//! Données déclaratives saisies à l'écran : ce que la DSN mensuelle et la DPAE exigent en plus du
//! bulletin (émetteur, contact, adresses, organismes destinataires, identité et contrat au sens
//! DSN de chaque salarié, données d'embauche), et paramétrage des congés du dossier (ADR-0022).
//!
//! - **Validation pure, côté serveur**, champ par champ, sans valeur par défaut : un champ
//!   obligatoire vide est une erreur sur ce champ ; un champ facultatif l'est par son étiquette
//!   (« laisser vide s'il n'y en a pas »). Chaque code est contrôlé par la **norme** (catalogue
//!   P27V01 de `paie-dsn` ; pour les rubriques propres à la DPAE, catalogue de `paie-dpae`) :
//!   longueur, format, énumération. Le texte du cahier technique n'est jamais repris : l'erreur
//!   cite l'identifiant de la rubrique.
//! - **Imposé par le serveur, jamais lu dans le formulaire** : SIREN de l'entreprise (celui du
//!   dossier), NIC de l'établissement (celui de son SIRET), IDCC (Syntec), nom, prénoms et NIR
//!   (identité chiffrée saisie à la création du salarié), logiciel et éditeur, nature, type,
//!   fraction, champ et devise de la déclaration (DSN mensuelle normale, seul cas produit).
//! - Forme stockée : [`DonneesDeclaratives`], un document chiffré par dossier (nature
//!   `parametres_dsn`), écrit à **version attendue**.
//! - `Debug` masqué sur chaque type qui porte une donnée personnelle (adresse, contact, identité).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use paie_conges::{ConfigConges, JourMois, JourSemaine, PolitiqueSolde, UniteJours};
use paie_dsn::Norme;
use paie_dsn::correspondance::EntreeContrat;
use paie_dsn::generateur::{
    AdresseEntree, AncienneteEntree, ContactEntree, ContratEntree, EmetteurEntree,
    EntrepriseEntree, EnvoiEntree, EtablissementEntree, IdentiteEntree, OrganismeEntree,
    SalarieEntree,
};
use paie_moteur::nombre::{ecrire_date, lire_date};
use paie_referentiel::time::Date;
use serde::{Deserialize, Serialize};

use super::depot::{
    Dossier, EtablissementDsn, IdentiteSaisie, NatureDeclaration, ParametrageConges, ParametresDsn,
};
use super::saisie::{
    Champs, Erreurs, IDCC_SYNTEC, Lecteur, OBLIGATOIRE, siren_valide, siret_valide,
};

/// Logiciel déclaré dans l'envoi (`S10.G00.00.001`) : imposé, jamais saisi.
pub(crate) const LOGICIEL: &str = "LIBRE-PAIE";
/// Éditeur déclaré dans l'envoi (`S10.G00.00.002`) : imposé, jamais saisi.
pub(crate) const EDITEUR: &str = "NUDIBRANCHES TECH";
/// Version du logiciel (`S10.G00.00.003`).
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Forme de la déclaration produite par le serveur : DSN mensuelle (nature `01`), normale (type
/// `01`), fraction unique (`11`), champ `01`, en euros (`01`). Ce sont les valeurs des DSN de
/// référence relues sans anomalie par DSN-Val (`fixtures/dsn/generees/`) ; le serveur ne produit
/// aucune autre forme.
const NATURE_MENSUELLE: &str = "01";
const TYPE_NORMALE: &str = "01";
const FRACTION_UNIQUE: &str = "11";
const CHAMP: &str = "01";
const DEVISE: &str = "01";

/// Bornes techniques de la saisie (tailles de listes), sans rien de réglementaire.
const ANNEES_MAX: usize = 10;
const FERIES_MAX: usize = 400;
const LONGUEUR_ZONE_MAX: usize = 8000;

// ---------- Règles de la norme ----------

/// Catalogues qui contrôlent les codes saisis : norme DSN P27V01, règles du contrat de la table
/// de correspondance (natures à terme et motifs de recours pris en charge) et catalogue de la
/// DPAE.
#[derive(Clone, Copy)]
pub(crate) struct Regles<'a> {
    norme: &'a Norme,
    contrat: &'a EntreeContrat,
    dpae: &'a paie_dpae::Catalogue,
}

impl fmt::Debug for Regles<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Regles")
    }
}

impl<'a> Regles<'a> {
    /// Règles de ces catalogues.
    pub(crate) fn new(
        norme: &'a Norme,
        contrat: &'a EntreeContrat,
        dpae: &'a paie_dpae::Catalogue,
    ) -> Self {
        Self {
            norme,
            contrat,
            dpae,
        }
    }

    /// Motifs de recours (`S21.G00.40.021`) pris en charge, liste du formulaire.
    pub(crate) fn motifs_recours(&self) -> &[String] {
        &self.contrat.motifs_recours_admis
    }

    /// Codes admis par la norme pour une rubrique énumérée (liste des choix d'un formulaire).
    pub(crate) fn valeurs(&self, rubrique: &str) -> Option<Vec<String>> {
        if let Some(r) = self.norme.rubrique(rubrique) {
            let t = self.norme.type_de(r)?;
            return t.valeurs.as_ref().map(|v| v.iter().cloned().collect());
        }
        self.dpae.rubrique(rubrique)?.valeurs.clone()
    }

    /// Contrôle une valeur selon sa rubrique : longueur, énumération, format. Une rubrique
    /// inconnue des catalogues est un refus (échec fermé).
    pub(crate) fn controler(&self, rubrique: &str, v: &str) -> Result<(), String> {
        let (min, max, dans_l_enumeration, format_admis) =
            if let Some(r) = self.norme.rubrique(rubrique) {
                let Some(t) = self.norme.type_de(r) else {
                    return Err(format!("rubrique {rubrique} sans type dans la norme"));
                };
                (
                    r.longueur_min,
                    r.longueur_max,
                    t.valeurs.as_ref().is_none_or(|x| x.contains(v)),
                    t.format.as_ref().is_none_or(|f| f.is_match(v)),
                )
            } else if let Some(r) = self.dpae.rubrique(rubrique) {
                (
                    r.longueur_min,
                    r.longueur_max,
                    r.valeurs.as_ref().is_none_or(|x| x.iter().any(|c| c == v)),
                    r.format.as_ref().is_none_or(|f| f.is_match(v)),
                )
            } else {
                return Err(format!("rubrique {rubrique} inconnue de la norme"));
            };
        let n = v.chars().count();
        if n < min || n > max {
            return Err(if min == max {
                format!("{min} caractères attendus (rubrique {rubrique})")
            } else {
                format!("de {min} à {max} caractères attendus (rubrique {rubrique})")
            });
        }
        if !dans_l_enumeration {
            return Err(format!("code absent de la norme (rubrique {rubrique})"));
        }
        if !format_admis {
            return Err(format!("format refusé par la norme (rubrique {rubrique})"));
        }
        Ok(())
    }
}

/// Lecture des champs contrôlés par la norme.
trait LectureNorme {
    fn code(&mut self, r: &Regles<'_>, champ: &str, rubrique: &str) -> Option<String>;
    fn code_facultatif(
        &mut self,
        r: &Regles<'_>,
        champ: &str,
        rubrique: &str,
    ) -> Option<Option<String>>;
    fn quantite(&mut self, r: &Regles<'_>, champ: &str, rubrique: &str) -> Option<String>;
    fn quantite_facultative(
        &mut self,
        r: &Regles<'_>,
        champ: &str,
        rubrique: &str,
    ) -> Option<Option<String>>;
}

impl LectureNorme for Lecteur<'_> {
    /// Valeur obligatoire, contrôlée par la norme.
    fn code(&mut self, r: &Regles<'_>, champ: &str, rubrique: &str) -> Option<String> {
        let v = self.c.valeur(champ).to_owned();
        if v.is_empty() {
            return self.erreur(champ, OBLIGATOIRE);
        }
        if v.chars().any(char::is_control) {
            return self.erreur(champ, "caractère de contrôle interdit");
        }
        match r.controler(rubrique, &v) {
            Ok(()) => Some(v),
            Err(m) => self.erreur(champ, m),
        }
    }

    /// Valeur facultative (vide : absente), contrôlée par la norme si elle est donnée.
    fn code_facultatif(
        &mut self,
        r: &Regles<'_>,
        champ: &str,
        rubrique: &str,
    ) -> Option<Option<String>> {
        if self.c.valeur(champ).is_empty() {
            return Some(None);
        }
        self.code(r, champ, rubrique).map(Some)
    }

    /// Quantité décimale (quotité, heures) : la virgule est lue comme le point décimal.
    fn quantite(&mut self, r: &Regles<'_>, champ: &str, rubrique: &str) -> Option<String> {
        let v = self.c.valeur(champ).replace(',', ".");
        if v.is_empty() {
            return self.erreur(champ, OBLIGATOIRE);
        }
        match r.controler(rubrique, &v) {
            Ok(()) => Some(v),
            Err(_) => self.erreur(
                champ,
                format!(
                    "nombre à deux décimales attendu, par exemple 151,67 (rubrique {rubrique})"
                ),
            ),
        }
    }

    fn quantite_facultative(
        &mut self,
        r: &Regles<'_>,
        champ: &str,
        rubrique: &str,
    ) -> Option<Option<String>> {
        if self.c.valeur(champ).is_empty() {
            return Some(None);
        }
        self.quantite(r, champ, rubrique).map(Some)
    }
}

// ---------- Formes saisies et stockées ----------

/// Adresse en France (voie, code postal, localité) : `Debug` masqué.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Adresse {
    /// Numéro, extension, nature et libellé de la voie.
    pub(crate) voie: String,
    /// Code postal.
    pub(crate) code_postal: String,
    /// Localité.
    pub(crate) localite: String,
}

