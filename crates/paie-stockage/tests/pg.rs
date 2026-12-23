//! Tests `tenant_*` et `sec_*` contre un vrai PostgreSQL, éphémère.
//!
//! Chaque exécution lance **son** conteneur PostgreSQL (image figée par empreinte,
//! `conteneur::IMAGE`), publié sur `127.0.0.1` seulement, avec le moteur de conteneurs de `LP_TEST_PG_MOTEUR`
//! (`docker` par défaut ; `podman` convient). Aucune base distante n'est utilisée. Le conteneur
//! est créé par le harnais et détruit à la fin du processus de test, quelle qu'en soit la cause
//! (réussite, échec, `SIGINT`, `SIGKILL`) : voir `conteneur::armer_ramasseur` (`commun/conteneur.rs`). La crate `testcontainers`
//! n'est pas utilisée : elle dépend d'`async-trait`, refusé par `deny.toml` (ADR-0015).
//!
//! Dans ce conteneur jetable, le superutilisateur crée les rôles `lp_migrations`, `lp_execution`
//! et `lp_administration` (`NOINHERIT`, mots de passe aléatoires de l'exécution) et retire à
//! `PUBLIC` le droit `TEMPORARY` sur les bases, comme le demande un déploiement conforme. Il ne
//! fait rien qu'un administrateur de PostgreSQL géré, non superutilisateur, ne puisse faire
//! (ADR-0016) : l'exécution des fonctions de grand objet reste accordée à `PUBLIC`. Les
//! assertions passent par les **rôles réels** ; le superutilisateur ne sert qu'à préparer :
//! amorcer les données, altérer une ligne hors application, poser une attaque sur un rôle.
//!
//! Chaque test crée son schéma `lp_t_<exécution>_<n>` (migrations appliquées par
//! `lp_migrations`) et le supprime à la fin, même en cas d'échec. Les tests tournent l'un après
//! l'autre : la liste blanche des rôles parcourt tous les schémas de la base, et certains tests
//! modifient un rôle le temps d'une attaque.
//!
//! Ces tests ne sont compilés qu'avec la fonction `test-pg` : `just test-pg` les lance, puis
//! vérifie qu'aucun conteneur ne reste. Sans moteur de conteneurs, ils **échouent** : jamais
//! ignorés. `just ci` ne les saute que sans moteur, avec un message explicite.

// Fichier de test : les fonctions d'aide échouent bruyamment, comme les tests.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    missing_docs
)]

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use paie_referentiel::{Cle, Contenu, Portee, Referentiel, Statut, rationnel};
use paie_stockage::{
    Administration, Avis, CleContexte, ContexteDossier, DUREE_JETON_SECONDES, DonneeSensible,
    ErreurStockage, Kek, NatureDocument, NomSchema, NouveauSalarie, NouvelleAnnulation,
    NouvelleSurcharge, NouvelleValidation, ParametresDossier, ParametresEtablissement,
    PorteeSurcharge, SalarieId, Source, Stockage, UtilisateurId, ValeurSurcharge,
    appliquer_migrations, installer_cle_contexte, verifier_role_administration,
    verifier_role_execution,
};
use paie_types::{CabinetId, DossierId, EtablissementId};
use sqlx::postgres::{PgArguments, PgConnectOptions, PgPoolOptions, PgQueryResult};
use sqlx::query::{Query, QueryScalar};
use sqlx::{Connection, Executor, PgConnection, PgPool, Postgres, Transaction};
use time::macros::{date, datetime};
use uuid::Uuid;

#[path = "commun/conteneur.rs"]
mod conteneur;

use conteneur::{execution, grappe, options_role, options_su};

/// Une seule exécution de test à la fois dans ce processus (voir l'en-tête).
static SERIE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Base {
    schema: NomSchema,
    /// Propriétaire des tables (`lp_migrations`), soumis à la RLS forcée.
    su: PgPool,
    /// Superutilisateur du conteneur, sur le schéma du test : prépare, n'affirme rien.
    admin: PgPool,
    exec: PgPool,
    serie: Option<tokio::sync::MutexGuard<'static, ()>>,
}

impl Base {
    fn options(&self, role: &str) -> PgConnectOptions {
        options_role(role).options([("search_path", self.schema.search_path())])
    }

    async fn connexion(&self, role: &str) -> PgConnection {
        PgConnection::connect_with(&self.options(role))
            .await
            .unwrap()
    }

    /// Connexion superutilisateur, sur le schéma du test.
    async fn connexion_admin(&self) -> PgConnection {
        PgConnection::connect_with(
            &options_su(grappe()).options([("search_path", self.schema.search_path())]),
        )
        .await
        .unwrap()
    }

    /// Transaction du superutilisateur : voit et écrit tout, déclencheurs compris. La RLS reste
    /// forcée sur toutes les tables : rien n'est désactivé pour préparer un test.
    async fn proprio(&self) -> Transaction<'static, Postgres> {
        self.admin.begin().await.unwrap()
    }

    async fn fin_proprio(&self, tx: Transaction<'static, Postgres>) {
        tx.commit().await.unwrap();
    }
}

/// Exécution d'une requête de préparation par le superutilisateur du conteneur.
trait ParProprio {
    type Sortie;
    async fn par_proprio(self, base: &Base) -> Result<Self::Sortie, sqlx::Error>;
}

impl<'q> ParProprio for Query<'q, Postgres, PgArguments> {
    type Sortie = PgQueryResult;
    async fn par_proprio(self, base: &Base) -> Result<PgQueryResult, sqlx::Error> {
        let mut tx = base.proprio().await;
        let r = self.execute(&mut *tx).await?;
        base.fin_proprio(tx).await;
        Ok(r)
    }
}

impl<'q, T> ParProprio for QueryScalar<'q, Postgres, T, PgArguments>
where
    T: Send + Unpin + for<'r> sqlx::Decode<'r, Postgres> + sqlx::Type<Postgres>,
    (T,): for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow>,
{
    type Sortie = T;
    async fn par_proprio(self, base: &Base) -> Result<T, sqlx::Error> {
        let mut tx = base.proprio().await;
        let r = self.fetch_one(&mut *tx).await?;
        base.fin_proprio(tx).await;
        Ok(r)
    }
}

/// Destruction du schéma du test, même après un échec. Elle ne bloque pas le fil du test : ses
/// transactions encore ouvertes doivent pouvoir se terminer (sqlx les annule en tâche de fond),
/// sinon `DROP SCHEMA` attendrait leurs verrous. Le verrou de série n'est rendu qu'une fois le
/// schéma détruit : le test suivant ne voit jamais le schéma du précédent.
impl Drop for Base {
    fn drop(&mut self) {
        let (cible, journal) = (self.schema.nom().to_owned(), self.schema.journal());
        let serie = self.serie.take();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(async {
                let mut c = PgConnection::connect_with(&options_su(grappe()))
                    .await
                    .unwrap();
                c.execute(sqlx::AssertSqlSafe(format!(
                    "DROP SCHEMA IF EXISTS \"{cible}\" CASCADE; DROP SCHEMA IF EXISTS \"{journal}\" CASCADE"
                )))
                .await
                .unwrap();
                c.close().await.unwrap();
            });
            drop(serie);
        });
    }
}

async fn nouvelle_base() -> Base {
    let serie = SERIE.lock().await;
    static N: AtomicU32 = AtomicU32::new(0);
    let schema = NomSchema::new(&format!(
        "lp_t_{}_{}",
        execution(),
        N.fetch_add(1, Ordering::SeqCst)
    ))
    .unwrap();
    let mut migr = PgConnection::connect_with(&options_role("lp_migrations"))
        .await
        .unwrap();
    let appliquees = appliquer_migrations(&mut migr, &schema).await.unwrap();
    assert_eq!(appliquees, vec![1, 2, 3, 4, 5]);
    // Rejouer est sans effet.
    assert!(
        appliquer_migrations(&mut migr, &schema)
            .await
            .unwrap()
            .is_empty()
    );
    installer_cle_contexte(&mut migr, &schema, &cle_contexte())
        .await
        .unwrap();
    migr.close().await.unwrap();
    let sp = schema.search_path();
    // Une attente de verrou trop longue est un échec, jamais un blocage silencieux.
    let su = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(options_role("lp_migrations").options([
            ("search_path", sp.clone()),
            ("lock_timeout", "30s".to_owned()),
        ]))
        .await
        .unwrap();
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(options_su(grappe()).options([
            ("search_path", sp.clone()),
            ("lock_timeout", "30s".to_owned()),
        ]))
        .await
        .unwrap();
    let exec = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(options_role("lp_execution").options([("search_path", sp)]))
        .await
        .unwrap();
    Base {
        schema,
        su,
        admin,
        exec,
        serie: Some(serie),
    }
}

/// Données de test synthétiques : deux dossiers, deux cabinets dont un seul mandaté.
struct Monde {
    base: Base,
    stockage: Stockage,
    referentiel: Referentiel,
    a: DossierId,
    b: DossierId,
    u_a: UtilisateurId,
    u_b: UtilisateurId,
    u_cab_mandate: UtilisateurId,
    u_cab_sans_mandat: UtilisateurId,
    u_salarie_a: UtilisateurId,
    etab_a: EtablissementId,
    etab_b: EtablissementId,
    salarie_a: SalarieId,
    salarie_b: SalarieId,
}

fn kek() -> Kek {
    Kek::depuis_octets(&[0x42; 32])
}

/// Clé de contexte installée par `nouvelle_base` (ADR-0024).
fn cle_contexte() -> CleContexte {
    CleContexte::depuis_octets(&[0x24; 32])
}

/// Expiration d'un jeton posé maintenant, comme la crate.
fn expiration() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp() + DUREE_JETON_SECONDES
}

/// Pid du processus serveur de la connexion.
async fn pid(c: &mut PgConnection) -> i32 {
    sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(c)
        .await
        .unwrap()
}

/// Pose `jeton` dans `lp.contexte` : pour la transaction (`local`) ou pour la session.
async fn poser(c: &mut PgConnection, jeton: &str, local: bool) {
    sqlx::query("SELECT set_config('lp.contexte', $1, $2)")
        .bind(jeton)
        .bind(local)
        .execute(c)
        .await
        .unwrap();
}

/// Pose le jeton signé de (`qui`, `dossier`) sur la connexion `c`, comme le fait la crate.
async fn poser_jeton(
    c: &mut PgConnection,
    qui: UtilisateurId,
    dossier: Option<DossierId>,
    local: bool,
) {
    let p = pid(&mut *c).await;
    let jeton = cle_contexte().jeton(qui, dossier, p, expiration());
    poser(c, &jeton, local).await;
}

fn salarie(etab: EtablissementId, matricule: &str) -> NouveauSalarie {
    // Valeurs fictives : NIR et IBAN de format plausible, inventés.
    NouveauSalarie {
        etablissement: etab,
        matricule: matricule.into(),
        nom: DonneeSensible::new("FICTIF"),
        prenoms: DonneeSensible::new("Camille"),
        nir: DonneeSensible::new("299999999999999"),
        iban: Some(DonneeSensible::new("FR7600000000000000000000000")),
    }
}

async fn inserer_uuid(su: &Base, sql: &'static str, binds: &[Uuid]) -> Uuid {
    let mut q = sqlx::query_scalar::<_, Uuid>(sql);
    for b in binds {
        q = q.bind(*b);
    }
    q.par_proprio(su).await.unwrap()
}

fn dossier(u: Uuid) -> DossierId {
    DossierId::depuis_octets(*u.as_bytes())
}

fn utilisateur(u: Uuid) -> UtilisateurId {
    UtilisateurId::depuis_octets(*u.as_bytes())
}

async fn monde() -> Monde {
    let base = nouvelle_base().await;
    let su = &base;
    let c1 = inserer_uuid(
        su,
        "INSERT INTO cabinet (denomination) VALUES ('Cabinet mandaté') RETURNING id",
        &[],
    )
    .await;
    let c2 = inserer_uuid(
        su,
        "INSERT INTO cabinet (denomination) VALUES ('Cabinet sans mandat') RETURNING id",
        &[],
    )
    .await;
    // Cabinet créateur des deux dossiers : le cabinet mandaté (ADR-0018, unicité du SIREN par
    // cabinet). Le mandat seul ouvre l'accès ; le cabinet créateur ne donne aucun droit.
    let a = inserer_uuid(su, "INSERT INTO dossier (siren, raison_sociale, cabinet_createur) VALUES ('100000001', 'Alpha FICTIF', $1) RETURNING id", &[c1]).await;
    let b = inserer_uuid(su, "INSERT INTO dossier (siren, raison_sociale, cabinet_createur) VALUES ('200000002', 'Beta FICTIF', $1) RETURNING id", &[c1]).await;
    let mut users = Vec::new();
    for sujet in ["u-a", "u-b", "u-c1", "u-c2", "u-sal"] {
        users.push(
            sqlx::query_scalar::<_, Uuid>(
                "INSERT INTO utilisateur (sujet_oidc) VALUES ($1) RETURNING id",
            )
            .bind(sujet)
            .par_proprio(su)
            .await
            .unwrap(),
        );
    }
    let (ua, ub, uc1, uc2, us) = (users[0], users[1], users[2], users[3], users[4]);
    for (u, d, role) in [
        (ua, a, "employeur_admin"),
        (ub, b, "employeur_admin"),
        (us, a, "salarie"),
    ] {
        sqlx::query(
            "INSERT INTO appartenance (utilisateur_id, dossier_id, role) VALUES ($1, $2, $3)",
        )
        .bind(u)
        .bind(d)
        .bind(role)
        .par_proprio(su)
        .await
        .unwrap();
    }
    for (u, c) in [(uc1, c1), (uc2, c2)] {
        sqlx::query("INSERT INTO appartenance (utilisateur_id, cabinet_id, role) VALUES ($1, $2, 'cabinet_gestionnaire')")
            .bind(u)
            .bind(c)
            .par_proprio(su)
            .await
            .unwrap();
    }
    sqlx::query("INSERT INTO mandat (cabinet_id, dossier_id) VALUES ($1, $2)")
        .bind(c1)
        .bind(a)
        .par_proprio(su)
        .await
        .unwrap();

    let stockage = Stockage::connecter(
        options_role("lp_execution"),
        &base.schema,
        kek(),
        cle_contexte(),
        2,
    )
    .await
    .unwrap();
    let referentiel = referentiel();
    let mut ids = Vec::new();
    for (u, d, siret) in [(ua, a, "10000000100011"), (ub, b, "20000000200012")] {
        let mut tx = stockage
            .ouvrir(ContexteDossier {
                utilisateur: utilisateur(u),
                dossier: dossier(d),
            })
            .await
            .unwrap();
        tx.creer_cle().await.unwrap();
        let etab = tx.ajouter_etablissement(siret).await.unwrap();
        let sal = tx.ajouter_salarie(&salarie(etab, "M001")).await.unwrap();
        tx.inscrire("bulletin", b"{\"net\":\"100\"}").await.unwrap();
        tx.ajouter_surcharge(
            &referentiel,
            &surcharge("s-1", PorteeSurcharge::Tenant, "0.0100"),
        )
        .await
        .unwrap();
        tx.valider().await.unwrap();
        ids.push((etab, sal));
    }
    Monde {
        base,
        stockage,
        referentiel,
        a: dossier(a),
        b: dossier(b),
        u_a: utilisateur(ua),
        u_b: utilisateur(ub),
        u_cab_mandate: utilisateur(uc1),
        u_cab_sans_mandat: utilisateur(uc2),
        u_salarie_a: utilisateur(us),
        etab_a: ids[0].0,
        etab_b: ids[1].0,
        salarie_a: ids[0].1,
        salarie_b: ids[1].1,
    }
}

const PARAMETRE: &str = "exemple-taux-surcharge";

/// Référentiel de test : un paramètre surchargeable par tenant et établissement, un autre non.
fn referentiel() -> Referentiel {
    let surchargeable = format!(
        r#"identifiant = "{PARAMETRE}"
libelle = "EXEMPLE FICTIF de taux surchargeable"
type = "decimal"
unite = "taux"
portee = "national"
surchargeable_par = ["tenant", "etablissement"]
dimensions = ["risque"]

[[valeur]]
id = "{PARAMETRE}-0001"
cle = {{ risque = "EXEMPLE" }}
effet_debut = 2020-01-01
publie_le = 2019-12-01
saisi_le = 2019-12-01T00:00:00Z
saisi_par = "agent:test"
valeur = "0.5"
[valeur.source]
reference = "EXEMPLE FICTIF"
url = "https://exemple.invalid/"
consulte_le = 2026-01-01
"#
    );
    let fige = r#"identifiant = "exemple-non-surchargeable"
libelle = "EXEMPLE FICTIF non surchargeable"
type = "decimal"
unite = "taux"
portee = "national"
surchargeable_par = []
dimensions = ["risque"]

[[valeur]]
id = "exemple-non-surchargeable-0001"
cle = { risque = "EXEMPLE" }
effet_debut = 2020-01-01
publie_le = 2019-12-01
saisi_le = 2019-12-01T00:00:00Z
saisi_par = "agent:test"
valeur = "0.5"
[valeur.source]
reference = "EXEMPLE FICTIF"
url = "https://exemple.invalid/"
consulte_le = 2026-01-01
"#;
    Referentiel::depuis_fichiers(&[
        (
            format!("divers/{PARAMETRE}.toml"),
            surchargeable.into_bytes(),
        ),
        (
            "divers/exemple-non-surchargeable.toml".to_owned(),
            fige.as_bytes().to_vec(),
        ),
    ])
    .unwrap()
}

fn surcharge(id: &str, portee: PorteeSurcharge, valeur: &str) -> NouvelleSurcharge {
    NouvelleSurcharge {
        id: id.into(),
        identifiant: PARAMETRE.into(),
        portee,
        cle: Cle::nouvelle([("risque", "EXEMPLE")]),
        effet_debut: date!(2026 - 01 - 01),
        effet_fin: None,
        publie_le: date!(2025 - 12 - 15),
        saisi_par: "agent:test".into(),
        valeur: ValeurSurcharge::Simple(valeur.into()),
        source: source(),
    }
}

fn source() -> Source {
    Source {
        reference: "EXEMPLE FICTIF".into(),
        url: "https://exemple.invalid/".into(),
        consulte_le: date!(2026 - 01 - 01),
    }
}

fn u(x: impl std::fmt::Display) -> Uuid {
    Uuid::parse_str(&x.to_string()).unwrap()
}

/// Transaction brute en `lp_execution`, contexte posé comme le fait la crate.
async fn tx_ctx(
    pool: &PgPool,
    utilisateur: UtilisateurId,
    dossier: DossierId,
) -> Transaction<'static, Postgres> {
    let mut tx = pool.begin().await.unwrap();
    poser_jeton(&mut tx, utilisateur, Some(dossier), true).await;
    tx
}

/// Insertion brute d'un salarié ($1 dossier, $2 établissement), chiffrés factices.
const INSERER_SALARIE: &str = "INSERT INTO salarie
    (dossier_id, id, etablissement_id, matricule, nom_chiffre, prenoms_chiffre, nir_chiffre)
    VALUES ($1, gen_random_uuid(), $2, 'X', '\\x00', '\\x00', '\\x00')";

const TABLES_DOSSIER: &[&str] = &[
    "etablissement",
    "salarie",
    "cle_dossier",
    "parametre_surcharge",
    "registre",
    "dossier_parametres",
    "etablissement_parametres",
    "document_chiffre",
];

/// Nombre de lignes visibles du dossier `d`, toutes tables métier confondues.
async fn visibles(c: &mut PgConnection, d: DossierId) -> i64 {
    let mut n: i64 = sqlx::query_scalar("SELECT count(*) FROM dossier WHERE id = $1")
        .bind(u(d))
        .fetch_one(&mut *c)
        .await
        .unwrap();
    for t in TABLES_DOSSIER {
        let k: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM {t} WHERE dossier_id = $1"
        )))
        .bind(u(d))
        .fetch_one(&mut *c)
        .await
        .unwrap();
        n += k;
    }
    n
}

