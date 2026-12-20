//! Conteneur PostgreSQL jetable des tests `test-pg`, partagé par les harnais qui l'incluent
//! (`#[path = ".../commun/conteneur.rs"] mod conteneur;`). Ce fichier ne dépend d'aucun autre.
//!
//! Chaque processus de test lance **son** conteneur ([`IMAGE`], figée par empreinte), publié sur
//! `127.0.0.1` seulement, avec le moteur de `LP_TEST_PG_MOTEUR` (`docker` par défaut). Le
//! conteneur porte l'étiquette [`ETIQUETTE`] de l'exécution et il est détruit à la fin du
//! processus, quelle qu'en soit la cause : voir [`armer_ramasseur`]. Le superutilisateur crée
//! les rôles `lp_migrations`, `lp_execution` et `lp_administration` (`NOINHERIT`, mots de passe
//! aléatoires) et retire à `PUBLIC` le droit `TEMPORARY` sur les bases.

#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    missing_docs
)]

use std::process::{ChildStdin, Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use sqlx::postgres::{PgConnectOptions, PgSslMode};
use sqlx::{Connection, Executor, PgConnection};
use uuid::Uuid;

/// Image PostgreSQL, figée par empreinte (index multi-architecture de `postgres:17`).
pub(crate) const IMAGE: &str =
    "postgres:17@sha256:1b1eb5b6a5814539681da4115da7c68dba070af277f94e0a771b05d3b2ff4b3a";
/// Étiquette posée sur le conteneur ; sa valeur est l'identifiant de l'exécution.
pub(crate) const ETIQUETTE: &str = "libre-paie.test-pg";
/// Base de test, créée par l'image au démarrage.
pub(crate) const BASE: &str = "libre_paie";
/// Rôles applicatifs créés dans le conteneur.
pub(crate) const ROLES: [&str; 3] = ["lp_migrations", "lp_execution", "lp_administration"];
/// Délai maximal de démarrage du conteneur.
pub(crate) const DEMARRAGE: Duration = Duration::from_secs(90);

/// Le conteneur de l'exécution : port publié sur `127.0.0.1` et mots de passe aléatoires.
pub(crate) struct Grappe {
    pub(crate) port: u16,
    pub(crate) mdp_su: String,
    pub(crate) mdp_roles: String,
}

/// Identifiant de l'exécution : `LP_TEST_PG_EXECUTION` (donné par `just test-pg`, qui supprime
/// ensuite le conteneur qui porte cette étiquette), ou un aléa.
pub(crate) fn execution() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| {
        let id = std::env::var("LP_TEST_PG_EXECUTION")
            .ok()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| Uuid::new_v4().simple().to_string());
        assert!(
            id.len() <= 32
                && id
                    .bytes()
                    .all(|o| o.is_ascii_lowercase() || o.is_ascii_digit()),
            "LP_TEST_PG_EXECUTION : 32 caractères [a-z0-9] au plus"
        );
        id.chars().take(16).collect()
    })
}

pub(crate) fn moteur() -> String {
    std::env::var("LP_TEST_PG_MOTEUR")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "docker".to_owned())
}

