//! Données de démonstration : `demo/cabinet.toml` (identités fictives) et les entrées des bulletins
//! de référence de `tests/golden/cas/`, incluses à la compilation. Aucune donnée réelle.
//!
//! Le référentiel de démonstration est `referentiel/` complété par
//! `tests/golden/referentiel-complement/` (même fusion que le harnais des bulletins de référence) :
//! toutes ses valeurs sont `non_validee`, donc aucun bulletin de démonstration n'est émissible.

use std::path::Path;

use paie_moteur::EntreesBulletin;
use paie_referentiel::time::Date;
use paie_referentiel::time::format_description::well_known::Iso8601;
use paie_referentiel::{Referentiel, instant_exact};
use paie_types::{CabinetId, Periode};
use serde::Deserialize;
use snafu::Snafu;

use super::depot::{Cabinet, Cycle, Dossier, Etablissement, Salarie};
use super::memoire::DonneesCabinet;

/// Identifiant du cabinet de démonstration.
pub(crate) const CABINET_DEMO: CabinetId = CabinetId::depuis_octets([0x0d; 16]);

const CABINET: &str = include_str!("../../demo/cabinet.toml");

/// Contrats de protection sociale complémentaire fictifs des bulletins de référence, repris pour
/// chaque dossier de démonstration.
const CONTRATS_PSC: &str = include_str!("../../../../tests/golden/contrats-psc.toml");

/// Bulletins de référence utilisables par la démonstration.
const CAS: &[(&str, &str)] = &[
    (
        "01-cadre-forfait-jours-au-dessus-du-plafond",
        include_str!(
            "../../../../tests/golden/cas/01-cadre-forfait-jours-au-dessus-du-plafond.toml"
        ),
    ),
    (
        "02-etam-35h-au-smic",
        include_str!("../../../../tests/golden/cas/02-etam-35h-au-smic.toml"),
    ),
    (
        "03-entree-en-cours-de-mois",
        include_str!("../../../../tests/golden/cas/03-entree-en-cours-de-mois.toml"),
    ),
    (
        "04-temps-partiel",
        include_str!("../../../../tests/golden/cas/04-temps-partiel.toml"),
    ),
    (
        "05-arret-maladie-maintien-syntec",
        include_str!("../../../../tests/golden/cas/05-arret-maladie-maintien-syntec.toml"),
    ),
    (
        "06-heures-supplementaires",
        include_str!("../../../../tests/golden/cas/06-heures-supplementaires.toml"),
    ),
    (
        "07-conges-dixieme",
        include_str!("../../../../tests/golden/cas/07-conges-dixieme.toml"),
    ),
    (
        "08-conges-maintien",
        include_str!("../../../../tests/golden/cas/08-conges-maintien.toml"),
    ),
    (
        "09-sortie-solde-conges",
        include_str!("../../../../tests/golden/cas/09-sortie-solde-conges.toml"),
    ),
    (
        "10-cadre-au-dessus-de-4-plafonds",
        include_str!("../../../../tests/golden/cas/10-cadre-au-dessus-de-4-plafonds.toml"),
    ),
    (
        "11-janvier-2027-echec-ferme",
        include_str!("../../../../tests/golden/cas/11-janvier-2027-echec-ferme.toml"),
    ),
];

/// Complément de référentiel des bulletins de référence (chemin relatif à `referentiel/`).
const COMPLEMENT: &[(&str, &str)] = &[
    (
        "retraite/apec-employeur.toml",
        include_str!(
            "../../../../tests/golden/referentiel-complement/retraite/apec-employeur.toml"
        ),
    ),
    (
        "retraite/apec-limite-pass.toml",
        include_str!(
            "../../../../tests/golden/referentiel-complement/retraite/apec-limite-pass.toml"
        ),
    ),
    (
        "retraite/apec-salarie.toml",
        include_str!("../../../../tests/golden/referentiel-complement/retraite/apec-salarie.toml"),
    ),
];

