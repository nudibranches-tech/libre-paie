//! Validation du référentiel : mêmes règles que `scripts/verifie-referentiel.py` (ADR-0009).
//!
//! Le noyau est pur : il reçoit des fichiers déjà lus (chemin relatif et octets) et retourne soit
//! le modèle typé, soit la liste complète des erreurs.

use std::collections::{BTreeMap, BTreeSet};

use time::{Date, Month, OffsetDateTime, Time, UtcOffset};
use toml::Table;
use toml::Value;
use toml::value::{Datetime, Offset};

use crate::decimal::{Forme, Rationnel, vers_entier, vers_rationnel};
use crate::modele::{
    Annulation, Avis, Cle, Contenu, Entree, Parametre, Portee, Source, Tranche, TypeParametre,
    Unite, Valeur, Validation,
};

const DOMAINES: [&str; 13] = [
    "securite-sociale",
    "retraite",
    "chomage",
    "csg-crds",
    "allegements",
    "pas",
    "smic",
    "syntec",
    "prevoyance-sante",
    "conges",
    "avantages",
    "saisies",
    "divers",
];

const CLES_FICHIER: [&str; 10] = [
    "identifiant",
    "libelle",
    "type",
    "unite",
    "unite_borne",
    "portee",
    "surchargeable_par",
    "dimensions",
    "valeur",
    "validation",
];
const CLES_VALEUR: [&str; 10] = [
    "id",
    "cle",
    "effet_debut",
    "effet_fin",
    "publie_le",
    "saisi_le",
    "saisi_par",
    "valeur",
    "source",
    "tranche",
];
const CLES_ANNULATION: [&str; 5] = ["id", "annule", "saisi_le", "saisi_par", "source"];
const CLES_SOURCE: [&str; 3] = ["reference", "url", "consulte_le"];
const CLES_TRANCHE: [&str; 3] = ["borne_inf", "borne_sup", "valeur"];
const CLES_VALIDATION: [&str; 5] = ["valeur_id", "relu_par", "relu_le", "primaire", "avis"];

/// Un fichier du référentiel : chemin relatif à la racine (séparateur `/`) et contenu brut.
pub(crate) type FichierBrut = (String, Vec<u8>);

/// Valide l'ensemble des fichiers ; retourne les paramètres par identifiant, ou toutes les erreurs.
pub(crate) fn valide(fichiers: &[FichierBrut]) -> Result<BTreeMap<String, Parametre>, Vec<String>> {
    let mut erreurs = Vec::new();
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    let mut parametres: BTreeMap<String, Parametre> = BTreeMap::new();
    if fichiers.is_empty() {
        erreurs.push("aucun fichier .toml".to_owned());
    }
    for (rel, octets) in fichiers {
        if let Some(p) = verifie_fichier(rel, octets, &mut ids, &mut erreurs) {
            if let Some(autre) = parametres.get(&p.identifiant) {
                erreurs.push(format!(
                    "{rel} : identifiant {:?} déjà déclaré dans le domaine {:?}",
                    p.identifiant, autre.domaine
                ));
            } else {
                parametres.insert(p.identifiant.clone(), p);
            }
        }
    }
    if erreurs.is_empty() {
        Ok(parametres)
    } else {
        Err(erreurs)
    }
}

struct Rapport<'a> {
    nom: &'a str,
    erreurs: &'a mut Vec<String>,
}

impl Rapport<'_> {
    /// Erreur au niveau du fichier.
    fn e(&mut self, m: impl AsRef<str>) {
        self.erreurs.push(format!("{} : {}", self.nom, m.as_ref()));
    }

    /// Erreur dont le message porte déjà son contexte.
    fn brut(&mut self, m: impl Into<String>) {
        self.erreurs.push(m.into());
    }
}

fn est_nom(s: &str, separateur: char) -> bool {
    !s.is_empty()
        && s.split(separateur).all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

fn cles_inconnues(t: &Table, autorisees: &[&str]) -> Vec<String> {
    t.keys()
        .filter(|k| !autorisees.contains(&k.as_str()))
        .cloned()
        .collect()
}

fn non_vide(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|s| !s.trim().is_empty())
}