/// Nombre total de lignes visibles dans les tables métier, sans filtre.
async fn toutes_visibles(c: &mut PgConnection) -> i64 {
    let mut n = 0;
    for t in TABLES_DOSSIER.iter().chain(&[
        "dossier",
        "cabinet",
        "utilisateur",
        "appartenance",
        "mandat",
    ]) {
        let k: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {t}")))
            .fetch_one(&mut *c)
            .await
            .unwrap();
        n += k;
    }
    n
}

fn code(e: &sqlx::Error) -> String {
    e.as_database_error()
        .and_then(|d| d.code())
        .map(|c| c.into_owned())
        .unwrap_or_default()
}

fn code_stockage(e: &ErreurStockage) -> String {
    match e {
        ErreurStockage::Base { source } => code(source),
        autre => panic!("erreur de base attendue : {autre:?}"),
    }
}

#[tokio::test]
async fn tenant_dossier_a_ne_lit_pas_b() {
    let m = monde().await;
    // Contrôle positif : chaque dossier voit ses propres lignes (6 : dossier + 5 tables).
    let mut tx = tx_ctx(&m.base.exec, m.u_b, m.b).await;
    assert_eq!(visibles(&mut tx, m.b).await, 6);
    tx.rollback().await.unwrap();

    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    assert_eq!(visibles(&mut tx, m.a).await, 6);
    // Refus : depuis A, rien de B, même en le demandant explicitement.
    assert_eq!(visibles(&mut tx, m.b).await, 0);
    tx.rollback().await.unwrap();

    // L'utilisateur de A qui pose B dans son contexte ne voit rien non plus.
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.b).await;
    assert_eq!(visibles(&mut tx, m.b).await, 0);
    assert_eq!(visibles(&mut tx, m.a).await, 0);
    tx.rollback().await.unwrap();

    // Par l'API : contexte refusé, et lecture d'un salarié de B depuis A vide.
    let refus = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.b,
        })
        .await
        .unwrap_err();
    assert!(matches!(refus, ErreurStockage::ContexteRefuse));
    let mut t = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .unwrap();
    assert!(t.lire_salarie(m.salarie_b).await.unwrap().is_none());
    assert!(t.lire_salarie(m.salarie_a).await.unwrap().is_some());
}

#[tokio::test]
async fn tenant_dossier_a_n_ecrit_pas_b() {
    let m = monde().await;
    // Insertion d'une ligne étiquetée B depuis A : refusée par WITH CHECK.
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let e = sqlx::query(INSERER_SALARIE)
        .bind(u(m.b))
        .bind(u(m.etab_b))
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");
    tx.rollback().await.unwrap();

    // Mise à jour d'une ligne de B depuis A : aucune ligne touchée.
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let r = sqlx::query("UPDATE salarie SET matricule = 'PIRATE' WHERE dossier_id = $1")
        .bind(u(m.b))
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(r.rows_affected(), 0);
    // Référence croisée : un salarié de A rattaché à un établissement de B est refusé
    // (clé étrangère composite).
    let e = sqlx::query(INSERER_SALARIE)
        .bind(u(m.a))
        .bind(u(m.etab_b))
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "23503", "{e}");
    tx.rollback().await.unwrap();

    // Contrôles positifs : B modifie sa ligne ; A référence son propre établissement.
    let mut tx = tx_ctx(&m.base.exec, m.u_b, m.b).await;
    let r = sqlx::query("UPDATE salarie SET matricule = 'M002' WHERE dossier_id = $1")
        .bind(u(m.b))
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(r.rows_affected(), 1);
    tx.rollback().await.unwrap();
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    sqlx::query(INSERER_SALARIE)
        .bind(u(m.a))
        .bind(u(m.etab_a))
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn tenant_cabinet_sans_mandat_ne_voit_rien() {
    let m = monde().await;
    // Contrôle positif : le cabinet mandaté voit le dossier A et son mandat.
    let mut tx = tx_ctx(&m.base.exec, m.u_cab_mandate, m.a).await;
    assert_eq!(visibles(&mut tx, m.a).await, 6);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM mandat")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(n, 1);
    tx.rollback().await.unwrap();
    assert!(
        m.stockage
            .ouvrir(ContexteDossier {
                utilisateur: m.u_cab_mandate,
                dossier: m.a
            })
            .await
            .is_ok()
    );

    // Refus : le cabinet mandaté sur A ne voit pas B, dossier sur lequel il n'a pas de mandat.
    let mut tx = tx_ctx(&m.base.exec, m.u_cab_mandate, m.b).await;
    assert_eq!(visibles(&mut tx, m.b).await, 0);
    assert_eq!(visibles(&mut tx, m.a).await, 0);
    tx.rollback().await.unwrap();
    let e = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_cab_mandate,
            dossier: m.b,
        })
        .await
        .unwrap_err();
    assert!(matches!(e, ErreurStockage::ContexteRefuse));

    // Refus : le cabinet sans mandat ne voit ni A, ni B, ni aucun mandat.
    for d in [m.a, m.b] {
        let mut tx = tx_ctx(&m.base.exec, m.u_cab_sans_mandat, d).await;
        assert_eq!(visibles(&mut tx, m.a).await, 0);
        assert_eq!(visibles(&mut tx, m.b).await, 0);
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM mandat")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(n, 0);
        tx.rollback().await.unwrap();
        let e = m
            .stockage
            .ouvrir(ContexteDossier {
                utilisateur: m.u_cab_sans_mandat,
                dossier: d,
            })
            .await
            .unwrap_err();
        assert!(matches!(e, ErreurStockage::ContexteRefuse));
    }
}

#[tokio::test]
async fn tenant_salarie_n_a_pas_acces_au_dossier() {
    let m = monde().await;
    // Contrôle positif : l'employeur voit son dossier.
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    assert_eq!(visibles(&mut tx, m.a).await, 6);
    tx.rollback().await.unwrap();
    // Le rôle `salarie` ne donne pas accès au dossier entier (échec fermé).
    let mut tx = tx_ctx(&m.base.exec, m.u_salarie_a, m.a).await;
    assert_eq!(visibles(&mut tx, m.a).await, 0);
    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn tenant_sans_contexte_rien() {
    let m = monde().await;
    let mut c = m.base.connexion("lp_execution").await;
    // Refus : aucune ligne visible, aucune insertion possible.
    assert_eq!(toutes_visibles(&mut c).await, 0);
    let e = sqlx::query(INSERER_SALARIE)
        .bind(u(m.a))
        .bind(u(m.etab_a))
        .execute(&mut c)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");
    // Contexte d'utilisateur seul (jeton signé sans dossier) : aucune ligne de dossier.
    let mut tx = c.begin().await.unwrap();
    poser_jeton(&mut tx, m.u_a, None, true).await;
    assert_eq!(visibles(&mut tx, m.a).await, 0);
    tx.rollback().await.unwrap();
    // Jeton mal formé : erreur, pas de repli.
    for mal_forme in ["pas-un-jeton", "v1:x:y:1:2:zz", "v2::::::"] {
        let mut tx = c.begin().await.unwrap();
        poser(&mut tx, mal_forme, true).await;
        let e = sqlx::query("SELECT count(*) FROM salarie")
            .fetch_one(&mut *tx)
            .await
            .unwrap_err();
        assert_eq!(code(&e), "LPC01", "{mal_forme} : {e}");
        tx.rollback().await.unwrap();
    }
    // Contrôle positif : la même connexion, avec un contexte valide, voit A.
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    assert_eq!(visibles(&mut tx, m.a).await, 6);
    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn sec_pool_contexte() {
    let m = monde().await;
    let stockage = Stockage::connecter(
        options_role("lp_execution"),
        &m.base.schema,
        kek(),
        cle_contexte(),
        1,
    )
    .await
    .unwrap();
    let mut t = stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .unwrap();
    assert!(t.lire_dossier().await.unwrap().is_some());
    t.valider().await.unwrap();

    // Contexte posé AU NIVEAU DE LA SESSION (sans LOCAL, hors transaction) sur la seule
    // connexion d'un pool configuré comme celui de Stockage::connecter.
    let pool = Stockage::options_pool(1)
        .connect_with(m.base.options("lp_execution"))
        .await
        .unwrap();
    const PID: &str = "SELECT pg_backend_pid()";
    const WORK_MEM: &str = "SELECT current_setting('work_mem')";
    let (pid, work_mem): (i32, String) = {
        let mut c = pool.acquire().await.unwrap();
        let pid: i32 = sqlx::query_scalar(PID).fetch_one(&mut *c).await.unwrap();
        let w: String = sqlx::query_scalar(WORK_MEM)
            .fetch_one(&mut *c)
            .await
            .unwrap();
        // Autre paramètre de session, hors `lp.*` : remis à zéro sans jeter la connexion.
        c.execute("SET work_mem = '77MB'").await.unwrap();
        (pid, w)
    };
    {
        let mut c = pool.acquire().await.unwrap();
        assert_eq!(
            sqlx::query_scalar::<_, i32>(PID)
                .fetch_one(&mut *c)
                .await
                .unwrap(),
            pid,
            "connexion remise à zéro, pas remplacée"
        );
        assert_eq!(
            sqlx::query_scalar::<_, String>(WORK_MEM)
                .fetch_one(&mut *c)
                .await
                .unwrap(),
            work_mem
        );
        poser_jeton(&mut c, m.u_a, Some(m.a), false).await;
        // Contrôle positif : sur cette connexion, le contexte de session ouvre bien A.
        assert_eq!(visibles(&mut c, m.a).await, 6);
    }
    // Réemprunt : le contexte a disparu, rien n'est visible.
    let mut c = pool.acquire().await.unwrap();
    let reste: Option<String> =
        sqlx::query_scalar("SELECT nullif(current_setting('lp.contexte', true), '')")
            .fetch_one(&mut *c)
            .await
            .unwrap();
    assert_eq!(reste, None);
    assert_eq!(toutes_visibles(&mut c).await, 0);
    drop(c);

    // Contrôle positif : un pool sans cette remise à zéro laisse fuir le contexte.
    let nu = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(m.base.options("lp_execution"))
        .await
        .unwrap();
    {
        let mut c = nu.acquire().await.unwrap();
        poser_jeton(&mut c, m.u_a, Some(m.a), false).await;
    }
    let mut c = nu.acquire().await.unwrap();
    assert_eq!(visibles(&mut c, m.a).await, 6);
}

#[tokio::test]
async fn sec_mandat_revoque() {
    let m = monde().await;
    let mut t = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_cab_mandate,
            dossier: m.a,
        })
        .await
        .unwrap();
    // Contrôle positif : accès avant révocation.
    assert!(t.lire_salarie(m.salarie_a).await.unwrap().is_some());
    // Révocation committée par l'employeur, pendant que la transaction est ouverte. Elle passe par
    // le propriétaire, dans le contexte de l'employeur de A (politique `mandat_parties`), sans
    // DDL : un `ALTER TABLE` attendrait les verrous de la transaction ouverte.
    let mut tx = m.base.su.begin().await.unwrap();
    poser_jeton(&mut tx, m.u_a, Some(m.a), true).await;
    let r = sqlx::query("UPDATE mandat SET revoque_le = now()")
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(r.rows_affected(), 1);
    tx.commit().await.unwrap();
    // Effet immédiat, même dans la transaction déjà ouverte (READ COMMITTED).
    assert!(t.lire_salarie(m.salarie_a).await.unwrap().is_none());
    assert!(t.lire_dossier().await.unwrap().is_none());
    t.annuler().await.unwrap();
    let e = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_cab_mandate,
            dossier: m.a,
        })
        .await
        .unwrap_err();
    assert!(matches!(e, ErreurStockage::ContexteRefuse));
}

#[tokio::test]
async fn sec_role_execution() {
    let m = monde().await;
    // lp_execution : conforme à sa liste blanche, sans aucun écart.
    let mut c = m.base.connexion("lp_execution").await;
    verifier_role_execution(&mut c, &m.base.schema)
        .await
        .unwrap();
    let (proprietaire, bypass, super_): (bool, bool, bool) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                        WHERE n.nspname = current_schema() AND c.relowner = (SELECT oid FROM pg_roles WHERE rolname = current_user)),
                r.rolbypassrls, r.rolsuper
         FROM pg_roles r WHERE r.rolname = current_user",
    )
    .fetch_one(&mut c)
    .await
    .unwrap();
    assert!(!proprietaire && !bypass && !super_);
    // Les tables appartiennent à lp_migrations.
    let autres: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
         WHERE n.nspname = current_schema() AND c.relkind = 'r' AND pg_get_userbyid(c.relowner) <> 'lp_migrations'",
    )
    .fetch_one(&mut c)
    .await
    .unwrap();
    assert_eq!(autres, 0);

    // Contrôle positif : la même vérification refuse le propriétaire.
    let mut c = m.base.connexion("lp_migrations").await;
    match verifier_role_execution(&mut c, &m.base.schema).await {
        Err(ErreurStockage::RoleNonConforme { constats }) => {
            assert!(
                constats.iter().any(|k| k.contains("propriétaire")),
                "{constats:?}"
            );
        }
        autre => panic!("refus attendu : {autre:?}"),
    }
}

/// Vérifie `role` sur le schéma du test.
async fn verifier(m: &Monde, role: &str) -> Result<(), ErreurStockage> {
    let mut c = m.base.connexion(role).await;
    if role == "lp_execution" {
        verifier_role_execution(&mut c, &m.base.schema).await
    } else {
        verifier_role_administration(&mut c, &m.base.schema).await
    }
}

/// Pose `attaque` en superutilisateur, vérifie que la vérification de `role` relève `attendu`,
/// puis applique `retour` et vérifie que tout est de nouveau conforme.
async fn attaque_detectee(m: &Monde, role: &str, attaque: &str, retour: &str, attendu: &str) {
    let mut admin = m.base.connexion_admin().await;
    let (attaque, retour) = (attaque.replace("{r}", role), retour.replace("{r}", role));
    admin
        .execute(sqlx::AssertSqlSafe(attaque.clone()))
        .await
        .unwrap();
    let resultat = verifier(m, role).await;
    admin
        .execute(sqlx::AssertSqlSafe(retour.clone()))
        .await
        .unwrap();
    match resultat {
        Err(ErreurStockage::RoleNonConforme { constats }) => {
            assert!(
                constats.iter().any(|k| k.contains(attendu)),
                "{role} {attaque} : {constats:?}"
            );
        }
        autre => panic!("{role} {attaque} : refus attendu, obtenu {autre:?}"),
    }
    verifier(m, role)
        .await
        .unwrap_or_else(|e| panic!("{role} {retour} : {e}"));
}

#[tokio::test]
async fn sec_role_attaques_reelles() {
    // Attaques qu'un superutilisateur seul peut poser : toutes relevées par la liste blanche, pour
    // chacun des deux rôles. Les droits que des plateformes accordent souvent d'office (CREATE ou
    // TEMPORARY sur la base, CREATE sur public, INHERIT, défauts d'un autre rôle) ne sont pas
    // tolérés davantage.
    let m = monde().await;
    let base = "libre_paie";
    let s = m.base.schema.nom().to_owned();
    let attaques: Vec<(String, String, String)> = vec![
        (
            "GRANT SET ON PARAMETER session_replication_role TO {r}".into(),
            "REVOKE SET ON PARAMETER session_replication_role FROM {r}".into(),
            "privilège sur le paramètre session_replication_role (SET)".into(),
        ),
        (
            "GRANT ALTER SYSTEM ON PARAMETER work_mem TO {r}".into(),
            "REVOKE ALTER SYSTEM ON PARAMETER work_mem FROM {r}".into(),
            "privilège sur le paramètre work_mem (ALTER SYSTEM)".into(),
        ),
        (
            "GRANT pg_read_server_files TO {r}".into(),
            "REVOKE pg_read_server_files FROM {r}".into(),
            "membre du rôle pg_read_server_files".into(),
        ),
        (
            "GRANT lp_migrations TO {r}".into(),
            "REVOKE lp_migrations FROM {r}".into(),
            "membre du rôle lp_migrations".into(),
        ),
        (
            "CREATE ROLE intrus; GRANT {r} TO intrus".into(),
            "DROP ROLE intrus".into(),
            "rôle accordé à intrus".into(),
        ),
        (
            "ALTER ROLE {r} BYPASSRLS".into(),
            "ALTER ROLE {r} NOBYPASSRLS".into(),
            "attribut de rôle BYPASSRLS".into(),
        ),
        (
            "ALTER ROLE {r} CREATEDB".into(),
            "ALTER ROLE {r} NOCREATEDB".into(),
            "attribut de rôle CREATEDB".into(),
        ),
        (
            "ALTER ROLE {r} CREATEROLE".into(),
            "ALTER ROLE {r} NOCREATEROLE".into(),
            "attribut de rôle CREATEROLE".into(),
        ),
        (
            "ALTER ROLE {r} INHERIT".into(),
            "ALTER ROLE {r} NOINHERIT".into(),
            "attribut de rôle INHERIT".into(),
        ),
        (
            format!("GRANT CREATE ON DATABASE {base} TO {{r}}"),
            format!("REVOKE CREATE ON DATABASE {base} FROM {{r}}"),
            format!("droit sur la base {base} (CREATE)"),
        ),
        (
            "GRANT TEMPORARY ON DATABASE postgres TO {r}".into(),
            "REVOKE TEMPORARY ON DATABASE postgres FROM {r}".into(),
            "droit sur la base postgres (TEMPORARY)".into(),
        ),
        (
            "GRANT CREATE ON SCHEMA public TO {r}".into(),
            "REVOKE CREATE ON SCHEMA public FROM {r}".into(),
            "droit CREATE sur le schéma public".into(),
        ),
        (
            format!("GRANT CREATE ON SCHEMA \"{s}\" TO {{r}}"),
            format!("REVOKE CREATE ON SCHEMA \"{s}\" FROM {{r}}"),
            format!("droit CREATE sur le schéma {s}"),
        ),
        (
            "ALTER DEFAULT PRIVILEGES FOR ROLE postgres IN SCHEMA public GRANT TRUNCATE ON TABLES TO {r}"
                .into(),
            "ALTER DEFAULT PRIVILEGES FOR ROLE postgres IN SCHEMA public REVOKE TRUNCATE ON TABLES FROM {r}"
                .into(),
            "privilège par défaut postgres / public / r (TRUNCATE)".into(),
        ),
        (
            "GRANT CREATE ON TABLESPACE pg_default TO {r}".into(),
            "REVOKE CREATE ON TABLESPACE pg_default FROM {r}".into(),
            "droit CREATE sur le tablespace pg_default".into(),
        ),
    ];
    for role in ["lp_execution", "lp_administration"] {
        // Contrôle positif : conforme avant toute attaque.
        verifier(&m, role).await.unwrap();
        for (attaque, retour, attendu) in &attaques {
            attaque_detectee(&m, role, attaque, retour, attendu).await;
        }
    }
    // L'attaque elle-même échoue sans le privilège : `session_replication_role = replica`
    // couperait les déclencheurs d'ajout seul.
    let mut c = m.base.connexion("lp_execution").await;
    let mut tx = c.begin().await.unwrap();
    let e = tx
        .execute("SET LOCAL session_replication_role = replica")
        .await
        .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");
    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn sec_migrations_refusent_un_schema_usurpe() {
    let m = monde().await;
    let mut admin = m.base.connexion_admin().await;
    // Un rôle qui a pu créer un schéma (CREATE sur la base) le prépare avant la migration, pour
    // la cible comme pour le journal.
    admin
        .execute("GRANT CREATE ON DATABASE libre_paie TO lp_execution")
        .await
        .unwrap();
    let base = format!("lp_u_{}", execution());
    let mut exec = m.base.connexion("lp_execution").await;
    for (n, squat) in [
        (0, format!("{base}_0")),
        (1, format!("{base}_1_migrations")),
    ] {
        exec.execute(sqlx::AssertSqlSafe(format!("CREATE SCHEMA \"{squat}\"")))
            .await
            .unwrap();
        let cible = NomSchema::new(&format!("{base}_{n}")).unwrap();
        let mut migr = PgConnection::connect_with(&options_role("lp_migrations"))
            .await
            .unwrap();
        match appliquer_migrations(&mut migr, &cible).await {
            Err(ErreurStockage::SchemaUsurpe {
                schema,
                proprietaire,
                ..
            }) => {
                assert_eq!(
                    (schema.as_str(), proprietaire.as_str()),
                    (squat.as_str(), "lp_execution")
                );
            }
            autre => panic!("{squat} : refus attendu, obtenu {autre:?}"),
        }
        // Rien n'a été créé dans le schéma usurpé.
        let objets: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname = $1",
        )
        .bind(&squat)
        .fetch_one(&mut migr)
        .await
        .unwrap();
        assert_eq!(objets, 0, "{squat}");
        admin
            .execute(sqlx::AssertSqlSafe(format!(
                "DROP SCHEMA IF EXISTS \"{base}_{n}\" CASCADE; \
                 DROP SCHEMA IF EXISTS \"{base}_{n}_migrations\" CASCADE"
            )))
            .await
            .unwrap();
    }
    admin
        .execute("REVOKE CREATE ON DATABASE libre_paie FROM lp_execution")
        .await
        .unwrap();
    // Contrôle positif : le même nom, libre, est migré normalement par lp_migrations.
    let libre = NomSchema::new(&format!("{base}_0")).unwrap();
    let mut migr = PgConnection::connect_with(&options_role("lp_migrations"))
        .await
        .unwrap();
    assert_eq!(
        appliquer_migrations(&mut migr, &libre).await.unwrap(),
        vec![1, 2, 3, 4, 5]
    );
    admin
        .execute(sqlx::AssertSqlSafe(format!(
            "DROP SCHEMA \"{base}_0\" CASCADE; DROP SCHEMA \"{base}_0_migrations\" CASCADE"
        )))
        .await
        .unwrap();
}

