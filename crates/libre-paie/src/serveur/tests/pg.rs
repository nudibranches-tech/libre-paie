//! Le serveur sur le dépôt PostgreSQL (`postgres.rs`), contre le conteneur jetable du harnais de
//! `paie-stockage` (`tests/commun/conteneur.rs`). Compilé avec la fonction `test-pg` seulement,
//! lancé par `just test-pg`.
//!
//! Le superutilisateur du conteneur ne sert qu'à préparer (cabinets, utilisateurs, rôles : ce que
//! l'application ne crée pas) et à constater (chiffrés en base). Tout le reste passe par le
//! routeur, connecté en `lp_execution`, RLS forcée.

use std::sync::atomic::{AtomicU32, Ordering};

use axum::Router;
use axum::http::StatusCode;
use paie_stockage::{Kek, NomSchema, Stockage, appliquer_migrations};
use paie_types::CabinetId;
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{Connection, Executor, PgConnection};

#[path = "../../../../paie-stockage/tests/commun/conteneur.rs"]
mod conteneur;

use conteneur::{execution, grappe, options_role, options_su};

use super::saisie::{envoyer, etablissement_de, fiche, paires, saisir_tout};
use super::{auth_pour, garde_locale, get};
use crate::serveur::postgres::DepotPostgres;
use crate::serveur::saisie::tests::DOSSIER_OK;
use crate::serveur::{UTILISATEUR_DEMO, config, demo, routeur};

/// Une base à la fois dans ce processus (la liste blanche parcourt tous les schémas).
static SERIE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const CABINET_A: &str = "0a0a0a0a-0a0a-0a0a-0a0a-0a0a0a0a0a0a";
const CABINET_B: &str = "0b0b0b0b-0b0b-0b0b-0b0b-0b0b0b0b0b0b";
const A: CabinetId = CabinetId::depuis_octets([0x0a; 16]);
const B: CabinetId = CabinetId::depuis_octets([0x0b; 16]);
/// Gestionnaire du cabinet A (l'utilisateur de la démonstration locale).
const U_A: &str = UTILISATEUR_DEMO;
/// Gestionnaire du cabinet B.
const U_B: &str = "0b0b0b0b-0000-4000-8000-000000000002";
/// Utilisateur présent en base, sans aucune appartenance.
const U_X: &str = "0c0c0c0c-0000-4000-8000-000000000003";

struct Base {
    schema: NomSchema,
    admin: PgPool,
    stockage: Stockage,
    serie: Option<tokio::sync::MutexGuard<'static, ()>>,
}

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

/// Schéma neuf, migré en `lp_migrations`, amorcé en superutilisateur : cabinets A et B, leurs
/// gestionnaires, et un utilisateur sans rôle. Aucun dossier.
async fn base() -> Base {
    let serie = SERIE.lock().await;
    static N: AtomicU32 = AtomicU32::new(0);
    let schema = NomSchema::new(&format!(
        "lp_s_{}_{}",
        execution(),
        N.fetch_add(1, Ordering::SeqCst)
    ))
    .unwrap();
    let mut migr = PgConnection::connect_with(&options_role("lp_migrations"))
        .await
        .unwrap();
    assert_eq!(
        appliquer_migrations(&mut migr, &schema).await.unwrap(),
        vec![1, 2, 3, 4]
    );
    migr.close().await.unwrap();
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(options_su(grappe()).options([("search_path", schema.search_path())]))
        .await
        .unwrap();
    let amorce = format!(
        "INSERT INTO cabinet (id, denomination) VALUES ('{CABINET_A}', 'Cabinet A (fictif)'), ('{CABINET_B}', 'Cabinet B (fictif)');
         INSERT INTO utilisateur (id, sujet_oidc) VALUES ('{U_A}', 'u-a'), ('{U_B}', 'u-b'), ('{U_X}', 'u-x');
         INSERT INTO appartenance (utilisateur_id, cabinet_id, role) VALUES
             ('{U_A}', '{CABINET_A}', 'cabinet_gestionnaire'), ('{U_B}', '{CABINET_B}', 'cabinet_gestionnaire');"
    );
    admin.execute(sqlx::AssertSqlSafe(amorce)).await.unwrap();
    let stockage = Stockage::connecter(
        options_role("lp_execution"),
        &schema,
        Kek::depuis_octets(&[0x42; 32]),
        2,
    )
    .await
    .unwrap();
    Base {
        schema,
        admin,
        stockage,
        serie: Some(serie),
    }
}

/// Routeur sur le dépôt PostgreSQL, session de `utilisateur` habilité gestionnaire de `cabinet`
/// dans l'annuaire (l'annuaire ne fait qu'autoriser : la base revérifie).
fn routeur_pg(b: &Base, cabinet: CabinetId, utilisateur: &str) -> Router {
    routeur(
        super::etat(DepotPostgres::nouveau(b.stockage.clone())),
        auth_pour(cabinet, utilisateur),
        garde_locale(),
    )
}

async fn compter(b: &Base, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(&b.admin).await.unwrap()
}