impl fmt::Debug for Adresse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Adresse(<masquée>)")
    }
}

impl Adresse {
    fn entree(&self) -> AdresseEntree {
        AdresseEntree {
            voie: self.voie.clone(),
            code_postal: self.code_postal.clone(),
            localite: self.localite.clone(),
        }
    }
}

/// Déclarant : émetteur, contact, siège, forme de l'envoi et date de versement des salaires du
/// mois. `Debug` masqué (contact nominatif).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Declarant {
    /// SIREN de l'émetteur (l'entreprise ou son cabinet).
    pub(crate) emetteur_siren: String,
    /// NIC de l'émetteur.
    pub(crate) emetteur_nic: String,
    /// Raison sociale de l'émetteur.
    pub(crate) emetteur_raison_sociale: String,
    /// Adresse de l'émetteur.
    pub(crate) emetteur_adresse: Adresse,
    /// Nom et prénom du contact.
    pub(crate) contact_nom: String,
    /// Adresse électronique du contact.
    pub(crate) contact_mel: String,
    /// Téléphone du contact.
    pub(crate) contact_telephone: String,
    /// Objet du contact dans la DPAE (`S20.G00.07.004` : `06`, `07` ou `08`).
    pub(crate) contact_objet_dpae: String,
    /// NIC du siège de l'entreprise.
    pub(crate) siege_nic: String,
    /// Adresse du siège.
    pub(crate) siege_adresse: Adresse,
    /// Point de dépôt (`S10.G00.00.007`).
    pub(crate) point_depot: String,
    /// Type de l'envoi (`S10.G00.00.008`).
    pub(crate) type_envoi: String,
    /// Numéro d'ordre de la déclaration (`S20.G00.05.004`).
    pub(crate) numero_ordre: String,
    /// Date de versement des salaires du mois en cours (`S21.G00.50.001`), `AAAA-MM-JJ`.
    pub(crate) date_versement: String,
}

impl fmt::Debug for Declarant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Declarant")
            .field("emetteur_siren", &self.emetteur_siren)
            .finish_non_exhaustive()
    }
}

/// Organisme destinataire d'un versement (Urssaf, retraite complémentaire).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OrganismeDeclare {
    /// Identifiant (SIRET de l'organisme).
    pub(crate) identifiant: String,
    /// Entité d'affectation, s'il y en a une.
    pub(crate) entite_affectation: Option<String>,
    /// Mode de paiement (`S21.G00.20.010`).
    pub(crate) mode_paiement: String,
}

impl OrganismeDeclare {
    fn entree(&self) -> OrganismeEntree {
        OrganismeEntree {
            identifiant: self.identifiant.clone(),
            entite_affectation: self.entite_affectation.clone(),
            mode_paiement: self.mode_paiement.clone(),
            bic: None,
            iban: None,
        }
    }
}

/// Établissement déclaré : adresse et organismes. `Debug` : adresse masquée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EtablissementDeclare {
    /// Adresse.
    pub(crate) adresse: Adresse,
    /// Urssaf.
    pub(crate) urssaf: OrganismeDeclare,
    /// Groupe de protection sociale Agirc-Arrco, s'il y en a un.
    pub(crate) retraite_complementaire: Option<OrganismeDeclare>,
}

/// Contrat au sens DSN (`S21.G00.40`), hors dates (celles du contrat de paie).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ContratDeclare {
    /// Les codes, par nom de champ du formulaire (voir [`CODES_CONTRAT`]).
    pub(crate) codes: BTreeMap<String, String>,
}

/// Ancienneté déclarée (`S21.G00.86`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AncienneteDeclaree {
    /// Type.
    pub(crate) type_anciennete: String,
    /// Unité.
    pub(crate) unite: String,
    /// Valeur.
    pub(crate) valeur: String,
}

/// Données déclaratives d'un salarié (hors nom, prénoms et NIR, qui viennent de l'identité
/// chiffrée) et données d'embauche de la DPAE. `Debug` masqué.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SalarieDeclare {
    /// Date de naissance, `AAAA-MM-JJ`.
    pub(crate) date_naissance: String,
    /// Sexe (`S21.G00.30.005` : `01` ou `02`), pour la DPAE.
    pub(crate) sexe: String,
    /// Nom d'usage, s'il y en a un.
    pub(crate) nom_usage: Option<String>,
    /// Localité de naissance, en toutes lettres.
    pub(crate) lieu_naissance: String,
    /// Département de naissance (`99` : à l'étranger).
    pub(crate) departement_naissance: String,
    /// Pays de naissance (code ISO).
    pub(crate) pays_naissance: String,
    /// Libellé du pays de naissance, pour une naissance à l'étranger (DPAE).
    pub(crate) libelle_pays_naissance: Option<String>,
    /// Codification UE.
    pub(crate) codification_ue: String,
    /// Adresse du salarié.
    pub(crate) adresse: Adresse,
    /// Contrat au sens DSN.
    pub(crate) contrat: ContratDeclare,
    /// Ancienneté, s'il y en a une à déclarer.
    pub(crate) anciennete: Option<AncienneteDeclaree>,
    /// Identifiant du taux PAS transmis par la DGFiP, s'il y en a un.
    pub(crate) identifiant_taux_pas: Option<String>,
    /// Heures rémunérées du mois, pour un contrat en heures.
    pub(crate) heures_remunerees: Option<String>,
    /// Heure prévisible d'embauche, `HH:MM`.
    pub(crate) heure_embauche: String,
    /// Durée de la période d'essai, en jours, s'il y en a une.
    pub(crate) periode_essai_jours: Option<u16>,
    /// Identifiant du service de prévention et de santé au travail (interentreprises).
    pub(crate) sante_travail: String,
}

impl fmt::Debug for SalarieDeclare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SalarieDeclare { .. }")
    }
}

/// Données déclaratives d'un dossier : un document chiffré, écrit à version attendue.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DonneesDeclaratives {
    /// Version lue (0 : aucun document) ; non stockée dans le contenu.
    #[serde(skip)]
    pub(crate) version: u64,
    /// Déclarant, s'il est saisi.
    pub(crate) declarant: Option<Declarant>,
    /// Établissements déclarés, par code d'établissement.
    pub(crate) etablissements: BTreeMap<String, EtablissementDeclare>,
    /// Salariés déclarés, par code de salarié.
    pub(crate) salaries: BTreeMap<String, SalarieDeclare>,
}

// ---------- Déclarant ----------

/// Champs du formulaire du déclarant.
pub(crate) const CHAMPS_DECLARANT: &[&str] = &[
    "emetteur_siren",
    "emetteur_nic",
    "emetteur_raison_sociale",
    "emetteur_voie",
    "emetteur_code_postal",
    "emetteur_localite",
    "contact_nom",
    "contact_mel",
    "contact_telephone",
    "contact_objet_dpae",
    "siege_nic",
    "siege_voie",
    "siege_code_postal",
    "siege_localite",
    "point_depot",
    "type_envoi",
    "numero_ordre",
    "date_versement",
];

/// Objets du contact admis dans la DPAE, avec leur libellé (`paie_dpae::entree::ObjetContact`).
pub(crate) const OBJETS_CONTACT: &[(&str, &str)] = &[
    ("06", "Identification des salariés"),
    ("07", "Identification de l'établissement"),
    ("08", "Tout organisme"),
];

fn adresse(
    l: &mut Lecteur<'_>,
    r: &Regles<'_>,
    prefixe: &str,
    rubriques: [&str; 3],
) -> Option<Adresse> {
    let voie = l.code(r, &format!("{prefixe}voie"), rubriques[0]);
    let code_postal = l.code(r, &format!("{prefixe}code_postal"), rubriques[1]);
    let localite = l.code(r, &format!("{prefixe}localite"), rubriques[2]);
    Some(Adresse {
        voie: voie?,
        code_postal: code_postal?,
        localite: localite?,
    })
}

/// SIRET = SIREN + NIC, clé vérifiée.
fn nic(
    l: &mut Lecteur<'_>,
    r: &Regles<'_>,
    champ: &str,
    rubrique: &str,
    siren: Option<&str>,
) -> Option<String> {
    let v = l.code(r, champ, rubrique)?;
    match siren {
        Some(s) if !siret_valide(&format!("{s}{v}")) => {
            l.erreur(champ, "le SIRET formé avec le SIREN n'a pas une clé valide")
        }
        _ => Some(v),
    }
}

