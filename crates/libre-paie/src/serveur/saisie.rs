//! Saisie : lecture et validation **côté serveur** des formulaires (dossier, établissement,
//! salarié et contrat Syntec, variables du mois, cumuls). Fonctions pures : un formulaire entre,
//! une saisie validée ou la liste des erreurs par champ sort.
//!
//! Échec fermé : un champ obligatoire vide, un choix absent, un champ inconnu ou en double est
//! une erreur, jamais une valeur par défaut. Seuls les champs que l'étiquette déclare
//! facultatifs (« laisser vide s'il n'y en a pas ») peuvent manquer, et leur absence a le sens
//! écrit à l'écran (aucune prime, aucune absence…).
//!
//! Aucun montant n'est calculé ici : les nombres saisis sont lus exactement (décimaux, jamais de
//! flottant) et transmis au moteur. Seul un taux saisi en pourcentage est converti en fraction
//! (division exacte par cent).

use std::collections::BTreeMap;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{CheckedDiv, CheckedMul, Signed, Zero};
use paie_moteur::nombre::lire_date;
use paie_moteur::{
    Absence, CategorieEffectif, CategorieEffectifHs, CategoriePrevoyance, Contrat, ContratsPsc,
    Cumuls, GarantiesCategorie, NatureAbsence, NatureContrat, Nombre, Prime, Regularisation,
    Statut, TempsTravail, Variables,
};
use paie_referentiel::time::OffsetDateTime;
use paie_referentiel::{Referentiel, rationnel};
use paie_types::{Montant, Periode};

use super::depot::{
    Dossier, IdentiteSaisie, SaisieDossier, SaisieEtablissement, SaisieSalarie, Salarie,
    dernier_jour, premier_jour,
};

/// Convention collective des dossiers saisis : Syntec (seule convention prise en charge).
pub(crate) const CONVENTION_SYNTEC: &str = "Bureaux d'études techniques (Syntec)";
/// IDCC de la convention Syntec.
pub(crate) const IDCC_SYNTEC: &str = "1486";
/// Bornes techniques de la saisie (longueurs, coefficient), alignées sur les contraintes du
/// schéma PostgreSQL (migration 0004) ; rien de réglementaire.
const LONGUEUR_NOM: usize = 100;
const LONGUEUR_LIBELLE: usize = 200;
const LONGUEUR_REFERENCE: usize = 300;
const COEFFICIENT_MAX: u64 = 9999;

/// Paramètre du référentiel dont les clés donnent les territoires du prélèvement à la source.
const PARAMETRE_TERRITOIRES: &str = "pas-taux-non-personnalise";

/// Champs d'un formulaire envoyé, sans le jeton CSRF (vérifié en amont). `Debug` n'affiche que
/// les noms des champs : les valeurs (nom, NIR, salaire…) n'en sortent jamais.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Champs(BTreeMap<String, String>);

impl std::fmt::Debug for Champs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Champs")
            .field(&self.0.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl Champs {
    /// Lit les couples d'un formulaire : un champ en double ou hors de `admis` est refusé.
    pub(crate) fn lire(couples: Vec<(String, String)>, admis: &[&str]) -> Result<Self, String> {
        let mut m = BTreeMap::new();
        for (k, v) in couples {
            if k == super::auth::CHAMP_CSRF {
                continue;
            }
            if !admis.contains(&k.as_str()) {
                return Err(format!("champ inattendu : {}", borne(&k)));
            }
            if m.insert(k.clone(), v).is_some() {
                return Err(format!("champ en double : {}", borne(&k)));
            }
        }
        Ok(Self(m))
    }

    /// Valeur d'un champ, espaces de bord retirés ; vide si absent.
    pub(crate) fn valeur(&self, nom: &str) -> &str {
        self.0.get(nom).map_or("", |v| v.trim())
    }

    /// Pose une valeur (pré-remplissage d'un formulaire de modification).
    pub(crate) fn poser(&mut self, nom: &str, valeur: impl Into<String>) {
        self.0.insert(nom.to_owned(), valeur.into());
    }
}

fn borne(s: &str) -> String {
    s.chars().take(40).collect()
}

/// Erreurs d'un formulaire, par champ (le champ `""` porte une erreur générale).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Erreurs(pub(crate) BTreeMap<String, String>);

impl Erreurs {
    pub(super) fn ajouter(&mut self, champ: &str, message: impl Into<String>) {
        self.0
            .entry(champ.to_owned())
            .or_insert_with(|| message.into());
    }

    /// Erreur d'un champ.
    pub(crate) fn de(&self, champ: &str) -> Option<&str> {
        self.0.get(champ).map(String::as_str)
    }

    /// Aucune erreur ?
    pub(crate) fn vide(&self) -> bool {
        self.0.is_empty()
    }

    /// Erreur générale (hors champ), par exemple un refus du dépôt.
    pub(crate) fn generale(message: impl Into<String>) -> Self {
        let mut e = Self::default();
        e.ajouter("", message);
        e
    }
}

// ---------- Lecture de valeurs élémentaires ----------

/// Lecteur : accumule les erreurs, renvoie `None` pour un champ invalide.
pub(super) struct Lecteur<'a> {
    pub(super) c: &'a Champs,
    pub(super) e: Erreurs,
}

pub(super) const OBLIGATOIRE: &str = "obligatoire";

impl<'a> Lecteur<'a> {
    pub(super) fn new(c: &'a Champs) -> Self {
        Self {
            c,
            e: Erreurs::default(),
        }
    }

    pub(super) fn erreur<T>(&mut self, champ: &str, message: impl Into<String>) -> Option<T> {
        self.e.ajouter(champ, message);
        None
    }

    /// Texte obligatoire, 1 à `max` caractères, sans caractère de contrôle.
    pub(super) fn texte(&mut self, champ: &str, max: usize) -> Option<String> {
        let v = self.c.valeur(champ);
        if v.is_empty() {
            return self.erreur(champ, OBLIGATOIRE);
        }
        self.texte_valide(champ, v, max)
    }

    pub(super) fn texte_valide(&mut self, champ: &str, v: &str, max: usize) -> Option<String> {
        if v.chars().count() > max {
            return self.erreur(champ, format!("{max} caractères au plus"));
        }
        if v.chars().any(char::is_control) {
            return self.erreur(champ, "caractère de contrôle interdit");
        }
        Some(v.to_owned())
    }

    /// Choix parmi `options` (valeur du formulaire, valeur rendue) ; vide = erreur.
    pub(super) fn choix<T: Copy>(&mut self, champ: &str, options: &[(&str, T)]) -> Option<T> {
        let v = self.c.valeur(champ);
        if v.is_empty() {
            return self.erreur(champ, "choix obligatoire");
        }
        match options.iter().find(|(k, _)| *k == v) {
            Some((_, t)) => Some(*t),
            None => self.erreur(champ, "choix inconnu"),
        }
    }

    pub(super) fn oui_non(&mut self, champ: &str) -> Option<bool> {
        self.choix(champ, &[("oui", true), ("non", false)])
    }

    /// Nombre exact (virgule ou point décimal, ou fraction `p/q`).
    pub(super) fn nombre_brut(&mut self, champ: &str, v: &str) -> Option<BigRational> {
        let normal = v.replace(',', ".");
        match rationnel(&normal) {
            Some(r) => Some(r),
            None => self.erreur(champ, "nombre attendu (par exemple 130,5)"),
        }
    }

    /// Nombre strictement positif obligatoire.
    pub(super) fn nombre_positif(&mut self, champ: &str) -> Option<BigRational> {
        let v = self.c.valeur(champ).to_owned();
        if v.is_empty() {
            return self.erreur(champ, OBLIGATOIRE);
        }
        let r = self.nombre_brut(champ, &v)?;
        if r.is_positive() {
            Some(r)
        } else {
            self.erreur(champ, "doit être strictement positif")
        }
    }

    /// Nombre positif ou nul facultatif (vide : absent).
    pub(super) fn nombre_facultatif(&mut self, champ: &str) -> Option<Option<BigRational>> {
        let v = self.c.valeur(champ).to_owned();
        if v.is_empty() {
            return Some(None);
        }
        let r = self.nombre_brut(champ, &v)?;
        if r.is_negative() {
            return self.erreur(champ, "ne peut pas être négatif");
        }
        Some(Some(r))
    }

    /// Pourcentage strictement compris entre 0 et 100, rendu en fraction (division exacte).
    pub(super) fn pourcentage(&mut self, champ: &str, zero_admis: bool) -> Option<BigRational> {
        let v = self.c.valeur(champ).to_owned();
        if v.is_empty() {
            return self.erreur(champ, OBLIGATOIRE);
        }
        let r = self.nombre_brut(champ, &v)?;
        let cent = BigRational::from_integer(BigInt::from(100));
        if r.is_negative() || (r.is_zero() && !zero_admis) || r >= cent {
            return self.erreur(champ, "pourcentage hors de l'intervalle admis");
        }
        r.checked_div(&cent)
    }