fn date_toml(v: Option<&Value>) -> Option<Date> {
    let Value::Datetime(dt) = v? else { return None };
    if dt.time.is_some() || dt.offset.is_some() {
        return None;
    }
    convertit_date(dt)
}

fn convertit_date(dt: &Datetime) -> Option<Date> {
    let d = dt.date?;
    Date::from_calendar_date(i32::from(d.year), Month::try_from(d.month).ok()?, d.day).ok()
}

/// Horodatage TOML avec fuseau, converti en UTC.
fn horodatage_toml(v: Option<&Value>) -> Option<OffsetDateTime> {
    let Value::Datetime(dt) = v? else { return None };
    let date = convertit_date(dt)?;
    let t = dt.time?;
    let heure = Time::from_hms_nano(
        t.hour,
        t.minute,
        t.second.unwrap_or_default(),
        t.nanosecond.unwrap_or_default(),
    )
    .ok()?;
    let decalage = match dt.offset? {
        Offset::Z => UtcOffset::UTC,
        Offset::Custom { minutes } => {
            UtcOffset::from_whole_seconds(i32::from(minutes).checked_mul(60)?).ok()?
        }
    };
    Some(
        date.with_time(heure)
            .assume_offset(decalage)
            .to_offset(UtcOffset::UTC),
    )
}

fn verifie_source(src: Option<&Value>, ou: &str, rap: &mut Rapport<'_>) -> Option<Source> {
    let Some(Value::Table(t)) = src else {
        rap.brut(format!("{ou} : source absente"));
        return None;
    };
    let inconnues = cles_inconnues(t, &CLES_SOURCE);
    if !inconnues.is_empty() {
        rap.brut(format!("{ou} : clés de source inconnues {inconnues:?}"));
    }
    let reference = non_vide(t.get("reference"));
    if reference.is_none() {
        rap.brut(format!("{ou} : source.reference manquante ou vide"));
    }
    let url = non_vide(t.get("url"));
    if url.is_none() {
        rap.brut(format!("{ou} : source.url manquante ou vide"));
    }
    let consulte_le = date_toml(t.get("consulte_le"));
    if consulte_le.is_none() {
        rap.brut(format!("{ou} : source.consulte_le doit être une date TOML"));
    }
    Some(Source {
        reference: reference?.to_owned(),
        url: url?.to_owned(),
        consulte_le: consulte_le?,
    })
}

fn decimal_chaine(v: Option<&Value>, forme: Forme) -> Option<Rationnel> {
    v.and_then(Value::as_str)
        .and_then(|s| vers_rationnel(s, forme))
}

