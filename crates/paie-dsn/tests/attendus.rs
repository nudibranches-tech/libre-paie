//! Recoupement avec DSN-Val (SC-001, SC-002) : pour chaque fixture de
//! `fixtures/dsn/synthetique/attendus.toml` (codes relevés sur DSN-Val 2027.1.0.6 le
//! 2026-12-18), le validateur natif lève chaque contrôle attendu qu'il implémente, et liste les
//! autres comme non évalués. La fixture valide ne lève aucune anomalie.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::path::Path;

use paie_dsn::{Norme, valider};
use serde::Deserialize;

#[derive(Deserialize)]
struct Attendus {
    fichier: Vec<Fichier>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct Fichier {
    nom: String,
    valide: bool,
    anomalies: Vec<String>,
    #[serde(default)]
    mutation: Option<String>,
    #[serde(default)]
    nota: Option<String>,
}

#[test]
fn dsn_validation_recoupement_dsn_val() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dsn/synthetique");
    let a: Attendus =
        toml::from_str(&std::fs::read_to_string(dir.join("attendus.toml")).unwrap()).unwrap();
    let norme = Norme::p27v01().unwrap();
    let mut ecarts = Vec::new();
    for f in a.fichier {
        let r = valider(&norme, &std::fs::read(dir.join(&f.nom)).unwrap());
        let leves: BTreeSet<&str> = r.controles_leves();
        if f.valide {
            assert!(r.anomalies.is_empty(), "{} : {:?}", f.nom, r.anomalies);
            continue;
        }
        assert!(
            !r.sans_anomalie_bloquante(),
            "{} : aucune anomalie bloquante",
            f.nom
        );
        for code in &f.anomalies {
            let non_evalue = r.non_evalues.iter().any(|(id, _)| id == code);
            if !leves.contains(code.as_str()) {
                if non_evalue {
                    ecarts.push(format!("{} : {code} non évalué (déclaré)", f.nom));
                } else {
                    panic!("{} : {code} attendu, ni levé ni déclaré non évalué", f.nom);
                }
            }
        }
    }
    // Écarts connus et déclarés (voir CONFORMITE.md) : contrôles non automatisables.
    for e in &ecarts {
        assert!(
            e.contains("S21.G00.40.001/SIG-14") || e.contains("S21.G00.78.003/SIG-17"),
            "écart non déclaré : {e}"
        );
    }
}