#[tokio::test]
async fn sec_pool_objets_temporaires() {
    let m = monde().await;
    let mut admin = m.base.connexion_admin().await;
    // Une base qui accorderait TEMPORARY quand même.
    admin
        .execute("GRANT TEMPORARY ON DATABASE libre_paie TO lp_execution")
        .await
        .unwrap();
    let creer = "CREATE TEMPORARY TABLE residu (x int)";
    let present = "SELECT count(*) FROM pg_catalog.pg_class WHERE relname = 'residu' AND relpersistence = 't'";
    let pool = Stockage::options_pool(1)
        .connect_with(m.base.options("lp_execution"))
        .await
        .unwrap();
    {
        let mut c = pool.acquire().await.unwrap();
        c.execute(creer).await.unwrap();
        let n: i64 = sqlx::query_scalar(present)
            .fetch_one(&mut *c)
            .await
            .unwrap();
        assert_eq!(n, 1);
    }
    // Réemprunt : l'objet temporaire a disparu.
    let mut c = pool.acquire().await.unwrap();
    let n: i64 = sqlx::query_scalar(present)
        .fetch_one(&mut *c)
        .await
        .unwrap();
    assert_eq!(n, 0);
    drop(c);
    // Contrôle positif : un pool sans cette remise à zéro le garde.
    let nu = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(m.base.options("lp_execution"))
        .await
        .unwrap();
    {
        let mut c = nu.acquire().await.unwrap();
        c.execute(creer).await.unwrap();
    }
    let mut c = nu.acquire().await.unwrap();
    let n: i64 = sqlx::query_scalar(present)
        .fetch_one(&mut *c)
        .await
        .unwrap();
    assert_eq!(n, 1);
    drop(c);
    nu.close().await;
    pool.close().await;
    admin
        .execute("REVOKE TEMPORARY ON DATABASE libre_paie FROM lp_execution")
        .await
        .unwrap();
    verifier(&m, "lp_execution").await.unwrap();
}

/// Ce qu'un emprunt laisse dans la session : un curseur `WITH HOLD` ouvert dans le contexte de A
/// (puis validé), un abonnement `LISTEN` et un verrou consultatif de session.
async fn laisser_residus(pool: &PgPool, m: &Monde) {
    let mut c = pool.acquire().await.unwrap();
    c.execute("BEGIN").await.unwrap();
    poser_jeton(&mut c, m.u_a, Some(m.a), true).await;
    c.execute("DECLARE fuite CURSOR WITH HOLD FOR SELECT dossier_id FROM salarie")
        .await
        .unwrap();
    c.execute("COMMIT").await.unwrap();
    c.execute("LISTEN canal_residuel").await.unwrap();
    c.execute("SELECT pg_advisory_lock(4242)").await.unwrap();
}

/// Résidus trouvés au réemprunt : (lignes de A relues par le curseur, abonnements, verrous
/// consultatifs). Le contexte de tenant, lui, est vide dans tous les cas.
async fn residus(pool: &PgPool, m: &Monde) -> (Option<usize>, i64, i64) {
    let mut c = pool.acquire().await.unwrap();
    assert_eq!(
        toutes_visibles(&mut c).await,
        0,
        "aucun contexte au réemprunt"
    );
    let lignes = match sqlx::query_scalar::<_, Uuid>("FETCH ALL FROM fuite")
        .fetch_all(&mut *c)
        .await
    {
        Ok(v) => {
            assert!(v.iter().all(|d| *d == u(m.a)), "{v:?}");
            Some(v.len())
        }
        Err(e) => {
            assert_eq!(code(&e), "34000", "curseur inexistant attendu : {e}");
            None
        }
    };
    let abonnements: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_listening_channels()")
        .fetch_one(&mut *c)
        .await
        .unwrap();
    let verrous: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND pid = pg_backend_pid()",
    )
    .fetch_one(&mut *c)
    .await
    .unwrap();
    (lignes, abonnements, verrous)
}

#[tokio::test]
async fn tenant_pool_curseur_with_hold() {
    let m = monde().await;
    // Pool configuré comme celui de Stockage::connecter : rien ne survit d'un emprunt à l'autre.
    let pool = Stockage::options_pool(1)
        .connect_with(m.base.options("lp_execution"))
        .await
        .unwrap();
    laisser_residus(&pool, &m).await;
    assert_eq!(residus(&pool, &m).await, (None, 0, 0));
    pool.close().await;
    // Contrôle positif : un pool sans cette remise à zéro rend, sans aucun contexte, les lignes
    // de A lues par le curseur, et garde abonnement et verrou.
    let nu = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(m.base.options("lp_execution"))
        .await
        .unwrap();
    laisser_residus(&nu, &m).await;
    let (lignes, abonnements, verrous) = residus(&nu, &m).await;
    assert!(lignes.is_some_and(|n| n >= 1), "{lignes:?}");
    assert_eq!((abonnements, verrous), (1, 1));
    nu.close().await;
}

/// Emprunte une connexion, passe par `SET ROLE` au rôle `sonde`, puis la rend au pool. Renvoie
/// le rôle courant au réemprunt.
async fn role_au_reemprunt(pool: &PgPool, sonde: &str) -> String {
    {
        let mut c = pool.acquire().await.unwrap();
        c.execute(sqlx::AssertSqlSafe(format!("SET ROLE {sonde}")))
            .await
            .unwrap();
    }
    let mut c = pool.acquire().await.unwrap();
    sqlx::query_scalar("SELECT current_user::text")
        .fetch_one(&mut *c)
        .await
        .unwrap()
}

#[tokio::test]
async fn sec_pool_role_residuel() {
    let m = monde().await;
    let sonde = format!("lp_sonde_{}", execution());
    let mut admin = m.base.connexion_admin().await;
    // Une base où `lp_execution` serait membre d'un autre rôle (la liste blanche le refuse, mais
    // seulement au démarrage).
    admin
        .execute(sqlx::AssertSqlSafe(format!(
            "CREATE ROLE {sonde} NOLOGIN; GRANT {sonde} TO lp_execution"
        )))
        .await
        .unwrap();
    let pool = Stockage::options_pool(1)
        .connect_with(m.base.options("lp_execution"))
        .await
        .unwrap();
    let apres = role_au_reemprunt(&pool, &sonde).await;
    pool.close().await;
    // Contrôle positif : un pool sans cette remise à zéro garde le rôle.
    let nu = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(m.base.options("lp_execution"))
        .await
        .unwrap();
    let nu_apres = role_au_reemprunt(&nu, &sonde).await;
    nu.close().await;
    admin
        .execute(sqlx::AssertSqlSafe(format!(
            "REVOKE {sonde} FROM lp_execution; DROP ROLE {sonde}"
        )))
        .await
        .unwrap();
    assert_eq!(apres, "lp_execution");
    assert_eq!(nu_apres, sonde);
}

/// Sur un emprunt, ouvre en SQL brut une transaction sous le contexte de A, modifie la raison
/// sociale de A sans valider, et rend la connexion. Un autre emprunteur ouvre ensuite une
/// transaction sur le dossier B et la valide. Renvoie le nombre de lignes portant la marque.
async fn ecriture_de_a_validee_par_b(pool: &PgPool, m: &Monde, marque: &str) -> i64 {
    {
        let mut c = pool.acquire().await.unwrap();
        c.execute("BEGIN").await.unwrap();
        poser_jeton(&mut c, m.u_a, Some(m.a), true).await;
        let r = sqlx::query("UPDATE dossier SET raison_sociale = $1")
            .bind(marque)
            .execute(&mut *c)
            .await
            .unwrap();
        assert_eq!(r.rows_affected(), 1);
    }
    let tx = tx_ctx(pool, m.u_b, m.b).await;
    tx.commit().await.unwrap();
    let mut admin = m.base.connexion_admin().await;
    sqlx::query_scalar("SELECT count(*) FROM dossier WHERE raison_sociale = $1")
        .bind(marque)
        .fetch_one(&mut admin)
        .await
        .unwrap()
}

#[tokio::test]
async fn sec_pool_transaction_ouverte() {
    let m = monde().await;
    let pool = Stockage::options_pool(1)
        .connect_with(m.base.options("lp_execution"))
        .await
        .unwrap();
    let valide = ecriture_de_a_validee_par_b(&pool, &m, "RESIDU-A FICTIF").await;
    pool.close().await;
    // Contrôle positif : sans cette remise à zéro, l'emprunteur de B valide l'écriture de A.
    let nu = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(m.base.options("lp_execution"))
        .await
        .unwrap();
    let nu_valide = ecriture_de_a_validee_par_b(&nu, &m, "RESIDU-A NU FICTIF").await;
    nu.close().await;
    assert_eq!(valide, 0);
    assert_eq!(nu_valide, 1);
}

#[tokio::test]
async fn sec_rls_toutes_tables() {
    let m = monde().await;
    let mut c = m.base.connexion("lp_execution").await;
    let non_forcees: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
         WHERE n.nspname = current_schema() AND c.relkind IN ('r', 'p')
           AND NOT (c.relrowsecurity AND c.relforcerowsecurity)",
    )
    .fetch_one(&mut c)
    .await
    .unwrap();
    assert_eq!(non_forcees, 0);
    verifier_role_execution(&mut c, &m.base.schema)
        .await
        .unwrap();
    // Contrôle positif : une table oubliée (RLS non forcée) est détectée.
    let mut migr = m.base.connexion("lp_migrations").await;
    migr.execute("ALTER TABLE registre NO FORCE ROW LEVEL SECURITY")
        .await
        .unwrap();
    match verifier_role_execution(&mut c, &m.base.schema).await {
        Err(ErreurStockage::RoleNonConforme { constats }) => {
            assert_eq!(
                constats,
                vec![format!("RLS non forcée sur {}.registre", m.base.schema)]
            );
        }
        autre => panic!("refus attendu : {autre:?}"),
    }
    // Une nouvelle table sans RLS aussi.
    migr.execute("CREATE TABLE oubliee (dossier_id uuid)")
        .await
        .unwrap();
    assert!(
        verifier_role_execution(&mut c, &m.base.schema)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn sec_execution_ne_contourne_pas_rls() {
    let m = monde().await;
    // lp_execution sans contexte : rien.
    let mut c = m.base.connexion("lp_execution").await;
    assert_eq!(toutes_visibles(&mut c).await, 0);
    // Le propriétaire lui-même est soumis à la RLS (FORCE) : rien sans contexte.
    let mut migr = m.base.connexion("lp_migrations").await;
    assert_eq!(toutes_visibles(&mut migr).await, 0);
    // Contrôle positif : le propriétaire voit tout dès que FORCE est retiré.
    let mut tx = migr.begin().await.unwrap();
    tx.execute("ALTER TABLE salarie NO FORCE ROW LEVEL SECURITY")
        .await
        .unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM salarie")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(n, 2);
    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn sec_registre_refuse_modification() {
    let m = monde().await;
    let mut t = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .unwrap();
    // Contrôle positif : l'ajout et la lecture fonctionnent.
    let e2 = t.inscrire("dsn", b"contenu 2").await.unwrap();
    assert_eq!(e2.sequence, 2);
    assert_eq!(
        t.lire_entree(2).await.unwrap().unwrap().1.as_slice(),
        b"contenu 2"
    );
    t.valider().await.unwrap();

    // lp_execution, dans le bon contexte : ni UPDATE, ni DELETE, ni TRUNCATE (droits).
    for sql in [
        "UPDATE registre SET nature = 'x'",
        "DELETE FROM registre",
        "TRUNCATE registre",
    ] {
        let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
        let e = sqlx::query(sql).execute(&mut *tx).await.unwrap_err();
        assert_eq!(code(&e), "42501", "{sql} : {e}");
        tx.rollback().await.unwrap();
    }
    // Même un superutilisateur (qui ignore RLS et droits) est arrêté par le déclencheur.
    for sql in [
        "UPDATE registre SET nature = 'x'",
        "DELETE FROM registre",
        "TRUNCATE registre",
    ] {
        let e = sqlx::query(sql).par_proprio(&m.base).await.unwrap_err();
        assert_eq!(code(&e), "LPA01", "{sql} : {e}");
    }
    // Contrôle positif du déclencheur : désactivé par le propriétaire, la modification passe.
    let mut tx = m.base.proprio().await;
    tx.execute("ALTER TABLE registre DISABLE TRIGGER ajout_seul")
        .await
        .unwrap();
    let r = sqlx::query("UPDATE registre SET nature = 'altere' WHERE sequence = 2")
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(r.rows_affected(), 1);
    tx.execute("ALTER TABLE registre ENABLE TRIGGER ajout_seul")
        .await
        .unwrap();
    m.base.fin_proprio(tx).await;
}

#[tokio::test]
async fn sec_registre_chaine_detecte_alteration() {
    let m = monde().await;
    let ctx = ContexteDossier {
        utilisateur: m.u_a,
        dossier: m.a,
    };
    let mut t = m.stockage.ouvrir(ctx).await.unwrap();
    t.inscrire("dsn", b"deux").await.unwrap();
    t.inscrire("dsn", b"trois").await.unwrap();
    // Contrôle positif : chaîne intacte.
    let v = t.verifier_registre().await.unwrap();
    assert_eq!(v.longueur, 3);
    t.valider().await.unwrap();

    // La base refuse une entrée mal chaînée, même en lp_execution dans le bon contexte.
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let e = sqlx::query(
        "INSERT INTO registre (dossier_id, sequence, nature, enregistre_le, contenu_chiffre, prev_hash, hash)
         VALUES ($1, 4, 'dsn', now(), '\\x00', $2, $2)",
    )
    .bind(u(m.a))
    .bind(vec![0_u8; 32])
    .execute(&mut *tx)
    .await
    .unwrap_err();
    assert_eq!(code(&e), "LPR01", "{e}");
    tx.rollback().await.unwrap();

    // Empreinte juste, mais `prev_hash` qui ne suit pas l'entrée 3 : refusée aussi.
    const INSERER_ENTREE_4: &str = "INSERT INTO registre
        (dossier_id, sequence, nature, enregistre_le, contenu_chiffre, prev_hash, hash)
        VALUES ($1, 4, 'dsn', '2026-01-01T00:00:00Z', '\\x00', $2,
                registre_empreinte($1, 4, 'dsn', '2026-01-01T00:00:00Z', '\\x00', $2))";
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let e = sqlx::query(INSERER_ENTREE_4)
        .bind(u(m.a))
        .bind(vec![7_u8; 32])
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "LPR01", "{e}");
    tx.rollback().await.unwrap();
    // Contrôle positif : la même insertion, avec le vrai `prev_hash`, est acceptée.
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let tete: Vec<u8> =
        sqlx::query_scalar("SELECT hash FROM registre WHERE dossier_id = $1 AND sequence = 3")
            .bind(u(m.a))
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    sqlx::query(INSERER_ENTREE_4)
        .bind(u(m.a))
        .bind(&tete)
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    // Empreinte falsifiée : bon prédécesseur, mais `hash` qui n'est pas celui du contenu.
    // C'est la base elle-même qui le recalcule et refuse.
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let e = sqlx::query(
        "INSERT INTO registre
            (dossier_id, sequence, nature, enregistre_le, contenu_chiffre, prev_hash, hash)
         VALUES ($1, 4, 'dsn', '2026-01-01T00:00:00Z', '\\x00', $2, $3)",
    )
    .bind(u(m.a))
    .bind(&tete)
    .bind(vec![7_u8; 32])
    .execute(&mut *tx)
    .await
    .unwrap_err();
    assert_eq!(code(&e), "LPR01", "{e}");
    tx.rollback().await.unwrap();
    // Trou de séquence : une entrée 5 chaînée sur la 3 (empreinte juste) est refusée.
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let e = sqlx::query(
        "INSERT INTO registre
            (dossier_id, sequence, nature, enregistre_le, contenu_chiffre, prev_hash, hash)
         VALUES ($1, 5, 'dsn', '2026-01-01T00:00:00Z', '\\x00', $2,
                 registre_empreinte($1, 5, 'dsn', '2026-01-01T00:00:00Z', '\\x00', $2))",
    )
    .bind(u(m.a))
    .bind(&tete)
    .execute(&mut *tx)
    .await
    .unwrap_err();
    assert_eq!(code(&e), "LPR01", "{e}");
    tx.rollback().await.unwrap();

    // Altération hors application (propriétaire, déclencheur coupé) : détectée.
    let mut tx = m.base.proprio().await;
    tx.execute("ALTER TABLE registre DISABLE TRIGGER ajout_seul")
        .await
        .unwrap();
    sqlx::query("UPDATE registre SET contenu_chiffre = contenu_chiffre || '\\x00'::bytea WHERE dossier_id = $1 AND sequence = 2")
        .bind(u(m.a))
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.execute("ALTER TABLE registre ENABLE TRIGGER ajout_seul")
        .await
        .unwrap();
    m.base.fin_proprio(tx).await;
    let mut t = m.stockage.ouvrir(ctx).await.unwrap();
    match t.verifier_registre().await {
        Err(ErreurStockage::RuptureChaine { sequence }) => assert_eq!(sequence, 2),
        autre => panic!("rupture attendue : {autre:?}"),
    }
    // Le chiffré altéré ne se déchiffre plus non plus.
    assert!(matches!(
        t.lire_entree(2).await,
        Err(ErreurStockage::Dechiffrement)
    ));
    // Le dossier B, non touché, reste intègre.
    let mut tb = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_b,
            dossier: m.b,
        })
        .await
        .unwrap();
    assert_eq!(tb.verifier_registre().await.unwrap().longueur, 1);
}