fn verifie_bareme(
    tranches: Option<&Value>,
    ou: &str,
    rap: &mut Rapport<'_>,
) -> Option<Vec<Tranche>> {
    let Some(Value::Array(liste)) =
        tranches.filter(|v| v.as_array().is_some_and(|a| !a.is_empty()))
    else {
        rap.brut(format!(
            "{ou} : un barème exige au moins une [[valeur.tranche]]"
        ));
        return None;
    };
    let mut resultat = Vec::new();
    let mut complet = true;
    let mut sup_precedente: Option<Rationnel> = None;
    for (i, v) in liste.iter().enumerate() {
        let o = format!("{ou} tranche {i}");
        let Value::Table(t) = v else {
            rap.brut(format!("{o} : table attendue"));
            return None;
        };
        let inconnues = cles_inconnues(t, &CLES_TRANCHE);
        if !inconnues.is_empty() {
            rap.brut(format!("{o} : clés inconnues {inconnues:?}"));
            complet = false;
        }
        let inf = decimal_chaine(t.get("borne_inf"), Forme::Decimal);
        if inf.is_none() {
            rap.brut(format!("{o} : borne_inf invalide {:?}", t.get("borne_inf")));
        }
        let valeur = decimal_chaine(t.get("valeur"), Forme::Rationnel);
        if valeur.is_none() {
            rap.brut(format!("{o} : valeur invalide {:?}", t.get("valeur")));
        }
        let derniere = i.saturating_add(1) == liste.len();
        let mut sup: Option<Rationnel> = None;
        let mut sup_ok = false;
        if let Some(brute) = t.get("borne_sup") {
            if derniere {
                rap.brut(format!("{o} : la dernière tranche n'a pas de borne_sup"));
                complet = false;
            }
            sup = decimal_chaine(Some(brute), Forme::Decimal);
            sup_ok = sup.is_some();
            match (&inf, &sup) {
                (_, None) => rap.brut(format!("{o} : borne_sup invalide {brute:?}")),
                (Some(a), Some(b)) if a >= b => rap.brut(format!(
                    "{o} : borne_inf doit être strictement inférieure à borne_sup"
                )),
                _ => {}
            }
        } else if !derniere {
            rap.brut(format!(
                "{o} : borne_sup obligatoire (seule la dernière tranche est ouverte)"
            ));
            complet = false;
        }
        if i > 0
            && let (Some(a), Some(prec)) = (&inf, &sup_precedente)
            && a != prec
        {
            rap.brut(format!(
                "{o} : tranches non contiguës (borne_inf différente de la borne_sup précédente)"
            ));
        }
        sup_precedente = if sup_ok { sup.clone() } else { None };
        match (inf, valeur) {
            (Some(borne_inf), Some(valeur)) if (sup.is_some() || !t.contains_key("borne_sup")) => {
                resultat.push(Tranche {
                    borne_inf,
                    borne_sup: sup,
                    valeur,
                });
            }
            _ => complet = false,
        }
    }
    // Les erreurs de contiguïté et de bornes sont déjà dans le rapport : le modèle n'est retenu
    // que si le fichier entier est sans erreur.
    if complet { Some(resultat) } else { None }
}

struct Entete {
    identifiant: Option<String>,
    libelle: Option<String>,
    type_: Option<TypeParametre>,
    unite: Option<Unite>,
    unite_borne: Option<Unite>,
    portee: Option<Portee>,
    surchargeable_par: Option<Vec<Portee>>,
    dimensions: Vec<String>,
    domaine: String,
}