/// De la saisie au bulletin sur PostgreSQL : mêmes entrées que le bulletin de référence 02,
/// données persistées (un routeur neuf les relit), identité chiffrée en base.
#[tokio::test]
async fn tenant_pg_saisie_de_bout_en_bout() {
    let b = base().await;
    let r = routeur_pg(&b, A, U_A);
    let (d, s) = saisir_tout(&r).await;
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/variables/{s}/confirmer"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/calcul"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    // Un serveur neuf (nouveau dépôt, même base) relit tout : rien n'est gardé en mémoire.
    let neuf = routeur_pg(&b, A, U_A);
    let (st, bulletin) = get(&neuf, &format!("/dossiers/{d}/salaries/{s}/bulletin")).await;
    assert_eq!(st, StatusCode::OK, "{bulletin}");
    assert!(bulletin.contains("Net à payer au salarié") && bulletin.contains("FICTIF Camille"));
    let (attendues, _) = demo::lire_cas("02-etam-35h-au-smic").unwrap();
    let empreinte = paie_moteur::empreinte_entrees(&attendues).unwrap();
    let (_, controle) = get(&neuf, &format!("/dossiers/{d}/controle?salarie={s}")).await;
    assert!(
        controle.contains(&empreinte.to_string()),
        "entrées = cas 02"
    );
    // Pas de bandeau « démonstration » sur des données saisies dans le stockage (R3).
    assert!(!bulletin.contains("Démonstration : données fictives"));
    // Une modification remet la paie en saisie dans la même transaction (R1) : plus de bulletin.
    let etab = etablissement_de(&neuf, &d).await;
    let modif = fiche(&etab, &[("salaire_base", "2000,00")]);
    let (st, _, _) = envoyer(
        &neuf,
        &format!("/dossiers/{d}/salaries/{s}/modifier"),
        &paires(&modif),
    )
    .await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    assert_eq!(
        get(&neuf, &format!("/dossiers/{d}/salaries/{s}/bulletin"))
            .await
            .0,
        StatusCode::CONFLICT
    );
    // Identité chiffrée : ni le NIR ni le nom en clair dans la table.
    assert_eq!(
        compter(
            &b,
            "SELECT count(*) FROM salarie WHERE position(convert_to('180019999999940', 'UTF8') IN nir_chiffre) > 0
                OR position(convert_to('Fictif', 'UTF8') IN nom_chiffre) > 0"
        )
        .await,
        0
    );
    assert_eq!(
        compter(&b, "SELECT count(*) FROM salarie").await,
        1,
        "contrôle positif"
    );
    // Fiche de paie chiffrée (B1) : ni le salaire, ni l'emploi, ni la position en clair ;
    // aucune colonne de paie en clair dans le schéma.
    assert_eq!(
        compter(
            &b,
            "SELECT count(*) FROM document_chiffre WHERE
                position(convert_to('1897.39', 'UTF8') IN contenu_chiffre) > 0
                OR position(convert_to('2000.00', 'UTF8') IN contenu_chiffre) > 0
                OR position(convert_to('Technicien', 'UTF8') IN contenu_chiffre) > 0
                OR position(convert_to('151.67', 'UTF8') IN contenu_chiffre) > 0"
        )
        .await,
        0
    );
    // Et dans tout le schéma : aucune colonne texte, jsonb ou binaire ne porte le salaire,
    // l'emploi, le NIR ni le nom (recherche sur chaque colonne de chaque table).
    let colonnes: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT table_name::text, column_name::text, data_type::text
         FROM information_schema.columns
         WHERE table_schema = $1 AND data_type IN ('text', 'jsonb', 'bytea', 'character varying')",
    )
    .bind(b.schema.nom())
    .fetch_all(&b.admin)
    .await
    .unwrap();
    assert!(colonnes.len() > 20, "contrôle positif : colonnes relevées");
    for (table, colonne, type_) in &colonnes {
        let expr = if type_ == "bytea" {
            format!("encode(\"{colonne}\", 'escape')")
        } else {
            format!("\"{colonne}\"::text")
        };
        for clair in [
            "1897.39",
            "1897,39",
            "2000.00",
            "Technicien",
            "180019999999940",
            "Fictif",
        ] {
            let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT count(*) FROM \"{table}\" WHERE position($1 IN {expr}) > 0"
            )))
            .bind(clair)
            .fetch_one(&b.admin)
            .await
            .unwrap();
            assert_eq!(n, 0, "{clair:?} en clair dans {table}.{colonne}");
        }
    }
    assert_eq!(
        compter(
            &b,
            "SELECT count(*) FROM document_chiffre WHERE nature = 'paie_salarie'"
        )
        .await,
        3,
        "contrôle positif : création, confirmation, modification : chaque état est une version"
    );
}