#[tokio::test]
async fn sec_effacement() {
    let m = monde().await;
    let ctx = ContexteDossier {
        utilisateur: m.u_a,
        dossier: m.a,
    };
    let mut t = m.stockage.ouvrir(ctx).await.unwrap();
    // Contrôle positif : avant destruction, tout se déchiffre.
    let s = t.lire_salarie(m.salarie_a).await.unwrap().unwrap();
    assert_eq!(s.nir.exposer(), "299999999999999");
    assert!(t.lire_entree(1).await.unwrap().is_some());
    // Documents de paie et de congés (ADR-0018) : lisibles avant destruction.
    t.ecrire_document(
        NatureDocument::PaieSalarie,
        m.salarie_a.octets(),
        0,
        &paie("Effacé", "2500.00"),
    )
    .await
    .unwrap();
    t.ecrire_document(
        NatureDocument::CompteConges,
        m.salarie_a.octets(),
        0,
        b"{\"absence\":\"PAIE-EN-CLAIR\"}",
    )
    .await
    .unwrap();
    assert_eq!(
        t.lire_documents(NatureDocument::PaieSalarie)
            .await
            .unwrap()
            .len(),
        1
    );
    t.valider().await.unwrap();
    let admin = Administration::connecter(options_role("lp_administration"), &m.base.schema, 1)
        .await
        .unwrap();
    admin.detruire_cle_dossier(m.a).await.unwrap();

    let mut t = m.stockage.ouvrir(ctx).await.unwrap();
    assert!(matches!(
        t.lire_salarie(m.salarie_a).await,
        Err(ErreurStockage::CleDetruite)
    ));
    assert!(matches!(
        t.lire_entree(1).await,
        Err(ErreurStockage::CleDetruite)
    ));
    assert!(matches!(
        t.inscrire("dsn", b"x").await,
        Err(ErreurStockage::CleDetruite)
    ));
    // Après destruction : plus aucun document lisible, ni écrivable.
    for nature in [NatureDocument::PaieSalarie, NatureDocument::CompteConges] {
        assert!(matches!(
            t.lire_document(nature, m.salarie_a.octets()).await,
            Err(ErreurStockage::CleDetruite)
        ));
        assert!(matches!(
            t.lire_documents(nature).await,
            Err(ErreurStockage::CleDetruite)
        ));
        assert!(matches!(
            t.ecrire_document(nature, m.salarie_a.octets(), 1, b"x")
                .await,
            Err(ErreurStockage::CleDetruite)
        ));
    }
    // Et rien en clair dans la table, lue par le superutilisateur.
    let clairs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document_chiffre
         WHERE position(convert_to('PAIE-EN-CLAIR', 'UTF8') IN contenu_chiffre) > 0
            OR position(convert_to('2500.00', 'UTF8') IN contenu_chiffre) > 0",
    )
    .par_proprio(&m.base)
    .await
    .unwrap();
    assert_eq!(clairs, 0);
    let lignes: i64 = sqlx::query_scalar("SELECT count(*) FROM document_chiffre")
        .par_proprio(&m.base)
        .await
        .unwrap();
    assert_eq!(lignes, 2, "contrôle positif : les chiffrés sont là");
    // La chaîne reste vérifiable : elle porte sur les chiffrés.
    assert_eq!(t.verifier_registre().await.unwrap().longueur, 1);
    // Aucune clé ne peut être recréée ni ressuscitée.
    let e = t.creer_cle().await.unwrap_err();
    assert_eq!(code_stockage(&e), "LPK01");
    t.annuler().await.unwrap();
    // Une seconde destruction est refusée.
    let e = admin.detruire_cle_dossier(m.a).await.unwrap_err();
    assert_eq!(code_stockage(&e), "LPK01");
    let e = sqlx::query(
        "UPDATE cle_dossier SET dek_enveloppee = '\\x01', detruite_le = NULL WHERE dossier_id = $1",
    )
    .bind(u(m.a))
    .par_proprio(&m.base)
    .await
    .unwrap_err();
    assert_eq!(code(&e), "LPK01", "{e}");
    // Le dossier B garde sa clé.
    let mut tb = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_b,
            dossier: m.b,
        })
        .await
        .unwrap();
    assert!(tb.lire_salarie(m.salarie_b).await.unwrap().is_some());
}

#[tokio::test]
async fn sec_crypto_chiffre_deplace_en_base() {
    let m = monde().await;
    let ctx = ContexteDossier {
        utilisateur: m.u_a,
        dossier: m.a,
    };
    let mut t = m.stockage.ouvrir(ctx).await.unwrap();
    let autre = t.ajouter_salarie(&salarie(m.etab_a, "M002")).await.unwrap();
    // Contrôle positif : les deux se lisent.
    assert!(t.lire_salarie(autre).await.unwrap().is_some());
    t.valider().await.unwrap();
    // Copier le NIR chiffré d'une ligne sur une autre : refusé au déchiffrement.
    sqlx::query(
        "UPDATE salarie SET nir_chiffre = (SELECT nir_chiffre FROM salarie WHERE id = $1) WHERE id = $2",
    )
    .bind(u(m.salarie_a))
    .bind(u(autre))
    .par_proprio(&m.base)
    .await
    .unwrap();
    let mut t = m.stockage.ouvrir(ctx).await.unwrap();
    assert!(matches!(
        t.lire_salarie(autre).await,
        Err(ErreurStockage::Dechiffrement)
    ));
    assert!(t.lire_salarie(m.salarie_a).await.unwrap().is_some());
}

#[tokio::test]
async fn tenant_surcharges_isolees_et_lecture_bitemporelle() {
    let m = monde().await;
    let r = &m.referentiel;
    let cle = Cle::nouvelle([("risque", "EXEMPLE")]);
    let d = date!(2026 - 06 - 01);
    let apres = time::OffsetDateTime::now_utc() + time::Duration::minutes(5);
    let ctx_a = ContexteDossier {
        utilisateur: m.u_a,
        dossier: m.a,
    };
    // s-1 (tenant) a été saisie par monde() ; on change de seconde avant e-1.
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;

    let mut t = m.stockage.ouvrir(ctx_a).await.unwrap();
    let saisi_e1 = t
        .ajouter_surcharge(
            r,
            &surcharge("e-1", PorteeSurcharge::Etablissement(m.etab_a), "2/3"),
        )
        .await
        .unwrap();
    assert_eq!(saisi_e1.nanosecond(), 0, "saisi_le tronqué à la seconde");
    let rang = t
        .ajouter_validation(&NouvelleValidation {
            valeur_id: "e-1".into(),
            relu_par: "agent:relecteur".into(),
            relu_le: date!(2026 - 02 - 02),
            primaire: true,
            avis: Avis::Conforme,
        })
        .await
        .unwrap();
    assert_eq!(rang, 1);
    let s = t
        .charger_surcharges(r, &[PARAMETRE], Some(m.etab_a))
        .await
        .unwrap();
    // Établissement prioritaire, validée, valeur rationnelle exacte.
    let v = r.resoudre(PARAMETRE, &cle, d, apres, &s).unwrap();
    assert_eq!(
        (v.valeur.id.as_str(), v.portee, v.statut()),
        ("e-1", Portee::Etablissement, Statut::Validee)
    );
    assert_eq!(v.contenu(), &Contenu::Decimal(rationnel("2/3").unwrap()));
    // Connue juste avant la saisie de e-1 : repli sur le tenant, non validée.
    let v = r
        .resoudre(
            PARAMETRE,
            &cle,
            d,
            saisi_e1 - time::Duration::seconds(1),
            &s,
        )
        .unwrap();
    assert_eq!(
        (v.valeur.id.as_str(), v.portee, v.statut()),
        ("s-1", Portee::Tenant, Statut::NonValidee)
    );
    // Sans établissement : tenant.
    let s0 = t.charger_surcharges(r, &[PARAMETRE], None).await.unwrap();
    assert_eq!(
        r.resoudre(PARAMETRE, &cle, d, apres, &s0)
            .unwrap()
            .valeur
            .id,
        "s-1"
    );
    // Avant toute surcharge : la valeur nationale du fichier.
    let v = r
        .resoudre(PARAMETRE, &cle, d, datetime!(2020-06-01 0:00 UTC), &s)
        .unwrap();
    assert_eq!(v.portee, Portee::National);
    // Paramètre non chargé : échec fermé.
    assert!(
        r.resoudre(
            PARAMETRE,
            &cle,
            d,
            apres,
            &paie_stockage::SurchargesDossier::default()
        )
        .is_err()
    );

    // Annulation : effective pour une lecture postérieure à sa saisie.
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    t.annuler_surcharge(&NouvelleAnnulation {
        id: "a-1".into(),
        annule: "e-1".into(),
        saisi_par: "agent:test".into(),
        source: source(),
    })
    .await
    .unwrap();
    let s = t
        .charger_surcharges(r, &[PARAMETRE], Some(m.etab_a))
        .await
        .unwrap();
    assert_eq!(
        r.resoudre(PARAMETRE, &cle, d, apres, &s).unwrap().valeur.id,
        "s-1"
    );
    t.valider().await.unwrap();

    // On n'annule pas une annulation.
    let mut t = m.stockage.ouvrir(ctx_a).await.unwrap();
    let e = t
        .annuler_surcharge(&NouvelleAnnulation {
            id: "a-2".into(),
            annule: "a-1".into(),
            saisi_par: "agent:test".into(),
            source: source(),
        })
        .await
        .unwrap_err();
    assert_eq!(code_stockage(&e), "LPS01");
    t.annuler().await.unwrap();

    // Départage : même clé, effets recouvrants, même seconde de saisie (même transaction).
    let mut t = m.stockage.ouvrir(ctx_a).await.unwrap();
    t.ajouter_surcharge(r, &surcharge("t-2", PorteeSurcharge::Tenant, "0.03"))
        .await
        .unwrap();
    let e = t
        .ajouter_surcharge(r, &surcharge("t-3", PorteeSurcharge::Tenant, "0.04"))
        .await
        .unwrap_err();
    assert_eq!(code_stockage(&e), "LPS01");
    t.annuler().await.unwrap();

    // Contrôles à l'écriture contre la déclaration du paramètre.
    let mut t = m.stockage.ouvrir(ctx_a).await.unwrap();
    let refusee = |e: ErreurStockage| matches!(e, ErreurStockage::SurchargeRefusee { .. });
    let mut fige = surcharge("f-1", PorteeSurcharge::Tenant, "0.1");
    fige.identifiant = "exemple-non-surchargeable".into();
    assert!(refusee(t.ajouter_surcharge(r, &fige).await.unwrap_err()));
    let mut cle_fausse = surcharge("f-2", PorteeSurcharge::Tenant, "0.1");
    cle_fausse.cle = Cle::nouvelle([("autre", "x")]);
    assert!(refusee(
        t.ajouter_surcharge(r, &cle_fausse).await.unwrap_err()
    ));
    for v in ["abc", "0,1", "1e3", "0.1234567890123", &"1".repeat(65)] {
        assert!(
            refusee(
                t.ajouter_surcharge(r, &surcharge("f-3", PorteeSurcharge::Tenant, v))
                    .await
                    .unwrap_err()
            ),
            "{v}"
        );
    }
    let conflit = surcharge(&format!("{PARAMETRE}-0001"), PorteeSurcharge::Tenant, "0.1");
    assert!(refusee(t.ajouter_surcharge(r, &conflit).await.unwrap_err()));
    let mut inconnu = surcharge("f-4", PorteeSurcharge::Tenant, "0.1");
    inconnu.identifiant = "inconnu".into();
    assert!(refusee(t.ajouter_surcharge(r, &inconnu).await.unwrap_err()));
    // Contrôle positif : la même saisie, conforme, passe.
    t.ajouter_surcharge(r, &surcharge("f-5", PorteeSurcharge::Tenant, "0.1"))
        .await
        .unwrap();
    t.annuler().await.unwrap();

    // En SQL brut, la base impose saisi_le et la grammaire, quoi que dise l'appelant.
    const INSERER: &str = "INSERT INTO parametre_surcharge (dossier_id, id, identifiant, portee, cle,
            effet_debut, publie_le, saisi_le, saisi_par, valeur, source_reference, source_url, source_consulte_le)
        VALUES ($1, $2, 'exemple-taux-surcharge', 'tenant', '{\"risque\": \"Z\"}', '2026-01-01', '2026-01-01',
            '2000-01-01T00:00:00Z', 'agent:test', $3, 'x', 'https://exemple.invalid/', '2026-01-01')
        RETURNING saisi_le = date_trunc('second', now())";
    for v in ["0.1234567890123", "libre", "01"] {
        let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
        let e = sqlx::query(INSERER)
            .bind(u(m.a))
            .bind("brut")
            .bind(v)
            .execute(&mut *tx)
            .await
            .unwrap_err();
        assert_eq!(code(&e), "23514", "{v} : {e}");
        tx.rollback().await.unwrap();
    }
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let impose: bool = sqlx::query_scalar(INSERER)
        .bind(u(m.a))
        .bind("brut")
        .bind("2/3")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert!(
        impose,
        "saisi_le antidaté par l'appelant : ignoré, remplacé par now() tronqué"
    );
    tx.rollback().await.unwrap();

    // Isolation : B ne lit pas la surcharge d'établissement de A, même en la nommant.
    let mut t = m.stockage.ouvrir(ctx_a).await.unwrap();
    t.ajouter_surcharge(
        r,
        &surcharge("e-9", PorteeSurcharge::Etablissement(m.etab_a), "0.02"),
    )
    .await
    .unwrap();
    t.valider().await.unwrap();
    let mut tb = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_b,
            dossier: m.b,
        })
        .await
        .unwrap();
    let sb = tb
        .charger_surcharges(r, &[PARAMETRE], Some(m.etab_a))
        .await
        .unwrap();
    let v = r.resoudre(PARAMETRE, &cle, d, apres, &sb).unwrap();
    assert_eq!(
        (v.valeur.id.as_str(), v.portee),
        ("s-1", Portee::Tenant),
        "B ne voit que sa propre surcharge"
    );
    // Rang des avis propre au dossier : B en ajoute deux, A reprend à 2.
    for _ in 0..2 {
        tb.ajouter_validation(&NouvelleValidation {
            valeur_id: "s-1".into(),
            relu_par: "agent:relecteur".into(),
            relu_le: date!(2026 - 02 - 02),
            primaire: false,
            avis: Avis::Conforme,
        })
        .await
        .unwrap();
    }
    let e = tb
        .ajouter_surcharge(
            r,
            &surcharge("pirate", PorteeSurcharge::Etablissement(m.etab_a), "0.9"),
        )
        .await
        .unwrap_err();
    assert_eq!(code_stockage(&e), "23503");
    tb.annuler().await.unwrap();
    let mut tb = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_b,
            dossier: m.b,
        })
        .await
        .unwrap();
    for attendu in [1, 2] {
        let rang = tb
            .ajouter_validation(&NouvelleValidation {
                valeur_id: "s-1".into(),
                relu_par: "agent:relecteur".into(),
                relu_le: date!(2026 - 02 - 02),
                primaire: false,
                avis: Avis::Conforme,
            })
            .await
            .unwrap();
        assert_eq!(rang, attendu);
    }
    tb.valider().await.unwrap();
    let mut t = m.stockage.ouvrir(ctx_a).await.unwrap();
    let rang = t
        .ajouter_validation(&NouvelleValidation {
            valeur_id: "e-9".into(),
            relu_par: "agent:relecteur".into(),
            relu_le: date!(2026 - 02 - 03),
            primaire: true,
            avis: Avis::Conforme,
        })
        .await
        .unwrap();
    assert_eq!(rang, 2, "le rang de A ne dépend pas de l'activité de B");
}

#[tokio::test]
async fn tenant_siret_du_dossier() {
    let m = monde().await;
    let mut t = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .unwrap();
    // Contrôle positif : SIRET de A accepté.
    t.ajouter_etablissement("10000000100029").await.unwrap();
    // SIRET de B refusé dans A.
    let e = t.ajouter_etablissement("20000000200029").await.unwrap_err();
    assert_eq!(code_stockage(&e), "LPE01");
}

/// Ajoute à `m` un utilisateur membre du cabinet `cabinet` (nouveau si `None`) et un mandat
/// sur A avec ce `debut` et cette `fin` (expressions SQL). Renvoie (utilisateur, appartenance).
async fn cabinet_mandate_sur_a(
    m: &Monde,
    sujet: &str,
    debut: &str,
    fin: &str,
) -> (UtilisateurId, Uuid, Uuid) {
    let su = &m.base;
    let c: Uuid = sqlx::query_scalar(
        "INSERT INTO cabinet (denomination) VALUES ('Cabinet test') RETURNING id",
    )
    .par_proprio(su)
    .await
    .unwrap();
    let uid: Uuid =
        sqlx::query_scalar("INSERT INTO utilisateur (sujet_oidc) VALUES ($1) RETURNING id")
            .bind(sujet)
            .par_proprio(su)
            .await
            .unwrap();
    let app: Uuid = sqlx::query_scalar(
        "INSERT INTO appartenance (utilisateur_id, cabinet_id, role) VALUES ($1, $2, 'cabinet_gestionnaire') RETURNING id",
    )
    .bind(uid)
    .bind(c)
    .par_proprio(su)
    .await
    .unwrap();
    let mandat: Uuid = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "INSERT INTO mandat (cabinet_id, dossier_id, debut, fin) VALUES ($1, $2, {debut}, {fin}) RETURNING id"
    )))
    .bind(c)
    .bind(u(m.a))
    .par_proprio(su)
    .await
    .unwrap();
    let _ = app;
    (utilisateur(uid), app, mandat)
}

async fn voit_a(m: &Monde, qui: UtilisateurId) -> i64 {
    let mut tx = tx_ctx(&m.base.exec, qui, m.a).await;
    let n = visibles(&mut tx, m.a).await;
    tx.rollback().await.unwrap();
    n
}

#[tokio::test]
async fn tenant_mandat_futur() {
    let m = monde().await;
    // Contrôle positif : mandat commencé, sans fin.
    let (en_cours, _, _) =
        cabinet_mandate_sur_a(&m, "u-en-cours", "now() - interval '1 day'", "NULL").await;
    assert_eq!(voit_a(&m, en_cours).await, 6);
    // Mandat qui commence demain : aucun accès aujourd'hui.
    let (futur, _, mandat) =
        cabinet_mandate_sur_a(&m, "u-futur", "now() + interval '1 day'", "NULL").await;
    assert_eq!(voit_a(&m, futur).await, 0);
    let e = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: futur,
            dossier: m.a,
        })
        .await
        .unwrap_err();
    assert!(matches!(e, ErreurStockage::ContexteRefuse));
    // Le cabinet ne voit pas non plus le mandat futur dans sa liste.
    let mut tx = tx_ctx(&m.base.exec, futur, m.a).await;
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM mandat")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(n, 0);
    tx.rollback().await.unwrap();
    // Le début venu (simulé en avançant le mandat), l'accès s'ouvre.
    sqlx::query("UPDATE mandat SET debut = now() - interval '1 second' WHERE id = $1")
        .bind(mandat)
        .par_proprio(&m.base)
        .await
        .unwrap();
    assert_eq!(voit_a(&m, futur).await, 6);
}

#[tokio::test]
async fn tenant_mandat_expire() {
    let m = monde().await;
    // Contrôle positif : mandat dont la fin est future.
    let (actif, _, _) = cabinet_mandate_sur_a(
        &m,
        "u-actif",
        "now() - interval '2 days'",
        "now() + interval '1 day'",
    )
    .await;
    assert_eq!(voit_a(&m, actif).await, 6);
    // Mandat échu hier : aucun accès.
    let (echu, _, _) = cabinet_mandate_sur_a(
        &m,
        "u-echu",
        "now() - interval '2 days'",
        "now() - interval '1 day'",
    )
    .await;
    assert_eq!(voit_a(&m, echu).await, 0);
    let e = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: echu,
            dossier: m.a,
        })
        .await
        .unwrap_err();
    assert!(matches!(e, ErreurStockage::ContexteRefuse));
}

#[tokio::test]
async fn sec_utilisateur_desactive() {
    let m = monde().await;
    // Contrôles positifs : l'employeur et le cabinet mandaté accèdent à A.
    assert_eq!(voit_a(&m, m.u_a).await, 6);
    assert_eq!(voit_a(&m, m.u_cab_mandate).await, 6);
    sqlx::query("UPDATE utilisateur SET desactive_le = now() WHERE id = ANY($1)")
        .bind(vec![u(m.u_a), u(m.u_cab_mandate)])
        .par_proprio(&m.base)
        .await
        .unwrap();
    // Désactivés : plus rien, par les deux voies (rôle employeur et mandat).
    assert_eq!(voit_a(&m, m.u_a).await, 0);
    assert_eq!(voit_a(&m, m.u_cab_mandate).await, 0);
    for qui in [m.u_a, m.u_cab_mandate] {
        let e = m
            .stockage
            .ouvrir(ContexteDossier {
                utilisateur: qui,
                dossier: m.a,
            })
            .await
            .unwrap_err();
        assert!(matches!(e, ErreurStockage::ContexteRefuse));
    }
}