fn verifie_entete(d: &Table, rel: &str, rap: &mut Rapport<'_>) -> Entete {
    let parts: Vec<&str> = rel.split('/').collect();
    let mut domaine = String::new();
    if let [dom, fichier] = parts.as_slice() {
        domaine = (*dom).to_owned();
        if !DOMAINES.contains(dom) {
            rap.e(format!("domaine inconnu {dom:?}"));
        }
        let stem = fichier.strip_suffix(".toml").unwrap_or(fichier);
        if d.get("identifiant").and_then(Value::as_str) != Some(stem) {
            rap.e("le nom du fichier doit être égal à `identifiant`");
        }
    } else {
        rap.e("chemin attendu : referentiel/<domaine>/<identifiant>.toml");
    }
    let inconnues = cles_inconnues(d, &CLES_FICHIER);
    if !inconnues.is_empty() {
        rap.e(format!("clés inconnues {inconnues:?}"));
    }
    let identifiant = d
        .get("identifiant")
        .and_then(Value::as_str)
        .filter(|s| est_nom(s, '-'))
        .map(str::to_owned);
    if identifiant.is_none() {
        rap.e("identifiant absent ou non kebab-case");
    }
    let libelle = non_vide(d.get("libelle")).map(str::to_owned);
    if libelle.is_none() {
        rap.e("libelle absent");
    }
    let type_ = d
        .get("type")
        .and_then(Value::as_str)
        .and_then(TypeParametre::depuis_nom);
    if type_.is_none() {
        rap.e(format!("type invalide {:?}", d.get("type")));
    }
    let unite = d
        .get("unite")
        .and_then(Value::as_str)
        .and_then(Unite::depuis_nom);
    if unite.is_none() {
        rap.e(format!("unite invalide {:?}", d.get("unite")));
    }
    let mut unite_borne = None;
    if type_ == Some(TypeParametre::Bareme) {
        unite_borne = d
            .get("unite_borne")
            .and_then(Value::as_str)
            .and_then(Unite::depuis_nom);
        if unite_borne.is_none() {
            rap.e("unite_borne obligatoire et valide pour un barème");
        }
    } else if d.contains_key("unite_borne") {
        rap.e("unite_borne n'est admise que pour un barème");
    }
    let portee = d
        .get("portee")
        .and_then(Value::as_str)
        .and_then(Portee::depuis_nom);
    if portee.is_none() {
        rap.e(format!("portee invalide {:?}", d.get("portee")));
    }
    let surchargeable_par = d
        .get("surchargeable_par")
        .and_then(Value::as_array)
        .and_then(|a| {
            a.iter()
                .map(|p| p.as_str().and_then(Portee::depuis_nom))
                .collect::<Option<Vec<_>>>()
        });
    if surchargeable_par.is_none() {
        rap.e("surchargeable_par doit être une liste de portées");
    }
    let dimensions = d.get("dimensions").and_then(Value::as_array).and_then(|a| {
        let noms = a
            .iter()
            .map(|x| x.as_str().filter(|s| est_nom(s, '_')).map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        let uniques: BTreeSet<&String> = noms.iter().collect();
        (uniques.len() == noms.len()).then_some(noms)
    });
    if dimensions.is_none() {
        rap.e("dimensions doit être une liste de noms uniques (snake_case)");
    }
    Entete {
        identifiant,
        libelle,
        type_,
        unite,
        unite_borne,
        portee,
        surchargeable_par,
        dimensions: dimensions.unwrap_or_default(),
        domaine,
    }
}

/// Valeur en cours d'analyse : chaque champ est absent s'il est invalide.
#[derive(Default)]
struct Partielle {
    id: Option<String>,
    cle: Option<Cle>,
    effet_debut: Option<Date>,
    effet_fin: Option<Date>,
    publie_le: Option<Date>,
    saisi_le: Option<OffsetDateTime>,
    saisi_par: Option<String>,
    contenu: Option<Contenu>,
    source: Option<Source>,
}

impl Partielle {
    fn finalise(self) -> Option<Valeur> {
        Some(Valeur {
            id: self.id?,
            cle: self.cle?,
            effet_debut: self.effet_debut?,
            effet_fin: self.effet_fin,
            publie_le: self.publie_le?,
            saisi_le: self.saisi_le?,
            saisi_par: self.saisi_par?,
            contenu: self.contenu?,
            source: self.source?,
            validations: Vec::new(),
        })
    }
}

enum Genre {
    Valeur(Box<Partielle>),
    Annulation {
        id: Option<String>,
        cible: Option<String>,
        saisi_le: Option<OffsetDateTime>,
        saisi_par: Option<String>,
        source: Option<Source>,
    },
}

fn verifie_valeur(
    v: &Table,
    i: usize,
    ids: &mut BTreeMap<String, String>,
    nom: &str,
    type_: Option<TypeParametre>,
    dims: &[String],
    rap: &mut Rapport<'_>,
) -> Genre {
    let id = v
        .get("id")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty());
    let ou = format!("{nom} valeur[{i}] ({})", id.unwrap_or("None"));
    match id {
        None => rap.brut(format!("{ou} : id manquant")),
        Some(vid) => {
            if let Some(autre) = ids.get(vid) {
                rap.brut(format!("{ou} : id non unique (déjà utilisé dans {autre})"));
            } else {
                ids.insert(vid.to_owned(), nom.to_owned());
            }
        }
    }
    let saisi_par = non_vide(v.get("saisi_par")).map(str::to_owned);
    if saisi_par.is_none() {
        rap.brut(format!("{ou} : saisi_par manquant"));
    }
    let saisi_le = horodatage_toml(v.get("saisi_le"));
    if saisi_le.is_none() {
        rap.brut(format!(
            "{ou} : saisi_le doit être un horodatage TOML avec fuseau (2026-12-18T20:00:00Z)"
        ));
    }
    let id = id.map(str::to_owned);
    if v.contains_key("annule") {
        let inconnues = cles_inconnues(v, &CLES_ANNULATION);
        if !inconnues.is_empty() {
            rap.brut(format!("{ou} : annulation, clés interdites {inconnues:?}"));
        }
        let source = verifie_source(v.get("source"), &ou, rap);
        let cible = v.get("annule").and_then(Value::as_str).map(str::to_owned);
        return Genre::Annulation {
            id,
            cible,
            saisi_le,
            saisi_par,
            source,
        };
    }
    let inconnues = cles_inconnues(v, &CLES_VALEUR);
    if !inconnues.is_empty() {
        rap.brut(format!("{ou} : clés inconnues {inconnues:?}"));
    }
    let cle = match v.get("cle") {
        Some(Value::Table(t))
            if t.len() == dims.len()
                && dims.iter().all(|d| t.contains_key(d))
                && t.values()
                    .all(|x| x.as_str().is_some_and(|s| !s.is_empty())) =>
        {
            Some(Cle::nouvelle(
                t.iter()
                    .filter_map(|(k, x)| x.as_str().map(|s| (k.as_str(), s))),
            ))
        }
        _ => {
            rap.brut(format!(
                "{ou} : cle doit renseigner exactement les dimensions {dims:?}"
            ));
            None
        }
    };
    let date = |k: &str, rap: &mut Rapport<'_>| {
        let d = date_toml(v.get(k));
        if d.is_none() {
            rap.brut(format!("{ou} : {k} doit être une date TOML"));
        }
        d
    };
    let effet_debut = date("effet_debut", rap);
    let publie_le = date("publie_le", rap);
    let mut effet_fin = None;
    if v.contains_key("effet_fin") {
        effet_fin = date("effet_fin", rap);
        if let (Some(fin), Some(debut)) = (effet_fin, effet_debut)
            && fin < debut
        {
            rap.brut(format!("{ou} : effet_fin antérieure à effet_debut"));
        }
    }
    let source = verifie_source(v.get("source"), &ou, rap);
    let contenu = verifie_contenu(v, type_, &ou, rap);
    Genre::Valeur(Box::new(Partielle {
        id,
        cle,
        effet_debut,
        effet_fin,
        publie_le,
        saisi_le,
        saisi_par,
        contenu,
        source,
    }))
}