/// Valide le déclarant d'un dossier. Le SIREN de l'entreprise est celui du dossier `d`.
pub(crate) fn valider_declarant(
    c: &Champs,
    r: &Regles<'_>,
    d: &Dossier,
) -> Result<Declarant, Erreurs> {
    let mut l = Lecteur::new(c);
    let emetteur_siren = match l.code(r, "emetteur_siren", "S10.G00.01.001") {
        Some(s) if siren_valide(&s) => Some(s),
        Some(_) => l.erreur("emetteur_siren", "clé de contrôle du SIREN invalide"),
        None => None,
    };
    let emetteur_nic = nic(
        &mut l,
        r,
        "emetteur_nic",
        "S10.G00.01.002",
        emetteur_siren.as_deref(),
    );
    let emetteur_raison_sociale = l.code(r, "emetteur_raison_sociale", "S10.G00.01.003");
    let emetteur_adresse = adresse(
        &mut l,
        r,
        "emetteur_",
        ["S10.G00.01.004", "S10.G00.01.005", "S10.G00.01.006"],
    );
    let contact_nom = l.code(r, "contact_nom", "S10.G00.02.002");
    let contact_mel = l.code(r, "contact_mel", "S10.G00.02.004");
    let contact_telephone = l.code(r, "contact_telephone", "S10.G00.02.005");
    let contact_objet_dpae = l
        .choix(
            "contact_objet_dpae",
            &OBJETS_CONTACT
                .iter()
                .map(|(k, _)| (*k, *k))
                .collect::<Vec<_>>(),
        )
        .map(str::to_owned);
    let siege_nic = nic(&mut l, r, "siege_nic", "S21.G00.06.002", Some(&d.siren));
    let siege_adresse = adresse(
        &mut l,
        r,
        "siege_",
        ["S21.G00.06.004", "S21.G00.06.005", "S21.G00.06.006"],
    );
    let point_depot = l.code(r, "point_depot", "S10.G00.00.007");
    let type_envoi = l.code(r, "type_envoi", "S10.G00.00.008");
    let numero_ordre = l.code(r, "numero_ordre", "S20.G00.05.004");
    let date_versement = l.date("date_versement").map(ecrire_date);
    let v = (|| {
        Some(Declarant {
            emetteur_siren: emetteur_siren?,
            emetteur_nic: emetteur_nic?,
            emetteur_raison_sociale: emetteur_raison_sociale?,
            emetteur_adresse: emetteur_adresse?,
            contact_nom: contact_nom?,
            contact_mel: contact_mel?,
            contact_telephone: contact_telephone?,
            contact_objet_dpae: contact_objet_dpae?,
            siege_nic: siege_nic?,
            siege_adresse: siege_adresse?,
            point_depot: point_depot?,
            type_envoi: type_envoi?,
            numero_ordre: numero_ordre?,
            date_versement: date_versement?,
        })
    })();
    l.fin(v)
}

fn poser_adresse(c: &mut Champs, prefixe: &str, a: &Adresse) {
    c.poser(&format!("{prefixe}voie"), a.voie.clone());
    c.poser(&format!("{prefixe}code_postal"), a.code_postal.clone());
    c.poser(&format!("{prefixe}localite"), a.localite.clone());
}

/// Formulaire pré-rempli depuis un déclarant enregistré.
pub(crate) fn champs_declarant(x: &Declarant) -> Champs {
    let mut c = Champs::default();
    c.poser("emetteur_siren", x.emetteur_siren.clone());
    c.poser("emetteur_nic", x.emetteur_nic.clone());
    c.poser("emetteur_raison_sociale", x.emetteur_raison_sociale.clone());
    poser_adresse(&mut c, "emetteur_", &x.emetteur_adresse);
    c.poser("contact_nom", x.contact_nom.clone());
    c.poser("contact_mel", x.contact_mel.clone());
    c.poser("contact_telephone", x.contact_telephone.clone());
    c.poser("contact_objet_dpae", x.contact_objet_dpae.clone());
    c.poser("siege_nic", x.siege_nic.clone());
    poser_adresse(&mut c, "siege_", &x.siege_adresse);
    c.poser("point_depot", x.point_depot.clone());
    c.poser("type_envoi", x.type_envoi.clone());
    c.poser("numero_ordre", x.numero_ordre.clone());
    c.poser("date_versement", x.date_versement.clone());
    c
}

// ---------- Établissement ----------

/// Champs du formulaire déclaratif d'un établissement.
pub(crate) const CHAMPS_ETABLISSEMENT_DSN: &[&str] = &[
    "voie",
    "code_postal",
    "localite",
    "urssaf_identifiant",
    "urssaf_entite",
    "urssaf_mode_paiement",
    "retraite_identifiant",
    "retraite_entite",
    "retraite_mode_paiement",
];

fn organisme(l: &mut Lecteur<'_>, r: &Regles<'_>, prefixe: &str) -> Option<OrganismeDeclare> {
    let identifiant = match l.code(r, &format!("{prefixe}_identifiant"), "S21.G00.20.001") {
        Some(s) if siret_valide(&s) => Some(s),
        Some(_) => l.erreur(
            &format!("{prefixe}_identifiant"),
            "SIRET de l'organisme : clé de contrôle invalide",
        ),
        None => None,
    };
    let entite = l.code_facultatif(r, &format!("{prefixe}_entite"), "S21.G00.20.002");
    let mode = l.code(r, &format!("{prefixe}_mode_paiement"), "S21.G00.20.010");
    Some(OrganismeDeclare {
        identifiant: identifiant?,
        entite_affectation: entite?,
        mode_paiement: mode?,
    })
}

/// Valide les données déclaratives d'un établissement. La retraite complémentaire est facultative
/// en bloc : ses trois champs vides signifient « aucun groupe de protection sociale ».
pub(crate) fn valider_etablissement_dsn(
    c: &Champs,
    r: &Regles<'_>,
) -> Result<EtablissementDeclare, Erreurs> {
    let mut l = Lecteur::new(c);
    let adresse = adresse(
        &mut l,
        r,
        "",
        ["S21.G00.11.003", "S21.G00.11.004", "S21.G00.11.005"],
    );
    let urssaf = organisme(&mut l, r, "urssaf");
    let retraite_vide = [
        "retraite_identifiant",
        "retraite_entite",
        "retraite_mode_paiement",
    ]
    .iter()
    .all(|k| c.valeur(k).is_empty());
    let retraite = if retraite_vide {
        Some(None)
    } else {
        organisme(&mut l, r, "retraite").map(Some)
    };
    let v = (|| {
        Some(EtablissementDeclare {
            adresse: adresse?,
            urssaf: urssaf?,
            retraite_complementaire: retraite?,
        })
    })();
    l.fin(v)
}

fn poser_organisme(c: &mut Champs, prefixe: &str, o: &OrganismeDeclare) {
    c.poser(&format!("{prefixe}_identifiant"), o.identifiant.clone());
    c.poser(
        &format!("{prefixe}_entite"),
        o.entite_affectation.clone().unwrap_or_default(),
    );
    c.poser(&format!("{prefixe}_mode_paiement"), o.mode_paiement.clone());
}

/// Formulaire pré-rempli depuis un établissement déclaré.
pub(crate) fn champs_etablissement_dsn(x: &EtablissementDeclare) -> Champs {
    let mut c = Champs::default();
    poser_adresse(&mut c, "", &x.adresse);
    poser_organisme(&mut c, "urssaf", &x.urssaf);
    if let Some(o) = &x.retraite_complementaire {
        poser_organisme(&mut c, "retraite", o);
    }
    c
}

// ---------- Salarié ----------

/// Codes du contrat au sens DSN : (champ, rubrique, étiquette). Tous obligatoires.
pub(crate) const CODES_CONTRAT: &[(&str, &str, &str)] = &[
    ("numero_contrat", "S21.G00.40.009", "Numéro du contrat"),
    (
        "statut_conventionnel",
        "S21.G00.40.002",
        "Statut conventionnel",
    ),
    (
        "statut_categoriel",
        "S21.G00.40.003",
        "Statut catégoriel de retraite complémentaire",
    ),
    ("pcs_ese", "S21.G00.40.004", "Code PCS-ESE"),
    ("libelle_emploi", "S21.G00.40.006", "Libellé de l'emploi"),
    ("nature_contrat", "S21.G00.40.007", "Nature du contrat"),
    (
        "dispositif",
        "S21.G00.40.008",
        "Dispositif de politique publique",
    ),
    (
        "modalite_temps",
        "S21.G00.40.014",
        "Modalité d'exercice du temps de travail",
    ),
    (
        "complement_regime",
        "S21.G00.40.016",
        "Complément de base au régime obligatoire",
    ),
    ("regime_maladie", "S21.G00.40.018", "Régime maladie"),
    ("lieu_travail", "S21.G00.40.019", "Lieu de travail (SIRET)"),
    ("regime_vieillesse", "S21.G00.40.020", "Régime vieillesse"),
    (
        "travailleur_etranger",
        "S21.G00.40.024",
        "Travailleur à l'étranger",
    ),
    ("statut_emploi", "S21.G00.40.026", "Statut d'emploi"),
    ("emplois_multiples", "S21.G00.40.036", "Emplois multiples"),
    (
        "employeurs_multiples",
        "S21.G00.40.037",
        "Employeurs multiples",
    ),
    ("regime_at", "S21.G00.40.039", "Régime AT"),
    ("code_risque_at", "S21.G00.40.040", "Code risque AT"),
    (
        "code_regime_retraite",
        "S21.G00.71.002",
        "Régime de retraite complémentaire",
    ),
];