#[tokio::test]
async fn sec_membre_cabinet_revoque() {
    let m = monde().await;
    let (membre, appartenance, _) =
        cabinet_mandate_sur_a(&m, "u-membre", "now() - interval '1 day'", "NULL").await;
    // Contrôle positif : membre actif d'un cabinet au mandat actif.
    assert_eq!(voit_a(&m, membre).await, 6);
    // Appartenance au cabinet révoquée, mandat toujours actif : plus rien.
    sqlx::query("UPDATE appartenance SET revoque_le = now() WHERE id = $1")
        .bind(appartenance)
        .par_proprio(&m.base)
        .await
        .unwrap();
    assert_eq!(voit_a(&m, membre).await, 0);
    let mut tx = tx_ctx(&m.base.exec, membre, m.a).await;
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM mandat")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(n, 0, "la liste des mandats du cabinet n'est plus visible");
    tx.rollback().await.unwrap();
    // Le cabinet mandaté d'origine, lui, accède toujours.
    assert_eq!(voit_a(&m, m.u_cab_mandate).await, 6);
}

#[tokio::test]
async fn sec_dek_ecriture_reservee() {
    let m = monde().await;
    // lp_execution, dans le bon contexte : ni INSERT, ni UPDATE, ni DELETE sur les clés.
    for sql in [
        "UPDATE cle_dossier SET dek_enveloppee = '\\x00'",
        "UPDATE cle_dossier SET dek_enveloppee = NULL, detruite_le = now()",
        "DELETE FROM cle_dossier",
        "INSERT INTO cle_dossier (dossier_id, dek_enveloppee, kek_empreinte) VALUES (gen_random_uuid(), '\\x00', 'x')",
    ] {
        let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
        let e = sqlx::query(sql).execute(&mut *tx).await.unwrap_err();
        assert_eq!(code(&e), "42501", "{sql} : {e}");
        tx.rollback().await.unwrap();
    }
    // La fonction de création refuse un second appel (clé déjà là), et tout appel sans contexte.
    let mut t = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .unwrap();
    assert_eq!(code_stockage(&t.creer_cle().await.unwrap_err()), "LPK01");
    t.annuler().await.unwrap();
    let mut c = m.base.connexion("lp_execution").await;
    let e = sqlx::query("SELECT creer_cle_dossier($1, 'aaaaaaaaaaaaaaaa')")
        .bind(vec![0_u8; 61])
        .execute(&mut c)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");
    // Remplacement d'une DEK vivante sans rotation de KEK : refusé même au superutilisateur.
    let e = sqlx::query("UPDATE cle_dossier SET dek_enveloppee = '\\x01' WHERE dossier_id = $1")
        .bind(u(m.a))
        .par_proprio(&m.base)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "LPK01", "{e}");
    // lp_administration ne voit rien d'autre et ne peut écrire qu'une destruction.
    let mut adm = m.base.connexion("lp_administration").await;
    for sql in [
        "SELECT count(*) FROM salarie",
        "SELECT count(*) FROM registre",
        "SELECT dek_enveloppee FROM cle_dossier",
    ] {
        let e = sqlx::query(sql).execute(&mut adm).await.unwrap_err();
        assert_eq!(code(&e), "42501", "{sql} : {e}");
    }
    let e = sqlx::query("UPDATE cle_dossier SET dek_enveloppee = '\\x01' WHERE dossier_id = $1")
        .bind(u(m.a))
        .execute(&mut adm)
        .await
        .unwrap_err();
    // Refusé par le déclencheur (LPK01), avant même la politique `administration_effacement`.
    assert_eq!(code(&e), "LPK01", "{e}");
    // Contrôle positif : la destruction par lp_administration passe, et seulement pour A.
    Administration::connecter(options_role("lp_administration"), &m.base.schema, 1)
        .await
        .unwrap()
        .detruire_cle_dossier(m.a)
        .await
        .unwrap();
    let mut tb = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_b,
            dossier: m.b,
        })
        .await
        .unwrap();
    assert!(tb.lire_salarie(m.salarie_b).await.unwrap().is_some());
}

#[tokio::test]
async fn sec_role_execution_liste_blanche() {
    let m = monde().await;
    let mut exec = m.base.connexion("lp_execution").await;
    // Contrôle positif : conforme tel que migré.
    verifier_role_execution(&mut exec, &m.base.schema)
        .await
        .unwrap();
    let mut migr = m.base.connexion("lp_migrations").await;
    // Chaque écart, appliqué puis retiré, doit être détecté.
    let cas: Vec<(&str, String, String, &str)> = vec![
        (
            "TRIGGER",
            "GRANT TRIGGER ON salarie TO lp_execution".into(),
            "REVOKE TRIGGER ON salarie FROM lp_execution".into(),
            "TRIGGER sur {s}.salarie",
        ),
        (
            "REFERENCES",
            "GRANT REFERENCES ON dossier TO lp_execution".into(),
            "REVOKE REFERENCES ON dossier FROM lp_execution".into(),
            "REFERENCES sur {s}.dossier",
        ),
        (
            "CREATE schéma",
            "GRANT CREATE ON SCHEMA {s} TO lp_execution".into(),
            "REVOKE CREATE ON SCHEMA {s} FROM lp_execution".into(),
            "CREATE sur le schéma {s}",
        ),
        (
            "INSERT appartenance",
            "GRANT INSERT ON appartenance TO lp_execution".into(),
            "REVOKE INSERT ON appartenance FROM lp_execution".into(),
            "INSERT sur {s}.appartenance",
        ),
        (
            "UPDATE colonne",
            "GRANT UPDATE (role) ON appartenance TO lp_execution".into(),
            "REVOKE UPDATE (role) ON appartenance FROM lp_execution".into(),
            "UPDATE sur {s}.appartenance.role",
        ),
        (
            "PUBLIC",
            "GRANT INSERT ON mandat TO PUBLIC".into(),
            "REVOKE INSERT ON mandat FROM PUBLIC".into(),
            "INSERT sur {s}.mandat",
        ),
        (
            "EXECUTE",
            "GRANT EXECUTE ON FUNCTION refuser_modification() TO lp_execution".into(),
            "REVOKE EXECUTE ON FUNCTION refuser_modification() FROM lp_execution".into(),
            "refuser_modification",
        ),
        (
            "déclencheur",
            "ALTER TABLE registre DISABLE TRIGGER chainage".into(),
            "ALTER TABLE registre ENABLE TRIGGER chainage".into(),
            "déclencheur chainage",
        ),
        (
            "politique",
            "CREATE POLICY ouverte ON salarie TO lp_execution USING (true)".into(),
            "DROP POLICY ouverte ON salarie".into(),
            "politique en trop : ouverte",
        ),
        (
            "droit manquant",
            "REVOKE INSERT ON registre FROM lp_execution".into(),
            "GRANT INSERT ON registre TO lp_execution".into(),
            "INSERT sur {s}.registre",
        ),
        (
            "politique de création ouverte à l'application",
            "ALTER POLICY creation_dossier ON dossier TO lp_execution, lp_migrations".into(),
            "ALTER POLICY creation_dossier ON dossier TO lp_migrations".into(),
            "politique creation_dossier sur {s}.dossier : rôles",
        ),
        (
            "politique de création élargie",
            "ALTER POLICY creation_dossier ON dossier WITH CHECK (true)".into(),
            "ALTER POLICY creation_dossier ON dossier WITH CHECK \
             (id = nullif(current_setting('lp.dossier_cree', true), '')::uuid)"
                .into(),
            "politique creation_dossier sur {s}.dossier : condition",
        ),
        (
            "clé modifiable",
            "GRANT UPDATE (contenu_chiffre) ON document_chiffre TO lp_execution".into(),
            "REVOKE UPDATE (contenu_chiffre) ON document_chiffre FROM lp_execution".into(),
            "UPDATE sur {s}.document_chiffre.contenu_chiffre",
        ),
        (
            "suppression des paramètres",
            "GRANT DELETE ON dossier_parametres TO lp_execution".into(),
            "REVOKE DELETE ON dossier_parametres FROM lp_execution".into(),
            "DELETE sur {s}.dossier_parametres",
        ),
        (
            "politique ouverte à PUBLIC",
            "ALTER POLICY dossier_courant ON salarie TO PUBLIC".into(),
            "ALTER POLICY dossier_courant ON salarie TO lp_execution, lp_migrations".into(),
            "politique dossier_courant sur {s}.salarie : rôles",
        ),
    ];
    for (quoi, avant, apres, attendu) in cas {
        migr.execute(sqlx::AssertSqlSafe(
            avant.replace("{s}", m.base.schema.nom()),
        ))
        .await
        .unwrap();
        match verifier_role_execution(&mut exec, &m.base.schema).await {
            Err(ErreurStockage::RoleNonConforme { constats }) => {
                assert!(
                    constats
                        .iter()
                        .any(|k| k.contains(&attendu.replace("{s}", m.base.schema.nom()))),
                    "{quoi} : {constats:?}"
                );
            }
            autre => panic!("{quoi} : refus attendu, obtenu {autre:?}"),
        }
        migr.execute(sqlx::AssertSqlSafe(
            apres.replace("{s}", m.base.schema.nom()),
        ))
        .await
        .unwrap();
        verifier_role_execution(&mut exec, &m.base.schema)
            .await
            .unwrap();
    }
    let mut exec = m.base.connexion("lp_execution").await;
    verifier_role_execution(&mut exec, &m.base.schema)
        .await
        .unwrap();
}

/// Applique `avant` (propriétaire `lp_migrations`), vérifie que la vérification de `role`
/// relève `attendu`, puis applique `apres` et vérifie que tout est de nouveau conforme.
async fn ecart_detecte(m: &Monde, role: &str, avant: &str, apres: &str, attendu: &str) {
    let attendu = attendu.replace("{s}", m.base.schema.nom());
    let (avant, apres) = (
        avant.replace("{s}", m.base.schema.nom()),
        apres.replace("{s}", m.base.schema.nom()),
    );
    let mut migr = m.base.connexion("lp_migrations").await;
    migr.execute(sqlx::AssertSqlSafe(avant.clone()))
        .await
        .unwrap();
    match verifier(m, role).await {
        Err(ErreurStockage::RoleNonConforme { constats }) => {
            assert!(
                constats.iter().any(|k| k.contains(&attendu)),
                "{avant} : {constats:?}"
            );
        }
        autre => panic!("{avant} : refus attendu, obtenu {autre:?}"),
    }
    migr.execute(sqlx::AssertSqlSafe(apres.to_owned()))
        .await
        .unwrap();
    verifier(m, role)
        .await
        .unwrap_or_else(|e| panic!("{apres} : {e}"));
}

#[tokio::test]
async fn sec_role_administration_liste_blanche() {
    let m = monde().await;
    // Contrôle positif.
    verifier_role_administration(
        &mut m.base.connexion("lp_administration").await,
        &m.base.schema,
    )
    .await
    .unwrap();
    // La vérification exige d'être connecté avec le rôle vérifié.
    match verifier_role_administration(&mut m.base.connexion("lp_execution").await, &m.base.schema)
        .await
    {
        Err(ErreurStockage::RoleNonConforme { constats }) => {
            assert!(
                constats
                    .iter()
                    .any(|k| k.contains("connecté en lp_execution")),
                "{constats:?}"
            );
        }
        autre => panic!("refus attendu : {autre:?}"),
    }
    let cas: Vec<(String, String, &str)> = vec![
        (
            "GRANT TRUNCATE ON salarie TO lp_administration".into(),
            "REVOKE TRUNCATE ON salarie FROM lp_administration".into(),
            "TRUNCATE sur {s}.salarie",
        ),
        (
            "GRANT UPDATE (kek_empreinte) ON cle_dossier TO lp_administration".into(),
            "REVOKE UPDATE (kek_empreinte) ON cle_dossier FROM lp_administration".into(),
            "UPDATE sur {s}.cle_dossier.kek_empreinte",
        ),
        (
            "GRANT SELECT (dek_enveloppee) ON cle_dossier TO lp_administration".into(),
            "REVOKE SELECT (dek_enveloppee) ON cle_dossier FROM lp_administration".into(),
            "SELECT sur {s}.cle_dossier.dek_enveloppee",
        ),
        (
            "ALTER POLICY administration_effacement ON cle_dossier WITH CHECK (true)".into(),
            "ALTER POLICY administration_effacement ON cle_dossier \
             WITH CHECK (dek_enveloppee IS NULL AND detruite_le IS NOT NULL)"
                .into(),
            "condition",
        ),
        (
            "ALTER POLICY administration_effacement ON cle_dossier TO lp_administration, lp_execution".into(),
            "ALTER POLICY administration_effacement ON cle_dossier TO lp_administration".into(),
            "politique administration_effacement",
        ),
        (
            "GRANT SELECT ON registre TO lp_administration".into(),
            "REVOKE SELECT ON registre FROM lp_administration".into(),
            "SELECT sur {s}.registre",
        ),
        (
            "GRANT EXECUTE ON FUNCTION dossier_courant() TO lp_administration".into(),
            "REVOKE EXECUTE ON FUNCTION dossier_courant() FROM lp_administration".into(),
            "dossier_courant",
        ),
        (
            "GRANT CREATE ON SCHEMA {s} TO lp_administration".into(),
            "REVOKE CREATE ON SCHEMA {s} FROM lp_administration".into(),
            "CREATE sur le schéma {s}",
        ),
        (
            "ALTER DEFAULT PRIVILEGES FOR ROLE lp_migrations IN SCHEMA {s} GRANT SELECT ON TABLES TO lp_administration".into(),
            "ALTER DEFAULT PRIVILEGES FOR ROLE lp_migrations IN SCHEMA {s} REVOKE SELECT ON TABLES FROM lp_administration".into(),
            "privilège par défaut",
        ),
        (
            "CREATE TYPE sonde AS ENUM ('x'); GRANT USAGE ON TYPE sonde TO lp_administration".into(),
            "DROP TYPE sonde".into(),
            "type {s}.sonde",
        ),
    ];
    for (avant, apres, attendu) in cas {
        ecart_detecte(&m, "lp_administration", &avant, &apres, attendu).await;
    }
    // Les mêmes privilèges par défaut et ACL de type sont relevés pour lp_execution.
    ecart_detecte(
        &m,
        "lp_execution",
        "ALTER DEFAULT PRIVILEGES FOR ROLE lp_migrations IN SCHEMA {s} GRANT SELECT ON TABLES TO lp_execution",
        "ALTER DEFAULT PRIVILEGES FOR ROLE lp_migrations IN SCHEMA {s} REVOKE SELECT ON TABLES FROM lp_execution",
        "privilège par défaut",
    )
    .await;
}

#[tokio::test]
async fn sec_creer_cle_format_controle() {
    let m = monde().await;
    // Un dossier C sans clé, dont l'employeur est l'utilisateur de A.
    let c: Uuid = sqlx::query_scalar(
        "INSERT INTO dossier (siren, raison_sociale, cabinet_createur)
         VALUES ('300000003', 'Gamma FICTIF', (SELECT min(id::text)::uuid FROM cabinet)) RETURNING id",
    )
    .par_proprio(&m.base)
    .await
    .unwrap();
    sqlx::query("INSERT INTO appartenance (utilisateur_id, dossier_id, role) VALUES ($1, $2, 'employeur_admin')")
        .bind(u(m.u_a))
        .bind(c)
        .par_proprio(&m.base)
        .await
        .unwrap();
    let dc = dossier(c);
    for (enveloppe, empreinte) in [
        (vec![1_u8; 60], "0123456789abcdef"),
        (vec![1_u8; 62], "0123456789abcdef"),
        (vec![1_u8; 61], "0123456789ABCDEF"),
        (vec![1_u8; 61], "court"),
    ] {
        let mut tx = tx_ctx(&m.base.exec, m.u_a, dc).await;
        let e = sqlx::query("SELECT creer_cle_dossier($1, $2)")
            .bind(&enveloppe)
            .bind(empreinte)
            .execute(&mut *tx)
            .await
            .unwrap_err();
        assert_eq!(
            code(&e),
            "LPK01",
            "{} octets, {empreinte} : {e}",
            enveloppe.len()
        );
        tx.rollback().await.unwrap();
    }
    // Contrôle positif : une enveloppe réelle passe, puis le dossier se chiffre et se relit.
    let mut t = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: dc,
        })
        .await
        .unwrap();
    t.creer_cle().await.unwrap();
    let etab = t.ajouter_etablissement("30000000300013").await.unwrap();
    let s = t.ajouter_salarie(&salarie(etab, "M001")).await.unwrap();
    assert!(t.lire_salarie(s).await.unwrap().is_some());
}

#[tokio::test]
async fn sec_detruite_le_et_connexion_neuve() {
    let m = monde().await;
    // detruite_le est fixé par la base, même si lp_administration en fournit un autre.
    let mut adm = m.base.connexion("lp_administration").await;
    sqlx::query("UPDATE cle_dossier SET dek_enveloppee = NULL, detruite_le = '1999-01-01' WHERE dossier_id = $1")
        .bind(u(m.a))
        .execute(&mut adm)
        .await
        .unwrap();
    let recent: bool = sqlx::query_scalar(
        "SELECT detruite_le > now() - interval '1 minute' FROM cle_dossier WHERE dossier_id = $1",
    )
    .bind(u(m.a))
    .par_proprio(&m.base)
    .await
    .unwrap();
    assert!(recent, "detruite_le antidaté par l'appelant : ignoré");

    // Les anciens paramètres posés dès l'ouverture (options de l'URL) n'ouvrent plus rien : la
    // base ne lit que le jeton signé (ADR-0024).
    let ancien = m.base.options("lp_execution").options([
        ("lp.utilisateur_id", m.u_b.to_string()),
        ("lp.dossier_id", m.b.to_string()),
    ]);
    let mut brute = PgConnection::connect_with(&ancien).await.unwrap();
    assert_eq!(visibles(&mut brute, m.b).await, 0);
    // Une connexion neuve qui porte un jeton dès l'ouverture est refusée par le pool, quel que
    // soit le jeton.
    let jeton = cle_contexte().jeton(m.u_b, Some(m.b), 1, expiration());
    let piege = m
        .base
        .options("lp_execution")
        .options([("lp.contexte", jeton)]);
    let mut brute = PgConnection::connect_with(&piege).await.unwrap();
    // Contrôle positif : le jeton est bien posé sur cette connexion (et refusé : autre pid).
    let pose: String = sqlx::query_scalar("SELECT current_setting('lp.contexte')")
        .fetch_one(&mut brute)
        .await
        .unwrap();
    assert!(pose.starts_with("v1:"));
    assert_eq!(
        refus_sql(&mut brute, "SELECT count(*) FROM salarie").await,
        "LPC01"
    );
    for options in [piege, ancien] {
        match Stockage::connecter(options, &m.base.schema, kek(), cle_contexte(), 1).await {
            Err(_) => {}
            Ok(s) => {
                let e = s
                    .ouvrir(ContexteDossier {
                        utilisateur: m.u_a,
                        dossier: m.a,
                    })
                    .await;
                assert!(
                    e.is_err(),
                    "une connexion au contexte préposé ne doit jamais servir"
                );
            }
        }
    }
}

/// Vecteurs d'empreinte calculés hors du moteur (SHA-256 de Python `hashlib`, d'après l'encodage
/// v1 documenté dans `src/registre.rs`), les mêmes que le test unitaire `vecteurs_independants` :
/// le calcul SQL rend les mêmes octets, horodatage en microsecondes compris.
#[tokio::test]
async fn sec_registre_empreinte_sql_vecteurs() {
    const E1: &str = "c6774f911c24cd6b6eacd2b40fec44828f8ec9bb54fce363863894bfefa4d5dc";
    const E2: &str = "06388126b6efd8cc24377506f433b3ee72c0997df04e7d5609caeebc4ac31fb4";
    let base = nouvelle_base().await;
    let mut c = base.connexion("lp_execution").await;
    let hex = |o: &[u8]| o.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let empreinte = async |c: &mut PgConnection, seq: i64, us: i64, octet: u8, prev: Vec<u8>| {
        sqlx::query_scalar::<_, Vec<u8>>(
            "SELECT registre_empreinte($1, $2, 'bulletin',
                    'epoch'::timestamptz + make_interval(secs => $3::double precision / 1000000),
                    $4, $5)",
        )
        .bind(Uuid::from_bytes([1; 16]))
        .bind(seq)
        .bind(us)
        .bind(vec![octet; 4])
        .bind(prev)
        .fetch_one(&mut *c)
        .await
        .unwrap()
    };
    let e1 = empreinte(&mut c, 1, 1_000, 1, vec![0; 32]).await;
    assert_eq!(hex(&e1), E1);
    let e2 = empreinte(&mut c, 2, 2_000, 2, e1.clone()).await;
    assert_eq!(hex(&e2), E2);
    // Contrôle négatif : une microseconde de plus change l'empreinte.
    assert_ne!(hex(&empreinte(&mut c, 1, 1_001, 1, vec![0; 32]).await), E1);
    c.close().await.unwrap();
}