fn verifie_contenu(
    v: &Table,
    type_: Option<TypeParametre>,
    ou: &str,
    rap: &mut Rapport<'_>,
) -> Option<Contenu> {
    let val = v.get("valeur");
    match type_? {
        TypeParametre::Bareme => {
            if val.is_some() {
                rap.brut(format!(
                    "{ou} : un barème n'a pas de valeur propre, seulement des [[valeur.tranche]]"
                ));
            }
            verifie_bareme(v.get("tranche"), ou, rap).map(Contenu::Bareme)
        }
        _ if v.contains_key("tranche") => {
            rap.brut(format!(
                "{ou} : [[valeur.tranche]] n'est admis que pour un barème"
            ));
            None
        }
        TypeParametre::Decimal => {
            let r = decimal_chaine(val, Forme::Rationnel).map(Contenu::Decimal);
            if r.is_none() {
                rap.brut(format!(
                    "{ou} : valeur invalide {val:?} (chaîne décimale, grammaire ADR-0009)"
                ));
            }
            r
        }
        TypeParametre::Entier => {
            let r = val
                .and_then(Value::as_str)
                .and_then(vers_entier)
                .map(Contenu::Entier);
            if r.is_none() {
                rap.brut(format!(
                    "{ou} : valeur invalide {val:?} (chaîne décimale, grammaire ADR-0009)"
                ));
            }
            r
        }
        TypeParametre::Booleen => {
            let r = match val.and_then(Value::as_str) {
                Some("vrai") => Some(Contenu::Booleen(true)),
                Some("faux") => Some(Contenu::Booleen(false)),
                _ => None,
            };
            if r.is_none() {
                rap.brut(format!("{ou} : booléen attendu, « vrai » ou « faux »"));
            }
            r
        }
        TypeParametre::Texte => {
            let r = val
                .and_then(Value::as_str)
                .map(|s| Contenu::Texte(s.to_owned()));
            if r.is_none() {
                rap.brut(format!("{ou} : texte attendu"));
            }
            r
        }
    }
}

