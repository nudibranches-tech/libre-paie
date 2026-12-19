//! Test différentiel : la crate et l'oracle `scripts/verifie-referentiel.py` rendent les mêmes
//! verdicts et les mêmes statuts, sur le vrai `referentiel/` et sur les fixtures des tests Python.
//!
//! Exige `python3` (déjà requis par `just taux-en-dur`) : son absence fait échouer le test.
#![allow(clippy::expect_used, clippy::panic)] // fonctions utilitaires de test hors des `#[test]`

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use paie_referentiel::{ErreurChargement, Referentiel};

fn racine_depot() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn python(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .current_dir(racine_depot())
        .args(["-I", "-B"])
        .args(args)
        .output()
        .expect("python3 est requis pour le test différentiel")
}

fn statuts_rust(r: &Referentiel) -> BTreeMap<String, String> {
    r.statuts()
        .into_iter()
        .map(|(id, s)| (id, s.nom().to_owned()))
        .collect()
}

#[test]
fn le_referentiel_du_depot_a_les_memes_statuts_que_l_oracle_python() {
    let sortie = python(&["scripts/verifie-referentiel.py", "referentiel", "--statuts"]);
    assert!(
        sortie.status.success(),
        "{}",
        String::from_utf8_lossy(&sortie.stderr)
    );
    let attendu: BTreeMap<String, String> = String::from_utf8_lossy(&sortie.stdout)
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(id, s)| (id.to_owned(), s.to_owned()))
        .collect();
    let r = Referentiel::charge(&racine_depot().join("referentiel")).expect("référentiel conforme");
    let reel = statuts_rust(&r);
    assert!(!reel.is_empty());
    assert_eq!(reel, attendu);
}

#[test]
fn les_fixtures_des_tests_python_ont_les_memes_verdicts_et_statuts() {
    let sortie = python(&["scripts/exporte-corpus-referentiel.py"]);
    assert!(
        sortie.status.success(),
        "{}",
        String::from_utf8_lossy(&sortie.stderr)
    );
    let corpus: serde_json::Value = serde_json::from_slice(&sortie.stdout).expect("JSON du corpus");
    let cas = corpus.as_array().expect("tableau");
    assert!(cas.len() > 50, "corpus trop petit : {}", cas.len());
    let mut divergences = Vec::new();
    for c in cas {
        let nom = c["nom"].as_str().expect("nom");
        let fichiers: Vec<(String, Vec<u8>)> = c["fichiers"]
            .as_object()
            .expect("fichiers")
            .iter()
            .map(|(rel, t)| {
                (
                    rel.clone(),
                    t.as_str().expect("contenu").as_bytes().to_vec(),
                )
            })
            .collect();
        let python_ko = c["nb_erreurs"].as_u64().expect("nb_erreurs") > 0;
        match Referentiel::depuis_fichiers(&fichiers) {
            Err(ErreurChargement::Invalide { erreurs }) => {
                // Seul le verdict est comparé : le nombre de messages peut différer (un id dupliqué
                // est aussi un chevauchement en Rust, pas en Python).
                if !python_ko {
                    divergences.push(format!("{nom} : Rust refuse ({erreurs:?}), Python accepte"));
                }
            }
            Err(e) => divergences.push(format!("{nom} : erreur inattendue {e}")),
            Ok(r) => {
                if python_ko {
                    divergences.push(format!("{nom} : Rust accepte, Python refuse"));
                    continue;
                }
                let attendu: BTreeMap<String, String> = c["statuts"]
                    .as_object()
                    .expect("statuts")
                    .iter()
                    .map(|(k, v)| (k.clone(), v.as_str().expect("statut").to_owned()))
                    .collect();
                if statuts_rust(&r) != attendu {
                    divergences.push(format!("{nom} : statuts différents"));
                }
            }
        }
    }
    assert!(
        divergences.is_empty(),
        "{} divergence(s) :\n{}",
        divergences.len(),
        divergences.join("\n")
    );
}