#[tokio::test]
async fn sec_chiffres_non_modifiables() {
    let m = monde().await;
    let colonnes = [
        "nom_chiffre",
        "prenoms_chiffre",
        "nir_chiffre",
        "iban_chiffre",
    ];
    // Remettre un chiffré (ici le sien) sur sa propre cellule : refusé pour chaque colonne.
    for col in colonnes {
        let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
        let e = sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE salarie SET {col} = {col} WHERE id = $1"
        )))
        .bind(u(m.salarie_a))
        .execute(&mut *tx)
        .await
        .unwrap_err();
        assert_eq!(code(&e), "42501", "{col} : {e}");
        tx.rollback().await.unwrap();
    }
    // Le contexte est bon : une colonne en clair modifiable passe.
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let r = sqlx::query("UPDATE salarie SET matricule = matricule WHERE id = $1")
        .bind(u(m.salarie_a))
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(r.rows_affected(), 1);
    tx.rollback().await.unwrap();
    // Contrôle positif : le droit rendu, la même mise à jour passe, et la liste blanche le relève.
    let mut migr = m.base.connexion("lp_migrations").await;
    migr.execute("GRANT UPDATE (nir_chiffre) ON salarie TO lp_execution")
        .await
        .unwrap();
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let r = sqlx::query("UPDATE salarie SET nir_chiffre = nir_chiffre WHERE id = $1")
        .bind(u(m.salarie_a))
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(r.rows_affected(), 1);
    tx.rollback().await.unwrap();
    migr.execute("REVOKE UPDATE (nir_chiffre) ON salarie FROM lp_execution")
        .await
        .unwrap();
    ecart_detecte(
        &m,
        "lp_execution",
        "GRANT UPDATE (iban_chiffre) ON salarie TO lp_execution",
        "REVOKE UPDATE (iban_chiffre) ON salarie FROM lp_execution",
        "privilège de colonne en trop : UPDATE sur {s}.salarie.iban_chiffre",
    )
    .await;
}

#[tokio::test]
async fn sec_grand_objet_present_refuse() {
    let m = monde().await;
    verifier(&m, "lp_execution").await.unwrap();
    // L'exécution des fonctions de grand objet reste accordée à `PUBLIC` (ADR-0016) : une session
    // `lp_execution` peut déposer un grand objet hors de tout contexte. Sa seule présence rend le
    // rôle non conforme.
    let mut c = m.base.connexion("lp_execution").await;
    let oid: i64 = sqlx::query_scalar("SELECT lo_from_bytea(0, '\\x6e6972'::bytea)::oid::int8")
        .fetch_one(&mut c)
        .await
        .unwrap();
    match verifier(&m, "lp_execution").await {
        Err(ErreurStockage::RoleNonConforme { constats }) => assert!(
            constats
                .iter()
                .any(|k| k == "grands objets présents dans la base : 1"),
            "{constats:?}"
        ),
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
    sqlx::query("SELECT lo_unlink($1::int8::oid)")
        .bind(oid)
        .execute(&mut c)
        .await
        .unwrap();
    // Contrôle positif : l'objet retiré, le rôle est de nouveau conforme.
    verifier(&m, "lp_execution").await.unwrap();
}

/// Constats de la vérification de `lp_execution`, qui doit refuser.
async fn refus(m: &Monde) -> Vec<String> {
    match verifier(m, "lp_execution").await {
        Err(ErreurStockage::RoleNonConforme { constats }) => constats,
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
}

#[tokio::test]
async fn sec_lo_compat_privileges_refuse() {
    let m = monde().await;
    let constat = "paramètre lo_compat_privileges activé".to_owned();
    let mut admin = m.base.connexion_admin().await;
    // Activé pour toute l'instance : seul le relevé de `lo_compat_privileges` le voit, aucun
    // paramètre par défaut n'étant posé.
    admin
        .execute("ALTER SYSTEM SET lo_compat_privileges = on")
        .await
        .unwrap();
    admin.execute("SELECT pg_reload_conf()").await.unwrap();
    let debut = Instant::now();
    loop {
        let mut c = m.base.connexion("lp_execution").await;
        let actif: bool =
            sqlx::query_scalar("SELECT current_setting('lo_compat_privileges')::bool")
                .fetch_one(&mut c)
                .await
                .unwrap();
        if actif {
            break;
        }
        assert!(
            debut.elapsed() < Duration::from_secs(10),
            "rechargement non pris en compte"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let constats = refus(&m).await;
    admin
        .execute("ALTER SYSTEM RESET lo_compat_privileges")
        .await
        .unwrap();
    admin.execute("SELECT pg_reload_conf()").await.unwrap();
    assert_eq!(constats, vec![constat.clone()]);
    // Activé pour le rôle dans la base : relevé aussi comme paramètre par défaut non admis.
    admin
        .execute("ALTER ROLE lp_execution IN DATABASE libre_paie SET lo_compat_privileges = on")
        .await
        .unwrap();
    let constats = refus(&m).await;
    admin
        .execute("ALTER ROLE lp_execution IN DATABASE libre_paie RESET lo_compat_privileges")
        .await
        .unwrap();
    assert!(constats.contains(&constat), "{constats:?}");
    // Contrôle positif : désactivé partout, le rôle est conforme.
    let debut = Instant::now();
    while verifier(&m, "lp_execution").await.is_err() {
        assert!(
            debut.elapsed() < Duration::from_secs(10),
            "rechargement non pris en compte"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[tokio::test]
async fn sec_parametres_par_defaut_du_role() {
    let m = monde().await;
    // Un rôle peut poser ses propres valeurs par défaut (et changer son mot de passe : aucun
    // droit ne l'interdit). La liste blanche n'admet que les délais (ADR-0016).
    let mut c = m.base.connexion("lp_execution").await;
    c.execute("ALTER ROLE lp_execution SET work_mem = '77MB'")
        .await
        .unwrap();
    let resultat = verifier(&m, "lp_execution").await;
    c.execute("ALTER ROLE lp_execution RESET work_mem")
        .await
        .unwrap();
    match resultat {
        Err(ErreurStockage::RoleNonConforme { constats }) => assert!(
            constats.iter().any(
                |k| k == "paramètre par défaut lp_execution / toutes les bases : work_mem=77MB"
            ),
            "{constats:?}"
        ),
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
    // Contrôle positif : retiré, le rôle est de nouveau conforme.
    verifier(&m, "lp_execution").await.unwrap();
    // Paramètres admis : posés par le rôle lui-même, sur le rôle dans la base et sur la base.
    let mut admin = m.base.connexion_admin().await;
    c.execute("ALTER ROLE lp_execution SET statement_timeout = '30s'")
        .await
        .unwrap();
    for role in ["lp_execution", "lp_administration"] {
        admin
            .execute(sqlx::AssertSqlSafe(format!(
                "ALTER ROLE {role} IN DATABASE libre_paie SET idle_in_transaction_session_timeout = '1min'; \
                 ALTER DATABASE libre_paie SET lock_timeout = '5s'"
            )))
            .await
            .unwrap();
        let resultat = verifier(&m, role).await;
        admin
            .execute(sqlx::AssertSqlSafe(format!(
                "ALTER ROLE {role} IN DATABASE libre_paie RESET idle_in_transaction_session_timeout; \
                 ALTER DATABASE libre_paie RESET lock_timeout"
            )))
            .await
            .unwrap();
        resultat.unwrap_or_else(|e| panic!("{role} : paramètres admis refusés : {e}"));
    }
    c.execute("ALTER ROLE lp_execution RESET statement_timeout")
        .await
        .unwrap();
    // Paramètres non admis, posés par un administrateur sur la base ou sur le rôle dans cette
    // base.
    for role in ["lp_execution", "lp_administration"] {
        attaque_detectee(
            &m,
            role,
            "ALTER DATABASE libre_paie SET work_mem = '77MB'",
            "ALTER DATABASE libre_paie RESET work_mem",
            "paramètre par défaut tous les rôles / libre_paie : work_mem=77MB",
        )
        .await;
        attaque_detectee(
            &m,
            role,
            "ALTER ROLE {r} IN DATABASE libre_paie SET search_path = 'public'",
            "ALTER ROLE {r} IN DATABASE libre_paie RESET search_path",
            "/ libre_paie : search_path=public",
        )
        .await;
    }
}

async fn schema_absent(c: &mut PgConnection, nom: &str) -> bool {
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_namespace WHERE nspname = $1")
        .bind(nom)
        .fetch_one(c)
        .await
        .unwrap();
    n == 0
}

#[tokio::test]
async fn sec_migrations_refusent_un_role_qui_contourne_la_rls() {
    let m = monde().await;
    let mut admin = m.base.connexion_admin().await;
    let nom = format!("lp_r_{}", execution());
    let cible = NomSchema::new(&nom).unwrap();
    admin
        .execute("ALTER ROLE lp_migrations BYPASSRLS")
        .await
        .unwrap();
    let mut migr = PgConnection::connect_with(&options_role("lp_migrations"))
        .await
        .unwrap();
    let resultat = appliquer_migrations(&mut migr, &cible).await;
    admin
        .execute("ALTER ROLE lp_migrations NOBYPASSRLS")
        .await
        .unwrap();
    match resultat {
        Err(ErreurStockage::RoleNonConforme { constats }) => {
            assert_eq!(
                constats,
                vec!["attribut de rôle BYPASSRLS sur lp_migrations".to_owned()]
            );
        }
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
    assert!(schema_absent(&mut admin, &nom).await, "rien n'est créé");
    // Un autre rôle que lp_migrations (ici le superutilisateur) est refusé aussi.
    match appliquer_migrations(&mut admin, &cible).await {
        Err(ErreurStockage::RoleNonConforme { constats }) => {
            assert!(
                constats
                    .iter()
                    .any(|k| k.contains("alors que lp_migrations")),
                "{constats:?}"
            );
            assert!(
                constats.iter().any(|k| k.contains("SUPERUSER")),
                "{constats:?}"
            );
        }
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
    assert!(schema_absent(&mut admin, &nom).await, "rien n'est créé");
    // Contrôle positif : lp_migrations sans BYPASSRLS migre.
    let mut migr = PgConnection::connect_with(&options_role("lp_migrations"))
        .await
        .unwrap();
    assert_eq!(
        appliquer_migrations(&mut migr, &cible).await.unwrap(),
        vec![1, 2, 3, 4, 5]
    );
    admin
        .execute(sqlx::AssertSqlSafe(format!(
            "DROP SCHEMA \"{nom}\" CASCADE; DROP SCHEMA \"{nom}_migrations\" CASCADE"
        )))
        .await
        .unwrap();
}

// ---------- Saisie (migration 4) ----------

fn cabinet(u: Uuid) -> CabinetId {
    CabinetId::depuis_octets(*u.as_bytes())
}

/// Cabinet d'appartenance de `qui` (préparation, superutilisateur).
async fn cabinet_de(m: &Monde, qui: UtilisateurId) -> CabinetId {
    let c: Uuid = sqlx::query_scalar(
        "SELECT cabinet_id FROM appartenance WHERE utilisateur_id = $1 AND cabinet_id IS NOT NULL",
    )
    .bind(u(qui))
    .par_proprio(&m.base)
    .await
    .unwrap();
    cabinet(c)
}

fn parametres_dossier(periode: &str) -> ParametresDossier {
    ParametresDossier {
        adresse: vec!["1 rue de l'Exemple".into(), "75008 Paris".into()],
        idcc: Some("1486".into()),
        convention: "Bureaux d'études techniques (Syntec)".into(),
        categorie_effectif: "moins_de_50".into(),
        categorie_effectif_hs: "20_et_plus".into(),
        regularisation_rgdu: "progressive".into(),
        assujetti_forfait_social: true,
        periode: periode.into(),
        cycle: "saisie".into(),
    }
}

fn parametres_etablissement(nom: &str, at_mp: Option<&str>) -> ParametresEtablissement {
    ParametresEtablissement {
        nom: nom.into(),
        naf: "6202A".into(),
        commune_libelle: "Paris 8e".into(),
        commune_insee: "75108".into(),
        territoire: "metropole".into(),
        assujetti_versement_mobilite: true,
        horaire_collectif_mensuel: Some("151.67".into()),
        at_mp_taux: at_mp.map(str::to_owned),
        at_mp_source: at_mp.map(|_| "Notification FICTIVE".to_owned()),
    }
}

/// Contenu d'un document de paie fictif : sa marque doit rester introuvable en clair en base.
fn paie(emploi: &str, salaire: &str) -> Vec<u8> {
    format!("{{\"emploi\":\"{emploi}\",\"salaire\":\"{salaire}\",\"marque\":\"PAIE-EN-CLAIR\"}}")
        .into_bytes()
}

/// Écrit les trois structures de saisie d'un dossier par l'API, sous le contexte `qui`.
async fn ecrire_saisie(
    m: &Monde,
    qui: UtilisateurId,
    d: DossierId,
    etab: EtablissementId,
    sal: SalarieId,
    marque: &str,
) {
    let mut tx = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: qui,
            dossier: d,
        })
        .await
        .unwrap();
    tx.ecrire_parametres_dossier(&parametres_dossier("2026-12"))
        .await
        .unwrap();
    tx.ecrire_parametres_etablissement(etab, &parametres_etablissement(marque, Some("0.009")))
        .await
        .unwrap();
    assert_eq!(
        tx.ecrire_document(
            NatureDocument::PaieSalarie,
            sal.octets(),
            0,
            &paie(marque, "2500.00")
        )
        .await
        .unwrap(),
        1
    );
    tx.valider().await.unwrap();
}

/// Appelle `creer_dossier` en SQL direct sous le contexte de `qui` et renvoie le message du
/// refus : la fonction doit refuser **elle-même**, avant toute écriture, et non compter sur la
/// politique du mandat ou sur la revérification du contexte par la crate.
async fn refus_de_la_fonction(m: &Monde, qui: UtilisateurId, cab: CabinetId) -> String {
    let mut tx = m.base.exec.begin().await.unwrap();
    poser_jeton(&mut tx, qui, None, true).await;
    let e = sqlx::query("SELECT creer_dossier($1, '700000007', 'Refusé FICTIF')")
        .bind(u(cab))
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");
    tx.rollback().await.unwrap();
    e.as_database_error().unwrap().message().to_owned()
}

const REFUS_CREATION: &str = "création de dossier : contexte absent ou non autorisé";

const TABLES_SAISIE: &[&str] = &[
    "dossier_parametres",
    "etablissement_parametres",
    "document_chiffre",
];

#[tokio::test]
async fn tenant_parametres_isoles() {
    let m = monde().await;
    ecrire_saisie(&m, m.u_a, m.a, m.etab_a, m.salarie_a, "Siège A").await;
    ecrire_saisie(&m, m.u_b, m.b, m.etab_b, m.salarie_b, "Siège B").await;

    // Par l'API, sous le contexte de A : seulement A.
    let mut tx = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .unwrap();
    assert_eq!(
        tx.lire_parametres_dossier().await.unwrap(),
        Some(parametres_dossier("2026-12"))
    );
    let etabs = tx.etablissements_detailles().await.unwrap();
    assert_eq!(etabs.len(), 1);
    assert_eq!(etabs[0].0.id, m.etab_a);
    assert_eq!(
        etabs[0].1,
        Some(parametres_etablissement("Siège A", Some("0.009")))
    );
    let paies = tx
        .lire_documents(NatureDocument::PaieSalarie)
        .await
        .unwrap();
    assert_eq!(paies.len(), 1);
    assert_eq!(paies[0].0, m.salarie_a.octets());
    assert_eq!(*paies[0].1.contenu, paie("Siège A", "2500.00"));
    assert_eq!(
        tx.lire_document(NatureDocument::PaieSalarie, m.salarie_b.octets())
            .await
            .unwrap(),
        None
    );
    assert!(
        !tx.modifier_affectation(m.salarie_b, m.etab_a, "PIRATE")
            .await
            .unwrap()
    );
    let salaries = tx.salaries().await.unwrap();
    assert_eq!(salaries.len(), 1);
    assert_eq!(salaries[0].id, m.salarie_a);
    // Contrôle positif : A écrit la version suivante du document de son salarié.
    assert_eq!(
        tx.ecrire_document(
            NatureDocument::PaieSalarie,
            m.salarie_a.octets(),
            1,
            &paie("Siège A", "2600.00")
        )
        .await
        .unwrap(),
        2
    );
    tx.annuler().await.unwrap();

    // Écrire chez B depuis A par l'API : la clé étrangère composite (dossier de A,
    // établissement ou salarié de B) refuse.
    for essai in 0..2 {
        let mut tx = m
            .stockage
            .ouvrir(ContexteDossier {
                utilisateur: m.u_a,
                dossier: m.a,
            })
            .await
            .unwrap();
        let e = if essai == 0 {
            tx.ecrire_parametres_etablissement(m.etab_b, &parametres_etablissement("X", None))
                .await
                .unwrap_err()
        } else {
            // Document sur le salarié de B, ou sur le dossier B lui-même : refusé par la base.
            tx.ecrire_document(
                NatureDocument::PaieSalarie,
                m.salarie_b.octets(),
                0,
                &paie("X", "1.00"),
            )
            .await
            .unwrap_err()
        };
        let attendu = if essai == 0 { "23503" } else { "LPD01" };
        assert_eq!(code_stockage(&e), attendu, "{e}");
        tx.annuler().await.unwrap();
    }

    // En SQL direct, sous le contexte de A : rien de B n'est lisible ni modifiable.
    for table in TABLES_SAISIE {
        let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
        let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM {table} WHERE dossier_id = $1"
        )))
        .bind(u(m.b))
        .fetch_one(&mut *tx)
        .await
        .unwrap();
        assert_eq!(n, 0, "{table} : B lisible depuis A");
        let n_a: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        assert_eq!(n_a, 1, "{table} : contrôle positif, A voit sa ligne");
        if *table == "document_chiffre" {
            // Ajout seul : aucune modification, même de ses propres lignes.
            let e = sqlx::query("UPDATE document_chiffre SET version = 9")
                .execute(&mut *tx)
                .await
                .unwrap_err();
            assert_eq!(code(&e), "42501", "{e}");
            tx.rollback().await.unwrap();
            continue;
        }
        let colonne = match *table {
            "dossier_parametres" => "convention",
            _ => "nom",
        };
        let r = sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE {table} SET {colonne} = 'PIRATE' WHERE dossier_id = $1"
        )))
        .bind(u(m.b))
        .execute(&mut *tx)
        .await
        .unwrap();
        assert_eq!(r.rows_affected(), 0, "{table} : B modifiable depuis A");
        tx.rollback().await.unwrap();
    }
    // Insertion d'une ligne étiquetée B depuis A : refusée par WITH CHECK (la ligne de B
    // existe déjà, mais la politique est évaluée avant l'unicité).
    let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
    let e = sqlx::query(
        "INSERT INTO dossier_parametres (dossier_id, adresse, convention, categorie_effectif,
             categorie_effectif_hs, regularisation_rgdu, periode, cycle, assujetti_forfait_social)
         VALUES ($1, '[\"x\"]', 'x', 'moins_de_50', 'moins_de_20', 'annuelle', '2026-12', 'saisie', false)",
    )
    .bind(u(m.b))
    .execute(&mut *tx)
    .await
    .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");
    tx.rollback().await.unwrap();
    // Contrôle positif : B lit toujours ses propres valeurs, intactes.
    let mut tx = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_b,
            dossier: m.b,
        })
        .await
        .unwrap();
    assert_eq!(
        *tx.lire_document(NatureDocument::PaieSalarie, m.salarie_b.octets())
            .await
            .unwrap()
            .unwrap()
            .contenu,
        paie("Siège B", "2500.00")
    );
    tx.annuler().await.unwrap();
}