/// Champs du contrat à terme (CDD) : obligatoires pour une nature à terme admise, à laisser vides
/// pour toute autre nature. La date est stockée `AAAA-MM-JJ` parmi les codes du contrat.
pub(crate) const FIN_PREVISIONNELLE: &str = "fin_previsionnelle";
/// Motif de recours (`S21.G00.40.021`).
pub(crate) const MOTIF_RECOURS: &str = "motif_recours";

/// Quotités du contrat : (champ, rubrique, étiquette).
pub(crate) const QUOTITES: &[(&str, &str, &str)] = &[
    (
        "quotite_reference",
        "S21.G00.40.012",
        "Quotité de travail de référence de la catégorie",
    ),
    ("quotite", "S21.G00.40.013", "Quotité de travail du contrat"),
];

/// Champs du formulaire déclaratif d'un salarié.
pub(crate) fn champs_salarie_dsn() -> Vec<&'static str> {
    let mut v = vec![
        "date_naissance",
        "sexe",
        "nom_usage",
        "lieu_naissance",
        "departement_naissance",
        "pays_naissance",
        "libelle_pays_naissance",
        "codification_ue",
        "voie",
        "code_postal",
        "localite",
        "anciennete_type",
        "anciennete_unite",
        "anciennete_valeur",
        "identifiant_taux_pas",
        "heures_remunerees",
        "heure_embauche",
        "periode_essai_jours",
        "sante_travail",
        FIN_PREVISIONNELLE,
        MOTIF_RECOURS,
    ];
    v.extend(CODES_CONTRAT.iter().map(|(k, _, _)| *k));
    v.extend(QUOTITES.iter().map(|(k, _, _)| *k));
    v
}

/// Code pays de la France (norme ISO 3166-1) : une naissance hors de France exige le libellé du
/// pays dans la DPAE (`S21.G00.30.029`).
pub(crate) const PAYS_FRANCE: &str = "FR";
/// Durée maximale d'une période d'essai saisissable, en jours : borne technique du format
/// (`S21.G00.40.082`, trois chiffres), sans rien de réglementaire.
const ESSAI_MAX_JOURS: u64 = 999;

fn heure(l: &mut Lecteur<'_>, champ: &str) -> Option<String> {
    let v = l.c.valeur(champ).to_owned();
    if v.is_empty() {
        return l.erreur(champ, OBLIGATOIRE);
    }
    match lire_heure(&v) {
        Some(_) => Some(v),
        None => l.erreur(champ, "heure HH:MM attendue (par exemple 09:00)"),
    }
}

/// Lit une heure `HH:MM` (00:00 à 23:59).
pub(crate) fn lire_heure(v: &str) -> Option<(u8, u8)> {
    let (h, m) = v.split_once(':')?;
    if h.len() != 2 || m.len() != 2 {
        return None;
    }
    let h: u8 = h.parse().ok()?;
    let m: u8 = m.parse().ok()?;
    (h < 24 && m < 60).then_some((h, m))
}

/// Date de fin prévisionnelle et motif de recours selon la nature du contrat, sans valeur par
/// défaut : obligatoires pour une nature à terme admise (CDD de droit privé), refusés pour une
/// nature sans terme. Une nature à terme non prise en charge (contrat de mission, CDD de droit
/// public, stage…) est refusée. `None` : erreur posée sur le champ en cause.
fn contrat_a_terme(
    l: &mut Lecteur<'_>,
    r: &Regles<'_>,
    nature: Option<&str>,
) -> Option<Vec<(String, String)>> {
    let Some(nature) = nature else {
        // Nature absente ou refusée : son erreur est déjà posée.
        return Some(Vec::new());
    };
    let regles = r.contrat;
    if !regles
        .natures_fin_previsionnelle
        .iter()
        .any(|n| n == nature)
    {
        let mut ok = true;
        for champ in [FIN_PREVISIONNELLE, MOTIF_RECOURS] {
            if !l.c.valeur(champ).is_empty() {
                l.erreur::<()>(
                    champ,
                    format!("à laisser vide : la nature de contrat {nature} n'a pas de terme"),
                );
                ok = false;
            }
        }
        return ok.then(Vec::new);
    }
    if !regles.natures_a_terme_admises.iter().any(|n| n == nature) {
        return l.erreur(
            "nature_contrat",
            format!(
                "nature de contrat {nature} non prise en charge : seul le CDD de droit privé (02) \
                 est déclarable"
            ),
        );
    }
    let fin = l.date(FIN_PREVISIONNELLE);
    let motif = match l.code(r, MOTIF_RECOURS, "S21.G00.40.021") {
        Some(m) if regles.motifs_recours_admis.contains(&m) => Some(m),
        Some(m) => l.erreur(
            MOTIF_RECOURS,
            format!("motif de recours {m} non pris en charge"),
        ),
        None => None,
    };
    Some(vec![
        (FIN_PREVISIONNELLE.to_owned(), ecrire_date(fin?)),
        (MOTIF_RECOURS.to_owned(), motif?),
    ])
}

/// Valide les données déclaratives d'un salarié.
pub(crate) fn valider_salarie_dsn(c: &Champs, r: &Regles<'_>) -> Result<SalarieDeclare, Erreurs> {
    let mut l = Lecteur::new(c);
    let date_naissance = l.date("date_naissance").map(ecrire_date);
    let sexe = l.code(r, "sexe", "S21.G00.30.005");
    let nom_usage = l.code_facultatif(r, "nom_usage", "S21.G00.30.003");
    let lieu_naissance = match l.code(r, "lieu_naissance", "S21.G00.30.007") {
        Some(v) if v.chars().all(|c| c.is_ascii_digit()) => l.erreur(
            "lieu_naissance",
            "localité en toutes lettres, pas un code commune",
        ),
        x => x,
    };
    let departement = l.code(r, "departement_naissance", "S21.G00.30.014");
    let pays = l.code(r, "pays_naissance", "S21.G00.30.015");
    let libelle_pays = l.code_facultatif(r, "libelle_pays_naissance", "S21.G00.30.029");
    let libelle_pays = match (&pays, libelle_pays) {
        (Some(p), Some(None)) if p != PAYS_FRANCE => l.erreur(
            "libelle_pays_naissance",
            "obligatoire pour une naissance hors de France (DPAE)",
        ),
        (_, x) => x,
    };
    let codification_ue = l.code(r, "codification_ue", "S21.G00.30.013");
    let adresse = adresse(
        &mut l,
        r,
        "",
        ["S21.G00.30.008", "S21.G00.30.009", "S21.G00.30.010"],
    );
    let mut codes = BTreeMap::new();
    let mut complet = true;
    for (champ, rubrique, _) in CODES_CONTRAT {
        match l.code(r, champ, rubrique) {
            Some(v) => {
                codes.insert((*champ).to_owned(), v);
            }
            None => complet = false,
        }
    }
    for (champ, rubrique, _) in QUOTITES {
        match l.quantite(r, champ, rubrique) {
            Some(v) => {
                codes.insert((*champ).to_owned(), v);
            }
            None => complet = false,
        }
    }
    if let Some(s) = codes.get("lieu_travail")
        && !siret_valide(s)
    {
        l.erreur::<()>("lieu_travail", "SIRET : clé de contrôle invalide");
        complet = false;
    }
    match contrat_a_terme(&mut l, r, codes.get("nature_contrat").map(String::as_str)) {
        Some(terme) => codes.extend(terme),
        None => complet = false,
    }
    let anciennete_vide = ["anciennete_type", "anciennete_unite", "anciennete_valeur"]
        .iter()
        .all(|k| c.valeur(k).is_empty());
    let anciennete = if anciennete_vide {
        Some(None)
    } else {
        let t = l.code(r, "anciennete_type", "S21.G00.86.001");
        let u = l.code(r, "anciennete_unite", "S21.G00.86.002");
        let v = l.code(r, "anciennete_valeur", "S21.G00.86.003");
        (|| {
            Some(Some(AncienneteDeclaree {
                type_anciennete: t?,
                unite: u?,
                valeur: v?,
            }))
        })()
    };
    let identifiant_taux_pas = l.code_facultatif(r, "identifiant_taux_pas", "S21.G00.50.008");
    let heures_remunerees = l.quantite_facultative(r, "heures_remunerees", "S21.G00.53.002");
    let heure_embauche = heure(&mut l, "heure_embauche");
    let periode_essai_jours = if c.valeur("periode_essai_jours").is_empty() {
        Some(None)
    } else {
        l.entier::<u16>("periode_essai_jours", 1, ESSAI_MAX_JOURS)
            .map(Some)
    };
    let sante_travail = l.code(r, "sante_travail", "S21.G00.30.030");
    let v = (|| {
        if !complet {
            return None;
        }
        Some(SalarieDeclare {
            date_naissance: date_naissance?,
            sexe: sexe?,
            nom_usage: nom_usage?,
            lieu_naissance: lieu_naissance?,
            departement_naissance: departement?,
            pays_naissance: pays?,
            libelle_pays_naissance: libelle_pays?,
            codification_ue: codification_ue?,
            adresse: adresse?,
            contrat: ContratDeclare { codes },
            anciennete: anciennete?,
            identifiant_taux_pas: identifiant_taux_pas?,
            heures_remunerees: heures_remunerees?,
            heure_embauche: heure_embauche?,
            periode_essai_jours: periode_essai_jours?,
            sante_travail: sante_travail?,
        })
    })();
    l.fin(v)
}

