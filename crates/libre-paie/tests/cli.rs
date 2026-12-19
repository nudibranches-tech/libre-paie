//! Tests de la commande `libre-paie referentiel verifier`.

#![allow(clippy::expect_used)] // fonctions utilitaires de test hors des `#[test]`

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn racine_depot() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn lance(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_libre-paie"))
        .args(args)
        .output()
        .expect("lancement du binaire")
}

#[test]
fn verifier_le_referentiel_du_depot_reussit() {
    let chemin = racine_depot().join("referentiel");
    let sortie = lance(&[
        "referentiel",
        "verifier",
        chemin.to_str().expect("chemin utf-8"),
    ]);
    assert!(
        sortie.status.success(),
        "{}",
        String::from_utf8_lossy(&sortie.stderr)
    );
    assert!(String::from_utf8_lossy(&sortie.stdout).starts_with("Référentiel conforme : "));
}

#[test]
fn verifier_un_referentiel_invalide_echoue() {
    let dossier = tempfile::tempdir().expect("dossier temporaire");
    std::fs::create_dir_all(dossier.path().join("divers")).expect("création");
    std::fs::write(
        dossier.path().join("divers/x.toml"),
        "identifiant = \"y\"\n",
    )
    .expect("écriture");
    let sortie = lance(&[
        "referentiel",
        "verifier",
        dossier.path().to_str().expect("utf-8"),
    ]);
    assert_eq!(sortie.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&sortie.stderr).contains("ERREUR"));
}

#[test]
fn verifier_un_dossier_absent_echoue() {
    let sortie = lance(&["referentiel", "verifier", "/chemin/qui/n/existe/pas"]);
    assert_eq!(sortie.status.code(), Some(1));
}

#[test]
fn argument_inconnu_est_un_usage_invalide() {
    assert_eq!(
        lance(&["referentiel", "verifier", "--bidon"]).status.code(),
        Some(2)
    );
    assert_eq!(lance(&["bidon"]).status.code(), Some(2));
}

fn resoudre_pmss(connu: &str) -> Output {
    let racine = racine_depot().join("referentiel");
    lance(&[
        "referentiel",
        "resoudre",
        "pmss",
        "--effet",
        "2027-01-15",
        "--connu",
        connu,
        "--racine",
        racine.to_str().expect("chemin utf-8"),
    ])
}

#[test]
fn resoudre_pmss_2027_a_un_instant_exact() {
    let sortie = resoudre_pmss("2026-12-18T22:00:00Z");
    assert!(
        sortie.status.success(),
        "{}",
        String::from_utf8_lossy(&sortie.stderr)
    );
    let texte = String::from_utf8_lossy(&sortie.stdout);
    let champs: Vec<&str> = texte.trim_end().split('\t').collect();
    assert_eq!(
        champs.get(..4),
        Some(["pmss-0002", "national", "validee", "4075"].as_slice())
    );
    assert!(
        champs
            .get(4)
            .is_some_and(|s| s.contains("Arrêté du 18 novembre 2026"))
    );
}

#[test]
fn resoudre_refuse_une_date_seule() {
    assert_eq!(resoudre_pmss("2026-12-18").status.code(), Some(2));
    assert_eq!(resoudre_pmss("2026-12-18T22:00:00").status.code(), Some(2));
}

#[test]
fn resoudre_echoue_ferme_avant_la_saisie() {
    assert_eq!(resoudre_pmss("2026-12-18T20:00:00Z").status.code(), Some(1));
}

/// Sans authentification (OIDC à venir), le serveur refuse de démarrer hors boucle locale : il s'arrête
/// avant d'écouter, avec un code d'échec et un message explicite.
#[test]
fn serveur_refuse_une_adresse_publique_sans_mode_demonstration() {
    for adresse in ["0.0.0.0:0", "[::]:0"] {
        let sortie = lance(&["serveur", "--adresse", adresse]);
        assert_eq!(sortie.status.code(), Some(1), "{adresse}");
        let erreur = String::from_utf8_lossy(&sortie.stderr);
        assert!(erreur.contains("refus d'écouter"), "{adresse} : {erreur}");
        assert!(
            erreur.contains("--demonstration-sans-authentification"),
            "{erreur}"
        );
    }
}
