//! Rejeu des bulletins de référence de `tests/golden/cas/` : chaque cas a été calculé à la main,
//! indépendamment du moteur ; le calcul détaillé et ses sources sont en commentaires dans le cas.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use std::collections::BTreeSet;

use commun::{Cas, calcule, lire_cas, noms_des_cas, referentiel_golden};
use paie_moteur::{ErreurCalcul, Nombre};
use paie_types::Montant;
use serde_json::Value;

fn montant(v: &Value) -> Option<Montant> {
    v.as_str().and_then(|s| s.parse().ok())
}

fn montant_toml(v: &toml::Value, ou: &str) -> Montant {
    v.as_str()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("{ou} : montant attendu illisible {v:?}"))
}

/// Compare le bulletin au résultat attendu ; rend la liste de tous les écarts.
fn ecarts(cas: &Cas) -> Vec<String> {
    let referentiel = referentiel_golden();
    let mut ecarts = Vec::new();
    let resultat = calcule(&referentiel, &cas.entrees, cas.connu_a, &cas.at_mp);
    if let Some(erreur) = cas.attendu.get("erreur") {
        assert_eq!(erreur.as_str(), Some("parametres_absents"), "{}", cas.nom);
        let attendus: Vec<String> = cas.attendu["parametres_absents"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect();
        match resultat {
            Err(ErreurCalcul::ParametresAbsents { identifiants, .. }) => {
                if identifiants != attendus {
                    ecarts.push(format!(
                        "paramètres absents : attendu {attendus:?}, obtenu {identifiants:?}"
                    ));
                }
            }
            Err(e) => ecarts.push(format!("erreur inattendue : {e}")),
            Ok(_) => ecarts.push("le calcul aurait dû échouer (échec fermé)".to_owned()),
        }
        return ecarts;
    }
    let bulletin = match resultat {
        Ok(b) => b,
        Err(e) => return vec![format!("calcul en échec : {e}")],
    };
    let json = serde_json::to_value(&bulletin).unwrap();
    for (cle, attendu) in &cas.attendu {
        match cle.as_str() {
            "lignes" | "cumuls" => {}
            "emissible" => {
                if json["emissible"].as_bool() != attendu.as_bool() {
                    ecarts.push(format!("emissible : attendu {attendu}"));
                }
            }
            "coefficient_rgdu" => {
                let a: Nombre =
                    serde_json::from_value(Value::String(attendu.as_str().unwrap().to_owned()))
                        .unwrap();
                if bulletin.rgdu.coefficient != a {
                    ecarts.push(format!(
                        "coefficient RGDU : attendu {a}, obtenu {}",
                        bulletin.rgdu.coefficient
                    ));
                }
            }
            "pas" => {
                let a = montant_toml(attendu, "pas");
                if bulletin.pas.montant != a {
                    ecarts.push(format!(
                        "pas : attendu {a}, obtenu {}",
                        bulletin.pas.montant
                    ));
                }
            }
            _ => {
                let a = montant_toml(attendu, cle);
                let o = montant(&json[cle.as_str()]);
                if o != Some(a) {
                    ecarts.push(format!("{cle} : attendu {a}, obtenu {o:?}"));
                }
            }
        }
    }
    if let Some(lignes) = cas.attendu.get("lignes").and_then(|v| v.as_table()) {
        let obtenues: BTreeSet<&str> = bulletin
            .lignes
            .iter()
            .map(|l| l.rubrique.as_str())
            .collect();
        let attendues: BTreeSet<&str> = lignes.keys().map(String::as_str).collect();
        for r in obtenues.difference(&attendues) {
            ecarts.push(format!("ligne inattendue : {r}"));
        }
        for (rubrique, champs) in lignes {
            let Some(ligne) = bulletin.lignes.iter().find(|l| &l.rubrique == rubrique) else {
                ecarts.push(format!("ligne absente : {rubrique}"));
                continue;
            };
            let champs = champs.as_table().unwrap();
            for (nom, obtenu) in [
                ("gain", ligne.gain),
                ("retenue_salariale", ligne.retenue_salariale),
                ("part_patronale", ligne.part_patronale),
            ] {
                let obtenu = obtenu.unwrap_or(Montant::ZERO);
                let attendu = champs
                    .get(nom)
                    .map_or(Montant::ZERO, |v| montant_toml(v, rubrique));
                if obtenu != attendu {
                    ecarts.push(format!(
                        "{rubrique}.{nom} : attendu {attendu}, obtenu {obtenu}"
                    ));
                }
            }
        }
    }
    if let Some(cumuls) = cas.attendu.get("cumuls").and_then(|v| v.as_table()) {
        for (cle, attendu) in cumuls {
            let a = montant_toml(attendu, cle);
            let o = montant(&json["cumuls"][cle.as_str()]);
            if o != Some(a) {
                ecarts.push(format!("cumuls.{cle} : attendu {a}, obtenu {o:?}"));
            }
        }
    }
    ecarts
}

fn rejoue(nom: &str) {
    let cas = lire_cas(nom);
    let e = ecarts(&cas);
    assert!(
        e.is_empty(),
        "{nom} : {} écart(s)\n  {}",
        e.len(),
        e.join("\n  ")
    );
}

/// Tous les fichiers de `tests/golden/cas/` ont un test `regle_*` ci-dessous.
#[test]
fn chaque_cas_a_son_test() {
    let source = include_str!("golden.rs");
    for nom in noms_des_cas() {
        assert!(
            source.contains(&format!("\"{nom}\"")),
            "{nom} n'a pas de test regle_* dans golden.rs"
        );
    }
}

#[test]
fn regle_golden_cadre_forfait_jours_au_dessus_du_plafond() {
    rejoue("01-cadre-forfait-jours-au-dessus-du-plafond");
}

#[test]
fn regle_golden_etam_35h_au_smic() {
    rejoue("02-etam-35h-au-smic");
}

#[test]
fn regle_golden_entree_en_cours_de_mois() {
    rejoue("03-entree-en-cours-de-mois");
}

#[test]
fn regle_golden_temps_partiel() {
    rejoue("04-temps-partiel");
}

#[test]
fn regle_golden_arret_maladie_maintien_syntec() {
    rejoue("05-arret-maladie-maintien-syntec");
}

#[test]
fn regle_golden_heures_supplementaires() {
    rejoue("06-heures-supplementaires");
}

#[test]
fn regle_golden_conges_dixieme() {
    rejoue("07-conges-dixieme");
}

#[test]
fn regle_golden_conges_maintien() {
    rejoue("08-conges-maintien");
}

#[test]
fn regle_golden_sortie_solde_conges() {
    rejoue("09-sortie-solde-conges");
}

#[test]
fn regle_golden_cadre_au_dessus_de_4_plafonds() {
    rejoue("10-cadre-au-dessus-de-4-plafonds");
}

#[test]
fn regle_golden_janvier_2027_echec_ferme() {
    rejoue("11-janvier-2027-echec-ferme");
}