fn verifie_fichier(
    rel: &str,
    octets: &[u8],
    ids: &mut BTreeMap<String, String>,
    erreurs: &mut Vec<String>,
) -> Option<Parametre> {
    let mut rap = Rapport { nom: rel, erreurs };
    let avant = rap.erreurs.len();
    let texte = match std::str::from_utf8(octets) {
        Ok(t) => t,
        Err(e) => {
            rap.e(format!("TOML invalide ({e})"));
            return None;
        }
    };
    let d: Table = match texte.parse() {
        Ok(d) => d,
        Err(e) => {
            rap.e(format!("TOML invalide ({e})"));
            return None;
        }
    };
    let entete = verifie_entete(&d, rel, &mut rap);
    let valeurs: Vec<Value> = match d.get("valeur") {
        None => Vec::new(),
        Some(Value::Array(a)) => a.clone(),
        Some(_) => {
            rap.e("[[valeur]] attendu");
            return None;
        }
    };
    if valeurs.is_empty() && !entete.portee.is_some_and(Portee::est_en_base) {
        rap.e("aucune valeur : seule une portée tenant ou etablissement peut être déclarée sans valeur");
    }
    let mut reelles: Vec<Partielle> = Vec::new();
    let mut annulations: Vec<Genre> = Vec::new();
    let mut ordre: Vec<(bool, usize)> = Vec::new();
    for (i, v) in valeurs.iter().enumerate() {
        let Value::Table(t) = v else {
            rap.e(format!("valeur[{i}] : table attendue"));
            continue;
        };
        match verifie_valeur(t, i, ids, rel, entete.type_, &entete.dimensions, &mut rap) {
            Genre::Valeur(p) => {
                ordre.push((true, reelles.len()));
                reelles.push(*p);
            }
            g @ Genre::Annulation { .. } => {
                ordre.push((false, annulations.len()));
                annulations.push(g);
            }
        }
    }
    verifie_annulations(&annulations, &reelles, &mut rap);
    verifie_chevauchements(&reelles, &mut rap);
    let validations = verifie_validations(&d, &reelles, &mut rap);
    if rap.erreurs.len() != avant {
        return None;
    }
    let mut entrees = Vec::new();
    let mut reelles: Vec<Option<Partielle>> = reelles.into_iter().map(Some).collect();
    let mut annulations: Vec<Option<Genre>> = annulations.into_iter().map(Some).collect();
    for (est_valeur, idx) in ordre {
        if est_valeur {
            let mut val = reelles.get_mut(idx)?.take()?.finalise()?;
            val.validations = validations.get(&val.id).cloned().unwrap_or_default();
            entrees.push(Entree::Valeur(val));
        } else if let Genre::Annulation {
            id,
            cible,
            saisi_le,
            saisi_par,
            source,
        } = annulations.get_mut(idx)?.take()?
        {
            entrees.push(Entree::Annulation(Annulation {
                id: id?,
                cible: cible?,
                saisi_le: saisi_le?,
                saisi_par: saisi_par?,
                source: source?,
            }));
        }
    }
    Some(Parametre {
        identifiant: entete.identifiant?,
        libelle: entete.libelle?,
        type_: entete.type_?,
        unite: entete.unite?,
        unite_borne: entete.unite_borne,
        portee: entete.portee?,
        surchargeable_par: entete.surchargeable_par?,
        dimensions: entete.dimensions,
        domaine: entete.domaine,
        entrees,
    })
}

fn verifie_annulations(annulations: &[Genre], reelles: &[Partielle], rap: &mut Rapport<'_>) {
    let ids_annulations: BTreeSet<&str> = annulations
        .iter()
        .filter_map(|g| match g {
            Genre::Annulation { id: Some(id), .. } => Some(id.as_str()),
            _ => None,
        })
        .collect();
    let ids_reels: BTreeSet<&str> = reelles.iter().filter_map(|p| p.id.as_deref()).collect();
    for g in annulations {
        let Genre::Annulation { id, cible, .. } = g else {
            continue;
        };
        let id = id.as_deref().unwrap_or("None");
        match cible.as_deref() {
            Some(c) if ids_annulations.contains(c) => {
                rap.e(format!("({id}) : on n'annule pas une annulation"));
            }
            Some(c) if ids_reels.contains(c) => {}
            autre => rap.e(format!(
                "({id}) : annule {autre:?}, introuvable dans ce fichier"
            )),
        }
    }
}