#[tokio::test]
async fn saisie_aller_retour() {
    let m = monde().await;
    let mut tx = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .unwrap();
    // Sans paramètres : rien à lire, cycle non modifiable.
    assert_eq!(tx.lire_parametres_dossier().await.unwrap(), None);
    assert!(!tx.changer_cycle("calcule").await.unwrap());
    assert_eq!(tx.etablissements_detailles().await.unwrap()[0].1, None);
    tx.ecrire_parametres_dossier(&parametres_dossier("2026-11"))
        .await
        .unwrap();
    // Mise à jour (insertion puis remplacement).
    let mut p = parametres_dossier("2026-12");
    p.idcc = None;
    p.adresse = vec!["Ligne unique".into()];
    tx.ecrire_parametres_dossier(&p).await.unwrap();
    assert!(tx.changer_cycle("calcule").await.unwrap());
    p.cycle = "calcule".into();
    assert_eq!(tx.lire_parametres_dossier().await.unwrap(), Some(p));
    tx.modifier_raison_sociale("Alpha RENOMMÉE").await.unwrap();
    assert_eq!(
        tx.lire_dossier().await.unwrap().unwrap().raison_sociale,
        "Alpha RENOMMÉE"
    );
    tx.ecrire_parametres_etablissement(m.etab_a, &parametres_etablissement("A", None))
        .await
        .unwrap();
    let pe = parametres_etablissement("A bis", Some("0.0123"));
    tx.ecrire_parametres_etablissement(m.etab_a, &pe)
        .await
        .unwrap();
    assert_eq!(tx.etablissements_detailles().await.unwrap()[0].1, Some(pe));
    let sa = m.salarie_a.octets();
    let n = NatureDocument::PaieSalarie;
    assert_eq!(
        tx.ecrire_document(n, sa, 0, &paie("A", "1.00"))
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        tx.ecrire_document(n, sa, 1, &paie("A bis", "3000.00"))
            .await
            .unwrap(),
        2
    );
    let lu = tx.lire_document(n, sa).await.unwrap().unwrap();
    assert_eq!(lu.version, 2);
    assert_eq!(*lu.contenu, paie("A bis", "3000.00"));
    // Version lue dépassée : refus typé, rien n'est écrit.
    assert!(matches!(
        tx.ecrire_document(n, sa, 1, b"x").await,
        Err(ErreurStockage::VersionConcurrente)
    ));
    assert_eq!(tx.lire_document(n, sa).await.unwrap().unwrap().version, 2);
    // Document de dossier : objet = le dossier, et rien d'autre.
    let da = m.a.octets();
    assert_eq!(
        tx.ecrire_document(NatureDocument::ParametresDsn, da, 0, b"{}")
            .await
            .unwrap(),
        1
    );

    assert!(
        tx.modifier_affectation(m.salarie_a, m.etab_a, "M009")
            .await
            .unwrap()
    );
    let s = tx.salaries().await.unwrap();
    assert_eq!(s[0].matricule, "M009");
    assert_eq!(s[0].nom.exposer(), "FICTIF");
    // Valeurs refusées par la base : cycle inconnu, taux sans source, adresse vide.
    for essai in 0..3 {
        let e = match essai {
            0 => tx.changer_cycle("valide").await.unwrap_err(),
            1 => {
                let mut x = parametres_etablissement("A", Some("0.01"));
                x.at_mp_source = None;
                tx.ecrire_parametres_etablissement(m.etab_a, &x)
                    .await
                    .unwrap_err()
            }
            _ => {
                let mut x = parametres_dossier("2026-12");
                x.adresse = vec![String::new()];
                tx.ecrire_parametres_dossier(&x).await.unwrap_err()
            }
        };
        assert_eq!(code_stockage(&e), "23514", "{e}");
        tx.annuler().await.unwrap();
        tx = m
            .stockage
            .ouvrir(ContexteDossier {
                utilisateur: m.u_a,
                dossier: m.a,
            })
            .await
            .unwrap();
    }
    tx.annuler().await.unwrap();
    // Document de dossier dont l'objet n'est pas le dossier : refusé par la base.
    let mut tx = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .unwrap();
    let e = tx
        .ecrire_document(
            NatureDocument::ParametrageConges,
            m.salarie_a.octets(),
            0,
            b"{}",
        )
        .await
        .unwrap_err();
    assert_eq!(code_stockage(&e), "LPD01", "{e}");
    tx.annuler().await.unwrap();
    // Identifiants relus depuis leur forme texte, et seulement elle.
    assert_eq!(
        SalarieId::depuis_texte(&m.salarie_a.to_string()),
        Some(m.salarie_a)
    );
    assert_eq!(UtilisateurId::depuis_texte(&m.u_a.to_string()), Some(m.u_a));
    let majuscules = m.u_a.to_string().to_uppercase();
    assert_eq!(UtilisateurId::depuis_texte(&majuscules), None);
    assert_eq!(
        SalarieId::depuis_texte(&u(m.salarie_a).simple().to_string()),
        None
    );
}

#[tokio::test]
async fn tenant_creer_dossier_reserve_au_cabinet() {
    let m = monde().await;
    let c1 = cabinet_de(&m, m.u_cab_mandate).await;
    let c2 = cabinet_de(&m, m.u_cab_sans_mandat).await;
    // Contrôle positif : un gestionnaire du cabinet crée un dossier, sa clé et ses données.
    let mut tx = m
        .stockage
        .creer_dossier(m.u_cab_mandate, c1, "300000003", "Gamma FICTIF")
        .await
        .unwrap();
    let g = tx.dossier();
    tx.creer_cle().await.unwrap();
    let etab = tx.ajouter_etablissement("30000000300013").await.unwrap();
    tx.ecrire_parametres_dossier(&parametres_dossier("2026-12"))
        .await
        .unwrap();
    tx.ecrire_parametres_etablissement(etab, &parametres_etablissement("Siège G", None))
        .await
        .unwrap();
    tx.valider().await.unwrap();
    let liste = m
        .stockage
        .dossiers_du_cabinet(m.u_cab_mandate, c1)
        .await
        .unwrap();
    assert!(liste.contains(&g) && liste.contains(&m.a), "{liste:?}");
    let mut tx = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_cab_mandate,
            dossier: g,
        })
        .await
        .unwrap();
    assert_eq!(tx.lire_dossier().await.unwrap().unwrap().siren, "300000003");
    tx.annuler().await.unwrap();

    // Le dossier créé est invisible d'un autre cabinet et de l'employeur d'un autre dossier.
    for qui in [m.u_cab_sans_mandat, m.u_a, m.u_b] {
        let e = m
            .stockage
            .ouvrir(ContexteDossier {
                utilisateur: qui,
                dossier: g,
            })
            .await
            .unwrap_err();
        assert!(matches!(e, ErreurStockage::ContexteRefuse), "{e:?}");
    }
    assert!(
        !m.stockage
            .dossiers_du_cabinet(m.u_cab_sans_mandat, c2)
            .await
            .unwrap()
            .contains(&g)
    );

    // Refus : membre d'un autre cabinet, employeur, salarié, utilisateur inconnu.
    let inconnu = utilisateur(Uuid::new_v4());
    for (qui, cab) in [
        (m.u_cab_sans_mandat, c1),
        (m.u_cab_mandate, c2),
        (m.u_a, c1),
        (m.u_salarie_a, c1),
        (inconnu, c1),
    ] {
        let e = m
            .stockage
            .creer_dossier(qui, cab, "400000004", "Refusé FICTIF")
            .await
            .unwrap_err();
        assert!(matches!(e, ErreurStockage::ContexteRefuse), "{e:?}");
        assert_eq!(refus_de_la_fonction(&m, qui, cab).await, REFUS_CREATION);
    }
    // Sans contexte, en SQL direct : refusé.
    let mut c = m.base.connexion("lp_execution").await;
    let e = sqlx::query("SELECT creer_dossier($1, '400000004', 'Refusé FICTIF')")
        .bind(u(c1))
        .execute(&mut c)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");

    // Membre révoqué, puis utilisateur désactivé : refusés ; actifs, ils créaient.
    let membre: Uuid =
        sqlx::query_scalar("INSERT INTO utilisateur (sujet_oidc) VALUES ('u-cree') RETURNING id")
            .par_proprio(&m.base)
            .await
            .unwrap();
    let appartenance: Uuid = sqlx::query_scalar(
        "INSERT INTO appartenance (utilisateur_id, cabinet_id, role)
         VALUES ($1, $2, 'cabinet_admin') RETURNING id",
    )
    .bind(membre)
    .bind(u(c1))
    .par_proprio(&m.base)
    .await
    .unwrap();
    let tx = m
        .stockage
        .creer_dossier(utilisateur(membre), c1, "400000004", "Admin FICTIF")
        .await
        .unwrap();
    // Sans validation, rien n'est créé : le SIREN reste libre.
    tx.annuler().await.unwrap();
    assert_eq!(
        m.stockage
            .dossiers_du_cabinet(m.u_cab_mandate, c1)
            .await
            .unwrap()
            .len(),
        2
    );
    sqlx::query("UPDATE utilisateur SET desactive_le = now() WHERE id = $1")
        .bind(membre)
        .par_proprio(&m.base)
        .await
        .unwrap();
    let e = m
        .stockage
        .creer_dossier(utilisateur(membre), c1, "400000004", "Admin FICTIF")
        .await
        .unwrap_err();
    assert!(matches!(e, ErreurStockage::ContexteRefuse), "{e:?}");
    assert_eq!(
        refus_de_la_fonction(&m, utilisateur(membre), c1).await,
        REFUS_CREATION
    );
    sqlx::query("UPDATE utilisateur SET desactive_le = NULL WHERE id = $1")
        .bind(membre)
        .par_proprio(&m.base)
        .await
        .unwrap();
    sqlx::query("UPDATE appartenance SET revoque_le = now() WHERE id = $1")
        .bind(appartenance)
        .par_proprio(&m.base)
        .await
        .unwrap();
    let e = m
        .stockage
        .creer_dossier(utilisateur(membre), c1, "400000004", "Admin FICTIF")
        .await
        .unwrap_err();
    assert!(matches!(e, ErreurStockage::ContexteRefuse), "{e:?}");
    assert_eq!(
        refus_de_la_fonction(&m, utilisateur(membre), c1).await,
        REFUS_CREATION
    );
}

#[tokio::test]
async fn tenant_dossiers_du_cabinet() {
    let m = monde().await;
    let c1 = cabinet_de(&m, m.u_cab_mandate).await;
    let c2 = cabinet_de(&m, m.u_cab_sans_mandat).await;
    // Contrôle positif : le cabinet mandaté sur A liste A, et lit sa dénomination.
    assert_eq!(
        m.stockage
            .dossiers_du_cabinet(m.u_cab_mandate, c1)
            .await
            .unwrap(),
        vec![m.a]
    );
    assert_eq!(
        m.stockage.cabinet(m.u_cab_mandate, c1).await.unwrap(),
        Some("Cabinet mandaté".to_owned())
    );
    // Cabinet dont l'utilisateur n'est pas membre, cabinet sans mandat, employeur de A (qui
    // voit le mandat sur son dossier, mais n'est membre d'aucun cabinet) : rien.
    for (qui, cab) in [
        (m.u_cab_mandate, c2),
        (m.u_cab_sans_mandat, c1),
        (m.u_cab_sans_mandat, c2),
        (m.u_a, c1),
    ] {
        assert!(
            m.stockage
                .dossiers_du_cabinet(qui, cab)
                .await
                .unwrap()
                .is_empty(),
            "{qui} {cab:?}"
        );
    }
    assert_eq!(m.stockage.cabinet(m.u_cab_mandate, c2).await.unwrap(), None);
    assert_eq!(m.stockage.cabinet(m.u_a, c1).await.unwrap(), None);
    // Mandat révoqué : plus listé.
    sqlx::query("UPDATE mandat SET revoque_le = now() WHERE dossier_id = $1")
        .bind(u(m.a))
        .par_proprio(&m.base)
        .await
        .unwrap();
    assert!(
        m.stockage
            .dossiers_du_cabinet(m.u_cab_mandate, c1)
            .await
            .unwrap()
            .is_empty()
    );
}

/// L'unicité du SIREN vaut par cabinet (ADR-0018) : deux cabinets créent chacun leur dossier du
/// même SIREN, chacun ne voit que le sien, et aucun refus ne révèle le dossier de l'autre. Le
/// même cabinet ne crée pas deux fois le même SIREN (contrôle positif du refus).
#[tokio::test]
async fn tenant_siren_unique_par_cabinet() {
    let m = monde().await;
    let c1 = cabinet_de(&m, m.u_cab_mandate).await;
    let c2 = cabinet_de(&m, m.u_cab_sans_mandat).await;
    // Le cabinet 2 crée le SIREN de A, dossier du cabinet 1 : accepté, aucun oracle.
    let tx = m
        .stockage
        .creer_dossier(m.u_cab_sans_mandat, c2, "100000001", "Alpha bis FICTIF")
        .await
        .unwrap();
    let d2 = tx.dossier();
    tx.valider().await.unwrap();
    assert_ne!(d2, m.a);
    assert_eq!(
        m.stockage
            .dossiers_du_cabinet(m.u_cab_sans_mandat, c2)
            .await
            .unwrap(),
        vec![d2]
    );
    assert!(
        !m.stockage
            .dossiers_du_cabinet(m.u_cab_mandate, c1)
            .await
            .unwrap()
            .contains(&d2)
    );
    let e = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_cab_mandate,
            dossier: d2,
        })
        .await
        .unwrap_err();
    assert!(matches!(e, ErreurStockage::ContexteRefuse), "{e:?}");
    // Le même cabinet, deux fois le même SIREN : refus typé, sans la valeur.
    for (qui, cab, siren) in [
        (m.u_cab_mandate, c1, "100000001"),
        (m.u_cab_sans_mandat, c2, "100000001"),
    ] {
        let e = m
            .stockage
            .creer_dossier(qui, cab, siren, "Doublon FICTIF")
            .await
            .unwrap_err();
        assert!(matches!(e, ErreurStockage::SirenDejaEnregistre), "{e:?}");
        assert!(!e.to_string().contains(siren));
    }
    let e = m
        .stockage
        .creer_dossier(m.u_cab_mandate, c1, "12345678", "Court FICTIF")
        .await
        .unwrap_err();
    assert!(
        matches!(e, ErreurStockage::IdentifiantInvalide { quoi: "SIREN" }),
        "{e:?}"
    );
    // Contrôle positif : un SIREN libre dans le cabinet est accepté.
    m.stockage
        .creer_dossier(m.u_cab_mandate, c1, "500000005", "Libre FICTIF")
        .await
        .unwrap()
        .valider()
        .await
        .unwrap();
}

