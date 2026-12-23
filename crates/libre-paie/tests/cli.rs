//! Tests de la commande `libre-paie referentiel verifier`.

#![allow(clippy::expect_used)] // fonctions utilitaires de test hors des `#[test]`

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn racine_depot() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Variables de configuration OIDC, retirées de l'environnement des tests.
const VARIABLES_OIDC: [&str; 8] = [
    "OIDC_ISSUER_URL",
    "OIDC_CLIENT_ID",
    "OIDC_CLIENT_SECRET",
    "OIDC_SCOPES",
    "LIBRE_PAIE_URL_PUBLIQUE",
    "LIBRE_PAIE_MFA_ACR",
    "LIBRE_PAIE_MFA_AMR",
    "LIBRE_PAIE_ANNUAIRE_FILE",
];

/// Variables du stockage, retirées elles aussi.
const VARIABLES_STOCKAGE: [&str; 10] = [
    "LIBRE_PAIE_DEPOT",
    "LIBRE_PAIE_DATABASE_URL",
    "LIBRE_PAIE_DATABASE_URL_FILE",
    "LIBRE_PAIE_KEK_FILE",
    "LIBRE_PAIE_CLE_CONTEXTE_FILE",
    "LIBRE_PAIE_MIGRATIONS_DATABASE_URL",
    "LIBRE_PAIE_MIGRATIONS_DATABASE_URL_FILE",
    "LIBRE_PAIE_SCHEMA",
    "LIBRE_PAIE_DB_CONNEXIONS",
    "LIBRE_PAIE_DB_TLS",
];

fn lance_avec(args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_libre-paie"));
    for v in VARIABLES_OIDC.iter().chain(VARIABLES_STOCKAGE.iter()) {
        c.env_remove(v);
    }
    c.args(args)
        .envs(env.iter().copied())
        .output()
        .expect("lancement du binaire")
}