/// Erreur de chargement de la démonstration : le serveur refuse de démarrer.
#[derive(Debug, Snafu)]
#[snafu(display("données de démonstration : {message}"))]
pub(crate) struct ErreurDemo {
    message: String,
}

fn erreur(message: impl Into<String>) -> ErreurDemo {
    ErreurDemo {
        message: message.into(),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fichier {
    cabinet: FichierCabinet,
    dossier: Vec<FichierDossier>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierCabinet {
    nom: String,
    gestionnaire: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierDossier {
    code: String,
    raison_sociale: String,
    siren: String,
    adresse: Vec<String>,
    convention: String,
    periode: String,
    calcul_lance: bool,
    etablissement: Vec<FichierEtablissement>,
    salarie: Vec<FichierSalarie>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierEtablissement {
    code: String,
    nom: String,
    siret: String,
    naf: String,
    commune: String,
    at_mp: Option<String>,
    at_mp_source: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierSalarie {
    code: String,
    nom: String,
    matricule: String,
    emploi: String,
    classification: Option<String>,
    etablissement: String,
    cas: String,
    conge: Option<[String; 2]>,
    #[serde(default = "vrai")]
    variables_confirmees: bool,
}

fn vrai() -> bool {
    true
}

/// Nom du gestionnaire fictif de la démonstration.
pub(crate) fn gestionnaire_demo() -> Result<String, ErreurDemo> {
    let f: Fichier = toml::from_str(CABINET).map_err(|e| erreur(e.to_string()))?;
    Ok(f.cabinet.gestionnaire)
}

fn date(texte: &str) -> Result<Date, ErreurDemo> {
    Date::parse(texte, &Iso8601::DATE).map_err(|e| erreur(format!("date {texte} : {e}")))
}

fn periode(texte: &str) -> Result<Periode, ErreurDemo> {
    let (a, m) = texte
        .split_once('-')
        .ok_or_else(|| erreur(format!("période {texte}")))?;
    let a: u16 = a.parse().map_err(|_| erreur(format!("période {texte}")))?;
    let m: u8 = m.parse().map_err(|_| erreur(format!("période {texte}")))?;
    Periode::new(a, m).map_err(|e| erreur(format!("période {texte} : {e}")))
}

/// Entrées et instant de connaissance d'un bulletin de référence.
pub(crate) fn lire_cas(
    nom: &str,
) -> Result<(EntreesBulletin, paie_referentiel::time::OffsetDateTime), ErreurDemo> {
    let texte = CAS
        .iter()
        .find(|(n, _)| *n == nom)
        .map(|(_, t)| *t)
        .ok_or_else(|| erreur(format!("cas inconnu : {nom}")))?;
    let mut t: toml::Table = toml::from_str(texte).map_err(|e| erreur(format!("{nom} : {e}")))?;
    let connu_a = t
        .get("cas")
        .and_then(|c| c.get("connu_a"))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| erreur(format!("{nom} : [cas] connu_a")))?;
    let connu_a = instant_exact(connu_a).map_err(|e| erreur(format!("{nom} : {e}")))?;
    let entree = t
        .remove("entree")
        .ok_or_else(|| erreur(format!("{nom} : [entree]")))?;
    let entrees: EntreesBulletin = entree
        .try_into()
        .map_err(|e| erreur(format!("{nom} : entrée : {e}")))?;
    Ok((entrees, connu_a))
}

/// Le cabinet de démonstration.
pub(crate) fn cabinet_demo() -> Result<DonneesCabinet, ErreurDemo> {
    let f: Fichier = toml::from_str(CABINET).map_err(|e| erreur(e.to_string()))?;
    let mut dossiers = Vec::new();
    for d in f.dossier {
        let periode_dossier = periode(&d.periode)?;
        let etablissements: Vec<Etablissement> = d
            .etablissement
            .into_iter()
            .map(|e| Etablissement {
                code: e.code,
                nom: e.nom,
                siret: e.siret,
                naf: e.naf,
                commune: e.commune,
                at_mp: e.at_mp,
                at_mp_source: e.at_mp_source,
            })
            .collect();
        let mut salaries = Vec::new();
        for s in d.salarie {
            if !etablissements.iter().any(|e| e.code == s.etablissement) {
                return Err(erreur(format!(
                    "{} : établissement inconnu {}",
                    s.code, s.etablissement
                )));
            }
            let (entrees, connu_a) = lire_cas(&s.cas)?;
            if entrees.periode != periode_dossier {
                return Err(erreur(format!(
                    "{} : le cas {} n'est pas de la période du dossier {}",
                    s.code, s.cas, d.code
                )));
            }
            let conge = match s.conge {
                Some([du, au]) => Some((date(&du)?, date(&au)?)),
                None => None,
            };
            salaries.push(Salarie {
                code: s.code,
                nom: s.nom,
                matricule: s.matricule,
                emploi: s.emploi,
                classification: s.classification,
                etablissement: s.etablissement,
                entrees,
                connu_a,
                conge,
                variables_confirmees: s.variables_confirmees,
                cas_reference: Some(s.cas),
            });
        }
        dossiers.push((
            Dossier {
                code: d.code,
                raison_sociale: d.raison_sociale,
                siren: d.siren,
                adresse: d.adresse,
                convention: d.convention,
                periode: periode_dossier,
                cycle: if d.calcul_lance {
                    Cycle::Calcule
                } else {
                    Cycle::Saisie
                },
                etablissements,
                contrats_psc: Some(
                    toml::from_str(CONTRATS_PSC)
                        .map_err(|e| erreur(format!("contrats de protection sociale : {e}")))?,
                ),
            },
            salaries,
        ));
    }
    Ok(DonneesCabinet {
        cabinet: Cabinet {
            id: CABINET_DEMO,
            nom: f.cabinet.nom,
        },
        dossiers,
    })
}

fn fichiers(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), ErreurDemo> {
    let lecture = std::fs::read_dir(dir).map_err(|e| erreur(format!("{}: {e}", dir.display())))?;
    let mut chemins = Vec::new();
    for e in lecture {
        chemins.push(e.map_err(|e| erreur(e.to_string()))?.path());
    }
    chemins.sort();
    for p in chemins {
        if p.is_dir() {
            fichiers(&p, base, out)?;
        } else if p.extension().is_some_and(|x| x == "toml") {
            let rel = p
                .strip_prefix(base)
                .map_err(|e| erreur(e.to_string()))?
                .to_string_lossy()
                .replace('\\', "/");
            let octets = std::fs::read(&p).map_err(|e| erreur(format!("{}: {e}", p.display())))?;
            out.push((rel, octets));
        }
    }
    Ok(())
}

/// `racine` (le référentiel) complété par le complément des bulletins de référence : un fichier
/// qui existe déjà reçoit seulement les entrées `[[valeur]]` du complément.
pub(crate) fn referentiel_demo(racine: &Path) -> Result<Referentiel, ErreurDemo> {
    let mut base = Vec::new();
    fichiers(racine, racine, &mut base)?;
    for (rel, texte) in COMPLEMENT {
        if let Some((_, existant)) = base.iter_mut().find(|(r, _)| r == rel) {
            let debut = texte
                .find("[[valeur]]")
                .ok_or_else(|| erreur(format!("complément sans [[valeur]] : {rel}")))?;
            let suite = texte
                .get(debut..)
                .ok_or_else(|| erreur(format!("complément illisible : {rel}")))?;
            existant.extend_from_slice(b"\n");
            existant.extend_from_slice(suite.as_bytes());
        } else {
            base.push(((*rel).to_owned(), texte.as_bytes().to_vec()));
        }
    }
    Referentiel::depuis_fichiers(&base).map_err(|e| erreur(format!("référentiel : {e}")))
}