#[tokio::test]
async fn sec_politique_creation_dossier() {
    let m = monde().await;
    let c1 = cabinet_de(&m, m.u_cab_mandate).await;
    let id = Uuid::new_v4();
    let inserer = "INSERT INTO dossier (id, siren, raison_sociale, cabinet_createur)
        VALUES ($1, '600000006', 'X', $2)";
    // lp_execution, même en posant `lp.dossier_cree` : aucun INSERT sur `dossier`.
    let mut tx = m.base.exec.begin().await.unwrap();
    poser_jeton(&mut tx, m.u_cab_mandate, None, true).await;
    sqlx::query("SELECT set_config('lp.dossier_cree', $1, true)")
        .bind(id.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    let e = sqlx::query(inserer)
        .bind(id)
        .bind(u(c1))
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");
    tx.rollback().await.unwrap();
    // Le propriétaire lui-même n'insère que la ligne désignée par `lp.dossier_cree`.
    let mut tx = m.base.su.begin().await.unwrap();
    let e = sqlx::query(inserer)
        .bind(id)
        .bind(u(c1))
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");
    tx.rollback().await.unwrap();
    let mut tx = m.base.su.begin().await.unwrap();
    sqlx::query("SELECT set_config('lp.dossier_cree', $1, true)")
        .bind(Uuid::new_v4().to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    let e = sqlx::query(inserer)
        .bind(id)
        .bind(u(c1))
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");
    tx.rollback().await.unwrap();
    // Contrôle positif : la ligne désignée passe la politique (annulée ensuite).
    let mut tx = m.base.su.begin().await.unwrap();
    sqlx::query("SELECT set_config('lp.dossier_cree', $1, true)")
        .bind(id.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query(inserer)
        .bind(id)
        .bind(u(c1))
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    // Et la fonction, elle, crée bien pour un membre.
    m.stockage
        .creer_dossier(m.u_cab_mandate, c1, "600000006", "Créé FICTIF")
        .await
        .unwrap()
        .valider()
        .await
        .unwrap();
}

/// Un document chiffré remis à une autre version (ancienne version rejouée), déplacé vers un
/// autre salarié ou vers un autre dossier est refusé au déchiffrement (données associées : dossier,
/// nature, objet, version). Le contenu n'est jamais en clair en base.
#[tokio::test]
async fn sec_document_chiffre_lie_et_illisible_en_base() {
    let m = monde().await;
    ecrire_saisie(&m, m.u_a, m.a, m.etab_a, m.salarie_a, "Siège A").await;
    ecrire_saisie(&m, m.u_b, m.b, m.etab_b, m.salarie_b, "Siège B").await;
    let n = NatureDocument::PaieSalarie;
    let mut tx = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .unwrap();
    tx.ecrire_document(n, m.salarie_a.octets(), 1, &paie("Siège A v2", "2600.00"))
        .await
        .unwrap();
    tx.valider().await.unwrap();
    // Rien en clair.
    let clairs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document_chiffre
         WHERE position(convert_to('PAIE-EN-CLAIR', 'UTF8') IN contenu_chiffre) > 0
            OR position(convert_to('Siège', 'UTF8') IN contenu_chiffre) > 0",
    )
    .par_proprio(&m.base)
    .await
    .unwrap();
    assert_eq!(clairs, 0);
    let lire = |qui: UtilisateurId, d: DossierId, objet: [u8; 16]| {
        let stockage = m.stockage.clone();
        async move {
            let mut tx = stockage
                .ouvrir(ContexteDossier {
                    utilisateur: qui,
                    dossier: d,
                })
                .await
                .unwrap();
            let r = tx.lire_document(n, objet).await;
            tx.annuler().await.unwrap();
            r
        }
    };
    // Contrôle positif : la version 2 se lit.
    assert_eq!(
        lire(m.u_a, m.a, m.salarie_a.octets())
            .await
            .unwrap()
            .unwrap()
            .version,
        2
    );
    // Ancienne version rejouée en version 3 (superutilisateur, hors application).
    sqlx::query(
        "INSERT INTO document_chiffre (dossier_id, nature, objet, version, contenu_chiffre)
         SELECT dossier_id, nature, objet, 3, contenu_chiffre FROM document_chiffre
         WHERE dossier_id = $1 AND version = 1",
    )
    .bind(u(m.a))
    .par_proprio(&m.base)
    .await
    .unwrap();
    assert!(matches!(
        lire(m.u_a, m.a, m.salarie_a.octets()).await,
        Err(ErreurStockage::Dechiffrement)
    ));
    // Chiffré déplacé vers un autre salarié du même dossier, même nature, même version : seul
    // l'objet diffère, et il suffit au refus.
    let mut tx = m
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .unwrap();
    let autre = tx
        .ajouter_salarie(&salarie(m.etab_a, "M002"))
        .await
        .unwrap();
    tx.valider().await.unwrap();
    sqlx::query(
        "INSERT INTO document_chiffre (dossier_id, nature, objet, version, contenu_chiffre)
         SELECT dossier_id, nature, $2, 1, contenu_chiffre FROM document_chiffre
         WHERE dossier_id = $1 AND objet = $3 AND version = 1",
    )
    .bind(u(m.a))
    .bind(u(autre))
    .bind(u(m.salarie_a))
    .par_proprio(&m.base)
    .await
    .unwrap();
    assert!(matches!(
        lire(m.u_a, m.a, autre.octets()).await,
        Err(ErreurStockage::Dechiffrement)
    ));
    // Chiffré de A déplacé sur le salarié de B, dans le dossier B.
    sqlx::query(
        "INSERT INTO document_chiffre (dossier_id, nature, objet, version, contenu_chiffre)
         SELECT $2, nature, $3, 2, contenu_chiffre FROM document_chiffre
         WHERE dossier_id = $1 AND version = 2",
    )
    .bind(u(m.a))
    .bind(u(m.b))
    .bind(u(m.salarie_b))
    .par_proprio(&m.base)
    .await
    .unwrap();
    assert!(matches!(
        lire(m.u_b, m.b, m.salarie_b.octets()).await,
        Err(ErreurStockage::Dechiffrement)
    ));
}

/// R4 : sans le contrôle d'appartenance de `creer_dossier`, la RLS du mandat refuse encore. Le
/// propriétaire (comme dans la fonction) insère le dossier désigné, puis un mandat pour un cabinet
/// dont l'utilisateur du contexte n'est pas membre : la politique `mandat_parties` le refuse.
/// Contrôle positif : pour son propre cabinet, le mandat passe.
#[tokio::test]
async fn sec_creer_dossier_mandat_refuse_par_la_rls() {
    let m = monde().await;
    let c1 = cabinet_de(&m, m.u_cab_mandate).await;
    let c2 = cabinet_de(&m, m.u_cab_sans_mandat).await;
    for (cab, refuse) in [(c2, true), (c1, false)] {
        let id = Uuid::new_v4();
        let mut tx = m.base.su.begin().await.unwrap();
        poser_jeton(&mut tx, m.u_cab_mandate, None, true).await;
        sqlx::query("SELECT set_config('lp.dossier_cree', $1, true)")
            .bind(id.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO dossier (id, siren, raison_sociale, cabinet_createur)
             VALUES ($1, '800000008', 'RLS FICTIF', $2)",
        )
        .bind(id)
        .bind(u(cab))
        .execute(&mut *tx)
        .await
        .unwrap();
        let r = sqlx::query("INSERT INTO mandat (cabinet_id, dossier_id) VALUES ($1, $2)")
            .bind(u(cab))
            .bind(id)
            .execute(&mut *tx)
            .await;
        if refuse {
            let e = r.unwrap_err();
            assert_eq!(code(&e), "42501", "{e}");
            assert!(
                e.to_string().contains("row-level security"),
                "refus de la RLS attendu : {e}"
            );
        } else {
            r.unwrap();
        }
        tx.rollback().await.unwrap();
    }
}

/// `document_chiffre` en ajout seul, prouvé par le comportement : `lp_execution` n'a pas le
/// droit ; le propriétaire (`lp_migrations`, dans le contexte du dossier) et le superutilisateur
/// sont arrêtés par le déclencheur. Limite (S17) : le propriétaire peut désactiver le déclencheur,
/// ce que montre le contrôle positif.
#[tokio::test]
async fn sec_document_chiffre_refuse_modification() {
    let m = monde().await;
    ecrire_saisie(&m, m.u_a, m.a, m.etab_a, m.salarie_a, "Siège A").await;
    let ordres = [
        "UPDATE document_chiffre SET version = 7",
        "DELETE FROM document_chiffre",
        "TRUNCATE document_chiffre",
    ];
    for sql in ordres {
        let mut tx = tx_ctx(&m.base.exec, m.u_a, m.a).await;
        let e = sqlx::query(sql).execute(&mut *tx).await.unwrap_err();
        assert_eq!(code(&e), "42501", "{sql} : {e}");
        tx.rollback().await.unwrap();
    }
    for sql in ordres {
        // Propriétaire, contexte du dossier posé : la ligne lui est visible.
        let mut tx = tx_ctx(&m.base.su, m.u_a, m.a).await;
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM document_chiffre")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(n, 1, "contrôle positif : le propriétaire voit la ligne");
        let e = sqlx::query(sql).execute(&mut *tx).await.unwrap_err();
        assert_eq!(code(&e), "LPA01", "propriétaire, {sql} : {e}");
        tx.rollback().await.unwrap();
        let e = sqlx::query(sql).par_proprio(&m.base).await.unwrap_err();
        assert_eq!(code(&e), "LPA01", "superutilisateur, {sql} : {e}");
    }
    let mut tx = m.base.proprio().await;
    tx.execute("ALTER TABLE document_chiffre DISABLE TRIGGER ajout_seul")
        .await
        .unwrap();
    let r = sqlx::query("DELETE FROM document_chiffre")
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(
        r.rows_affected(),
        1,
        "limite S17 : trigger désactivé, la suppression passe"
    );
    tx.rollback().await.unwrap();
}

// --- Contexte de dossier signé, vérifié en base (ADR-0024) ---------------------------------

/// Erreur SQL de `sql` sous le jeton déjà posé sur `c` : son code.
async fn refus_sql(c: &mut PgConnection, sql: &'static str) -> String {
    let e = sqlx::query(sql).fetch_one(c).await.unwrap_err();
    code(&e)
}

/// La menace de l'issue : une session `lp_execution` compromise pose elle-même le contexte d'un
/// autre dossier avec les anciens paramètres. La base ne les lit plus : rien n'est visible ni
/// insérable. Contrôle positif : sur la même connexion, le jeton signé de B ouvre B.
#[tokio::test]
async fn tenant_contexte_pose_sans_signature_ignore() {
    let m = monde().await;
    let mut c = m.base.connexion("lp_execution").await;
    let mut tx = c.begin().await.unwrap();
    // Session légitime de A, puis l'attaquant tente de basculer sur B.
    poser_jeton(&mut tx, m.u_a, Some(m.a), true).await;
    assert_eq!(visibles(&mut tx, m.a).await, 6);
    sqlx::query(
        "SELECT set_config('lp.utilisateur_id', $1, true), set_config('lp.dossier_id', $2, true)",
    )
    .bind(m.u_b.to_string())
    .bind(m.b.to_string())
    .execute(&mut *tx)
    .await
    .unwrap();
    assert_eq!(visibles(&mut tx, m.b).await, 0, "B reste invisible");
    let e = sqlx::query(INSERER_SALARIE)
        .bind(u(m.b))
        .bind(u(m.etab_b))
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "42501", "{e}");
    tx.rollback().await.unwrap();
    // Sans aucun jeton, les anciens paramètres seuls n'ouvrent rien non plus.
    let mut tx = c.begin().await.unwrap();
    sqlx::query(
        "SELECT set_config('lp.utilisateur_id', $1, true), set_config('lp.dossier_id', $2, true)",
    )
    .bind(m.u_b.to_string())
    .bind(m.b.to_string())
    .execute(&mut *tx)
    .await
    .unwrap();
    assert_eq!(visibles(&mut tx, m.b).await, 0);
    assert_eq!(toutes_visibles(&mut tx).await, 0);
    tx.rollback().await.unwrap();
    // Jeton signé d'utilisateur seul (contexte d'une liste de dossiers), complété à la main par
    // un dossier auquel cet utilisateur a pourtant accès : rien, le jeton seul fait foi.
    let mut tx = c.begin().await.unwrap();
    poser_jeton(&mut tx, m.u_a, None, true).await;
    sqlx::query("SELECT set_config('lp.dossier_id', $1, true)")
        .bind(m.a.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(visibles(&mut tx, m.a).await, 0);
    tx.rollback().await.unwrap();
    // Contrôles positifs, sur la même connexion.
    let mut tx = c.begin().await.unwrap();
    poser_jeton(&mut tx, m.u_a, Some(m.a), true).await;
    assert_eq!(visibles(&mut tx, m.a).await, 6);
    tx.rollback().await.unwrap();
    let mut tx = c.begin().await.unwrap();
    poser_jeton(&mut tx, m.u_b, Some(m.b), true).await;
    assert_eq!(visibles(&mut tx, m.b).await, 6);
    tx.rollback().await.unwrap();
}

/// Un jeton forgé sans la clé est refusé par la base (`LPC01`) : signé par une autre clé,
/// dossier ou utilisateur remplacé dans un jeton valide, signature d'un autre jeton.
/// Contrôle positif : le jeton signé par la bonne clé ouvre B.
#[tokio::test]
async fn tenant_jeton_forge_refuse() {
    let m = monde().await;
    let mut c = m.base.connexion("lp_execution").await;
    let p = pid(&mut c).await;
    let exp = expiration();
    let vrai_a = cle_contexte().jeton(m.u_a, Some(m.a), p, exp);
    let vrai_b = cle_contexte().jeton(m.u_b, Some(m.b), p, exp);
    let (corps_b, signature_b) = vrai_b.rsplit_once(':').unwrap();
    let (_, signature_a) = vrai_a.rsplit_once(':').unwrap();
    let autre_cle = CleContexte::depuis_octets(&[0x25; 32]).jeton(m.u_b, Some(m.b), p, exp);
    let dossier_remplace = vrai_a.replace(&m.a.to_string(), &m.b.to_string());
    let utilisateur_remplace = vrai_a.replace(&m.u_a.to_string(), &m.u_b.to_string());
    let signature_d_un_autre = format!("{corps_b}:{signature_a}");
    let signature_majuscule = format!("{corps_b}:{}", signature_b.to_uppercase());
    let sans_dossier_signe = cle_contexte().jeton(m.u_b, None, p, exp);
    let dossier_ajoute = sans_dossier_signe.replacen("::", &format!(":{}:", m.b), 1);
    for (nom, jeton) in [
        ("autre clé", autre_cle.as_str()),
        ("dossier remplacé", dossier_remplace.as_str()),
        ("utilisateur remplacé", utilisateur_remplace.as_str()),
        ("signature d'un autre jeton", signature_d_un_autre.as_str()),
        ("signature en majuscules", signature_majuscule.as_str()),
        (
            "dossier ajouté à un jeton sans dossier",
            dossier_ajoute.as_str(),
        ),
    ] {
        assert_ne!(jeton, vrai_b, "{nom}");
        let mut tx = c.begin().await.unwrap();
        poser(&mut tx, jeton, true).await;
        assert_eq!(
            refus_sql(&mut tx, "SELECT count(*) FROM salarie").await,
            "LPC01",
            "{nom}"
        );
        tx.rollback().await.unwrap();
    }
    // Contrôle positif : le vrai jeton de B, sur la même connexion.
    let mut tx = c.begin().await.unwrap();
    poser(&mut tx, &vrai_b, true).await;
    assert_eq!(visibles(&mut tx, m.b).await, 6);
    tx.rollback().await.unwrap();
}

/// Un jeton capturé ne sert que dans sa session serveur et avant son expiration.
/// Contrôles positifs : le même jeton dans sa session ; un jeton non expiré.
#[tokio::test]
async fn tenant_jeton_rejoue_refuse() {
    let m = monde().await;
    let mut origine = m.base.connexion("lp_execution").await;
    let mut autre = m.base.connexion("lp_execution").await;
    let p = pid(&mut origine).await;
    assert_ne!(p, pid(&mut autre).await);
    let jeton = cle_contexte().jeton(m.u_a, Some(m.a), p, expiration());
    // Rejoué dans une autre session : refusé.
    let mut tx = autre.begin().await.unwrap();
    poser(&mut tx, &jeton, true).await;
    assert_eq!(
        refus_sql(&mut tx, "SELECT count(*) FROM salarie").await,
        "LPC01"
    );
    tx.rollback().await.unwrap();
    // Contrôle positif : dans sa session d'origine.
    let mut tx = origine.begin().await.unwrap();
    poser(&mut tx, &jeton, true).await;
    assert_eq!(visibles(&mut tx, m.a).await, 6);
    tx.rollback().await.unwrap();
    // Expiré (une seconde avant le début de la transaction) : refusé, même dans sa session.
    let mut tx = origine.begin().await.unwrap();
    let debut: i64 = sqlx::query_scalar("SELECT floor(extract(epoch FROM now()))::bigint")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    let expire = cle_contexte().jeton(m.u_a, Some(m.a), p, debut - 1);
    poser(&mut tx, &expire, true).await;
    assert_eq!(
        refus_sql(&mut tx, "SELECT count(*) FROM salarie").await,
        "LPC01"
    );
    tx.rollback().await.unwrap();
    // Contrôle positif : expiration à la seconde suivante.
    let mut tx = origine.begin().await.unwrap();
    let debut: i64 = sqlx::query_scalar("SELECT ceil(extract(epoch FROM now()))::bigint")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    let limite = cle_contexte().jeton(m.u_a, Some(m.a), p, debut);
    poser(&mut tx, &limite, true).await;
    assert_eq!(visibles(&mut tx, m.a).await, 6);
    tx.rollback().await.unwrap();
}

/// La clé de contexte n'est lisible ni modifiable par aucun rôle applicatif, et seul le
/// propriétaire peut l'installer. Contrôle positif : le propriétaire, lui, la lit.
#[tokio::test]
async fn sec_cle_contexte_illisible() {
    let m = monde().await;
    for role in ["lp_execution", "lp_administration"] {
        let mut c = m.base.connexion(role).await;
        for sql in [
            "SELECT count(*) FROM cle_contexte",
            "SELECT installer_cle_contexte('\\x00'::bytea)",
            "UPDATE cle_contexte SET cle_interne = cle_externe",
            "DELETE FROM cle_contexte",
        ] {
            let e = sqlx::query(sqlx::AssertSqlSafe(sql))
                .execute(&mut c)
                .await
                .unwrap_err();
            assert_eq!(code(&e), "42501", "{role} : {sql} : {e}");
        }
    }
    // Le lanceur refuse d'installer la clé sous un autre rôle que lp_migrations.
    let mut exec = m.base.connexion("lp_execution").await;
    assert!(matches!(
        installer_cle_contexte(&mut exec, &m.base.schema, &cle_contexte()).await,
        Err(ErreurStockage::RoleNonConforme { .. })
    ));
    // Contrôle positif : le propriétaire voit la ligne (une seule).
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM cle_contexte")
        .fetch_one(&m.base.su)
        .await
        .unwrap();
    assert_eq!(n, 1);
    // Une clé de mauvaise taille est refusée par la fonction d'installation.
    let mut migr = m.base.connexion("lp_migrations").await;
    let e = sqlx::query("SELECT installer_cle_contexte($1)")
        .bind(vec![0_u8; 31])
        .execute(&mut migr)
        .await
        .unwrap_err();
    assert_eq!(code(&e), "LPC02", "{e}");
}

/// Une table temporaire `cle_contexte` avec la clé de l'attaquant ne masque pas la vraie :
/// `pg_temp` vient en dernier dans le chemin figé de `contexte_verifie()`. Le droit
/// `TEMPORARY` est accordé le temps du test. Contrôle positif : la table piégée existe bien
/// dans la session de l'attaquant, et le jeton signé par la vraie clé passe.
#[tokio::test]
async fn sec_cle_contexte_table_temporaire_ignoree() {
    let m = monde().await;
    let mut admin = m.base.connexion_admin().await;
    admin
        .execute("DO $$ BEGIN EXECUTE format('GRANT TEMPORARY ON DATABASE %I TO lp_execution', current_database()); END $$")
        .await
        .unwrap();
    let mut c = m.base.connexion("lp_execution").await;
    let cle_attaquant = [0x66_u8; 32];
    let mut ci = vec![0x36_u8; 64];
    let mut ce = vec![0x5c_u8; 64];
    for (i, k) in cle_attaquant.iter().enumerate() {
        ci[i] ^= k;
        ce[i] ^= k;
    }
    c.execute(
        "CREATE TEMPORARY TABLE cle_contexte (id smallint, cle_interne bytea, cle_externe bytea)",
    )
    .await
    .unwrap();
    sqlx::query("INSERT INTO pg_temp.cle_contexte VALUES (1, $1, $2)")
        .bind(&ci)
        .bind(&ce)
        .execute(&mut c)
        .await
        .unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_temp.cle_contexte")
        .fetch_one(&mut c)
        .await
        .unwrap();
    assert_eq!(n, 1, "piège en place");
    let p = pid(&mut c).await;
    let forge = CleContexte::depuis_octets(&cle_attaquant).jeton(m.u_b, Some(m.b), p, expiration());
    let mut tx = c.begin().await.unwrap();
    poser(&mut tx, &forge, true).await;
    let refus = refus_sql(&mut tx, "SELECT count(*) FROM salarie").await;
    tx.rollback().await.unwrap();
    let mut tx = c.begin().await.unwrap();
    poser_jeton(&mut tx, m.u_b, Some(m.b), true).await;
    let positif = visibles(&mut tx, m.b).await;
    tx.rollback().await.unwrap();
    drop(c);
    admin
        .execute("DO $$ BEGIN EXECUTE format('REVOKE TEMPORARY ON DATABASE %I FROM lp_execution', current_database()); END $$")
        .await
        .unwrap();
    assert_eq!(refus, "LPC01");
    assert_eq!(positif, 6);
}

/// Le pool refuse de s'ouvrir si la base n'a pas la même clé de contexte : clé absente, puis
/// autre clé. Après remplacement de la clé (rotation), l'ancienne est refusée et la nouvelle
/// acceptée. Contrôles positifs : la bonne clé ouvre le pool, puis le dossier.
#[tokio::test]
async fn sec_cle_contexte_absente_ou_differente() {
    let m = monde().await;
    let ouvrir = |cle: CleContexte| {
        let schema = m.base.schema.clone();
        async move { Stockage::connecter(options_role("lp_execution"), &schema, kek(), cle, 1).await }
    };
    let refuse = |r: Result<Stockage, ErreurStockage>, motif: &str| match r {
        Err(ErreurStockage::ContexteNonVerifie { motif: m }) => {
            assert!(m.contains(motif), "{m}");
        }
        autre => panic!("refus attendu, obtenu {autre:?}"),
    };
    // Autre clé que celle de la base.
    refuse(
        ouvrir(CleContexte::depuis_octets(&[0x25; 32])).await,
        "signature invalide",
    );
    // Contrôle positif.
    let bon = ouvrir(cle_contexte()).await.unwrap();
    assert!(
        bon.ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
        .is_ok()
    );
    // Clé absente : retirée par le superutilisateur, hors application.
    let mut admin = m.base.connexion_admin().await;
    admin.execute("DELETE FROM cle_contexte").await.unwrap();
    refuse(ouvrir(cle_contexte()).await, "clé de contexte absente");
    // Un pool déjà ouvert : chaque ouverture de transaction est refusée, en échec fermé.
    match bon
        .ouvrir(ContexteDossier {
            utilisateur: m.u_a,
            dossier: m.a,
        })
        .await
    {
        Err(ErreurStockage::ContexteNonVerifie { .. }) => {}
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
    // Rotation : nouvelle clé installée par lp_migrations.
    let nouvelle = || CleContexte::depuis_octets(&[0x26; 32]);
    let mut migr = m.base.connexion("lp_migrations").await;
    installer_cle_contexte(&mut migr, &m.base.schema, &nouvelle())
        .await
        .unwrap();
    refuse(ouvrir(cle_contexte()).await, "signature invalide");
    let apres = ouvrir(nouvelle()).await.unwrap();
    assert!(
        apres
            .ouvrir(ContexteDossier {
                utilisateur: m.u_a,
                dossier: m.a,
            })
            .await
            .is_ok()
    );
    // Remise de la clé du monde, pour la fin du test.
    installer_cle_contexte(&mut migr, &m.base.schema, &cle_contexte())
        .await
        .unwrap();
}

/// Liste blanche, sur un vrai PostgreSQL : un droit de lecture de la clé de contexte, ou
/// d'exécution de son installation, accordé à lp_execution est refusé ; sa politique ouverte à
/// lp_execution aussi. Contrôle positif : après retrait, le rôle est conforme.
#[tokio::test]
async fn sec_liste_blanche_cle_contexte() {
    let m = monde().await;
    ecart_detecte(
        &m,
        "lp_execution",
        "GRANT SELECT ON {s}.cle_contexte TO lp_execution",
        "REVOKE SELECT ON {s}.cle_contexte FROM lp_execution",
        "privilège en trop : SELECT sur {s}.cle_contexte",
    )
    .await;
    ecart_detecte(
        &m,
        "lp_execution",
        "GRANT EXECUTE ON FUNCTION {s}.installer_cle_contexte(bytea) TO lp_execution",
        "REVOKE EXECUTE ON FUNCTION {s}.installer_cle_contexte(bytea) FROM lp_execution",
        "droit EXECUTE en trop : {s}.installer_cle_contexte",
    )
    .await;
    ecart_detecte(
        &m,
        "lp_execution",
        "ALTER POLICY cle_contexte_proprietaire ON {s}.cle_contexte TO lp_execution, lp_migrations",
        "ALTER POLICY cle_contexte_proprietaire ON {s}.cle_contexte TO lp_migrations",
        "politique cle_contexte_proprietaire sur {s}.cle_contexte : rôles",
    )
    .await;
}