/// Formulaire pré-rempli depuis un salarié déclaré.
pub(crate) fn champs_salarie_dsn_depuis(x: &SalarieDeclare) -> Champs {
    let mut c = Champs::default();
    c.poser("date_naissance", x.date_naissance.clone());
    c.poser("sexe", x.sexe.clone());
    c.poser("nom_usage", x.nom_usage.clone().unwrap_or_default());
    c.poser("lieu_naissance", x.lieu_naissance.clone());
    c.poser("departement_naissance", x.departement_naissance.clone());
    c.poser("pays_naissance", x.pays_naissance.clone());
    c.poser(
        "libelle_pays_naissance",
        x.libelle_pays_naissance.clone().unwrap_or_default(),
    );
    c.poser("codification_ue", x.codification_ue.clone());
    poser_adresse(&mut c, "", &x.adresse);
    for (k, v) in &x.contrat.codes {
        c.poser(k, v.clone());
    }
    if let Some(a) = &x.anciennete {
        c.poser("anciennete_type", a.type_anciennete.clone());
        c.poser("anciennete_unite", a.unite.clone());
        c.poser("anciennete_valeur", a.valeur.clone());
    }
    c.poser(
        "identifiant_taux_pas",
        x.identifiant_taux_pas.clone().unwrap_or_default(),
    );
    c.poser(
        "heures_remunerees",
        x.heures_remunerees.clone().unwrap_or_default(),
    );
    c.poser("heure_embauche", x.heure_embauche.clone());
    c.poser(
        "periode_essai_jours",
        x.periode_essai_jours
            .map(|j| j.to_string())
            .unwrap_or_default(),
    );
    c.poser("sante_travail", x.sante_travail.clone());
    c
}

// ---------- Assemblage de l'entrée du générateur DSN ----------

/// Date `AAAA-MM-JJ` lue (forme stockée).
fn date_stockee(v: &str) -> Option<Date> {
    lire_date(v)
}

/// `JJMMAAAA` (format de la norme pour la date de naissance).
fn jjmmaaaa(d: Date) -> String {
    format!("{:02}{:02}{:04}", d.day(), u8::from(d.month()), d.year())
}

/// Le NIR déclaré : les 13 premiers caractères du NIR saisi (sans la clé).
pub(crate) fn nir_declare(nir: &str) -> Option<String> {
    nir.get(..13).map(str::to_owned)
}

/// Code d'un contrat déclaré ; vide s'il manque (le générateur refuse alors le fichier).
fn code(x: &ContratDeclare, champ: &str) -> String {
    x.codes.get(champ).cloned().unwrap_or_default()
}

/// Entrée du générateur pour un salarié déclaré dont l'identité est connue.
pub(crate) fn salarie_entree(
    s: &SalarieDeclare,
    identite: &IdentiteSaisie,
    date_versement: Date,
) -> Option<SalarieEntree> {
    let k = &s.contrat;
    Some(SalarieEntree {
        identite: IdentiteEntree {
            nir: nir_declare(&identite.nir)?,
            nom: identite.nom.clone(),
            prenoms: identite.prenoms.clone(),
            date_naissance: jjmmaaaa(date_stockee(&s.date_naissance)?),
            lieu_naissance: Some(s.lieu_naissance.clone()),
            adresse: s.adresse.entree(),
            codification_ue: s.codification_ue.clone(),
            departement_naissance: s.departement_naissance.clone(),
            pays_naissance: s.pays_naissance.clone(),
        },
        contrat: ContratEntree {
            numero: code(k, "numero_contrat"),
            statut_conventionnel: code(k, "statut_conventionnel"),
            statut_categoriel: code(k, "statut_categoriel"),
            pcs_ese: code(k, "pcs_ese"),
            libelle_emploi: code(k, "libelle_emploi"),
            nature: code(k, "nature_contrat"),
            dispositif: code(k, "dispositif"),
            quotite_reference: code(k, "quotite_reference"),
            quotite: code(k, "quotite"),
            modalite_temps: code(k, "modalite_temps"),
            complement_regime: code(k, "complement_regime"),
            regime_maladie: code(k, "regime_maladie"),
            lieu_travail: code(k, "lieu_travail"),
            regime_vieillesse: code(k, "regime_vieillesse"),
            travailleur_etranger: code(k, "travailleur_etranger"),
            statut_emploi: code(k, "statut_emploi"),
            emplois_multiples: code(k, "emplois_multiples"),
            employeurs_multiples: code(k, "employeurs_multiples"),
            regime_at: code(k, "regime_at"),
            code_risque_at: code(k, "code_risque_at"),
            code_regime_retraite: code(k, "code_regime_retraite"),
            fin_previsionnelle: k.codes.get(FIN_PREVISIONNELLE).and_then(|v| lire_date(v)),
            motif_recours: k.codes.get(MOTIF_RECOURS).cloned(),
        },
        anciennetes: s
            .anciennete
            .iter()
            .map(|a| AncienneteEntree {
                type_anciennete: a.type_anciennete.clone(),
                unite: a.unite.clone(),
                valeur: a.valeur.clone(),
            })
            .collect(),
        date_versement,
        identifiant_taux_pas: s.identifiant_taux_pas.clone(),
        heures_remunerees: s.heures_remunerees.clone(),
    })
}

/// Données déclaratives DSN d'un dossier saisi, assemblées depuis la saisie, le dossier et les
/// identités des salariés. `None` si le déclarant n'est pas saisi. Un établissement ou un salarié
/// non déclaré est absent : l'écran de la DSN le signale comme donnée manquante.
pub(crate) fn assembler_dsn(
    d: &Dossier,
    x: &DonneesDeclaratives,
    identites: &BTreeMap<String, IdentiteSaisie>,
) -> Option<ParametresDsn> {
    let dec = x.declarant.as_ref()?;
    let date_versement = date_stockee(&dec.date_versement)?;
    let etablissements = d
        .etablissements
        .iter()
        .filter_map(|e| {
            let decl = x.etablissements.get(&e.code)?;
            Some((
                e.code.clone(),
                EtablissementDsn {
                    entree: EtablissementEntree {
                        nic: e.siret.get(9..)?.to_owned(),
                        adresse: decl.adresse.entree(),
                        idcc: IDCC_SYNTEC.to_owned(),
                    },
                    urssaf: decl.urssaf.entree(),
                    retraite_complementaire: decl
                        .retraite_complementaire
                        .as_ref()
                        .map(OrganismeDeclare::entree),
                },
            ))
        })
        .collect();
    let salaries = x
        .salaries
        .iter()
        .filter_map(|(code, s)| {
            let id = identites.get(code)?;
            Some((code.clone(), salarie_entree(s, id, date_versement)?))
        })
        .collect();
    Some(ParametresDsn {
        envoi: EnvoiEntree {
            logiciel: LOGICIEL.to_owned(),
            editeur: EDITEUR.to_owned(),
            version_logiciel: Some(VERSION.to_owned()),
            point_depot: dec.point_depot.clone(),
            type_envoi: dec.type_envoi.clone(),
        },
        emetteur: EmetteurEntree {
            siren: dec.emetteur_siren.clone(),
            nic: dec.emetteur_nic.clone(),
            raison_sociale: dec.emetteur_raison_sociale.clone(),
            adresse: dec.emetteur_adresse.entree(),
        },
        contact: ContactEntree {
            nom: dec.contact_nom.clone(),
            mel: dec.contact_mel.clone(),
            telephone: dec.contact_telephone.clone(),
        },
        declaration: NatureDeclaration {
            nature: NATURE_MENSUELLE.to_owned(),
            type_declaration: TYPE_NORMALE.to_owned(),
            fraction: FRACTION_UNIQUE.to_owned(),
            numero_ordre: dec.numero_ordre.clone(),
            champ: CHAMP.to_owned(),
            devise: DEVISE.to_owned(),
        },
        entreprise: EntrepriseEntree {
            siren: d.siren.clone(),
            nic_siege: dec.siege_nic.clone(),
            adresse: dec.siege_adresse.entree(),
            idcc: Some(IDCC_SYNTEC.to_owned()),
        },
        etablissements,
        salaries,
    })
}

// ---------- Paramétrage des congés ----------