/// Valeurs regroupées par (clé, `saisi_le`) : identifiant, début et fin d'effet.
type Groupes<'a> = BTreeMap<(&'a Cle, OffsetDateTime), Vec<(&'a str, Date, Option<Date>)>>;

fn verifie_chevauchements(reelles: &[Partielle], rap: &mut Rapport<'_>) {
    let mut groupes: Groupes<'_> = BTreeMap::new();
    for p in reelles {
        if let (Some(id), Some(cle), Some(debut), Some(saisi)) =
            (p.id.as_deref(), p.cle.as_ref(), p.effet_debut, p.saisi_le)
        {
            groupes
                .entry((cle, saisi))
                .or_default()
                .push((id, debut, p.effet_fin));
        }
    }
    for liste in groupes.values() {
        for (i, (ida, debut_a, fin_a)) in liste.iter().enumerate() {
            for (idb, debut_b, fin_b) in liste.iter().skip(i.saturating_add(1)) {
                let a_avant_fin_b = fin_b.is_none_or(|f| *debut_a <= f);
                let b_avant_fin_a = fin_a.is_none_or(|f| *debut_b <= f);
                if a_avant_fin_b && b_avant_fin_a {
                    rap.e(format!(
                        "{ida} et {idb} se chevauchent (même cle, même saisi_le)"
                    ));
                }
            }
        }
    }
}

fn verifie_validations(
    d: &Table,
    reelles: &[Partielle],
    rap: &mut Rapport<'_>,
) -> BTreeMap<String, Vec<Validation>> {
    let mut resultat: BTreeMap<String, Vec<Validation>> = BTreeMap::new();
    let liste = match d.get("validation") {
        None => return resultat,
        Some(Value::Array(a)) => a,
        Some(_) => {
            rap.e("[[validation]] attendu");
            return resultat;
        }
    };
    let ids_reels: BTreeSet<&str> = reelles.iter().filter_map(|p| p.id.as_deref()).collect();
    for (k, v) in liste.iter().enumerate() {
        let o = format!("{} validation[{k}]", rap.nom);
        let Value::Table(t) = v else {
            rap.brut(format!("{o} : table attendue"));
            continue;
        };
        let inconnues = cles_inconnues(t, &CLES_VALIDATION);
        if !inconnues.is_empty() {
            rap.brut(format!("{o} : clés inconnues {inconnues:?}"));
        }
        let cible = t
            .get("valeur_id")
            .and_then(Value::as_str)
            .filter(|c| ids_reels.contains(c));
        if cible.is_none() {
            rap.brut(format!(
                "{o} : valeur_id {:?} introuvable",
                t.get("valeur_id")
            ));
        }
        let relu_le = date_toml(t.get("relu_le"));
        if relu_le.is_none() {
            rap.brut(format!("{o} : relu_le doit être une date"));
        }
        let primaire = t.get("primaire").and_then(Value::as_bool);
        if primaire.is_none() {
            rap.brut(format!("{o} : primaire doit être un booléen"));
        }
        let avis = match t.get("avis").and_then(Value::as_str) {
            Some("conforme") => Some(Avis::Conforme),
            Some("non_conforme") => Some(Avis::NonConforme),
            _ => {
                rap.brut(format!("{o} : avis doit être conforme ou non_conforme"));
                None
            }
        };
        let relu_par = t
            .get("relu_par")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty());
        if relu_par.is_none() {
            rap.brut(format!("{o} : relu_par manquant"));
        }
        if let (Some(c), Some(relu_le), Some(primaire), Some(avis), Some(relu_par)) =
            (cible, relu_le, primaire, avis, relu_par)
        {
            resultat.entry(c.to_owned()).or_default().push(Validation {
                relu_par: relu_par.to_owned(),
                relu_le,
                primaire,
                avis,
            });
        }
    }
    resultat
}
