//! Paie de janvier 2027 lue à l'instant `2026-12-20T12:00:00Z`, après la saisie des paramètres
//! 2027 publiés au 20/12/2026 (issue « Paramètres 2027 : inventaire, saisie des valeurs publiées
//! et échec fermé du reste »).
//!
//! Attendu, établi sans le moteur : la liste des paramètres que le pipeline résout (section
//! Pipeline de `crates/paie-moteur/README.md`) comparée à l'inventaire 2027 du référentiel
//! (`crates/paie-referentiel/tests/parametres_2027.rs`). Un seul paramètre du pipeline n'a pas de
//! valeur au 31/01/2027 : le SMIC de référence de la réduction générale, dont la lecture est
//! ambiguë et non saisie. La rédaction de CSS D. 241-7, II applicable aux périodes de 2027
//! (décret n° 2026-1037, art. 1er, II, 1° et art. 3, II) vise le SMIC « applicable au 1er janvier
//! 2026 » ; le décret n° 2026-509 du 12/06/2026, art. 2, applique ces mots « au titre de l'année
//! 2026 » (question « RGDU 2027 : SMIC de référence et dérogation de branche »).
//! Le calcul échoue donc fermé, pour un ETAM au mois comme pour un cadre au forfait jours.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod commun;

use commun::{calcule, fichiers_golden, racine, referentiel_golden};
use paie_moteur::{EntreesBulletin, ErreurCalcul};
use paie_referentiel::{Referentiel, instant_exact};

const INSTANT: &str = "2026-12-20T12:00:00Z";

/// Les entrées du cas de référence `nom`, déplacées en janvier 2027 : période, fait générateur,
/// et cumuls de l'année remis à zéro (premier mois de l'année civile).
fn entrees_janvier_2027(nom: &str) -> (EntreesBulletin, String) {
    let chemin = racine()
        .join("tests/golden/cas")
        .join(format!("{nom}.toml"));
    let texte = std::fs::read_to_string(&chemin).unwrap();
    let mut t: toml::Table = toml::from_str(&texte).unwrap();
    let at_mp = t["cas"]["at_mp_taux"].as_str().unwrap().to_owned();
    let entree = t.get_mut("entree").and_then(|v| v.as_table_mut()).unwrap();
    entree.insert("periode".into(), "2027-01".into());
    entree.insert("date_fait_generateur".into(), "2027-01-31".into());
    let cumuls = entree
        .get_mut("cumuls")
        .and_then(|v| v.as_table_mut())
        .unwrap();
    for (_, v) in cumuls.iter_mut() {
        *v = "0.00".into();
    }
    let entrees: EntreesBulletin = toml::Value::Table(entree.clone()).try_into().unwrap();
    (entrees, at_mp)
}

fn parametres_absents(nom: &str) -> Vec<String> {
    let (entrees, at_mp) = entrees_janvier_2027(nom);
    assert_eq!(entrees.periode.to_string(), "2027-01");
    let connu_a = instant_exact(INSTANT).unwrap();
    match calcule(&referentiel_golden(), &entrees, connu_a, &at_mp) {
        Err(ErreurCalcul::ParametresAbsents { identifiants, .. }) => identifiants,
        Err(e) => panic!("{nom} : erreur inattendue : {e}"),
        Ok(_) => panic!("{nom} : le calcul de janvier 2027 aurait dû échouer (échec fermé)"),
    }
}

#[test]
fn regle_janvier_2027_etam_seul_le_smic_de_reference_rgdu_manque() {
    assert_eq!(
        parametres_absents("11-janvier-2027-echec-ferme"),
        ["rgdu-smic-reference-horaire"]
    );
}

#[test]
fn regle_janvier_2027_cadre_forfait_jours_seul_le_smic_de_reference_rgdu_manque() {
    assert_eq!(
        parametres_absents("01-cadre-forfait-jours-au-dessus-du-plafond"),
        ["rgdu-smic-reference-horaire"]
    );
}

/// Contrôle positif : avec une valeur **fictive** du SMIC de référence 2027, ajoutée en mémoire
/// pour ce test seulement (jamais dans `referentiel/`), la même paie se calcule de bout en bout.
/// Aucun autre paramètre ne manque donc, ni à la résolution ni au calcul.
#[test]
fn regle_janvier_2027_controle_positif_seul_ce_parametre_bloque() {
    const FICTIF: &str = r#"
[[valeur]]
id = "test-fictif-rgdu-smic-reference-horaire-2027"
cle = {}
effet_debut = 2027-01-01
publie_le = 2026-12-20
saisi_le = 2026-12-20T09:00:00Z
saisi_par = "test:controle-positif"
valeur = "12.51"
[valeur.source]
reference = "VALEUR FICTIVE de test : contrôle positif, aucune source"
url = "https://exemple.invalid/"
consulte_le = 2026-12-20
"#;
    let mut fichiers = fichiers_golden();
    let (_, octets) = fichiers
        .iter_mut()
        .find(|(rel, _)| rel == "allegements/rgdu-smic-reference-horaire.toml")
        .unwrap();
    octets.extend_from_slice(FICTIF.as_bytes());
    let referentiel = Referentiel::depuis_fichiers(&fichiers).unwrap();
    let connu_a = instant_exact(INSTANT).unwrap();
    for nom in [
        "11-janvier-2027-echec-ferme",
        "01-cadre-forfait-jours-au-dessus-du-plafond",
    ] {
        let (entrees, at_mp) = entrees_janvier_2027(nom);
        if let Err(e) = calcule(&referentiel, &entrees, connu_a, &at_mp) {
            panic!("{nom} : le calcul devrait aboutir avec la valeur fictive : {e}");
        }
    }
}