/// Jours de la semaine (champ du formulaire, jour, libellé).
pub(crate) const JOURS: &[(&str, JourSemaine, &str)] = &[
    ("jour_lundi", JourSemaine::Lundi, "Lundi"),
    ("jour_mardi", JourSemaine::Mardi, "Mardi"),
    ("jour_mercredi", JourSemaine::Mercredi, "Mercredi"),
    ("jour_jeudi", JourSemaine::Jeudi, "Jeudi"),
    ("jour_vendredi", JourSemaine::Vendredi, "Vendredi"),
    ("jour_samedi", JourSemaine::Samedi, "Samedi"),
    ("jour_dimanche", JourSemaine::Dimanche, "Dimanche"),
];

/// Champs du formulaire du paramétrage des congés.
pub(crate) fn champs_conges() -> Vec<&'static str> {
    let mut v = vec![
        "unite",
        "politique_solde",
        "debut_periode",
        "stipulation_fractionnement",
        "annees_calendrier",
        "feries_chomes",
    ];
    v.extend(JOURS.iter().map(|(k, _, _)| *k));
    v
}

const UNITES: &[(&str, UniteJours)] = &[
    ("ouvrables", UniteJours::Ouvrables),
    ("ouvres", UniteJours::Ouvres),
];
const POLITIQUES: &[(&str, PolitiqueSolde)] = &[
    ("signaler", PolitiqueSolde::Signaler),
    ("bloquer", PolitiqueSolde::Bloquer),
];

/// Lit `JJ/MM` (jour et mois, sans année).
fn jour_mois(v: &str) -> Option<JourMois> {
    let (j, m) = v.split_once('/')?;
    if j.len() != 2 || m.len() != 2 {
        return None;
    }
    JourMois::new(m.parse().ok()?, j.parse().ok()?).ok()
}

/// Valide le paramétrage des congés d'un dossier Syntec (la convention est imposée : dossiers
/// saisis). Aucun choix n'a de valeur par défaut ; les jours décomptés sont cochés un à un.
pub(crate) fn valider_parametrage_conges(c: &Champs) -> Result<ParametrageConges, Erreurs> {
    let mut l = Lecteur::new(c);
    let unite = l.choix("unite", UNITES);
    let politique = l.choix("politique_solde", POLITIQUES);
    let debut = match c.valeur("debut_periode") {
        "" => l.erreur("debut_periode", OBLIGATOIRE),
        v => match jour_mois(v) {
            Some(x) => Some(x),
            None => l.erreur(
                "debut_periode",
                "jour et mois JJ/MM attendus (par exemple 01/06)",
            ),
        },
    };
    let stipulation = l.oui_non("stipulation_fractionnement");
    let mut jours = Vec::new();
    for (champ, jour, _) in JOURS {
        match c.valeur(champ) {
            "" => {}
            "oui" => jours.push(*jour),
            _ => {
                l.erreur::<()>(champ, "case à cocher : valeur inconnue");
            }
        }
    }
    if jours.is_empty() {
        l.erreur::<()>("jour_lundi", "cochez au moins un jour décompté");
    }
    let annees = match c.valeur("annees_calendrier") {
        "" => l.erreur("annees_calendrier", OBLIGATOIRE),
        v => lire_annees(v).map_or_else(
            || {
                l.erreur(
                    "annees_calendrier",
                    format!("années AAAA séparées par des virgules, {ANNEES_MAX} au plus"),
                )
            },
            Some,
        ),
    };
    let feries = match lire_feries(c.valeur("feries_chomes")) {
        Ok(f) => Some(f),
        Err(m) => l.erreur("feries_chomes", m),
    };
    let feries = match (&annees, feries) {
        (Some(a), Some(f)) => match f.iter().find(|d| !a.contains(&d.year())) {
            Some(d) => l.erreur(
                "feries_chomes",
                format!(
                    "le {} n'est pas dans une année déclarée du calendrier",
                    ecrire_date(*d)
                ),
            ),
            None => Some(f),
        },
        (_, f) => f,
    };
    let v = (|| {
        Some(ParametrageConges {
            config: ConfigConges {
                unite: unite?,
                politique_solde: politique?,
                debut_periode_reference: debut?,
                convention_syntec: true,
                jours_decomptes: jours,
                ratio_ouvres: None,
                stipulation_fractionnement: stipulation?,
            },
            annees_calendrier: annees?,
            feries_chomes: feries?,
        })
    })();
    l.fin(v)
}

fn lire_annees(v: &str) -> Option<BTreeSet<i32>> {
    let mut a = BTreeSet::new();
    for x in v.split(',') {
        let x = x.trim();
        if x.len() != 4 || !x.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        a.insert(x.parse().ok()?);
    }
    (!a.is_empty() && a.len() <= ANNEES_MAX).then_some(a)
}

/// Jours fériés chômés : une date `AAAA-MM-JJ` par ligne ; vide : aucun jour férié chômé.
fn lire_feries(v: &str) -> Result<BTreeSet<Date>, String> {
    if v.len() > LONGUEUR_ZONE_MAX {
        return Err("liste trop longue".to_owned());
    }
    let mut f = BTreeSet::new();
    for (i, ligne) in v
        .lines()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .enumerate()
    {
        let d = lire_date(ligne)
            .ok_or_else(|| format!("ligne {} : date AAAA-MM-JJ attendue", i.saturating_add(1)))?;
        if !f.insert(d) {
            return Err(format!("le {} figure deux fois", ecrire_date(d)));
        }
    }
    if f.len() > FERIES_MAX {
        return Err(format!("{FERIES_MAX} jours au plus"));
    }
    Ok(f)
}