fn lance(args: &[&str]) -> Output {
    lance_avec(args, &[])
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

/// Sans OIDC configuré, le serveur refuse de démarrer hors boucle locale : il s'arrête avant
/// d'écouter, avec un code d'échec et un message explicite. L'ancien drapeau d'exposition sans
/// authentification n'existe plus.
#[test]
fn serveur_refuse_une_adresse_publique_sans_oidc() {
    for adresse in ["0.0.0.0:0", "[::]:0"] {
        let sortie = lance(&["serveur", "--adresse", adresse]);
        assert_eq!(sortie.status.code(), Some(1), "{adresse}");
        let erreur = String::from_utf8_lossy(&sortie.stderr);
        assert!(erreur.contains("refus d'écouter"), "{adresse} : {erreur}");
        assert!(erreur.contains("OIDC_ISSUER_URL"), "{erreur}");
    }
    let sortie = lance(&[
        "serveur",
        "--adresse",
        "0.0.0.0:0",
        "--demonstration-sans-authentification",
    ]);
    assert_eq!(sortie.status.code(), Some(2), "drapeau supprimé");
}

/// Une configuration OIDC partielle est une erreur de démarrage, jamais un mode dégradé.
#[test]
fn serveur_refuse_une_configuration_oidc_partielle() {
    let sortie = lance_avec(
        &["serveur", "--adresse", "0.0.0.0:0"],
        &[("OIDC_ISSUER_URL", "https://idp.example/emetteur")],
    );
    assert_eq!(sortie.status.code(), Some(1));
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(erreur.contains("configuration OIDC partielle"), "{erreur}");
}

/// Une variable du stockage posée sans `LIBRE_PAIE_DEPOT=postgresql` arrête le démarrage : jamais
/// de repli silencieux sur les données de démonstration.
#[test]
fn serveur_refuse_une_configuration_de_stockage_incomplete() {
    let sortie = lance_avec(
        &["serveur", "--adresse", "127.0.0.1:0"],
        &[("LIBRE_PAIE_KEK_FILE", "kek-absente")],
    );
    assert_eq!(sortie.status.code(), Some(1));
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(erreur.contains("LIBRE_PAIE_DEPOT=postgresql"), "{erreur}");
    let sortie = lance_avec(
        &["serveur", "--adresse", "127.0.0.1:0"],
        &[
            ("LIBRE_PAIE_DEPOT", "postgresql"),
            ("LIBRE_PAIE_KEK_FILE", "kek-absente"),
        ],
    );
    assert_eq!(sortie.status.code(), Some(1));
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(erreur.contains("LIBRE_PAIE_DATABASE_URL"), "{erreur}");
}

/// Avec l'OIDC (déploiement), le dépôt en mémoire et ses données de démonstration sont refusés.
#[test]
fn serveur_refuse_la_memoire_avec_oidc() {
    let sortie = lance_avec(
        &["serveur", "--adresse", "127.0.0.1:0"],
        &[
            ("OIDC_ISSUER_URL", "https://idp.example/emetteur"),
            ("OIDC_CLIENT_ID", "client-libre-paie"),
            ("OIDC_SCOPES", "openid email"),
            ("LIBRE_PAIE_URL_PUBLIQUE", "https://paie.example"),
            ("LIBRE_PAIE_MFA_ACR", "mfa"),
        ],
    );
    assert_eq!(sortie.status.code(), Some(1));
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(
        erreur.contains("réservé à la démonstration locale"),
        "{erreur}"
    );
}

/// `stockage amorcer-demo` refuse, avant toute connexion et toute lecture de la KEK (le fichier
/// n'existe pas, l'hôte n'existe pas), une base distante en `verify-full` et l'absence du drapeau
/// de confirmation.
#[test]
fn amorcer_demo_refuse_hors_base_jetable_locale() {
    let distante = [
        ("LIBRE_PAIE_DEPOT", "postgresql"),
        (
            "LIBRE_PAIE_DATABASE_URL",
            "postgres://u:p@base.exemple.invalid/b?sslmode=verify-full",
        ),
        ("LIBRE_PAIE_KEK_FILE", "kek-absente"),
        ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "cle-absente"),
    ];
    let sortie = lance_avec(
        &["stockage", "amorcer-demo", "--je-confirme-base-jetable"],
        &distante,
    );
    assert_eq!(sortie.status.code(), Some(1));
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(
        erreur.contains("boucle locale") && !erreur.contains("KEK"),
        "{erreur}"
    );
    let locale = [
        ("LIBRE_PAIE_DEPOT", "postgresql"),
        (
            "LIBRE_PAIE_DATABASE_URL",
            "postgres://u:p@127.0.0.1:9/b?sslmode=disable",
        ),
        ("LIBRE_PAIE_DB_TLS", "desactive_boucle_locale"),
        ("LIBRE_PAIE_KEK_FILE", "kek-absente"),
        ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "cle-absente"),
    ];
    let sortie = lance_avec(&["stockage", "amorcer-demo"], &locale);
    assert_eq!(sortie.status.code(), Some(1));
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(erreur.contains("--je-confirme-base-jetable"), "{erreur}");
    // Contrôle positif des gardes : avec le drapeau et la boucle locale, on va plus loin (et l'on
    // échoue ensuite sur la KEK absente, jamais sur une garde).
    let referentiel = racine_depot().join("referentiel");
    let sortie = lance_avec(
        &[
            "stockage",
            "amorcer-demo",
            "--je-confirme-base-jetable",
            "--referentiel",
            referentiel.to_str().expect("chemin UTF-8"),
        ],
        &locale,
    );
    assert_eq!(sortie.status.code(), Some(1));
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(erreur.contains("KEK"), "{erreur}");
}

/// `stockage migrer` exige la clé de contexte (ADR-0024) et la lit avant toute connexion (l'hôte
/// n'existe pas) : sans elle, ou illisible, refus. Contrôle positif : la variable posée, l'échec
/// vient ensuite du fichier absent, jamais de la connexion.
#[test]
fn migrer_exige_la_cle_de_contexte() {
    let url = (
        "LIBRE_PAIE_MIGRATIONS_DATABASE_URL",
        "postgres://u:p@base.exemple.invalid/b?sslmode=verify-full",
    );
    let sortie = lance_avec(&["stockage", "migrer"], &[url]);
    assert_eq!(sortie.status.code(), Some(1));
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(erreur.contains("LIBRE_PAIE_CLE_CONTEXTE_FILE"), "{erreur}");
    let sortie = lance_avec(
        &["stockage", "migrer"],
        &[url, ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "cle-absente")],
    );
    assert_eq!(sortie.status.code(), Some(1));
    let erreur = String::from_utf8_lossy(&sortie.stderr);
    assert!(
        erreur.contains("fichier de clé de contexte illisible") && !erreur.contains("connexion"),
        "{erreur}"
    );
}