/// Lance une commande du moteur ; renvoie sa sortie standard, ou une erreur lisible.
pub(crate) fn lancer(args: &[&str], env: &[(&str, &str)]) -> Result<String, String> {
    let moteur = moteur();
    let sortie = Command::new(&moteur)
        .args(args)
        .envs(env.iter().copied())
        .output()
        .map_err(|e| {
            format!(
                "moteur de conteneurs requis pour les tests PostgreSQL : `{moteur}` introuvable \
                 ou inutilisable ({e}). Installer docker (ou podman, avec \
                 LP_TEST_PG_MOTEUR=podman) puis relancer `just test-pg`."
            )
        })?;
    if !sortie.status.success() {
        return Err(format!(
            "moteur de conteneurs requis pour les tests PostgreSQL : `{moteur} {}` a échoué : {}",
            args.first().copied().unwrap_or_default(),
            String::from_utf8_lossy(&sortie.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&sortie.stdout).trim().to_owned())
}

pub(crate) fn options_su(g: &Grappe) -> PgConnectOptions {
    PgConnectOptions::new()
        .host("127.0.0.1")
        .port(g.port)
        .username("postgres")
        .password(&g.mdp_su)
        .database(BASE)
        .ssl_mode(PgSslMode::Disable)
}

/// Démarre le conteneur, attend PostgreSQL, puis crée les rôles applicatifs.
pub(crate) fn demarrer() -> Result<Grappe, String> {
    let mdp_su = Uuid::new_v4().simple().to_string();
    let mdp_roles = Uuid::new_v4().simple().to_string();
    let etiquette = format!("{ETIQUETTE}={}", execution());
    let base = format!("POSTGRES_DB={BASE}");
    // Le mot de passe passe par l'environnement du client (`--env NOM` sans valeur), jamais par
    // la ligne de commande.
    let id = lancer(
        &[
            "run",
            "--detach",
            "--rm",
            "--label",
            &etiquette,
            "--env",
            "POSTGRES_PASSWORD",
            "--env",
            &base,
            "--publish",
            "127.0.0.1::5432",
            IMAGE,
        ],
        &[("POSTGRES_PASSWORD", &mdp_su)],
    )?;
    if let Err(e) = armer_ramasseur(&id) {
        let _ = lancer(&["rm", "--force", &id], &[]);
        return Err(e);
    }
    let publie = lancer(&["port", &id, "5432/tcp"], &[])?;
    let port = publie
        .lines()
        .filter_map(|l| l.rsplit_once(':'))
        .find_map(|(_, p)| p.parse::<u16>().ok())
        .ok_or_else(|| format!("port publié illisible : {publie}"))?;
    let g = Grappe {
        port,
        mdp_su,
        mdp_roles,
    };
    // Le client sqlx vit dans son propre fil : chaque test a son environnement d'exécution tokio.
    std::thread::scope(|s| {
        s.spawn(|| {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| e.to_string())?
                .block_on(preparer(&g))
        })
        .join()
        .map_err(|_| "préparation du conteneur interrompue".to_owned())?
    })?;
    Ok(g)
}

/// Arme la destruction du conteneur `id` à la fin du processus de test.
///
/// Un `sh` enfant attend la fin de son entrée standard, puis supprime le conteneur. Seul ce
/// processus tient l'extrémité d'écriture du tube (gardée dans un `static`, jamais libérée, et
/// fermée à l'`exec` des autres commandes) : le noyau la ferme quand le processus se termine,
/// de quelque façon que ce soit, `SIGKILL` compris. L'enfant ignore `SIGINT`, `SIGHUP` et
/// `SIGTERM` (dispositions héritées par `cat` et par la commande de suppression) : un `Ctrl-C`
/// envoyé au groupe de processus ne l'empêche pas de faire le ménage.
pub(crate) fn armer_ramasseur(id: &str) -> Result<(), String> {
    static ENTREE: OnceLock<ChildStdin> = OnceLock::new();
    let mut enfant = Command::new("sh")
        .args([
            "-c",
            "trap '' INT HUP TERM; cat > /dev/null; exec \"$0\" rm --force \"$1\" > /dev/null 2>&1",
            &moteur(),
            id,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("ramasseur du conteneur impossible à lancer : {e}"))?;
    let entree = enfant
        .stdin
        .take()
        .ok_or_else(|| "ramasseur du conteneur sans entrée standard".to_owned())?;
    ENTREE
        .set(entree)
        .map_err(|_| "un seul conteneur par processus de test".to_owned())
}

/// Attend que PostgreSQL accepte les connexions TCP (l'amorçage de l'image n'écoute que sur son
/// socket local), puis prépare la grappe en superutilisateur.
pub(crate) async fn preparer(g: &Grappe) -> Result<(), String> {
    let debut = Instant::now();
    let mut su = loop {
        match PgConnection::connect_with(&options_su(g)).await {
            Ok(c) => break c,
            Err(e) if debut.elapsed() > DEMARRAGE => {
                return Err(format!("PostgreSQL du conteneur injoignable : {e}"));
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(250)).await,
        }
    };
    let mut sql = String::new();
    for role in ROLES {
        sql.push_str(&format!(
            "CREATE ROLE {role} LOGIN NOINHERIT PASSWORD '{}';",
            g.mdp_roles
        ));
    }
    // lp_migrations crée les schémas ; personne ne crée d'objet temporaire.
    sql.push_str(&format!(
        "GRANT CREATE ON DATABASE {BASE} TO lp_migrations;"
    ));
    for base in [BASE, "postgres", "template1"] {
        sql.push_str(&format!("REVOKE TEMPORARY ON DATABASE {base} FROM PUBLIC;"));
    }
    su.execute(sqlx::AssertSqlSafe(sql))
        .await
        .map_err(|e| format!("préparation des rôles : {e}"))?;
    su.close().await.map_err(|e| e.to_string())
}

pub(crate) fn grappe() -> &'static Grappe {
    static G: OnceLock<Result<Grappe, String>> = OnceLock::new();
    match G.get_or_init(demarrer) {
        Ok(g) => g,
        Err(e) => panic!("{e}"),
    }
}

/// Options d'un rôle applicatif, sans chemin de recherche.
pub(crate) fn options_role(role: &str) -> PgConnectOptions {
    assert!(ROLES.contains(&role), "rôle de test inconnu : {role}");
    let g = grappe();
    options_su(g).username(role).password(&g.mdp_roles)
}