/// Formulaire pré-rempli depuis un paramétrage enregistré.
pub(crate) fn champs_conges_depuis(p: &ParametrageConges) -> Champs {
    let mut c = Champs::default();
    let cfg = &p.config;
    c.poser(
        "unite",
        UNITES
            .iter()
            .find(|(_, u)| *u == cfg.unite)
            .map_or("", |(k, _)| k),
    );
    c.poser(
        "politique_solde",
        POLITIQUES
            .iter()
            .find(|(_, x)| *x == cfg.politique_solde)
            .map_or("", |(k, _)| k),
    );
    c.poser(
        "debut_periode",
        format!(
            "{:02}/{:02}",
            cfg.debut_periode_reference.jour(),
            cfg.debut_periode_reference.mois()
        ),
    );
    c.poser(
        "stipulation_fractionnement",
        if cfg.stipulation_fractionnement {
            "oui"
        } else {
            "non"
        },
    );
    for (champ, jour, _) in JOURS {
        if cfg.jours_decomptes.contains(jour) {
            c.poser(champ, "oui");
        }
    }
    c.poser(
        "annees_calendrier",
        p.annees_calendrier
            .iter()
            .map(i32::to_string)
            .collect::<Vec<_>>()
            .join(", "),
    );
    c.poser(
        "feries_chomes",
        p.feries_chomes
            .iter()
            .map(|d| ecrire_date(*d))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    c
}

/// Le changement de paramétrage change-t-il la tenue du compteur (unité, période de référence,
/// jours décomptés, convention) ? Refusé dès qu'un compte de congés existe : le journal est tenu
/// dans l'unité et les exercices de l'ancien paramétrage.
pub(crate) fn change_la_tenue(avant: &ParametrageConges, apres: &ParametrageConges) -> bool {
    let (a, b) = (&avant.config, &apres.config);
    a.unite != b.unite
        || a.debut_periode_reference != b.debut_periode_reference
        || a.jours_decomptes != b.jours_decomptes
        || a.convention_syntec != b.convention_syntec
        || a.ratio_ouvres != b.ratio_ouvres
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing)]

    use super::*;
    use crate::serveur::saisie::tests::{champs, dossier_saisi};
    use crate::serveur::tests::declaratif::{
        CDD_FIN, CONGES_OK, DECLARANT_OK, ETAB_DSN_OK, NIR, SALARIE_DSN_OK, salarie_cdd,
    };

    struct Catalogues {
        norme: Norme,
        table: paie_dsn::Correspondance,
        dpae: paie_dpae::Catalogue,
    }

    fn catalogues() -> Catalogues {
        let norme = Norme::p27v01().unwrap();
        let table = paie_dsn::Correspondance::p27v01(&norme).unwrap();
        Catalogues {
            norme,
            table,
            dpae: paie_dpae::Catalogue::p27v01().unwrap(),
        }
    }

    /// Les champs que l'étiquette déclare facultatifs (vides : absents).
    const FACULTATIFS: &[&str] = &[
        "urssaf_entite",
        "retraite_identifiant",
        "retraite_entite",
        "retraite_mode_paiement",
        "nom_usage",
        "libelle_pays_naissance",
        "anciennete_type",
        "anciennete_unite",
        "anciennete_valeur",
        "identifiant_taux_pas",
        "heures_remunerees",
        "periode_essai_jours",
        "feries_chomes",
        "jour_lundi",
        "jour_mardi",
        "jour_mercredi",
        "jour_jeudi",
        "jour_vendredi",
    ];

    /// Chaque champ obligatoire retiré du formulaire valide est une erreur **sur ce champ** ;
    /// jamais une valeur par défaut. Contrôle positif : le formulaire complet est accepté.
    fn chaque_champ_obligatoire<T: std::fmt::Debug>(
        ok: &[(&str, &str)],
        valider: impl Fn(&Champs) -> Result<T, Erreurs>,
    ) {
        assert!(valider(&champs(ok)).is_ok(), "contrôle positif");
        for (champ, v) in ok {
            if FACULTATIFS.contains(champ) || v.is_empty() {
                continue;
            }
            let sans: Vec<(&str, &str)> = ok.iter().copied().filter(|(k, _)| k != champ).collect();
            let e = valider(&champs(&sans)).unwrap_err();
            assert!(e.de(champ).is_some(), "{champ} : {e:?}");
        }
    }

    #[test]
    fn declarant_valide_et_refus() {
        let c = catalogues();
        let r = Regles::new(&c.norme, &c.table.contrat, &c.dpae);
        let d = dossier_saisi();
        chaque_champ_obligatoire(DECLARANT_OK, |x| valider_declarant(x, &r, &d));
        let v = valider_declarant(&champs(DECLARANT_OK), &r, &d).unwrap();
        assert_eq!(v.date_versement, "2026-12-31");
        assert_eq!(champs_declarant(&v), champs(DECLARANT_OK), "aller-retour");
        for (champ, faux, motif) in [
            ("emetteur_siren", "999999981", "clé"),
            ("emetteur_nic", "00018", "SIRET"),
            ("siege_nic", "00018", "SIRET"),
            ("point_depot", "09", "code absent de la norme"),
            ("contact_mel", "x", "caractères attendus"),
            ("contact_objet_dpae", "17", "choix inconnu"),
            ("numero_ordre", "01", "format refusé"),
            ("date_versement", "31/12/2026", "date"),
        ] {
            let mut x = champs(DECLARANT_OK);
            x.poser(champ, faux);
            let e = valider_declarant(&x, &r, &d).unwrap_err();
            assert!(
                e.de(champ).is_some_and(|m| m.contains(motif)),
                "{champ} : {e:?}"
            );
        }
    }

    #[test]
    fn etablissement_declare_valide_et_refus() {
        let c = catalogues();
        let r = Regles::new(&c.norme, &c.table.contrat, &c.dpae);
        chaque_champ_obligatoire(ETAB_DSN_OK, |x| valider_etablissement_dsn(x, &r));
        let v = valider_etablissement_dsn(&champs(ETAB_DSN_OK), &r).unwrap();
        assert!(v.retraite_complementaire.is_some());
        // Retraite complémentaire : les trois champs vides = aucun groupe.
        let mut sans = champs(ETAB_DSN_OK);
        for k in [
            "retraite_identifiant",
            "retraite_entite",
            "retraite_mode_paiement",
        ] {
            sans.poser(k, "");
        }
        assert!(
            valider_etablissement_dsn(&sans, &r)
                .unwrap()
                .retraite_complementaire
                .is_none()
        );
        // Un seul des trois : le groupe est incomplet, erreur sur le champ manquant.
        sans.poser("retraite_identifiant", "77568291700015");
        let e = valider_etablissement_dsn(&sans, &r).unwrap_err();
        assert!(e.de("retraite_mode_paiement").is_some(), "{e:?}");
        let mut faux = champs(ETAB_DSN_OK);
        faux.poser("urssaf_identifiant", "78861779300014");
        assert!(
            valider_etablissement_dsn(&faux, &r)
                .unwrap_err()
                .de("urssaf_identifiant")
                .is_some()
        );
        assert_eq!(champs_etablissement_dsn(&v), champs(ETAB_DSN_OK));
    }

    #[test]
    fn salarie_declare_valide_et_refus() {
        let c = catalogues();
        let r = Regles::new(&c.norme, &c.table.contrat, &c.dpae);
        chaque_champ_obligatoire(SALARIE_DSN_OK, |x| valider_salarie_dsn(x, &r));
        let v = valider_salarie_dsn(&champs(SALARIE_DSN_OK), &r).unwrap();
        assert_eq!(
            v.contrat.codes["quotite"], "151.67",
            "virgule lue comme point"
        );
        assert_eq!(v.periode_essai_jours, Some(60));
        assert_eq!(champs_salarie_dsn_depuis(&v).valeur("nature_contrat"), "01");
        for (champ, faux, motif) in [
            ("nature_contrat", "77", "code absent de la norme"),
            ("lieu_naissance", "75056", "toutes lettres"),
            ("lieu_travail", "99999998000018", "clé"),
            ("quotite", "151", "deux décimales"),
            ("heure_embauche", "9h", "HH:MM"),
            ("heure_embauche", "24:00", "HH:MM"),
            ("periode_essai_jours", "0", "entier"),
            ("sexe", "03", "code absent"),
            ("departement_naissance", "2C", "format refusé"),
        ] {
            let mut x = champs(SALARIE_DSN_OK);
            x.poser(champ, faux);
            let e = valider_salarie_dsn(&x, &r).unwrap_err();
            assert!(
                e.de(champ).is_some_and(|m| m.contains(motif)),
                "{champ}={faux} : {e:?}"
            );
        }
        // Hors de France, le libellé du pays est exigé (DPAE).
        let mut x = champs(SALARIE_DSN_OK);
        x.poser("pays_naissance", "BE");
        x.poser("departement_naissance", "99");
        let e = valider_salarie_dsn(&x, &r).unwrap_err();
        assert!(e.de("libelle_pays_naissance").is_some(), "{e:?}");
        x.poser("libelle_pays_naissance", "BELGIQUE");
        assert!(valider_salarie_dsn(&x, &r).is_ok(), "contrôle positif");
        // Ancienneté : tout ou rien.
        let mut x = champs(SALARIE_DSN_OK);
        x.poser("anciennete_valeur", "");
        let e = valider_salarie_dsn(&x, &r).unwrap_err();
        assert!(e.de("anciennete_valeur").is_some(), "{e:?}");
        for k in ["anciennete_type", "anciennete_unite"] {
            x.poser(k, "");
        }
        assert!(valider_salarie_dsn(&x, &r).unwrap().anciennete.is_none());
    }

    /// Contrat à terme : la date de fin prévisionnelle et le motif de recours sont exigés pour un
    /// CDD de droit privé, sans valeur par défaut, et refusés pour un CDI ; un motif hors de la
    /// liste prise en charge et une nature à terme non prise en charge sont refusés. Le CDD
    /// valide arrive au générateur DSN avec sa date et son motif.
    #[test]
    fn salarie_cdd_valide_et_refus() {
        let c = catalogues();
        let r = Regles::new(&c.norme, &c.table.contrat, &c.dpae);
        let cdd = salarie_cdd();
        let v = valider_salarie_dsn(&champs(&cdd), &r).unwrap();
        assert_eq!(v.contrat.codes[FIN_PREVISIONNELLE], CDD_FIN);
        assert_eq!(v.contrat.codes[MOTIF_RECOURS], "02");
        let relu = champs_salarie_dsn_depuis(&v);
        assert_eq!(relu.valeur(FIN_PREVISIONNELLE), CDD_FIN);
        assert_eq!(relu.valeur(MOTIF_RECOURS), "02");
        let identite = IdentiteSaisie {
            nom: "FICTIF".to_owned(),
            prenoms: "CAMILLE".to_owned(),
            nir: NIR.to_owned(),
        };
        let date =
            Date::from_calendar_date(2026, paie_referentiel::time::Month::December, 31).unwrap();
        let entree = salarie_entree(&v, &identite, date).unwrap();
        assert_eq!(
            entree.contrat.fin_previsionnelle,
            Date::from_calendar_date(2027, paie_referentiel::time::Month::June, 20).ok()
        );
        assert_eq!(entree.contrat.motif_recours.as_deref(), Some("02"));
        // Le CDI n'a ni l'une ni l'autre.
        let cdi = valider_salarie_dsn(&champs(SALARIE_DSN_OK), &r).unwrap();
        let entree = salarie_entree(&cdi, &identite, date).unwrap();
        assert_eq!(entree.contrat.fin_previsionnelle, None);
        assert_eq!(entree.contrat.motif_recours, None);
        for (champ, valeur, en_cause, motif) in [
            (FIN_PREVISIONNELLE, "", FIN_PREVISIONNELLE, "obligatoire"),
            (FIN_PREVISIONNELLE, "20/06/2027", FIN_PREVISIONNELLE, ""),
            (MOTIF_RECOURS, "", MOTIF_RECOURS, "obligatoire"),
            (MOTIF_RECOURS, "05", MOTIF_RECOURS, "05 non pris en charge"),
            (MOTIF_RECOURS, "03", MOTIF_RECOURS, "03 non pris en charge"),
            (
                MOTIF_RECOURS,
                "16",
                MOTIF_RECOURS,
                "code absent de la norme",
            ),
            (
                "nature_contrat",
                "03",
                "nature_contrat",
                "non prise en charge",
            ),
            (
                "nature_contrat",
                "10",
                "nature_contrat",
                "non prise en charge",
            ),
        ] {
            let mut x = champs(&cdd);
            x.poser(champ, valeur);
            let e = valider_salarie_dsn(&x, &r).unwrap_err();
            assert!(
                e.de(en_cause).is_some_and(|m| m.contains(motif)),
                "{champ}={valeur} : {e:?}"
            );
        }
        // CDI : date et motif refusés, chacun sur son champ ; vides, le CDI passe.
        for champ in [FIN_PREVISIONNELLE, MOTIF_RECOURS] {
            let mut x = champs(&cdd);
            x.poser("nature_contrat", "01");
            x.poser(
                if champ == FIN_PREVISIONNELLE {
                    MOTIF_RECOURS
                } else {
                    FIN_PREVISIONNELLE
                },
                "",
            );
            let e = valider_salarie_dsn(&x, &r).unwrap_err();
            assert!(
                e.de(champ).is_some_and(|m| m.contains("à laisser vide")),
                "{champ} : {e:?}"
            );
            x.poser(champ, "");
            assert!(valider_salarie_dsn(&x, &r).is_ok(), "contrôle positif");
        }
    }

    #[test]
    fn parametrage_conges_valide_et_refus() {
        chaque_champ_obligatoire(CONGES_OK, valider_parametrage_conges);
        let p = valider_parametrage_conges(&champs(CONGES_OK)).unwrap();
        assert_eq!(p.config.unite, UniteJours::Ouvres);
        assert_eq!(p.config.jours_decomptes.len(), 5);
        assert!(p.config.convention_syntec, "dossiers saisis : Syntec");
        assert_eq!(
            p.config.ratio_ouvres, None,
            "Syntec : équivalence du référentiel"
        );
        assert_eq!(p.feries_chomes.len(), 2);
        assert_eq!(champs_conges_depuis(&p), champs(CONGES_OK), "aller-retour");
        // Aucun jour coché : refusé (aucun jour n'est coché d'office).
        let mut x = champs(CONGES_OK);
        for (k, _, _) in JOURS {
            x.poser(k, "");
        }
        assert!(
            valider_parametrage_conges(&x)
                .unwrap_err()
                .de("jour_lundi")
                .is_some()
        );
        for (champ, faux, motif) in [
            ("debut_periode", "31/02", "JJ/MM"),
            ("debut_periode", "1/6", "JJ/MM"),
            ("annees_calendrier", "26", "AAAA"),
            ("feries_chomes", "2025-12-25", "année déclarée"),
            ("feries_chomes", "2026-12-25\n2026-12-25", "deux fois"),
            ("feries_chomes", "25/12/2026", "AAAA-MM-JJ"),
            ("jour_samedi", "on", "valeur inconnue"),
            ("unite", "heures", "choix inconnu"),
        ] {
            let mut x = champs(CONGES_OK);
            x.poser(champ, faux);
            let e = valider_parametrage_conges(&x).unwrap_err();
            assert!(
                e.de(champ).is_some_and(|m| m.contains(motif)),
                "{champ}={faux:?} : {e:?}"
            );
        }
        // Calendrier vide : aucun jour férié chômé, admis (l'étiquette le dit).
        let mut x = champs(CONGES_OK);
        x.poser("feries_chomes", "");
        assert!(
            valider_parametrage_conges(&x)
                .unwrap()
                .feries_chomes
                .is_empty()
        );
    }

    #[test]
    fn tenue_du_compteur() {
        let p = valider_parametrage_conges(&champs(CONGES_OK)).unwrap();
        let mut q = p.clone();
        q.config.politique_solde = PolitiqueSolde::Bloquer;
        q.feries_chomes.clear();
        assert!(
            !change_la_tenue(&p, &q),
            "solde et calendrier : modifiables"
        );
        for changer in [
            |c: &mut ConfigConges| c.unite = UniteJours::Ouvrables,
            |c: &mut ConfigConges| c.jours_decomptes.push(JourSemaine::Samedi),
            |c: &mut ConfigConges| {
                c.debut_periode_reference = JourMois::new(5, 1).unwrap_or(c.debut_periode_reference)
            },
        ] {
            let mut q = p.clone();
            changer(&mut q.config);
            assert!(change_la_tenue(&p, &q));
        }
    }

    /// L'entrée du générateur : identité imposée (NIR sans la clé, nom, prénoms), SIREN du dossier,
    /// NIC du SIRET, IDCC Syntec, forme de la déclaration imposée.
    #[test]
    fn assemblage_impose_ce_qui_ne_se_saisit_pas() {
        let c = catalogues();
        let r = Regles::new(&c.norme, &c.table.contrat, &c.dpae);
        let d = dossier_saisi();
        let e = &d.etablissements[0];
        // Émetteur : un cabinet, d'un autre SIREN que l'entreprise (fictif, voir
        // `crates/libre-paie/demo/README.md`).
        let mut cabinet = champs(DECLARANT_OK);
        cabinet.poser("emetteur_siren", "999999915");
        cabinet.poser("emetteur_nic", "00013");
        let x = DonneesDeclaratives {
            version: 3,
            declarant: Some(valider_declarant(&cabinet, &r, &d).unwrap()),
            etablissements: [(
                e.code.clone(),
                valider_etablissement_dsn(&champs(ETAB_DSN_OK), &r).unwrap(),
            )]
            .into(),
            salaries: [
                (
                    "s-1".to_owned(),
                    valider_salarie_dsn(&champs(SALARIE_DSN_OK), &r).unwrap(),
                ),
                (
                    "s-2".to_owned(),
                    valider_salarie_dsn(&champs(SALARIE_DSN_OK), &r).unwrap(),
                ),
            ]
            .into(),
        };
        let identites = [(
            "s-1".to_owned(),
            IdentiteSaisie {
                nom: "Fictif".to_owned(),
                prenoms: "Camille".to_owned(),
                nir: NIR.to_owned(),
            },
        )]
        .into();
        let p = assembler_dsn(&d, &x, &identites).unwrap();
        assert_eq!(p.entreprise.siren, d.siren);
        assert_eq!(p.emetteur.siren, "999999915");
        assert_eq!(p.entreprise.nic_siege, "00017");
        assert_eq!(p.entreprise.idcc.as_deref(), Some(IDCC_SYNTEC));
        let etab = &p.etablissements[&e.code];
        assert_eq!(etab.entree.nic, e.siret[9..]);
        assert_eq!(etab.entree.idcc, IDCC_SYNTEC);
        assert_eq!(p.declaration.nature, "01");
        assert_eq!(p.declaration.fraction, "11");
        assert_eq!(p.envoi.logiciel, LOGICIEL);
        let s = &p.salaries["s-1"];
        assert_eq!(s.identite.nir, "1800175999001");
        assert_eq!(s.identite.nom, "Fictif");
        assert_eq!(s.identite.date_naissance, "15011980");
        assert_eq!(s.date_versement.to_string(), "2026-12-31");
        assert!(
            !p.salaries.contains_key("s-2"),
            "sans identité : absent, signalé par la DSN"
        );
        // Sans déclarant : rien.
        let sans = DonneesDeclaratives {
            declarant: None,
            ..x.clone()
        };
        assert!(assembler_dsn(&d, &sans, &identites).is_none());
        // Forme stockée : la version n'est pas dans le contenu ; un champ inconnu est refusé.
        let json = serde_json::to_string(&x).unwrap();
        assert!(!json.contains("\"version\""));
        let relu: DonneesDeclaratives = serde_json::from_str(&json).unwrap();
        assert_eq!(relu, DonneesDeclaratives { version: 0, ..x });
        let inconnu = json.replacen('{', "{\"version\":3,", 1);
        assert!(serde_json::from_str::<DonneesDeclaratives>(&inconnu).is_err());
        assert!(serde_json::from_str::<DonneesDeclaratives>("{}").is_err());
    }

    /// `Debug` masqué : chaque type qui porte une donnée personnelle, seul et dans ses parents.
    #[test]
    fn debug_masque_sur_chaque_type_declaratif() {
        let c = catalogues();
        let r = Regles::new(&c.norme, &c.table.contrat, &c.dpae);
        let d = dossier_saisi();
        let declarant = valider_declarant(&champs(DECLARANT_OK), &r, &d).unwrap();
        let etab = valider_etablissement_dsn(&champs(ETAB_DSN_OK), &r).unwrap();
        let sal = valider_salarie_dsn(&champs(SALARIE_DSN_OK), &r).unwrap();
        let x = DonneesDeclaratives {
            version: 1,
            declarant: Some(declarant.clone()),
            etablissements: [("e".to_owned(), etab.clone())].into(),
            salaries: [("s".to_owned(), sal.clone())].into(),
        };
        let rendus = [
            format!("{:?}", declarant.emetteur_adresse),
            format!("{declarant:?}"),
            format!("{etab:?}"),
            format!("{sal:?}"),
            format!("{x:?}"),
            format!("{:?}", champs(SALARIE_DSN_OK)),
        ];
        for r in &rendus {
            for clair in [
                "CONTACT FICTIF",
                "contact@exemple.invalid",
                "0100000000",
                "RUE DE L EXEMPLE",
                "RUE DE LA FIXTURE",
                "33000",
                "1980-01-15",
                "PARIS",
                "BORDEAUX",
                "SPST0001",
            ] {
                assert!(!r.contains(clair), "{clair} dans {r}");
            }
        }
        assert!(
            rendus[1].contains("999999980"),
            "contrôle positif : le SIREN reste visible"
        );
    }
}