/// Le cabinet B ne voit, ne lit, ni ne modifie rien du dossier de A, par aucune route ; A le peut.
#[tokio::test]
async fn tenant_pg_un_cabinet_ne_voit_ni_ne_modifie_l_autre() {
    let b = base().await;
    let r_a = routeur_pg(&b, A, U_A);
    let r_b = routeur_pg(&b, B, U_B);
    let (d, s) = saisir_tout(&r_a).await;
    let (_, liste_b) = get(&r_b, "/").await;
    assert!(!liste_b.contains("Société Saisie Exemple"));
    for uri in [
        format!("/dossiers/{d}"),
        format!("/dossiers/{d}/variables"),
        format!("/dossiers/{d}/controle"),
        format!("/dossiers/{d}/modifier"),
        format!("/dossiers/{d}/salaries/{s}"),
        format!("/dossiers/{d}/salaries/{s}/modifier"),
    ] {
        assert_eq!(get(&r_b, &uri).await.0, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(
            get(&r_a, &uri).await.0,
            StatusCode::OK,
            "contrôle positif {uri}"
        );
    }
    let etab = etablissement_de(&r_a, &d).await;
    let fiche = fiche(&etab, &[("salaire_base", "9999,00")]);
    let fiche = paires(&fiche);
    for uri in [
        format!("/dossiers/{d}/salaries/{s}/modifier"),
        format!("/dossiers/{d}/variables/{s}/confirmer"),
        format!("/dossiers/{d}/calcul"),
    ] {
        assert_eq!(
            envoyer(&r_b, &uri, &fiche).await.0,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    assert_eq!(
        envoyer(&r_b, &format!("/dossiers/{d}/modifier"), DOSSIER_OK)
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    // Rien n'a bougé : la fiche n'est ni modifiée ni confirmée.
    let (_, page_a) = get(&r_a, &format!("/dossiers/{d}/variables")).await;
    assert!(page_a.contains("0 salarié confirmé sur 1"));
    // Contrôle positif : A modifie par la même route.
    let (st, _, _) = envoyer(
        &r_a,
        &format!("/dossiers/{d}/salaries/{s}/modifier"),
        &fiche,
    )
    .await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    // Unicité du SIREN par cabinet (B2) : B crée son propre dossier du même SIREN, sans rien
    // apprendre de celui de A, et ne voit que le sien.
    let (st, lieu, _) = envoyer(&r_b, "/dossiers", DOSSIER_OK).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let d_b = lieu.unwrap().trim_start_matches("/dossiers/").to_owned();
    assert_ne!(d_b, d);
    assert_eq!(
        get(&r_a, &format!("/dossiers/{d_b}")).await.0,
        StatusCode::NOT_FOUND
    );
    // Le même cabinet ne le crée pas deux fois (contrôle positif du refus).
    let (st, _, corps) = envoyer(&r_b, "/dossiers", DOSSIER_OK).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(corps.contains("SIREN déjà enregistré dans ce cabinet"));
}

/// L'annuaire ne suffit pas : un utilisateur que l'annuaire dit gestionnaire de A, mais sans
/// appartenance en base, ne lit ni ne crée rien. Contrôle positif : le membre réel crée.
#[tokio::test]
async fn tenant_pg_membre_absent_de_la_base() {
    let b = base().await;
    let intrus = routeur_pg(&b, A, U_X);
    assert_ne!(get(&intrus, "/").await.0, StatusCode::OK);
    let (st, _, _) = envoyer(&intrus, "/dossiers", DOSSIER_OK).await;
    assert!(!st.is_success() && !st.is_redirection(), "{st}");
    assert_eq!(compter(&b, "SELECT count(*) FROM dossier").await, 0);
    let membre = routeur_pg(&b, A, U_A);
    assert_eq!(get(&membre, "/").await.0, StatusCode::OK);
    assert_eq!(
        envoyer(&membre, "/dossiers", DOSSIER_OK).await.0,
        StatusCode::SEE_OTHER
    );
    assert_eq!(compter(&b, "SELECT count(*) FROM dossier").await, 1);
    // Un identifiant d'annuaire qui n'est pas un UUID est refusé (aucune correspondance devinée).
    let mal_forme = routeur_pg(&b, A, "gestionnaire-sans-uuid");
    assert_ne!(get(&mal_forme, "/").await.0, StatusCode::OK);
}

/// Un utilisateur membre de deux cabinets en base, dont la session vaut pour B, ne lit pas un
/// dossier mandaté à A : le dépôt vérifie le cabinet du tenant avant d'ouvrir la transaction (la
/// RLS seule l'aurait laissé passer). Contrôle positif : la même personne, en session A, le lit.
#[tokio::test]
async fn tenant_pg_utilisateur_de_deux_cabinets() {
    let b = base().await;
    let r_a = routeur_pg(&b, A, U_A);
    let (d, s) = saisir_tout(&r_a).await;
    b.admin
        .execute(sqlx::AssertSqlSafe(format!(
            "INSERT INTO appartenance (utilisateur_id, cabinet_id, role) VALUES ('{U_A}', '{CABINET_B}', 'cabinet_gestionnaire')"
        )))
        .await
        .unwrap();
    let en_b = routeur_pg(&b, B, U_A);
    for uri in [
        format!("/dossiers/{d}"),
        format!("/dossiers/{d}/salaries/{s}"),
        format!("/dossiers/{d}/salaries/{s}/modifier"),
    ] {
        assert_eq!(get(&en_b, &uri).await.0, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(
            get(&r_a, &uri).await.0,
            StatusCode::OK,
            "contrôle positif {uri}"
        );
    }
    let (_, liste) = get(&en_b, "/").await;
    assert!(!liste.contains("Société Saisie Exemple"));
}

/// Un matricule déjà présent (casse ignorée) est refusé, et le salarié n'est pas créé.
#[tokio::test]
async fn tenant_pg_matricule_en_double_refuse() {
    let b = base().await;
    let r = routeur_pg(&b, A, U_A);
    let (d, _) = saisir_tout(&r).await;
    let etab = etablissement_de(&r, &d).await;
    let mut champs = vec![
        ("nom", "Autre".to_owned()),
        ("prenoms", "Dominique".to_owned()),
        ("nir", "180019999999940".to_owned()),
    ];
    champs.extend(fiche(&etab, &[("matricule", "s-0001")]));
    let (st, _, corps) = envoyer(&r, &format!("/dossiers/{d}/salaries"), &paires(&champs)).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(corps.contains("matricule déjà présent"));
    assert_eq!(compter(&b, "SELECT count(*) FROM salarie").await, 1);
    // Contrôle positif : un autre matricule est accepté.
    champs.retain(|(k, _)| *k != "matricule");
    champs.push(("matricule", "S-0002".to_owned()));
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/salaries"), &paires(&champs)).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    assert_eq!(compter(&b, "SELECT count(*) FROM salarie").await, 2);
}

/// Un mandat révoqué en base coupe l'accès au dossier, quoi que dise l'annuaire.
#[tokio::test]
async fn tenant_pg_mandat_revoque() {
    let b = base().await;
    let r = routeur_pg(&b, A, U_A);
    let (d, _) = saisir_tout(&r).await;
    assert_eq!(
        get(&r, &format!("/dossiers/{d}")).await.0,
        StatusCode::OK,
        "contrôle positif"
    );
    b.admin
        .execute("UPDATE mandat SET revoque_le = now()")
        .await
        .unwrap();
    assert_eq!(
        get(&r, &format!("/dossiers/{d}")).await.0,
        StatusCode::NOT_FOUND
    );
    let (_, liste) = get(&r, "/").await;
    assert!(!liste.contains("Société Saisie Exemple"));
}

/// Au démarrage, le dépôt n'ouvre que si le rôle connecté est le rôle d'exécution conforme : la
/// même configuration avec l'URL du propriétaire des tables est refusée.
#[tokio::test]
async fn sec_pg_demarrage_verifie_le_role() {
    use std::io::Write as _;
    use std::os::unix::fs::PermissionsExt as _;
    let b = base().await;
    let dossier = tempfile::tempdir().unwrap();
    let kek = dossier.path().join("kek");
    let mut f = std::fs::File::create(&kek).unwrap();
    f.write_all("42".repeat(32).as_bytes()).unwrap();
    std::fs::set_permissions(&kek, std::fs::Permissions::from_mode(0o600)).unwrap();
    let g = grappe();
    let url = |role: &str| {
        format!(
            "postgres://{role}:{}@127.0.0.1:{}/{}?sslmode=disable",
            g.mdp_roles,
            g.port,
            conteneur::BASE
        )
    };
    let cfg = |role: &str| {
        let vars = [
            ("LIBRE_PAIE_DEPOT", "postgresql".to_owned()),
            ("LIBRE_PAIE_DATABASE_URL", url(role)),
            ("LIBRE_PAIE_KEK_FILE", kek.display().to_string()),
            ("LIBRE_PAIE_SCHEMA", b.schema.nom().to_owned()),
            ("LIBRE_PAIE_DB_TLS", "desactive_boucle_locale".to_owned()),
        ];
        match config::lire_config(
            &|k| vars.iter().find(|(x, _)| *x == k).map(|(_, v)| v.clone()),
            &|_| Err(std::io::Error::other("sans objet")),
        )
        .unwrap()
        {
            config::ConfigDepot::Postgresql(p) => p,
            config::ConfigDepot::Memoire => panic!("postgresql attendu"),
        }
    };
    assert!(
        crate::serveur::connecter_postgres(&cfg("lp_execution"))
            .await
            .is_ok(),
        "contrôle positif : rôle d'exécution conforme"
    );
    let refus = crate::serveur::connecter_postgres(&cfg("lp_migrations"))
        .await
        .unwrap_err();
    assert!(refus.contains("rôle d'exécution refusé"), "{refus}");
    assert!(
        !refus.contains(&g.mdp_roles),
        "aucun secret dans le message"
    );
}

/// Congés et DSN d'essai sur PostgreSQL : les méthodes du dépôt ne servent que le dossier du
/// cabinet du tenant ; le compte de congés est chiffré, versionné (écriture concurrente refusée)
/// et relu à l'identique. Contrôle positif : le cabinet A lit et écrit son compte.
#[tokio::test]
async fn tenant_pg_conges_et_dsn() {
    use crate::serveur::depot::{Depot, ErreurDepot, Tenant};
    use crate::serveur::documents::ParametrageStocke;
    use paie_stockage::{ContexteDossier, NatureDocument};

    let b = base().await;
    let r = routeur_pg(&b, A, U_A);
    let (d, s) = saisir_tout(&r).await;
    let depot = DepotPostgres::nouveau(b.stockage.clone());
    let ua = crate::serveur::auth::autorisation::UtilisateurId::nouveau(U_A).unwrap();
    let ub = crate::serveur::auth::autorisation::UtilisateurId::nouveau(U_B).unwrap();
    let ta = Tenant::nouveau(A, ua);
    let tb = Tenant::nouveau(B, ub);
    let demo_ = super::cabinet();
    let (_, modele) = demo_.comptes.iter().next().unwrap();
    let parametrage = demo_.conges.values().next().unwrap().clone();

    // Rien de saisi : None, sans erreur.
    assert!(depot.parametres_dsn(&ta, &d).await.unwrap().is_none());
    assert!(depot.parametrage_conges(&ta, &d).await.unwrap().is_none());
    assert!(depot.compte_conges(&ta, &d, &s).await.unwrap().is_none());

    // Paramétrage des congés écrit par le stockage (aucun écran ne le saisit encore).
    let id_d =
        paie_types::DossierId::depuis_octets(crate::serveur::postgres::uuid_octets(&d).unwrap());
    let mut tx = b
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: paie_stockage::UtilisateurId::depuis_texte(U_A).unwrap(),
            dossier: id_d,
        })
        .await
        .unwrap();
    let json = serde_json::to_vec(&ParametrageStocke::depuis(&parametrage)).unwrap();
    tx.ecrire_document(NatureDocument::ParametrageConges, id_d.octets(), 0, &json)
        .await
        .unwrap();
    // DSN : un document illisible est refusé (échec fermé), jamais lu comme vide.
    tx.ecrire_document(NatureDocument::ParametresDsn, id_d.octets(), 0, b"{}")
        .await
        .unwrap();
    tx.valider().await.unwrap();
    let relu = depot.parametrage_conges(&ta, &d).await.unwrap().unwrap();
    assert_eq!(relu.config, parametrage.config);
    assert!(matches!(
        depot.parametres_dsn(&ta, &d).await,
        Err(ErreurDepot::Indisponible { .. })
    ));

    // Compte de congés : version 0 → 1, relu à l'identique ; version périmée refusée.
    let compte = crate::serveur::depot::CompteConges {
        version: 0,
        ..modele.clone()
    };
    depot
        .enregistrer_compte_conges(&ta, &d, &s, compte.clone())
        .await
        .unwrap();
    let lu = depot.compte_conges(&ta, &d, &s).await.unwrap().unwrap();
    assert_eq!(lu.version, 1);
    assert_eq!(
        lu,
        crate::serveur::depot::CompteConges {
            version: 1,
            ..compte.clone()
        }
    );
    assert!(matches!(
        depot
            .enregistrer_compte_conges(&ta, &d, &s, compte.clone())
            .await,
        Err(ErreurDepot::Concurrence { .. })
    ));

    // Le cabinet B : rien, par aucune des quatre méthodes.
    assert!(matches!(
        depot.parametres_dsn(&tb, &d).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert!(matches!(
        depot.parametrage_conges(&tb, &d).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert!(matches!(
        depot.compte_conges(&tb, &d, &s).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert!(matches!(
        depot
            .enregistrer_compte_conges(&tb, &d, &s, lu.clone())
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    // Contrôle positif : A écrit la version suivante.
    depot
        .enregistrer_compte_conges(&ta, &d, &s, lu.clone())
        .await
        .unwrap();
    assert_eq!(
        depot
            .compte_conges(&ta, &d, &s)
            .await
            .unwrap()
            .unwrap()
            .version,
        2
    );
    // Salarié inconnu du dossier : introuvable.
    assert!(matches!(
        depot
            .compte_conges(&ta, &d, "00000000-0000-4000-8000-000000000000")
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    // Chiffré : les dates des demandes ne sont pas en clair.
    if let Some(dem) = compte.demandes.first() {
        let debut = paie_moteur::nombre::ecrire_date(dem.demande.periode.debut);
        let n: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM document_chiffre
             WHERE position(convert_to($1, 'UTF8') IN contenu_chiffre) > 0",
        )
        .bind(debut)
        .fetch_one(&b.admin)
        .await
        .unwrap();
        assert_eq!(n, 0);
    }
}

/// `enregistrer_contrats_psc` au niveau du dépôt PostgreSQL (P1) : le cabinet B, et l'utilisateur
/// membre des deux cabinets connecté au titre de B, reçoivent « introuvable » et n'écrivent rien ;
/// le cabinet A écrit ses contrats (contrôle positif), relus chiffrés et intacts.
#[tokio::test]
async fn tenant_pg_contrats_psc() {
    use crate::serveur::auth::autorisation::UtilisateurId as IdAnnuaire;
    use crate::serveur::depot::{Depot, ErreurDepot, Tenant};

    let b = base().await;
    let r = routeur_pg(&b, A, U_A);
    let (d, _) = saisir_tout(&r).await;
    let depot = DepotPostgres::nouveau(b.stockage.clone());
    let ta = Tenant::nouveau(A, IdAnnuaire::nouveau(U_A).unwrap());
    let tb = Tenant::nouveau(B, IdAnnuaire::nouveau(U_B).unwrap());
    let mut contrats = depot.dossier(&ta, &d).await.unwrap().contrats_psc.unwrap();
    let versions = || async {
        compter(
            &b,
            "SELECT count(*) FROM document_chiffre WHERE nature = 'contrats_psc'",
        )
        .await
    };
    assert_eq!(versions().await, 1);
    contrats.reference = "Contrats PIRATES".to_owned();
    // Cabinet B : introuvable.
    assert!(matches!(
        depot.enregistrer_contrats_psc(&tb, &d, &contrats).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    // Utilisateur membre des deux cabinets en base, connecté au titre de B : introuvable aussi
    // (la RLS seule l'aurait laissé passer, le double contrôle du cabinet l'arrête).
    b.admin
        .execute(sqlx::AssertSqlSafe(format!(
            "INSERT INTO appartenance (utilisateur_id, cabinet_id, role) VALUES ('{U_A}', '{CABINET_B}', 'cabinet_gestionnaire')"
        )))
        .await
        .unwrap();
    let ta_en_b = Tenant::nouveau(B, IdAnnuaire::nouveau(U_A).unwrap());
    assert!(matches!(
        depot
            .enregistrer_contrats_psc(&ta_en_b, &d, &contrats)
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert_eq!(versions().await, 1, "rien n'est écrit");
    assert_ne!(
        depot
            .dossier(&ta, &d)
            .await
            .unwrap()
            .contrats_psc
            .unwrap()
            .reference,
        "Contrats PIRATES"
    );
    // Contrôle positif : A écrit la version suivante, relue à l'identique.
    contrats.reference = "Contrats A bis (fictifs)".to_owned();
    depot
        .enregistrer_contrats_psc(&ta, &d, &contrats)
        .await
        .unwrap();
    assert_eq!(versions().await, 2);
    assert_eq!(
        depot.dossier(&ta, &d).await.unwrap().contrats_psc.unwrap(),
        contrats
    );
}

/// Démonstration amorcée **par le dépôt PostgreSQL** (`stockage amorcer-demo`) ; parcours du
/// congé de TEST Chloé (Gamma, octobre 2026) : bulletin du cas 07 (indemnité 744,00 €, absence
/// 590,91 €, net 1 994,72 €), puis clôture par la route, non rejouable. Tout passe par le chemin
/// PostgreSQL (documents chiffrés).
#[tokio::test]
async fn tenant_pg_demonstration_conges_et_cloture() {
    use crate::serveur::auth::autorisation::UtilisateurId as IdAnnuaire;
    use crate::serveur::depot::{Depot, Tenant};

    let b = base().await;
    let depot = DepotPostgres::nouveau(b.stockage.clone());
    let ta = Tenant::nouveau(A, IdAnnuaire::nouveau(U_A).unwrap());
    let n = crate::serveur::amorce::amorcer(&depot, &ta, &super::cabinet())
        .await
        .unwrap();
    assert_eq!(n, super::cabinet().dossiers.len());
    // Pas de double amorçage : refus explicite, avant toute écriture.
    let avant = compter(&b, "SELECT count(*) FROM dossier").await;
    let e = crate::serveur::amorce::amorcer(&depot, &ta, &super::cabinet())
        .await
        .unwrap_err();
    assert!(
        matches!(&e, crate::serveur::depot::ErreurDepot::Refuse { motif } if motif.contains("déjà des dossiers")),
        "{e:?}"
    );
    assert_eq!(compter(&b, "SELECT count(*) FROM dossier").await, avant);
    let gamma = depot
        .dossiers(&ta)
        .await
        .unwrap()
        .into_iter()
        .find(|d| d.raison_sociale.contains("Gamma"))
        .unwrap()
        .code;
    let salaries = depot.salaries(&ta, &gamma).await.unwrap();
    let chloe = salaries
        .iter()
        .find(|s| s.nom.contains("Chloé"))
        .unwrap()
        .code
        .clone();
    let r = routeur_pg(&b, A, U_A);
    for s in &salaries {
        let (st, _, _) = envoyer(
            &r,
            &format!("/dossiers/{gamma}/variables/{}/confirmer", s.code),
            &[],
        )
        .await;
        assert_eq!(st, StatusCode::SEE_OTHER);
    }
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{gamma}/calcul"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let (st, page) = get(&r, &format!("/dossiers/{gamma}/salaries/{chloe}/bulletin")).await;
    assert_eq!(st, StatusCode::OK, "{page}");
    let texte = page.replace(['\u{a0}', '\u{202f}'], " ");
    for attendu in ["744,00", "590,91", "1 994,72", "12/10/2026", "16/10/2026"] {
        assert!(texte.contains(attendu), "{attendu} absent");
    }
    // Compteurs de congés lus sur PostgreSQL.
    let (st, conges) = get(&r, &format!("/dossiers/{gamma}/salaries/{chloe}/conges")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(conges.contains("Chloé"));
    // Clôture par la route, puis refusée une seconde fois (non rejouable).
    let (st, _, corps) = envoyer(&r, &format!("/dossiers/{gamma}/cloture"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER, "{corps}");
    assert_eq!(depot.clotures(&ta, &gamma).await.unwrap().len(), 1);
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{gamma}/cloture"), &[]).await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(depot.clotures(&ta, &gamma).await.unwrap().len(), 1);
    // Chiffré : le nom de la salariée n'est nulle part en clair.
    assert_eq!(
        compter(
            &b,
            "SELECT count(*) FROM document_chiffre WHERE position(convert_to('Chloé', 'UTF8') IN contenu_chiffre) > 0"
        )
        .await,
        0
    );
}

/// Clôture PostgreSQL au niveau du dépôt : isolation (cabinet B, utilisateur de deux cabinets),
/// période vérifiée, non rejouable, atomique (un compte périmé annule tout), et deux clôtures
/// concurrentes dont une seule passe. Contrôles positifs.
#[tokio::test]
async fn tenant_pg_cloture() {
    use crate::serveur::auth::autorisation::UtilisateurId as IdAnnuaire;
    use crate::serveur::depot::{Cloture, CompteConges, Depot, ErreurDepot, Tenant};

    let b = base().await;
    let r = routeur_pg(&b, A, U_A);
    let (d, s) = saisir_tout(&r).await;
    let depot = DepotPostgres::nouveau(b.stockage.clone());
    let ta = Tenant::nouveau(A, IdAnnuaire::nouveau(U_A).unwrap());
    let tb = Tenant::nouveau(B, IdAnnuaire::nouveau(U_B).unwrap());
    let modele = super::cabinet().comptes.values().next().unwrap().clone();
    let compte = CompteConges {
        version: 0,
        ..modele
    };
    let periode = depot.dossier(&ta, &d).await.unwrap().periode;
    let cloture = Cloture {
        periode,
        le: paie_moteur::nombre::lire_date("2026-12-31").unwrap(),
        par: U_A.to_owned(),
        salaries: Vec::new(),
    };
    let introuvable =
        |r: Result<(), ErreurDepot>| matches!(r, Err(ErreurDepot::Introuvable { .. }));
    // Cabinet B, et utilisateur membre des deux cabinets au titre de B : introuvable.
    assert!(matches!(
        depot.clotures(&tb, &d).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert!(introuvable(
        depot
            .cloturer(&tb, &d, cloture.clone(), vec![(s.clone(), compte.clone())])
            .await
    ));
    b.admin
        .execute(sqlx::AssertSqlSafe(format!(
            "INSERT INTO appartenance (utilisateur_id, cabinet_id, role) VALUES ('{U_A}', '{CABINET_B}', 'cabinet_gestionnaire')"
        )))
        .await
        .unwrap();
    let ta_en_b = Tenant::nouveau(B, IdAnnuaire::nouveau(U_A).unwrap());
    assert!(introuvable(
        depot
            .cloturer(
                &ta_en_b,
                &d,
                cloture.clone(),
                vec![(s.clone(), compte.clone())]
            )
            .await
    ));
    // Période autre que celle du dossier : refusée.
    let autre = Cloture {
        periode: periode.precedente().unwrap(),
        ..cloture.clone()
    };
    assert!(matches!(
        depot.cloturer(&ta, &d, autre, Vec::new()).await,
        Err(ErreurDepot::Concurrence { .. })
    ));
    // Atomique : un compte de version périmée annule toute la clôture.
    let perime = CompteConges {
        version: 7,
        ..compte.clone()
    };
    assert!(matches!(
        depot
            .cloturer(&ta, &d, cloture.clone(), vec![(s.clone(), perime)])
            .await,
        Err(ErreurDepot::Concurrence { .. })
    ));
    assert!(depot.clotures(&ta, &d).await.unwrap().is_empty());
    assert!(depot.compte_conges(&ta, &d, &s).await.unwrap().is_none());
    // Deux clôtures concurrentes de la même période : une seule passe.
    let (r1, r2) = tokio::join!(
        depot.cloturer(&ta, &d, cloture.clone(), vec![(s.clone(), compte.clone())]),
        depot.cloturer(&ta, &d, cloture.clone(), vec![(s.clone(), compte.clone())])
    );
    assert_eq!(
        usize::from(r1.is_ok()) + usize::from(r2.is_ok()),
        1,
        "{r1:?} {r2:?}"
    );
    assert_eq!(
        depot.clotures(&ta, &d).await.unwrap(),
        vec![cloture.clone()]
    );
    assert_eq!(
        depot
            .compte_conges(&ta, &d, &s)
            .await
            .unwrap()
            .unwrap()
            .version,
        1
    );
    // Non rejouable : même période, compte à jour : refusée.
    let a_jour = depot.compte_conges(&ta, &d, &s).await.unwrap().unwrap();
    assert!(matches!(
        depot
            .cloturer(&ta, &d, cloture.clone(), vec![(s.clone(), a_jour)])
            .await,
        Err(ErreurDepot::Concurrence { .. })
    ));
    assert_eq!(depot.clotures(&ta, &d).await.unwrap().len(), 1);
}

/// L'amorçage refuse une base dont le cabinet a déjà un dossier (même saisi à la main, d'un SIREN
/// absent de la démonstration) : rien n'est écrit. Contrôle positif dans
/// `tenant_pg_demonstration_conges_et_cloture` (cabinet vide).
#[tokio::test]
async fn sec_pg_amorcage_refuse_base_non_vide() {
    use crate::serveur::auth::autorisation::UtilisateurId as IdAnnuaire;
    use crate::serveur::depot::{ErreurDepot, Tenant};

    let b = base().await;
    let r = routeur_pg(&b, A, U_A);
    let mut autre = DOSSIER_OK.to_vec();
    autre.retain(|(k, _)| *k != "siren");
    autre.push(("siren", "999999915"));
    assert_eq!(
        envoyer(&r, "/dossiers", &autre).await.0,
        StatusCode::SEE_OTHER
    );
    let depot = DepotPostgres::nouveau(b.stockage.clone());
    let ta = Tenant::nouveau(A, IdAnnuaire::nouveau(U_A).unwrap());
    let e = crate::serveur::amorce::amorcer(&depot, &ta, &super::cabinet())
        .await
        .unwrap_err();
    assert!(
        matches!(&e, ErreurDepot::Refuse { motif } if motif.contains("déjà des dossiers")),
        "{e:?}"
    );
    assert_eq!(
        compter(&b, "SELECT count(*) FROM dossier").await,
        1,
        "rien n'est écrit"
    );
}

/// Le parcours de ce lot sur PostgreSQL (ADR-0022) : dossier et salarié créés à l'écran,
/// déclarations et congés saisis, calcul, DSN d'essai sans anomalie bloquante, DPAE d'essai ; un
/// serveur neuf relit tout ; les données déclaratives sont chiffrées en base ; le cabinet B ne
/// voit ni n'écrit rien, par les routes comme par le dépôt (contrôle positif : A).
#[tokio::test]
async fn tenant_pg_declarations_dsn_et_dpae() {
    use super::declaratif::{
        CONGES_OK, DECLARANT_OK, EMBAUCHE, ETAB_DSN_OK, SALARIE_DSN_OK, declarer, saisir,
        telecharger, verifier_dpae,
    };
    use crate::serveur::depot::{Depot, ErreurDepot, Tenant};

    let b = base().await;
    let r = routeur_pg(&b, A, U_A);
    let (d, e, s) = saisir(&r, EMBAUCHE).await;
    let rb = routeur_pg(&b, B, U_B);
    // Le cabinet B : 404 sur chaque formulaire, chaque écriture et la DPAE ; rien n'est écrit.
    let routes = [
        (format!("/dossiers/{d}/declarations"), DECLARANT_OK),
        (
            format!("/dossiers/{d}/etablissements/{e}/declarations"),
            ETAB_DSN_OK,
        ),
        (
            format!("/dossiers/{d}/salaries/{s}/declarations"),
            SALARIE_DSN_OK,
        ),
        (format!("/dossiers/{d}/conges/parametrage"), CONGES_OK),
    ];
    for (uri, champs) in &routes {
        assert_eq!(get(&rb, uri).await.0, StatusCode::NOT_FOUND, "GET {uri}");
        assert_eq!(
            envoyer(&rb, uri, champs).await.0,
            StatusCode::NOT_FOUND,
            "POST {uri}"
        );
    }
    for uri in [
        format!("/dossiers/{d}/salaries/{s}/dpae"),
        format!("/dossiers/{d}/salaries/{s}/dpae/fichier"),
    ] {
        assert_eq!(get(&rb, &uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
    assert_eq!(
        compter(
            &b,
            "SELECT count(*) FROM document_chiffre WHERE nature IN ('parametres_dsn', 'parametrage_conges')"
        )
        .await,
        0
    );
    // Contrôle positif : A, par les mêmes routes.
    declarer(&r, &d, &e, &s).await;
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/variables/{s}/confirmer"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/calcul"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    // Un serveur neuf relit tout depuis la base.
    let neuf = routeur_pg(&b, A, U_A);
    let (_, page) = get(&neuf, &format!("/dossiers/{d}")).await;
    assert_eq!(page.matches("À saisir").count(), 0, "{page}");
    let (st, dsn) = get(&neuf, &format!("/dossiers/{d}/dsn")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(dsn.contains("Fichier d'essai produit"), "{dsn}");
    assert!(dsn.contains("0 anomalie bloquante"));
    let (st, _, octets) = telecharger(&neuf, &format!("/dossiers/{d}/dsn/{e}/fichier")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(String::from_utf8_lossy(&octets).contains("S21.G00.30.001,'1800175999001'"));
    verifier_dpae(&neuf, &d, &s).await;
    // Chiffré : aucune donnée déclarative en clair dans la base.
    for clair in [
        "contact@exemple.invalid",
        "CONTACT FICTIF",
        "RUE DE LA FIXTURE",
        "BORDEAUX",
        "SPST0001",
        "C2026-0001",
        "1980-01-15",
        "2026-12-25",
    ] {
        let n: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM document_chiffre WHERE position(convert_to($1, 'UTF8') IN contenu_chiffre) > 0",
        )
        .bind(clair)
        .fetch_one(&b.admin)
        .await
        .unwrap();
        assert_eq!(n, 0, "{clair} en clair");
    }
    assert_eq!(
        compter(
            &b,
            "SELECT count(*) FROM document_chiffre WHERE nature = 'parametres_dsn'"
        )
        .await,
        3,
        "contrôle positif : déclarant, établissement, salarié : trois versions"
    );
    // Au niveau du dépôt : B introuvable en lecture et en écriture ; version périmée refusée.
    let depot = DepotPostgres::nouveau(b.stockage.clone());
    let ta = Tenant::nouveau(
        A,
        crate::serveur::auth::autorisation::UtilisateurId::nouveau(U_A).unwrap(),
    );
    let tb = Tenant::nouveau(
        B,
        crate::serveur::auth::autorisation::UtilisateurId::nouveau(U_B).unwrap(),
    );
    let lu = depot.donnees_declaratives(&ta, &d).await.unwrap();
    assert_eq!(lu.version, 3);
    assert!(matches!(
        depot.donnees_declaratives(&tb, &d).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert!(matches!(
        depot
            .enregistrer_donnees_declaratives(&tb, &d, lu.clone())
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    let p = depot.parametrage_conges(&ta, &d).await.unwrap().unwrap();
    assert!(matches!(
        depot.enregistrer_parametrage_conges(&tb, &d, &p).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    let perime = crate::serveur::declaratif::DonneesDeclaratives {
        version: 2,
        ..lu.clone()
    };
    assert!(matches!(
        depot
            .enregistrer_donnees_declaratives(&ta, &d, perime)
            .await,
        Err(ErreurDepot::Concurrence { .. })
    ));
    let mut etranger = lu.clone();
    let x = etranger.salaries.values().next().unwrap().clone();
    etranger
        .salaries
        .insert("00000000-0000-4000-8000-000000000000".to_owned(), x);
    assert!(matches!(
        depot
            .enregistrer_donnees_declaratives(&ta, &d, etranger)
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert_eq!(depot.donnees_declaratives(&ta, &d).await.unwrap(), lu);
    depot
        .enregistrer_donnees_declaratives(&ta, &d, lu.clone())
        .await
        .unwrap();
    // Utilisateur membre des deux cabinets en base, connecté au titre de B : introuvable aussi
    // (la RLS seule l'aurait laissé passer, le double contrôle du cabinet l'arrête) ; rien
    // n'est écrit.
    b.admin
        .execute(sqlx::AssertSqlSafe(format!(
            "INSERT INTO appartenance (utilisateur_id, cabinet_id, role) VALUES ('{U_A}', '{CABINET_B}', 'cabinet_gestionnaire')"
        )))
        .await
        .unwrap();
    let ta_en_b = Tenant::nouveau(
        B,
        crate::serveur::auth::autorisation::UtilisateurId::nouveau(U_A).unwrap(),
    );
    let versions = || async {
        compter(
            &b,
            "SELECT count(*) FROM document_chiffre WHERE nature IN ('parametres_dsn', 'parametrage_conges')",
        )
        .await
    };
    let avant = versions().await;
    let courant = depot.donnees_declaratives(&ta, &d).await.unwrap();
    assert!(matches!(
        depot.donnees_declaratives(&ta_en_b, &d).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert!(matches!(
        depot
            .enregistrer_donnees_declaratives(&ta_en_b, &d, courant.clone())
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert!(matches!(
        depot.enregistrer_parametrage_conges(&ta_en_b, &d, &p).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert_eq!(versions().await, avant, "rien n'est écrit");
    // Contrôle positif : le même utilisateur, au titre de A, lit et écrit.
    depot
        .enregistrer_donnees_declaratives(&ta, &d, courant)
        .await
        .unwrap();
    assert_eq!(versions().await, avant + 1);
    // Paramétrage : la tenue du compteur se fige dès qu'un compte existe (même transaction).
    let mut ouvrables = p.clone();
    ouvrables.config.unite = paie_conges::UniteJours::Ouvrables;
    depot
        .enregistrer_parametrage_conges(&ta, &d, &ouvrables)
        .await
        .unwrap();
    depot
        .enregistrer_parametrage_conges(&ta, &d, &p)
        .await
        .unwrap();
    depot
        .enregistrer_compte_conges(&ta, &d, &s, crate::serveur::conges::compte_vide(&p))
        .await
        .unwrap();
    assert!(matches!(
        depot
            .enregistrer_parametrage_conges(&ta, &d, &ouvrables)
            .await,
        Err(ErreurDepot::Refuse { .. })
    ));
    assert_eq!(depot.parametrage_conges(&ta, &d).await.unwrap(), Some(p));
    // Le paramétrage remet la paie en saisie, dans la même écriture.
    let (_, controle) = get(&neuf, &format!("/dossiers/{d}/salaries/{s}/bulletin")).await;
    assert!(
        !controle.contains("Net à payer au salarié"),
        "calcul annulé"
    );
}

/// Attend, sans durée fixe, qu'une session soit bloquée sur un verrou consultatif
/// (`pg_locks`, `locktype = 'advisory'`, `granted = false`, base du test, session d'une autre connexion
/// que l'observateur, en attente d'un verrou) : c'est l'observation qu'une opération
/// attend vraiment le verrou. Échoue avec un message clair si rien n'attend après dix secondes
/// (le verrou a été retiré, ou l'opération a fini sans l'attendre).
async fn attendre_verrou_en_attente<T>(
    admin: &sqlx::PgPool,
    tache: &tokio::task::JoinHandle<T>,
    quoi: &str,
) {
    let limite = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let en_attente: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_locks l JOIN pg_stat_activity a ON a.pid = l.pid \
             WHERE l.locktype = 'advisory' AND NOT l.granted \
             AND l.database = (SELECT oid FROM pg_database WHERE datname = current_database()) \
             AND a.pid <> pg_backend_pid() AND a.wait_event_type = 'Lock'",
        )
        .fetch_one(admin)
        .await
        .unwrap();
        if en_attente > 0 {
            assert!(
                !tache.is_finished(),
                "{quoi} : finie malgré le verrou en attente"
            );
            return;
        }
        assert!(
            !tache.is_finished(),
            "{quoi} : finie sans avoir attendu le verrou consultatif"
        );
        assert!(
            std::time::Instant::now() < limite,
            "{quoi} : aucun verrou consultatif en attente après 10 s"
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}

/// Le figement du paramétrage des congés ne croise pas la création concurrente d'un premier
/// compte : une transaction qui écrit un compte sous le verrou des comptes fait attendre le
/// changement de tenue, qui voit ensuite le compte et refuse. Contrôle positif : sans compte, le
/// même changement passe.
#[tokio::test]
async fn tenant_pg_figement_du_parametrage_sans_course() {
    use super::declaratif::{EMBAUCHE, declarer, saisir};
    use crate::serveur::depot::{Depot, ErreurDepot, Tenant};
    use crate::serveur::documents::CompteStocke;
    use paie_stockage::{ContexteDossier, NatureDocument};

    let b = base().await;
    let r = routeur_pg(&b, A, U_A);
    let (d, e, s) = saisir(&r, EMBAUCHE).await;
    declarer(&r, &d, &e, &s).await;
    let depot = DepotPostgres::nouveau(b.stockage.clone());
    let ta = Tenant::nouveau(
        A,
        crate::serveur::auth::autorisation::UtilisateurId::nouveau(U_A).unwrap(),
    );
    let p = depot.parametrage_conges(&ta, &d).await.unwrap().unwrap();
    let mut ouvrables = p.clone();
    ouvrables.config.unite = paie_conges::UniteJours::Ouvrables;
    // Contrôle positif : sans compte, la tenue change, puis revient.
    depot
        .enregistrer_parametrage_conges(&ta, &d, &ouvrables)
        .await
        .unwrap();
    depot
        .enregistrer_parametrage_conges(&ta, &d, &p)
        .await
        .unwrap();
    // Une transaction crée le premier compte sous le verrou des comptes, sans valider encore.
    let id_d =
        paie_types::DossierId::depuis_octets(crate::serveur::postgres::uuid_octets(&d).unwrap());
    let id_s = paie_stockage::SalarieId::depuis_texte(&s).unwrap();
    let mut tx = b
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: paie_stockage::UtilisateurId::depuis_texte(U_A).unwrap(),
            dossier: id_d,
        })
        .await
        .unwrap();
    tx.verrouiller_nature(NatureDocument::CompteConges)
        .await
        .unwrap();
    let compte = serde_json::to_vec(&CompteStocke::depuis(&crate::serveur::conges::compte_vide(
        &p,
    )))
    .unwrap();
    tx.ecrire_document(NatureDocument::CompteConges, id_s.octets(), 0, &compte)
        .await
        .unwrap();
    // Le changement de tenue, lancé pendant ce temps, attend le verrou…
    let concurrent = tokio::spawn({
        let depot = depot.clone();
        let (ta, d, ouvrables) = (ta.clone(), d.clone(), ouvrables.clone());
        async move {
            depot
                .enregistrer_parametrage_conges(&ta, &d, &ouvrables)
                .await
        }
    });
    attendre_verrou_en_attente(&b.admin, &concurrent, "le changement de tenue").await;
    tx.valider().await.unwrap();
    // … puis voit le compte et refuse.
    assert!(matches!(
        concurrent.await.unwrap(),
        Err(ErreurDepot::Refuse { .. })
    ));
    assert_eq!(
        depot.parametrage_conges(&ta, &d).await.unwrap(),
        Some(p.clone())
    );
    // Réciproque : l'écriture d'un compte prend le même verrou et attend une transaction qui le
    // tient (celle d'un changement de paramétrage).
    let lu = depot.compte_conges(&ta, &d, &s).await.unwrap().unwrap();
    let mut tx = b
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: paie_stockage::UtilisateurId::depuis_texte(U_A).unwrap(),
            dossier: id_d,
        })
        .await
        .unwrap();
    tx.verrouiller_nature(NatureDocument::CompteConges)
        .await
        .unwrap();
    let ecriture = tokio::spawn({
        let depot = depot.clone();
        let (ta, d, s) = (ta.clone(), d.clone(), s.clone());
        async move { depot.enregistrer_compte_conges(&ta, &d, &s, lu).await }
    });
    attendre_verrou_en_attente(&b.admin, &ecriture, "l'écriture du compte").await;
    tx.valider().await.unwrap();
    ecriture.await.unwrap().unwrap();
    assert_eq!(
        depot
            .compte_conges(&ta, &d, &s)
            .await
            .unwrap()
            .unwrap()
            .version,
        2
    );
    // La clôture prend le même verrou : elle attend aussi une transaction qui le tient.
    let mut tx = b
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: paie_stockage::UtilisateurId::depuis_texte(U_A).unwrap(),
            dossier: id_d,
        })
        .await
        .unwrap();
    tx.verrouiller_nature(NatureDocument::CompteConges)
        .await
        .unwrap();
    let periode = depot.dossier(&ta, &d).await.unwrap().periode;
    let cloture = crate::serveur::depot::Cloture {
        periode,
        le: paie_moteur::nombre::lire_date("2026-12-31").unwrap(),
        par: U_A.to_owned(),
        salaries: Vec::new(),
    };
    let fermeture = tokio::spawn({
        let depot = depot.clone();
        let (ta, d) = (ta.clone(), d.clone());
        async move { depot.cloturer(&ta, &d, cloture, Vec::new()).await }
    });
    attendre_verrou_en_attente(&b.admin, &fermeture, "la clôture").await;
    tx.valider().await.unwrap();
    fermeture.await.unwrap().unwrap();
    assert_eq!(depot.clotures(&ta, &d).await.unwrap().len(), 1);
}

/// Régularisation d'un mois refusé sur PostgreSQL : le refus et sa régularisation vivent dans le
/// document chiffré du compte (motif absent du texte en base), relus à l'identique. Le cabinet B
/// reçoit 404 sur la route et ne change rien ; contrôle positif : le gestionnaire de A régularise
/// décembre 2026 (un mois de travail effectif : 2,5 jours ouvrables → 3, L. 3141-7, × 5/6 = 2,5
/// jours ouvrés).
#[tokio::test]
async fn tenant_pg_regularisation_d_un_mois_refuse() {
    use crate::serveur::depot::{Depot, Tenant};
    use crate::serveur::documents::ParametrageStocke;
    use paie_stockage::{ContexteDossier, NatureDocument};

    let b = base().await;
    let r = routeur_pg(&b, A, U_A);
    let (d, s) = saisir_tout(&r).await;
    let depot = DepotPostgres::nouveau(b.stockage.clone());
    let ta = Tenant::nouveau(
        A,
        crate::serveur::auth::autorisation::UtilisateurId::nouveau(U_A).unwrap(),
    );
    let parametrage = super::cabinet().conges.get("alpha").unwrap().clone();
    let id_d =
        paie_types::DossierId::depuis_octets(crate::serveur::postgres::uuid_octets(&d).unwrap());
    let mut tx = b
        .stockage
        .ouvrir(ContexteDossier {
            utilisateur: paie_stockage::UtilisateurId::depuis_texte(U_A).unwrap(),
            dossier: id_d,
        })
        .await
        .unwrap();
    let json = serde_json::to_vec(&ParametrageStocke::depuis(&parametrage)).unwrap();
    tx.ecrire_document(NatureDocument::ParametrageConges, id_d.octets(), 0, &json)
        .await
        .unwrap();
    tx.valider().await.unwrap();
    let sal = depot.salarie(&ta, &d, &s).await.unwrap();
    let mut compte = crate::serveur::conges::compte_vide(&parametrage);
    let decembre = paie_types::Periode::new(2026, 12).unwrap();
    crate::serveur::conges::acquerir_mois_clos(
        &mut compte,
        &parametrage,
        super::calculateur().referentiel(),
        super::maintenant_test(),
        decembre,
        &sal.entrees.contrat,
        Err("absence dans le mois".to_owned()),
    );
    depot
        .enregistrer_compte_conges(&ta, &d, &s, compte)
        .await
        .unwrap();
    let uri = format!("/dossiers/{d}/salaries/{s}/conges/regularisation");
    let motif = "Regularisation-secrete-du-mois";
    let corps = [
        ("mois", "2026-12"),
        ("mode", "declarer"),
        ("travail_effectif", "1"),
        ("arret_non_professionnel", "0"),
        ("arret_avec_maintien", "0"),
        ("motif", motif),
    ];
    let rb = routeur_pg(&b, B, U_B);
    let (st, _, _) = envoyer(&rb, &uri, &corps).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let avant = depot.compte_conges(&ta, &d, &s).await.unwrap().unwrap();
    assert!(avant.incomplet());
    let (st, _, corps_page) = envoyer(&r, &uri, &corps).await;
    assert_eq!(st, StatusCode::SEE_OTHER, "{corps_page}");
    let apres = depot.compte_conges(&ta, &d, &s).await.unwrap().unwrap();
    assert_eq!(apres.version, avant.version + 1);
    assert!(!apres.incomplet());
    let g = apres.acquisitions_refusees[0]
        .regularisation
        .clone()
        .unwrap();
    assert_eq!(g.motif, motif);
    assert_eq!(g.par, U_A);
    assert_eq!(
        g.jours.valeur(),
        &num_rational::BigRational::new(5.into(), 2.into())
    );
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document_chiffre
         WHERE position(convert_to($1, 'UTF8') IN contenu_chiffre) > 0",
    )
    .bind(motif)
    .fetch_one(&b.admin)
    .await
    .unwrap();
    assert_eq!(n, 0);
}