    /// Montant en euros (au centime), obligatoire.
    pub(super) fn montant(&mut self, champ: &str) -> Option<Montant> {
        let v = self.c.valeur(champ).to_owned();
        if v.is_empty() {
            return self.erreur(champ, OBLIGATOIRE);
        }
        self.montant_brut(champ, &v)
    }

    pub(super) fn montant_brut(&mut self, champ: &str, v: &str) -> Option<Montant> {
        let sans_espaces: String = v.chars().filter(|c| !c.is_whitespace()).collect();
        match sans_espaces.parse::<Montant>() {
            Ok(m) if m.centimes() < 0 => self.erreur(champ, "ne peut pas être négatif"),
            Ok(m) => Some(m),
            Err(_) => self.erreur(champ, "montant en euros attendu (par exemple 2 500,00)"),
        }
    }

    /// Montant facultatif : vide signifie « aucun » (l'étiquette le dit).
    pub(super) fn montant_facultatif(&mut self, champ: &str) -> Option<Option<Montant>> {
        let v = self.c.valeur(champ).to_owned();
        if v.is_empty() {
            return Some(None);
        }
        self.montant_brut(champ, &v).map(Some)
    }

    pub(super) fn date(&mut self, champ: &str) -> Option<paie_referentiel::time::Date> {
        let v = self.c.valeur(champ).to_owned();
        if v.is_empty() {
            return self.erreur(champ, OBLIGATOIRE);
        }
        match lire_date(&v) {
            Some(d) => Some(d),
            None => self.erreur(champ, "date AAAA-MM-JJ attendue"),
        }
    }

    pub(super) fn date_facultative(
        &mut self,
        champ: &str,
    ) -> Option<Option<paie_referentiel::time::Date>> {
        if self.c.valeur(champ).is_empty() {
            return Some(None);
        }
        self.date(champ).map(Some)
    }

    pub(super) fn entier<T: TryFrom<u64>>(&mut self, champ: &str, min: u64, max: u64) -> Option<T> {
        let v = self.c.valeur(champ).to_owned();
        if v.is_empty() {
            return self.erreur(champ, OBLIGATOIRE);
        }
        let n = if !v.is_empty() && v.len() <= 6 && v.bytes().all(|b| b.is_ascii_digit()) {
            v.parse::<u64>().ok()
        } else {
            None
        };
        match n {
            Some(n) if (min..=max).contains(&n) => T::try_from(n).ok().or_else(|| {
                self.e.ajouter(champ, "entier hors bornes");
                None
            }),
            _ => self.erreur(champ, format!("entier de {min} à {max} attendu")),
        }
    }

    pub(super) fn fin<T>(self, valeur: Option<T>) -> Result<T, Erreurs> {
        match valeur {
            Some(v) if self.e.vide() => Ok(v),
            _ => {
                let mut e = self.e;
                if e.vide() {
                    e.ajouter("", "saisie incomplète");
                }
                Err(e)
            }
        }
    }
}

// ---------- Identifiants ----------

/// Clé de Luhn (SIREN, SIRET).
fn luhn(chiffres: &str) -> bool {
    let mut somme = 0_u32;
    for (i, b) in chiffres.bytes().rev().enumerate() {
        let Some(c) = char::from(b).to_digit(10) else {
            return false;
        };
        let c = if i % 2 == 1 {
            let d = c.saturating_mul(2);
            if d > 9 { d.saturating_sub(9) } else { d }
        } else {
            c
        };
        somme = somme.saturating_add(c);
    }
    somme.is_multiple_of(10)
}

fn chiffres(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_digit())
}

/// SIREN : 9 chiffres, clé de Luhn.
pub(crate) fn siren_valide(s: &str) -> bool {
    chiffres(s, 9) && luhn(s)
}

/// SIREN de La Poste, dont les SIRET suivent une autre règle de contrôle (INSEE).
const SIREN_LA_POSTE: &str = "356000000";

/// SIRET : 14 chiffres, clé de Luhn (pour La Poste : somme des chiffres multiple de 5).
pub(crate) fn siret_valide(s: &str) -> bool {
    if !chiffres(s, 14) {
        return false;
    }
    if s.starts_with(SIREN_LA_POSTE) {
        let somme: u32 = s.bytes().filter_map(|b| char::from(b).to_digit(10)).sum();
        return somme.is_multiple_of(5);
    }
    luhn(s)
}

/// NIR : 13 caractères (département corse `2A`/`2B` admis) et clé de contrôle sur 2 chiffres,
/// `97 − (NIR mod 97)`, `2A` lu `19` et `2B` lu `18` pour le calcul de la clé.
pub(crate) fn nir_valide(s: &str) -> bool {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if s.len() != 15 || !s.is_ascii() {
        return false;
    }
    let Some((corps, cle)) = s.split_at_checked(13) else {
        return false;
    };
    let (Some(avant), Some(dep), Some(apres)) = (corps.get(..5), corps.get(5..7), corps.get(7..))
    else {
        return false;
    };
    let corps = match dep {
        "2A" | "2a" => format!("{avant}19{apres}"),
        "2B" | "2b" => format!("{avant}18{apres}"),
        _ => corps.to_owned(),
    };
    if !chiffres(&corps, 13) || !chiffres(cle, 2) {
        return false;
    }
    if !matches!(
        corps.as_bytes().first(),
        Some(b'1' | b'2' | b'3' | b'4' | b'7' | b'8')
    ) {
        return false;
    }
    let (Ok(n), Ok(k)) = (corps.parse::<u64>(), cle.parse::<u64>()) else {
        return false;
    };
    97_u64.checked_sub(n % 97) == Some(k)
}

/// NIR normalisé : sans espace, `2a`/`2b` en majuscules.
pub(crate) fn nir_normalise(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_uppercase()
}

fn naf_valide(s: &str) -> bool {
    match s.as_bytes() {
        [a, b, c, d, e] => {
            [a, b, c, d].iter().all(|x| x.is_ascii_digit()) && e.is_ascii_uppercase()
        }
        _ => false,
    }
}

fn commune_insee_valide(s: &str) -> bool {
    match s.as_bytes() {
        [a, b, c, d, e] => {
            [c, d, e].iter().all(|x| x.is_ascii_digit())
                && (a.is_ascii_digit() && b.is_ascii_digit()
                    || (*a == b'2' && matches!(b, b'A' | b'B')))
        }
        _ => false,
    }
}

fn matricule_valide(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn position_valide(s: &str) -> bool {
    !s.is_empty() && s.len() <= 20 && s.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

// ---------- Nombres exacts : écriture ----------

/// Écrit un rationnel en décimal exact (`0.009`), si son développement est fini (12 décimales au
/// plus) ; sinon `None`.
pub(crate) fn decimal(r: &BigRational) -> Option<String> {
    let dix = BigInt::from(10);
    let mut puissance = BigInt::from(1);
    for k in 0..=12_usize {
        let produit = r.checked_mul(&BigRational::from_integer(puissance.clone()))?;
        if produit.is_integer() {
            let n = produit.to_integer();
            let signe = if n.is_negative() { "-" } else { "" };
            let chiffres = n.abs().to_string();
            if k == 0 {
                return Some(format!("{signe}{chiffres}"));
            }
            let largeur = k.saturating_add(1);
            let chiffres = format!("{chiffres:0>largeur$}");
            let coupe = chiffres.len().saturating_sub(k);
            let (ent, dec) = chiffres.split_at_checked(coupe)?;
            return Some(format!("{signe}{ent}.{dec}"));
        }
        puissance = puissance.checked_mul(&dix)?;
    }
    None
}

/// Fraction multipliée par cent (pourcentage), exactement.
fn fois_cent(r: &BigRational) -> Option<BigRational> {
    r.checked_mul(&BigRational::from_integer(BigInt::from(100)))
}

/// Fraction (`0.009`) écrite en pourcentage (`0.9`), pour pré-remplir un formulaire.
pub(crate) fn en_pourcentage(fraction: &str) -> String {
    rationnel(fraction)
        .and_then(|r| fois_cent(&r))
        .and_then(|r| decimal(&r))
        .unwrap_or_default()
}

fn nombre_texte(n: &Nombre) -> String {
    decimal(n.valeur()).unwrap_or_else(|| n.canonique())
}

// ---------- Dossier ----------

/// Champs du formulaire de dossier.
pub(crate) const CHAMPS_DOSSIER: &[&str] = &[
    "raison_sociale",
    "siren",
    "adresse",
    "periode",
    "categorie_effectif",
    "categorie_effectif_hs",
    "regularisation_rgdu",
    "assujetti_forfait_social",
];

fn periode(texte: &str) -> Option<Periode> {
    let (a, m) = texte.split_once('-')?;
    if a.len() != 4 || m.len() != 2 {
        return None;
    }
    Periode::new(a.parse().ok()?, m.parse().ok()?).ok()
}

/// Valide le formulaire d'un dossier employeur.
pub(crate) fn valider_dossier(c: &Champs) -> Result<SaisieDossier, Erreurs> {
    let mut l = Lecteur::new(c);
    let raison_sociale = l.texte("raison_sociale", LONGUEUR_LIBELLE);
    let siren = {
        let v: String = c
            .valeur("siren")
            .chars()
            .filter(|x| !x.is_whitespace())
            .collect();
        if v.is_empty() {
            l.erreur("siren", OBLIGATOIRE)
        } else if siren_valide(&v) {
            Some(v)
        } else {
            l.erreur("siren", "SIREN invalide (9 chiffres, clé de contrôle)")
        }
    };
    let lignes: Vec<String> = c
        .valeur("adresse")
        .lines()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(str::to_owned)
        .collect();
    let adresse = if lignes.is_empty() {
        l.erreur("adresse", OBLIGATOIRE)
    } else if lignes.len() > 4 {
        l.erreur("adresse", "quatre lignes au plus")
    } else if lignes
        .iter()
        .any(|x| x.chars().count() > LONGUEUR_LIBELLE || x.chars().any(char::is_control))
    {
        l.erreur("adresse", "lignes trop longues ou caractère de contrôle")
    } else {
        Some(lignes)
    };
    let p = match c.valeur("periode") {
        "" => l.erreur("periode", OBLIGATOIRE),
        v => periode(v).or_else(|| l.erreur("periode", "mois AAAA-MM attendu")),
    };
    let ce = l.choix(
        "categorie_effectif",
        &[
            ("moins_de_50", CategorieEffectif::MoinsDe50),
            ("50_et_plus", CategorieEffectif::CinquanteEtPlus),
        ],
    );
    let ce_hs = l.choix(
        "categorie_effectif_hs",
        &[
            ("moins_de_20", CategorieEffectifHs::MoinsDe20),
            ("20_et_plus", CategorieEffectifHs::VingtEtPlus),
        ],
    );
    let forfait_social = l.oui_non("assujetti_forfait_social");
    let regul = l.choix(
        "regularisation_rgdu",
        &[
            ("progressive", Regularisation::Progressive),
            ("annuelle", Regularisation::Annuelle),
        ],
    );
    let r = (|| {
        Some(SaisieDossier {
            raison_sociale: raison_sociale?,
            siren: siren?,
            adresse: adresse?,
            convention: CONVENTION_SYNTEC.to_owned(),
            periode: p?,
            paie: paie_moteur::Dossier {
                idcc: Some(IDCC_SYNTEC.to_owned()),
                categorie_effectif: ce?,
                categorie_effectif_heures_supplementaires: ce_hs?,
                regularisation_rgdu: regul?,
                assujetti_forfait_social: forfait_social?,
            },
        })
    })();
    l.fin(r)
}

/// Champs pré-remplis depuis un dossier saisi.
pub(crate) fn champs_dossier(d: &Dossier) -> Champs {
    let mut c = Champs::default();
    c.poser("raison_sociale", d.raison_sociale.clone());
    c.poser("siren", d.siren.clone());
    c.poser("adresse", d.adresse.join("\n"));
    c.poser(
        "periode",
        format!("{:04}-{:02}", d.periode.annee(), d.periode.mois()),
    );
    if let Some(p) = &d.paie {
        c.poser("categorie_effectif", p.categorie_effectif.cle());
        c.poser(
            "categorie_effectif_hs",
            p.categorie_effectif_heures_supplementaires.cle(),
        );
        c.poser(
            "regularisation_rgdu",
            match p.regularisation_rgdu {
                Regularisation::Progressive => "progressive",
                Regularisation::Annuelle => "annuelle",
            },
        );
        c.poser("assujetti_forfait_social", oui(p.assujetti_forfait_social));
    }
    c
}

// ---------- Établissement ----------

/// Champs du formulaire d'établissement.
pub(crate) const CHAMPS_ETABLISSEMENT: &[&str] = &[
    "siret",
    "nom",
    "naf",
    "commune",
    "commune_insee",
    "territoire",
    "versement_mobilite",
    "horaire_collectif",
    "at_mp",
    "at_mp_source",
];

/// Territoires du prélèvement à la source connus du référentiel (clés du barème du taux non
/// personnalisé), triés.
pub(crate) fn territoires(r: &Referentiel) -> Vec<String> {
    let mut v: Vec<String> = r
        .parametre(PARAMETRE_TERRITOIRES)
        .map(|p| {
            p.entrees
                .iter()
                .filter_map(|e| match e {
                    paie_referentiel::Entree::Valeur(v) => v
                        .cle
                        .couples()
                        .find(|(d, _)| *d == "territoire")
                        .map(|(_, x)| x.to_owned()),
                    paie_referentiel::Entree::Annulation(_) => None,
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v.dedup();
    v
}

/// Valide le formulaire d'un établissement du dossier de SIREN `siren`.
pub(crate) fn valider_etablissement(
    c: &Champs,
    siren: &str,
    territoires: &[String],
) -> Result<SaisieEtablissement, Erreurs> {
    let mut l = Lecteur::new(c);
    let siret: String = c
        .valeur("siret")
        .chars()
        .filter(|x| !x.is_whitespace())
        .collect();
    let siret = if siret.is_empty() {
        l.erreur("siret", OBLIGATOIRE)
    } else if !siret_valide(&siret) {
        l.erreur("siret", "SIRET invalide (14 chiffres, clé de contrôle)")
    } else if !siret.starts_with(siren) {
        l.erreur("siret", "le SIRET doit commencer par le SIREN du dossier")
    } else {
        Some(siret)
    };
    let nom = l.texte("nom", LONGUEUR_LIBELLE);
    let naf = {
        let v = c.valeur("naf").replace('.', "").to_uppercase();
        if v.is_empty() {
            l.erreur("naf", OBLIGATOIRE)
        } else if naf_valide(&v) {
            Some(v)
        } else {
            l.erreur("naf", "code NAF attendu (par exemple 6202A)")
        }
    };
    let commune = l.texte("commune", LONGUEUR_LIBELLE);
    let insee = {
        let v = c.valeur("commune_insee").to_uppercase();
        if v.is_empty() {
            l.erreur("commune_insee", OBLIGATOIRE)
        } else if commune_insee_valide(&v) {
            Some(v)
        } else {
            l.erreur(
                "commune_insee",
                "code INSEE de commune attendu (5 caractères)",
            )
        }
    };
    let territoire = match c.valeur("territoire") {
        "" => l.erreur("territoire", "choix obligatoire"),
        v if territoires.iter().any(|t| t == v) => Some(v.to_owned()),
        _ => l.erreur("territoire", "territoire inconnu du référentiel"),
    };
    let vm = l.oui_non("versement_mobilite");
    let horaire = l
        .nombre_facultatif("horaire_collectif")
        .map(|o| o.filter(|r| !r.is_zero()).map(Nombre));
    if c.valeur("horaire_collectif").replace(',', ".").trim() == "0" {
        l.e.ajouter("horaire_collectif", "doit être strictement positif");
    }
    let (at_mp, at_mp_source) = match (c.valeur("at_mp"), c.valeur("at_mp_source")) {
        ("", "") => (Some(None), Some(None)),
        ("", _) => (
            l.erreur("at_mp", "taux exigé avec la référence de la notification"),
            None,
        ),
        (_, "") => (
            None,
            l.erreur(
                "at_mp_source",
                "référence de la notification exigée avec le taux",
            ),
        ),
        _ => (
            l.pourcentage("at_mp", false)
                .and_then(|r| decimal(&r).or_else(|| l.erreur("at_mp", "taux trop précis")))
                .map(Some),
            l.texte("at_mp_source", LONGUEUR_REFERENCE).map(Some),
        ),
    };
    let r = (|| {
        Some(SaisieEtablissement {
            siret: siret?,
            nom: nom?,
            naf: naf?,
            commune: commune?,
            paie: paie_moteur::Etablissement {
                commune: insee?,
                territoire: territoire?,
                assujetti_versement_mobilite: vm?,
                horaire_collectif_mensuel: horaire?,
            },
            at_mp: at_mp?,
            at_mp_source: at_mp_source?,
        })
    })();
    l.fin(r)
}

/// Champs pré-remplis depuis un établissement saisi.
pub(crate) fn champs_etablissement(e: &super::depot::Etablissement) -> Champs {
    let mut c = Champs::default();
    c.poser("siret", e.siret.clone());
    c.poser("nom", e.nom.clone());
    c.poser("naf", e.naf.clone());
    c.poser("commune", e.commune.clone());
    if let Some(p) = &e.paie {
        c.poser("commune_insee", p.commune.clone());
        c.poser("territoire", p.territoire.clone());
        c.poser(
            "versement_mobilite",
            if p.assujetti_versement_mobilite {
                "oui"
            } else {
                "non"
            },
        );
        if let Some(h) = &p.horaire_collectif_mensuel {
            c.poser("horaire_collectif", nombre_texte(h));
        }
    }
    if let Some(t) = &e.at_mp {
        c.poser("at_mp", en_pourcentage(t));
    }
    if let Some(s) = &e.at_mp_source {
        c.poser("at_mp_source", s.clone());
    }
    c
}

// ---------- Protection sociale complémentaire (contrats du dossier) ----------

/// Catégories des contrats de prévoyance et de frais de santé, et leur préfixe de champ.
const CATEGORIES_PSC: [(&str, CategoriePrevoyance); 2] = [
    ("cadre", CategoriePrevoyance::Cadre),
    ("non_cadre", CategoriePrevoyance::NonCadre),
];

/// Garanties d'une catégorie : (suffixe du champ, libellé, est un taux en pourcentage).
pub(crate) const GARANTIES_PSC: &[(&str, &str, bool)] = &[
    (
        "prevoyance_salarial_t1",
        "Prévoyance, part salariale, tranche 1 (%)",
        true,
    ),
    (
        "prevoyance_patronal_t1",
        "Prévoyance, part patronale, tranche 1 (%)",
        true,
    ),
    (
        "prevoyance_salarial_t2",
        "Prévoyance, part salariale, tranche 2 (%)",
        true,
    ),
    (
        "prevoyance_patronal_t2",
        "Prévoyance, part patronale, tranche 2 (%)",
        true,
    ),
    (
        "sante_salariale",
        "Frais de santé, cotisation salariale mensuelle (€)",
        false,
    ),
    (
        "sante_patronale",
        "Frais de santé, cotisation patronale mensuelle (€)",
        false,
    ),
];

/// Champs du formulaire des contrats de protection sociale.
pub(crate) fn champs_contrats_psc() -> Vec<String> {
    let mut v = vec!["reference".to_owned(), "effet_debut".to_owned()];
    for (cat, _) in CATEGORIES_PSC {
        v.push(format!("{cat}_couverte"));
        for (g, _, _) in GARANTIES_PSC {
            v.push(format!("{cat}_{g}"));
        }
    }
    v
}

fn garanties(l: &mut Lecteur<'_>, cat: &str) -> Option<Option<GarantiesCategorie>> {
    match l.oui_non(&format!("{cat}_couverte"))? {
        false => {
            for (g, _, _) in GARANTIES_PSC {
                let champ = format!("{cat}_{g}");
                if !l.c.valeur(&champ).is_empty() {
                    l.e.ajouter(&champ, "sans objet : catégorie non couverte");
                }
            }
            Some(None)
        }
        true => {
            let mut taux = Vec::new();
            let mut montants = Vec::new();
            for (g, _, est_taux) in GARANTIES_PSC {
                let champ = format!("{cat}_{g}");
                if *est_taux {
                    taux.push(l.pourcentage(&champ, true).map(Nombre));
                } else {
                    montants.push(l.montant(&champ));
                }
            }
            let mut t = taux.into_iter();
            let mut m = montants.into_iter();
            let mut tx = || t.next().flatten();
            let mut mx = || m.next().flatten();
            Some(Some(GarantiesCategorie {
                prevoyance_salarial_t1: tx()?,
                prevoyance_patronal_t1: tx()?,
                prevoyance_salarial_t2: tx()?,
                prevoyance_patronal_t2: tx()?,
                sante_salariale: mx()?,
                sante_patronale: mx()?,
            }))
        }
    }
}

/// Valide les contrats de prévoyance et de frais de santé du dossier ; `saisi_le` est l'instant de
/// la saisie (instant de connaissance de ces valeurs).
pub(crate) fn valider_contrats_psc(
    c: &Champs,
    saisi_le: OffsetDateTime,
) -> Result<ContratsPsc, Erreurs> {
    let mut l = Lecteur::new(c);
    let reference = l.texte("reference", LONGUEUR_REFERENCE);
    let effet = l.date("effet_debut");
    let cadre = garanties(&mut l, "cadre");
    let non_cadre = garanties(&mut l, "non_cadre");
    if matches!((&cadre, &non_cadre), (Some(None), Some(None))) {
        l.e.ajouter(
            "cadre_couverte",
            "au moins une catégorie doit être couverte",
        );
    }
    let r = (|| {
        Some(ContratsPsc {
            reference: reference?,
            effet_debut: effet?,
            saisi_le: paie_moteur::nombre::ecrire_instant(saisi_le),
            cadre: cadre?,
            non_cadre: non_cadre?,
        })
    })();
    l.fin(r)
}

/// Champs pré-remplis depuis les contrats du dossier.
pub(crate) fn champs_contrats_psc_depuis(p: &ContratsPsc) -> Champs {
    let mut c = Champs::default();
    c.poser("reference", p.reference.clone());
    c.poser(
        "effet_debut",
        paie_moteur::nombre::ecrire_date(p.effet_debut),
    );
    for (cat, categorie) in CATEGORIES_PSC {
        let g = match categorie {
            CategoriePrevoyance::Cadre => &p.cadre,
            CategoriePrevoyance::NonCadre => &p.non_cadre,
        };
        c.poser(&format!("{cat}_couverte"), oui(g.is_some()));
        if let Some(g) = g {
            let pct = |n: &Nombre| {
                fois_cent(n.valeur())
                    .and_then(|r| decimal(&r))
                    .unwrap_or_default()
            };
            c.poser(
                &format!("{cat}_prevoyance_salarial_t1"),
                pct(&g.prevoyance_salarial_t1),
            );
            c.poser(
                &format!("{cat}_prevoyance_patronal_t1"),
                pct(&g.prevoyance_patronal_t1),
            );
            c.poser(
                &format!("{cat}_prevoyance_salarial_t2"),
                pct(&g.prevoyance_salarial_t2),
            );
            c.poser(
                &format!("{cat}_prevoyance_patronal_t2"),
                pct(&g.prevoyance_patronal_t2),
            );
            c.poser(
                &format!("{cat}_sante_salariale"),
                g.sante_salariale.to_string(),
            );
            c.poser(
                &format!("{cat}_sante_patronale"),
                g.sante_patronale.to_string(),
            );
        }
    }
    c
}

// ---------- Salarié ----------

/// Champs de l'identité (création seulement).
pub(crate) const CHAMPS_IDENTITE: &[&str] = &["nom", "prenoms", "nir"];

/// Noms des cumuls de l'année, dans l'ordre de `paie_moteur::Cumuls`, avec leur libellé.
pub(crate) const CUMULS: &[(&str, &str)] = &[
    ("cumul_remuneration", "Rémunération brute soumise"),
    ("cumul_plafond", "Plafonds de sécurité sociale des périodes"),
    ("cumul_tranche_1", "Assiette de la tranche 1"),
    ("cumul_tranche_2", "Assiette de la tranche 2"),
    ("cumul_chomage", "Assiette chômage"),
    ("cumul_apec", "Assiette APEC"),
    ("cumul_cet", "Assiette de la CET"),
    ("cumul_revenus_csg", "Revenus d'activité soumis à la CSG"),
    (
        "cumul_csg_dans_la_limite",
        "Part dans la limite de quatre plafonds",
    ),
    ("cumul_smic_rgdu", "SMIC de référence de la RGDU"),
    ("cumul_reduction_rgdu", "RGDU déjà appliquée"),
    (
        "cumul_heures_supplementaires_exonerees",
        "Heures supplémentaires déjà exonérées",
    ),
    ("cumul_net_imposable", "Net imposable"),
    ("cumul_prelevement_source", "Prélèvement à la source"),
];

/// Champs de la fiche de paie (création et modification).
pub(crate) const CHAMPS_FICHE: &[&str] = &[
    "matricule",
    "emploi",
    "etablissement",
    "statut",
    "position",
    "coefficient",
    "modalite",
    "categorie_prevoyance",
    "date_debut",
    "date_fin",
    "nature_contrat",
    "anciennete",
    "salaire_base",
    "temps",
    "heures_mensuelles",
    "temps_partiel",
    "heures_hebdomadaires",
    "proratiser_plafond",
    "jours_annuels",
    "assurance_chomage",
    "contrat_court",
    "pas",
    "taux_pas",
    "unites_theoriques",
    "absence_non_remuneree",
    "unites_hors_contrat",
    "prime_libelle",
    "prime_montant",
    "versements_non_soumis",
    "autres_retenues",
    "cumuls",
    "cumul_remuneration",
    "cumul_plafond",
    "cumul_tranche_1",
    "cumul_tranche_2",
    "cumul_chomage",
    "cumul_apec",
    "cumul_cet",
    "cumul_revenus_csg",
    "cumul_csg_dans_la_limite",
    "cumul_smic_rgdu",
    "cumul_reduction_rgdu",
    "cumul_heures_supplementaires_exonerees",
    "cumul_net_imposable",
    "cumul_prelevement_source",
];

/// Champs du formulaire de création d'un salarié.
pub(crate) fn champs_creation_salarie() -> Vec<&'static str> {
    CHAMPS_IDENTITE
        .iter()
        .chain(CHAMPS_FICHE.iter())
        .copied()
        .collect()
}

/// Valide l'identité d'un nouveau salarié.
pub(crate) fn valider_identite(c: &Champs) -> Result<IdentiteSaisie, Erreurs> {
    let mut l = Lecteur::new(c);
    let nom = l.texte("nom", LONGUEUR_NOM);
    let prenoms = l.texte("prenoms", LONGUEUR_NOM);
    let nir = match c.valeur("nir") {
        "" => l.erreur("nir", OBLIGATOIRE),
        v if nir_valide(v) => Some(nir_normalise(v)),
        _ => l.erreur("nir", "NIR invalide (15 caractères, clé de contrôle)"),
    };
    let r = (|| {
        Some(IdentiteSaisie {
            nom: nom?,
            prenoms: prenoms?,
            nir: nir?,
        })
    })();
    l.fin(r)
}

fn cumuls_nuls() -> Cumuls {
    Cumuls {
        remuneration: Montant::ZERO,
        plafond: Montant::ZERO,
        tranche_1: Montant::ZERO,
        tranche_2: Montant::ZERO,
        chomage: Montant::ZERO,
        apec: Montant::ZERO,
        cet: Montant::ZERO,
        revenus_csg: Montant::ZERO,
        csg_dans_la_limite: Montant::ZERO,
        smic_rgdu: Montant::ZERO,
        reduction_rgdu: Montant::ZERO,
        heures_supplementaires_exonerees: Montant::ZERO,
        net_imposable: Montant::ZERO,
        prelevement_source: Montant::ZERO,
    }
}

fn cumuls_saisis(l: &mut Lecteur<'_>) -> Option<Cumuls> {
    let mut m: Vec<Option<Montant>> = Vec::new();
    for (champ, _) in CUMULS {
        m.push(l.montant(champ));
    }
    let mut it = m.into_iter();
    let mut suivant = || it.next().flatten();
    Some(Cumuls {
        remuneration: suivant()?,
        plafond: suivant()?,
        tranche_1: suivant()?,
        tranche_2: suivant()?,
        chomage: suivant()?,
        apec: suivant()?,
        cet: suivant()?,
        revenus_csg: suivant()?,
        csg_dans_la_limite: suivant()?,
        smic_rgdu: suivant()?,
        reduction_rgdu: suivant()?,
        heures_supplementaires_exonerees: suivant()?,
        net_imposable: suivant()?,
        prelevement_source: suivant()?,
    })
}

/// Valide la fiche de paie d'un salarié du dossier `d` ; `connu_a` est l'instant de la saisie.
pub(crate) fn valider_fiche(
    c: &Champs,
    d: &Dossier,
    connu_a: OffsetDateTime,
) -> Result<SaisieSalarie, Erreurs> {
    let mut l = Lecteur::new(c);
    let matricule = match c.valeur("matricule") {
        "" => l.erreur("matricule", OBLIGATOIRE),
        v if matricule_valide(v) => Some(v.to_owned()),
        _ => l.erreur(
            "matricule",
            "1 à 64 caractères : lettres, chiffres, tiret, tiret bas",
        ),
    };
    let emploi = l.texte("emploi", LONGUEUR_LIBELLE);
    let etablissement = match c.valeur("etablissement") {
        "" => l.erreur("etablissement", "choix obligatoire"),
        v if d
            .etablissements
            .iter()
            .any(|e| e.code == v && e.paie.is_some()) =>
        {
            Some(v.to_owned())
        }
        _ => l.erreur("etablissement", "établissement inconnu"),
    };
    let statut = l.choix(
        "statut",
        &[
            ("etam", Statut::Etam),
            ("ingenieur_cadre", Statut::IngenieurCadre),
        ],
    );
    let position = match c.valeur("position") {
        "" => l.erreur("position", OBLIGATOIRE),
        v if position_valide(v) => Some(v.to_owned()),
        _ => l.erreur("position", "position attendue (par exemple 2.1)"),
    };
    let coefficient: Option<u16> = l.entier("coefficient", 1, COEFFICIENT_MAX);
    let modalite = l.choix("modalite", &[("1", 1_u8), ("2", 2), ("3", 3)]);
    let debut = l.date("date_debut");
    let fin = l.date_facultative("date_fin");
    let nature = l.choix(
        "nature_contrat",
        &[("cdi", NatureContrat::Cdi), ("cdd", NatureContrat::Cdd)],
    );
    let anciennete: Option<u32> = l.entier("anciennete", 0, 80);
    let salaire = l.montant("salaire_base");
    if salaire.is_some_and(|m| m == Montant::ZERO) {
        l.e.ajouter("salaire_base", "doit être strictement positif");
    }
    let mut hebdo: Option<Option<Nombre>> = Some(None);
    let temps = match l.choix("temps", &[("heures", true), ("forfait_jours", false)]) {
        Some(true) => {
            let h = l.nombre_positif("heures_mensuelles");
            let partiel = l.oui_non("temps_partiel");
            // Versement santé (CSS D. 911-7) : seuil en heures par semaine, exigé du temps partiel.
            hebdo = match (partiel, c.valeur("heures_hebdomadaires")) {
                (Some(true), "") => l.erreur(
                    "heures_hebdomadaires",
                    "exigée pour un temps partiel (versement santé, CSS D. 911-7)",
                ),
                (_, "") => Some(None),
                _ => l
                    .nombre_positif("heures_hebdomadaires")
                    .map(|x| Some(Nombre(x))),
            };
            let proratiser = match (partiel, c.valeur("proratiser_plafond")) {
                (Some(true), _) => l.oui_non("proratiser_plafond"),
                (_, "" | "non") => Some(false),
                (_, _) => l.erreur(
                    "proratiser_plafond",
                    "sans objet hors temps partiel : choisir « non »",
                ),
            };
            (|| {
                Some(TempsTravail::Heures {
                    heures_mensuelles: Nombre(h?),
                    temps_partiel: partiel?,
                    proratiser_plafond: proratiser?,
                })
            })()
        }
        Some(false) => {
            if !c.valeur("heures_hebdomadaires").is_empty() {
                hebdo = l.erreur(
                    "heures_hebdomadaires",
                    "sans objet pour un forfait en jours : laisser vide",
                );
            }
            l.nombre_positif("jours_annuels")
                .map(|j| TempsTravail::ForfaitJours {
                    jours_annuels: Nombre(j),
                })
        }
        None => None,
    };
    let chomage = l.oui_non("assurance_chomage");
    let categorie_prevoyance = l.choix(
        "categorie_prevoyance",
        &[
            ("cadre", CategoriePrevoyance::Cadre),
            ("non_cadre", CategoriePrevoyance::NonCadre),
        ],
    );
    let court = l.oui_non("contrat_court");
    let pas = match l.choix(
        "pas",
        &[("personnalise", 0_u8), ("grille", 1), ("option", 2)],
    ) {
        Some(0) => l
            .pourcentage("taux_pas", true)
            .map(|t| (Some(Nombre(t)), false)),
        Some(1) => Some((None, false)),
        Some(_) => Some((None, true)),
        None => None,
    };
    if matches!(pas, Some((None, _))) && !c.valeur("taux_pas").is_empty() {
        l.e.ajouter(
            "taux_pas",
            "un taux n'est admis qu'avec le choix « taux personnalisé »",
        );
    }
    // Variables du mois.
    let unites = l.nombre_positif("unites_theoriques");
    let mut absences = Vec::new();
    for (champ, nature) in [
        ("absence_non_remuneree", NatureAbsence::NonRemuneree),
        ("unites_hors_contrat", NatureAbsence::HorsContrat),
    ] {
        match l.nombre_facultatif(champ) {
            Some(Some(u)) if !u.is_zero() => absences.push(Absence {
                nature,
                unites: Nombre(u),
            }),
            _ => {}
        }
    }
    let primes = match (c.valeur("prime_libelle"), c.valeur("prime_montant")) {
        ("", "") => Some(Vec::new()),
        ("", _) => l.erreur("prime_libelle", "libellé exigé avec le montant"),
        (_, "") => l.erreur("prime_montant", "montant exigé avec le libellé"),
        _ => {
            let libelle = l.texte("prime_libelle", LONGUEUR_NOM);
            let montant = l.montant("prime_montant");
            (|| {
                Some(vec![Prime {
                    libelle: libelle?,
                    montant: montant?,
                }])
            })()
        }
    };
    let versements = l.montant_facultatif("versements_non_soumis");
    let retenues = l.montant_facultatif("autres_retenues");
    let cumuls = match l.choix("cumuls", &[("nuls", true), ("saisis", false)]) {
        Some(true) => {
            for (champ, _) in CUMULS {
                if !c.valeur(champ).is_empty() {
                    l.e.ajouter(champ, "sans objet avec des cumuls nuls");
                }
            }
            Some(cumuls_nuls())
        }
        Some(false) => cumuls_saisis(&mut l),
        None => None,
    };
    // Cohérence avec la période du dossier.
    let (premier, dernier) = (premier_jour(d.periode), dernier_jour(d.periode));
    if let (Some(debut), Some(dernier)) = (debut, dernier)
        && debut > dernier
    {
        l.e.ajouter("date_debut", "le contrat commence après la période de paie");
    }
    if let (Some(Some(fin)), Some(debut)) = (fin, debut)
        && fin < debut
    {
        l.e.ajouter("date_fin", "la fin précède le début");
    }
    if let (Some(Some(fin)), Some(premier)) = (fin, premier)
        && fin < premier
    {
        l.e.ajouter("date_fin", "le contrat finit avant la période de paie");
    }
    // Cumuls nuls refusés si le salarié était sous contrat avant ce mois, dans la même année :
    // des paies antérieures de l'année existent, leurs cumuls ne sont pas nuls.
    if let (Some(true), Some(debut), Some(premier)) = (
        matches!(c.valeur("cumuls"), "nuls").then_some(true),
        debut,
        premier,
    ) && debut < premier
        && d.periode.mois() > 1
    {
        l.e.ajouter(
            "cumuls",
            "sous contrat avant ce mois dans la même année : saisir les cumuls",
        );
    }
    let r = (|| {
        let (taux_pas, option) = pas?;
        Some(SaisieSalarie {
            matricule: matricule?,
            emploi: emploi?,
            position: position?,
            coefficient: coefficient?,
            etablissement: etablissement?,
            salarie: paie_moteur::Salarie {
                anciennete_annees: anciennete?,
                taux_pas,
                option_taux_non_personnalise: option,
            },
            contrat: Contrat {
                statut: statut?,
                categorie_prevoyance: categorie_prevoyance?,
                modalite: modalite?,
                date_debut: debut?,
                date_fin: fin?,
                nature: Some(nature?),
                salaire_base_mensuel: salaire?,
                temps_travail: temps?,
                heures_hebdomadaires: hebdo?,
                assujetti_assurance_chomage: chomage?,
                contrat_court_premiers_mois: court?,
                apprenti: false,
            },
            variables: Variables {
                unites_theoriques_mois: Nombre(unites?),
                absences,
                heures_supplementaires: Vec::new(),
                primes: primes?,
                conges_pris: None,
                indemnite_compensatrice: None,
                arret_maladie: None,
                versements_non_soumis: versements?.unwrap_or(Montant::ZERO),
                autres_retenues: retenues?.unwrap_or(Montant::ZERO),
            },
            cumuls: cumuls?,
            connu_a,
        })
    })();
    l.fin(r)
}

fn oui(b: bool) -> &'static str {
    if b { "oui" } else { "non" }
}

/// Champs pré-remplis depuis un salarié saisi.
pub(crate) fn champs_salarie(s: &Salarie) -> Champs {
    let mut c = Champs::default();
    let Some(f) = &s.saisie else {
        return c;
    };
    c.poser("matricule", f.matricule.clone());
    c.poser("emploi", f.emploi.clone());
    c.poser("etablissement", f.etablissement.clone());
    c.poser(
        "statut",
        match f.contrat.statut {
            Statut::Etam => "etam",
            Statut::IngenieurCadre => "ingenieur_cadre",
        },
    );
    c.poser("position", f.position.clone());
    c.poser("coefficient", f.coefficient.to_string());
    c.poser("modalite", f.contrat.modalite.to_string());
    c.poser("categorie_prevoyance", f.contrat.categorie_prevoyance.cle());
    c.poser(
        "date_debut",
        paie_moteur::nombre::ecrire_date(f.contrat.date_debut),
    );
    if let Some(fin) = f.contrat.date_fin {
        c.poser("date_fin", paie_moteur::nombre::ecrire_date(fin));
    }
    if let Some(n) = f.contrat.nature {
        c.poser(
            "nature_contrat",
            match n {
                NatureContrat::Cdi => "cdi",
                NatureContrat::Cdd => "cdd",
            },
        );
    }
    if let Some(h) = &f.contrat.heures_hebdomadaires {
        c.poser("heures_hebdomadaires", nombre_texte(h));
    }
    c.poser("anciennete", f.salarie.anciennete_annees.to_string());
    c.poser("salaire_base", f.contrat.salaire_base_mensuel.to_string());
    match &f.contrat.temps_travail {
        TempsTravail::Heures {
            heures_mensuelles,
            temps_partiel,
            proratiser_plafond,
        } => {
            c.poser("temps", "heures");
            c.poser("heures_mensuelles", nombre_texte(heures_mensuelles));
            c.poser("temps_partiel", oui(*temps_partiel));
            c.poser("proratiser_plafond", oui(*proratiser_plafond));
        }
        TempsTravail::ForfaitJours { jours_annuels } => {
            c.poser("temps", "forfait_jours");
            c.poser("jours_annuels", nombre_texte(jours_annuels));
        }
    }
    c.poser(
        "assurance_chomage",
        oui(f.contrat.assujetti_assurance_chomage),
    );
    c.poser("contrat_court", oui(f.contrat.contrat_court_premiers_mois));
    match (&f.salarie.taux_pas, f.salarie.option_taux_non_personnalise) {
        (_, true) => c.poser("pas", "option"),
        (Some(t), false) => {
            c.poser("pas", "personnalise");
            c.poser(
                "taux_pas",
                fois_cent(t.valeur())
                    .and_then(|r| decimal(&r))
                    .unwrap_or_default(),
            );
        }
        (None, false) => c.poser("pas", "grille"),
    }
    let v = &f.variables;
    c.poser("unites_theoriques", nombre_texte(&v.unites_theoriques_mois));
    for a in &v.absences {
        let champ = match a.nature {
            NatureAbsence::NonRemuneree => "absence_non_remuneree",
            NatureAbsence::HorsContrat => "unites_hors_contrat",
            NatureAbsence::Maladie => continue,
        };
        c.poser(champ, nombre_texte(&a.unites));
    }
    if let Some(p) = v.primes.first() {
        c.poser("prime_libelle", p.libelle.clone());
        c.poser("prime_montant", p.montant.to_string());
    }
    if v.versements_non_soumis != Montant::ZERO {
        c.poser("versements_non_soumis", v.versements_non_soumis.to_string());
    }
    if v.autres_retenues != Montant::ZERO {
        c.poser("autres_retenues", v.autres_retenues.to_string());
    }
    if f.cumuls == cumuls_nuls() {
        c.poser("cumuls", "nuls");
    } else {
        c.poser("cumuls", "saisis");
        let k = &f.cumuls;
        let valeurs = [
            k.remuneration,
            k.plafond,
            k.tranche_1,
            k.tranche_2,
            k.chomage,
            k.apec,
            k.cet,
            k.revenus_csg,
            k.csg_dans_la_limite,
            k.smic_rgdu,
            k.reduction_rgdu,
            k.heures_supplementaires_exonerees,
            k.net_imposable,
            k.prelevement_source,
        ];
        for ((champ, _), m) in CUMULS.iter().zip(valeurs) {
            c.poser(champ, m.to_string());
        }
    }
    c
}

#[cfg(test)]
pub(crate) mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing)]

    use super::*;
    use crate::serveur::depot::{Cycle, Etablissement};

    pub(crate) fn champs(couples: &[(&str, &str)]) -> Champs {
        let mut c = Champs::default();
        for (k, v) in couples {
            c.poser(k, *v);
        }
        c
    }

    /// Dossier fictif (SIREN prouvé absent des registres, voir `demo/README.md`).
    pub(crate) const DOSSIER_OK: &[(&str, &str)] = &[
        ("raison_sociale", "Société Saisie Exemple SAS (fictive)"),
        ("siren", "999 999 980"),
        ("adresse", "1 rue de l’Exemple\n75008 Paris"),
        ("periode", "2026-12"),
        ("categorie_effectif", "moins_de_50"),
        ("categorie_effectif_hs", "20_et_plus"),
        ("regularisation_rgdu", "progressive"),
        ("assujetti_forfait_social", "oui"),
    ];

    #[test]
    fn cles_de_controle() {
        assert!(siren_valide("999999980"));
        assert!(!siren_valide("999999981"), "clé fausse");
        assert!(!siren_valide("99999998"), "longueur");
        assert!(siret_valide("99999998000017"));
        assert!(!siret_valide("99999998000018"));
        assert!(
            siret_valide("35600000000001"),
            "La Poste : somme multiple de 5"
        );
        assert!(!siret_valide("35600000000002"));
        // NIR fictif : département 99 (né à l'étranger), code pays 999 ; clé 97 − (n mod 97).
        assert!(nir_valide("180019999999940"));
        assert!(nir_valide("1 80 01 99 999 999 40"));
        assert!(!nir_valide("180019999999941"), "clé fausse");
        assert!(!nir_valide("580019999999940"), "premier chiffre");
        // Corse : 2A lu 19 pour la clé.
        let n: u64 = 1_800_119_999_999;
        let cle = 97 - n % 97;
        assert!(nir_valide(&format!("180012A999999{cle:02}")));
        assert!(!nir_valide(&format!("1800119999999{:02}", (cle + 1) % 97)));
    }

    #[test]
    fn decimaux_exacts() {
        let r = |s: &str| rationnel(s).unwrap();
        assert_eq!(decimal(&r("9/1000")).unwrap(), "0.009");
        assert_eq!(decimal(&r("151.67")).unwrap(), "151.67");
        assert_eq!(decimal(&r("218")).unwrap(), "218");
        assert_eq!(decimal(&r("-1/4")).unwrap(), "-0.25");
        assert!(decimal(&r("1/3")).is_none(), "développement infini");
        assert_eq!(en_pourcentage("0.009"), "0.9");
    }

    #[test]
    fn dossier_valide_et_refus() {
        let d = valider_dossier(&champs(DOSSIER_OK)).unwrap();
        assert_eq!(d.siren, "999999980");
        assert_eq!(d.adresse.len(), 2);
        assert_eq!(d.paie.idcc.as_deref(), Some(IDCC_SYNTEC));
        // Chaque champ obligatoire retiré est une erreur sur ce champ : jamais de valeur par
        // défaut.
        for (champ, _) in DOSSIER_OK {
            let sans: Vec<(&str, &str)> = DOSSIER_OK
                .iter()
                .copied()
                .filter(|(k, _)| k != champ)
                .collect();
            let e = valider_dossier(&champs(&sans)).unwrap_err();
            assert!(e.de(champ).is_some(), "{champ} : {e:?}");
        }
        let mut c = champs(DOSSIER_OK);
        c.poser("siren", "999999981");
        assert!(valider_dossier(&c).unwrap_err().de("siren").is_some());
        c = champs(DOSSIER_OK);
        c.poser("categorie_effectif", "beaucoup");
        assert!(
            valider_dossier(&c)
                .unwrap_err()
                .de("categorie_effectif")
                .is_some()
        );
    }

    #[test]
    fn champs_inconnus_ou_en_double_refuses() {
        let ok = vec![("siren".to_owned(), "1".to_owned())];
        assert!(Champs::lire(ok, CHAMPS_DOSSIER).is_ok());
        let double = vec![
            ("siren".to_owned(), "1".to_owned()),
            ("siren".to_owned(), "2".to_owned()),
        ];
        assert!(Champs::lire(double, CHAMPS_DOSSIER).is_err());
        let inconnu = vec![("taux".to_owned(), "1".to_owned())];
        assert!(Champs::lire(inconnu, CHAMPS_DOSSIER).is_err());
        let csrf = vec![("_csrf".to_owned(), "x".to_owned())];
        assert!(Champs::lire(csrf, CHAMPS_DOSSIER).is_ok(), "jeton ignoré");
    }

    pub(crate) const ETAB_OK: &[(&str, &str)] = &[
        ("siret", "99999998000017"),
        ("nom", "Siège (fictif)"),
        ("naf", "62.02A"),
        ("commune", "Paris 8e"),
        ("commune_insee", "75108"),
        ("territoire", "metropole"),
        ("versement_mobilite", "oui"),
        ("horaire_collectif", ""),
        ("at_mp", "0,9"),
        ("at_mp_source", "Notification fictive"),
    ];

    #[test]
    fn etablissement_valide_et_refus() {
        let t = vec!["metropole".to_owned()];
        let e = valider_etablissement(&champs(ETAB_OK), "999999980", &t).unwrap();
        assert_eq!(e.at_mp.as_deref(), Some("0.009"));
        assert_eq!(e.naf, "6202A");
        assert_eq!(e.paie.horaire_collectif_mensuel, None);
        let mut c = champs(ETAB_OK);
        c.poser("siret", "99999996400011");
        assert!(
            valider_etablissement(&c, "999999980", &t)
                .unwrap_err()
                .de("siret")
                .is_some(),
            "SIRET d'un autre SIREN"
        );
        c = champs(ETAB_OK);
        c.poser("at_mp_source", "");
        assert!(
            valider_etablissement(&c, "999999980", &t)
                .unwrap_err()
                .de("at_mp_source")
                .is_some()
        );
        c = champs(ETAB_OK);
        c.poser("at_mp", "");
        c.poser("at_mp_source", "");
        let sans = valider_etablissement(&c, "999999980", &t).unwrap();
        assert_eq!(sans.at_mp, None, "taux absent : calcul refusé plus tard");
        c = champs(ETAB_OK);
        c.poser("territoire", "lune");
        assert!(
            valider_etablissement(&c, "999999980", &t)
                .unwrap_err()
                .de("territoire")
                .is_some()
        );
        c = champs(ETAB_OK);
        c.poser("versement_mobilite", "");
        assert!(
            valider_etablissement(&c, "999999980", &t)
                .unwrap_err()
                .de("versement_mobilite")
                .is_some()
        );
        c = champs(ETAB_OK);
        c.poser("horaire_collectif", "0");
        assert!(
            valider_etablissement(&c, "999999980", &t)
                .unwrap_err()
                .de("horaire_collectif")
                .is_some()
        );
    }

    pub(crate) const FICHE_OK: &[(&str, &str)] = &[
        ("matricule", "S-0001"),
        ("emploi", "Technicien support (fictif)"),
        ("etablissement", "99999998000017"),
        ("statut", "etam"),
        ("position", "1.1"),
        ("coefficient", "230"),
        ("modalite", "1"),
        ("categorie_prevoyance", "non_cadre"),
        ("date_debut", "2026-12-01"),
        ("nature_contrat", "cdi"),
        ("anciennete", "0"),
        ("salaire_base", "1897,39"),
        ("temps", "heures"),
        ("heures_mensuelles", "151,67"),
        ("temps_partiel", "non"),
        ("assurance_chomage", "oui"),
        ("contrat_court", "non"),
        ("pas", "grille"),
        ("unites_theoriques", "154"),
        ("cumuls", "nuls"),
    ];

    /// Contrats de protection sociale fictifs : ceux des bulletins de référence
    /// (`tests/golden/contrats-psc.toml`), taux saisis en pourcentage.
    pub(crate) const PSC_OK: &[(&str, &str)] = &[
        (
            "reference",
            "Contrats fictifs du dossier (aucun organisme réel)",
        ),
        ("effet_debut", "2026-01-01"),
        ("cadre_couverte", "oui"),
        ("cadre_prevoyance_salarial_t1", "0"),
        ("cadre_prevoyance_patronal_t1", "1,5"),
        ("cadre_prevoyance_salarial_t2", "0,6"),
        ("cadre_prevoyance_patronal_t2", "0,6"),
        ("cadre_sante_salariale", "40,25"),
        ("cadre_sante_patronale", "40,25"),
        ("non_cadre_couverte", "oui"),
        ("non_cadre_prevoyance_salarial_t1", "0,4"),
        ("non_cadre_prevoyance_patronal_t1", "0,45"),
        ("non_cadre_prevoyance_salarial_t2", "0,55"),
        ("non_cadre_prevoyance_patronal_t2", "0,55"),
        ("non_cadre_sante_salariale", "32,20"),
        ("non_cadre_sante_patronale", "48,30"),
    ];

    /// Les contrats saisis égalent ceux des bulletins de référence (même fichier que le
    /// harnais du moteur), à l'instant de saisie près.
    #[test]
    fn contrats_psc_valides_et_refus() {
        let attendus: ContratsPsc =
            toml::from_str(include_str!("../../../../tests/golden/contrats-psc.toml")).unwrap();
        let instant = paie_referentiel::instant_exact("2026-01-01T00:00:00Z").unwrap();
        let mut lus = valider_contrats_psc(&champs(PSC_OK), instant).unwrap();
        lus.reference = attendus.reference.clone();
        assert_eq!(lus, attendus);
        assert_eq!(
            valider_contrats_psc(&champs_contrats_psc_depuis(&lus), instant).unwrap(),
            lus,
            "aller-retour du formulaire"
        );
        for (champ, _) in PSC_OK {
            let sans: Vec<(&str, &str)> =
                PSC_OK.iter().copied().filter(|(k, _)| k != champ).collect();
            let e = valider_contrats_psc(&champs(&sans), instant).unwrap_err();
            assert!(e.de(champ).is_some(), "{champ} : {e:?}");
        }
        let mut c = champs(PSC_OK);
        c.poser("cadre_couverte", "non");
        assert!(
            valider_contrats_psc(&c, instant)
                .unwrap_err()
                .de("cadre_prevoyance_patronal_t1")
                .is_some()
        );
        for (k, _, _) in GARANTIES_PSC {
            c.poser(&format!("cadre_{k}"), "");
        }
        assert!(valider_contrats_psc(&c, instant).unwrap().cadre.is_none());
        c.poser("non_cadre_couverte", "non");
        for (k, _, _) in GARANTIES_PSC {
            c.poser(&format!("non_cadre_{k}"), "");
        }
        assert!(
            valider_contrats_psc(&c, instant)
                .unwrap_err()
                .de("cadre_couverte")
                .is_some()
        );
    }

    pub(crate) fn dossier_saisi() -> Dossier {
        let s = valider_dossier(&champs(DOSSIER_OK)).unwrap();
        let e = valider_etablissement(&champs(ETAB_OK), "999999980", &["metropole".to_owned()])
            .unwrap();
        Dossier {
            code: s.siren.clone(),
            raison_sociale: s.raison_sociale,
            siren: s.siren,
            adresse: s.adresse,
            convention: s.convention,
            periode: s.periode,
            cycle: Cycle::Saisie,
            etablissements: vec![Etablissement {
                code: e.siret.clone(),
                nom: e.nom,
                siret: e.siret,
                naf: e.naf,
                commune: e.commune,
                at_mp: e.at_mp,
                at_mp_source: e.at_mp_source,
                paie: Some(e.paie),
            }],
            paie: Some(s.paie),
            contrats_psc: None,
        }
    }

    fn instant() -> OffsetDateTime {
        paie_referentiel::instant_exact("2026-12-19T15:00:00Z").unwrap()
    }

    #[test]
    fn fiche_valide_et_refus() {
        let d = dossier_saisi();
        let f = valider_fiche(&champs(FICHE_OK), &d, instant()).unwrap();
        assert_eq!(
            f.contrat.salaire_base_mensuel,
            Montant::depuis_centimes(189_739)
        );
        assert!(f.variables.absences.is_empty() && f.variables.primes.is_empty());
        assert_eq!(f.cumuls, cumuls_nuls());
        assert!(f.entrees(&d).is_some());
        // Chaque champ obligatoire retiré : erreur sur ce champ.
        for (champ, _) in FICHE_OK {
            let sans: Vec<(&str, &str)> = FICHE_OK
                .iter()
                .copied()
                .filter(|(k, _)| k != champ)
                .collect();
            let e = valider_fiche(&champs(&sans), &d, instant()).unwrap_err();
            assert!(e.de(champ).is_some(), "{champ} : {e:?}");
        }
        // Taux personnalisé : obligatoire avec ce choix, interdit sans lui.
        let mut c = champs(FICHE_OK);
        c.poser("pas", "personnalise");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("taux_pas")
                .is_some()
        );
        c.poser("taux_pas", "7,5");
        let f = valider_fiche(&c, &d, instant()).unwrap();
        assert_eq!(
            f.salarie.taux_pas.unwrap().valeur(),
            &rationnel("0.075").unwrap()
        );
        c.poser("pas", "grille");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("taux_pas")
                .is_some()
        );
        // Contrat hors de la période.
        c = champs(FICHE_OK);
        c.poser("date_debut", "2027-01-05");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("date_debut")
                .is_some()
        );
        // Cumuls nuls refusés pour un salarié présent avant décembre.
        c = champs(FICHE_OK);
        c.poser("date_debut", "2025-03-01");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("cumuls")
                .is_some()
        );
        // Cumuls saisis : les quatorze montants sont exigés.
        c.poser("cumuls", "saisis");
        let e = valider_fiche(&c, &d, instant()).unwrap_err();
        assert_eq!(
            CUMULS.iter().filter(|(k, _)| e.de(k).is_some()).count(),
            CUMULS.len()
        );
        // Forfait jours : jours exigés.
        c = champs(FICHE_OK);
        c.poser("temps", "forfait_jours");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("jours_annuels")
                .is_some()
        );
        c.poser("jours_annuels", "218");
        assert!(valider_fiche(&c, &d, instant()).is_ok());
        // Temps partiel : le choix de proratisation et la durée hebdomadaire (versement santé,
        // CSS D. 911-7) deviennent obligatoires.
        c = champs(FICHE_OK);
        c.poser("temps_partiel", "oui");
        let e = valider_fiche(&c, &d, instant()).unwrap_err();
        assert!(e.de("proratiser_plafond").is_some());
        assert!(e.de("heures_hebdomadaires").is_some());
        c.poser("proratiser_plafond", "non");
        c.poser("heures_hebdomadaires", "24");
        let f = valider_fiche(&c, &d, instant()).unwrap();
        assert_eq!(
            f.contrat.heures_hebdomadaires.unwrap().valeur(),
            &rationnel("24").unwrap()
        );
        c.poser("heures_hebdomadaires", "0");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("heures_hebdomadaires")
                .is_some()
        );
        // Durée hebdomadaire sans objet pour un forfait en jours.
        c = champs(FICHE_OK);
        c.poser("temps", "forfait_jours");
        c.poser("jours_annuels", "218");
        c.poser("heures_hebdomadaires", "35");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("heures_hebdomadaires")
                .is_some()
        );
        // Nature du contrat : CDI ou CDD seulement, reprise dans la fiche.
        c = champs(FICHE_OK);
        c.poser("nature_contrat", "interim");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("nature_contrat")
                .is_some()
        );
        c.poser("nature_contrat", "cdd");
        let f = valider_fiche(&c, &d, instant()).unwrap();
        assert_eq!(f.contrat.nature, Some(NatureContrat::Cdd));
        // Prime : libellé et montant vont ensemble.
        c = champs(FICHE_OK);
        c.poser("prime_montant", "100");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("prime_libelle")
                .is_some()
        );
        // Établissement d'un autre dossier.
        c = champs(FICHE_OK);
        c.poser("etablissement", "99999996400011");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("etablissement")
                .is_some()
        );
        // Salaire nul refusé.
        c = champs(FICHE_OK);
        c.poser("salaire_base", "0");
        assert!(
            valider_fiche(&c, &d, instant())
                .unwrap_err()
                .de("salaire_base")
                .is_some()
        );
    }

    #[test]
    fn identite_valide_et_refus() {
        let c = champs(&[
            ("nom", "Fictif"),
            ("prenoms", "Camille"),
            ("nir", "1 80 01 99 999 999 40"),
        ]);
        let i = valider_identite(&c).unwrap();
        assert_eq!(i.nir, "180019999999940");
        assert_eq!(i.nom_affiche(), "FICTIF Camille");
        assert!(!format!("{i:?}").contains("18001"), "Debug masque le NIR");
        let mut c2 = c.clone();
        c2.poser("nir", "180019999999941");
        assert!(valider_identite(&c2).unwrap_err().de("nir").is_some());
    }

    /// Aller-retour : une fiche relue dans un formulaire puis revalidée est identique.
    #[test]
    fn aller_retour_des_formulaires() {
        let d = dossier_saisi();
        assert_eq!(
            valider_dossier(&champs_dossier(&d)).unwrap().paie,
            d.paie.clone().unwrap()
        );
        let e = &d.etablissements[0];
        let relu = valider_etablissement(
            &champs_etablissement(e),
            "999999980",
            &["metropole".to_owned()],
        )
        .unwrap();
        assert_eq!(relu.at_mp, e.at_mp);
        let mut c = champs(FICHE_OK);
        c.poser("pas", "personnalise");
        c.poser("taux_pas", "7.5");
        c.poser("prime_libelle", "Prime exceptionnelle (fictive)");
        c.poser("prime_montant", "150,00");
        c.poser("absence_non_remuneree", "7");
        c.poser("nature_contrat", "cdd");
        c.poser("date_fin", "2027-05-31");
        c.poser("temps_partiel", "oui");
        c.poser("proratiser_plafond", "non");
        c.poser("heures_hebdomadaires", "24,5");
        let f = valider_fiche(&c, &d, instant()).unwrap();
        assert_eq!(f.contrat.nature, Some(NatureContrat::Cdd));
        assert!(f.contrat.heures_hebdomadaires.is_some());
        let s = Salarie {
            code: "s-1".to_owned(),
            nom: "FICTIF Camille".to_owned(),
            matricule: f.matricule.clone(),
            emploi: f.emploi.clone(),
            classification: Some(f.classification()),
            etablissement: f.etablissement.clone(),
            entrees: f.entrees(&d).unwrap(),
            connu_a: instant(),
            conge: None,
            variables_confirmees: false,
            cas_reference: None,
            saisie: Some(f.clone()),
        };
        assert_eq!(
            valider_fiche(&champs_salarie(&s), &d, instant()).unwrap(),
            f
        );
    }
}
