//! Vérification des rôles applicatifs par **liste blanche fermée**.
//!
//! [`verifier_role_execution`] et [`verifier_role_administration`] se lancent **connectées
//! en tant que le rôle vérifié** : au démarrage pour `lp_execution`, et en recette après
//! chaque migration pour les deux. Tout ce qui n'est pas explicitement attendu est refusé :
//!
//! - attributs du rôle : ni `SUPERUSER`, ni `CREATEROLE`, ni `CREATEDB`, ni `REPLICATION`, ni
//!   `BYPASSRLS`, et `NOINHERIT` ;
//! - appartenances (`pg_auth_members`) : le rôle n'est membre d'aucun rôle, même de façon
//!   transitive (ni héritage ni `SET ROLE`), et aucun rôle n'est membre de lui ;
//! - privilèges **effectifs** (directs, hérités ou accordés à `PUBLIC`), comparés à
//!   l'ensemble exact attendu : bases (`CREATE`, `TEMPORARY`), tablespaces, schémas, tables,
//!   colonnes, séquences et fonctions de tous les schémas non système ;
//! - ACL explicites : types, privilèges par défaut (`pg_default_acl`) et privilèges sur
//!   paramètres (`pg_parameter_acl`, `GRANT SET` / `ALTER SYSTEM`), accordés au rôle ou à
//!   `PUBLIC` ;
//! - propriété : le rôle ne possède aucun objet (base, schéma, relation, fonction, type) ;
//! - paramètres par défaut (`pg_db_role_setting`) qui s'appliquent à ses sessions, qu'ils
//!   soient posés sur le rôle (`ALTER ROLE … SET`, qu'un rôle peut faire sur lui-même), sur la
//!   base (`ALTER DATABASE … SET`) ou pour tous les rôles : seuls les noms de
//!   [`PARAMETRES_DEFAUT_ADMIS`] sont admis (ADR-0016) ;
//! - grands objets, qui échappent à la RLS : aucun grand objet présent dans la base, et
//!   `lo_compat_privileges` désactivé. L'exécution des fonctions `lo_*` n'est pas vérifiée :
//!   la retirer exige d'en être propriétaire, ce qu'un PostgreSQL géré ne permet pas (ADR-0016) ;
//! - catalogue de `paie` : ensemble exact des tables, RLS forcée, ensemble exact des
//!   politiques et de leurs rôles (jamais `PUBLIC`), déclencheurs de garantie actifs.
//!
//! Échec fermé : la moindre différence est un manquement. Il n'existe aucune exception, ni par
//! hébergeur ni par configuration : une plateforme qui accorde d'office un droit hors de la liste
//! ne convient pas, tant que ce droit n'est pas retiré.

use std::collections::BTreeSet;

use snafu::{ResultExt, ensure};
use sqlx::PgConnection;

use crate::erreur::{BaseSnafu, Resultat, RoleNonConformeSnafu};
use crate::schema::NomSchema;

/// Droits attendus d'un rôle sur une table de `paie`.
#[derive(Debug, Clone, Copy)]
pub struct DroitsTable {
    /// Nom de la table.
    pub table: &'static str,
    /// Privilèges de table (`SELECT`, `INSERT`…).
    pub table_privs: &'static [&'static str],
    /// Colonnes lisibles par privilège de colonne (en plus d'un `SELECT` de table).
    pub colonnes_select: &'static [&'static str],
    /// Colonnes modifiables par privilège de colonne.
    pub colonnes_update: &'static [&'static str],
}

/// Paramètres qu'une valeur par défaut (`pg_db_role_setting`) peut poser sur les sessions d'un
/// rôle vérifié : des délais, qui bornent une session sans rien ouvrir (ADR-0016). Le nom est
/// comparé à l'identique ; tout autre nom est refusé.
pub const PARAMETRES_DEFAUT_ADMIS: &[&str] = &[
    "statement_timeout",
    "idle_in_transaction_session_timeout",
    "lock_timeout",
];

/// Liste blanche d'un rôle : tout le reste est refusé.
#[derive(Debug, Clone, Copy)]
pub struct ListeBlanche {
    /// Nom du rôle vérifié (doit être le rôle connecté).
    pub role: &'static str,
    /// Droits exacts sur les tables de `paie` ; aucune autre table, d'aucun schéma.
    pub tables: &'static [DroitsTable],
    /// Fonctions de `paie` exécutables ; aucune autre, d'aucun schéma non système.
    pub fonctions: &'static [&'static str],
}

const fn table(t: &'static str, privs: &'static [&'static str]) -> DroitsTable {
    DroitsTable {
        table: t,
        table_privs: privs,
        colonnes_select: &[],
        colonnes_update: &[],
    }
}

/// Liste blanche de `lp_execution`, le rôle de l'application.
pub const LISTE_EXECUTION: ListeBlanche = ListeBlanche {
    role: "lp_execution",
    tables: &[
        table("appartenance", &["SELECT"]),
        table("cabinet", &["SELECT"]),
        table("cle_dossier", &["SELECT"]),
        table("document_chiffre", &["INSERT", "SELECT"]),
        DroitsTable {
            table: "dossier",
            table_privs: &["SELECT"],
            colonnes_select: &[],
            colonnes_update: &["raison_sociale"],
        },
        DroitsTable {
            table: "dossier_parametres",
            table_privs: &["INSERT", "SELECT"],
            colonnes_select: &[],
            colonnes_update: &[
                "adresse",
                "assujetti_forfait_social",
                "categorie_effectif",
                "categorie_effectif_hs",
                "convention",
                "cycle",
                "idcc",
                "periode",
                "regularisation_rgdu",
            ],
        },
        table("etablissement", &["INSERT", "SELECT"]),
        DroitsTable {
            table: "etablissement_parametres",
            table_privs: &["INSERT", "SELECT"],
            colonnes_select: &[],
            colonnes_update: &[
                "assujetti_versement_mobilite",
                "at_mp_source",
                "at_mp_taux",
                "commune_insee",
                "commune_libelle",
                "horaire_collectif_mensuel",
                "naf",
                "nom",
                "territoire",
            ],
        },
        table("mandat", &["SELECT"]),
        table("parametre_surcharge", &["INSERT", "SELECT"]),
        table("parametre_validation", &["INSERT", "SELECT"]),
        table("registre", &["INSERT", "SELECT"]),
        DroitsTable {
            table: "salarie",
            table_privs: &["INSERT", "SELECT"],
            colonnes_select: &[],
            colonnes_update: &["etablissement_id", "matricule"],
        },
        table("utilisateur", &["SELECT"]),
    ],
    fonctions: &[
        "contexte_verifie",
        "creer_cle_dossier",
        "creer_dossier",
        "dossier_courant",
        "dossier_demande",
        "registre_empreinte",
        "tranches_valides",
        "utilisateur_courant",
    ],
};

/// Liste blanche de `lp_administration`, réservé à l'effacement RGPD : lire `dossier_id` et
/// `detruite_le` de `paie.cle_dossier`, y écrire `dek_enveloppee` et `detruite_le`. Rien d'autre.
pub const LISTE_ADMINISTRATION: ListeBlanche = ListeBlanche {
    role: "lp_administration",
    tables: &[DroitsTable {
        table: "cle_dossier",
        table_privs: &[],
        colonnes_select: &["detruite_le", "dossier_id"],
        colonnes_update: &["dek_enveloppee", "detruite_le"],
    }],
    fonctions: &[],
};

/// Tables métier attendues dans le schéma `paie`, et seulement elles.
pub const TABLES_METIER: &[&str] = &[
    "appartenance",
    "cabinet",
    "cle_contexte",
    "cle_dossier",
    "document_chiffre",
    "dossier",
    "dossier_parametres",
    "etablissement",
    "etablissement_parametres",
    "mandat",
    "parametre_surcharge",
    "parametre_validation",
    "registre",
    "salarie",
    "utilisateur",
];

/// Tables en ajout seul.
pub const TABLES_AJOUT_SEUL: &[&str] = &[
    "registre",
    "parametre_surcharge",
    "parametre_validation",
    "document_chiffre",
];

/// Politiques attendues, (table, nom), et seulement elles.
pub const POLITIQUES: &[(&str, &str)] = &[
    ("appartenance", "appartenance_soi"),
    ("cabinet", "cabinet_membre"),
    ("cle_contexte", "cle_contexte_proprietaire"),
    ("cle_dossier", "administration_effacement"),
    ("cle_dossier", "dossier_courant"),
    ("document_chiffre", "dossier_courant"),
    ("dossier", "creation_dossier"),
    ("dossier", "dossier_courant"),
    ("dossier_parametres", "dossier_courant"),
    ("etablissement", "dossier_courant"),
    ("etablissement_parametres", "dossier_courant"),
    ("mandat", "mandat_parties"),
    ("parametre_surcharge", "dossier_courant"),
    ("parametre_validation", "dossier_courant"),
    ("registre", "dossier_courant"),
    ("salarie", "dossier_courant"),
    ("utilisateur", "utilisateur_soi"),
];

/// Condition exacte (forme analysée par PostgreSQL) de la politique d'effacement.
const EFFACEMENT_WITH_CHECK: &str = "((dek_enveloppee IS NULL) AND (detruite_le IS NOT NULL))";

/// Politique d'insertion d'un dossier par le propriétaire seul, dans `creer_dossier`.
const CREATION_DOSSIER: &str = "creation_dossier";

/// Politique de la clé de contexte (ADR-0024) : le propriétaire seul, donc
/// `contexte_verifie()` (SECURITY DEFINER) ; aucun autre rôle.
const CLE_CONTEXTE: &str = "cle_contexte_proprietaire";

/// Condition exacte (forme analysée par PostgreSQL) de la politique de création de dossier.
const CREATION_DOSSIER_WITH_CHECK: &str =
    "(id = (NULLIF(current_setting('lp.dossier_cree'::text, true), ''::text))::uuid)";

/// Déclencheurs qui portent une garantie, (table, nom) : présents et actifs.
pub const DECLENCHEURS: &[(&str, &str)] = &[
    ("cle_dossier", "cycle_de_vie"),
    ("cle_dossier", "sans_troncature"),
    ("document_chiffre", "ajout_seul"),
    ("document_chiffre", "ajout_seul_troncature"),
    ("document_chiffre", "objet_et_version"),
    ("etablissement", "siret_du_dossier"),
    ("parametre_surcharge", "ajout_seul"),
    ("parametre_surcharge", "ajout_seul_troncature"),
    ("parametre_surcharge", "regles_adr_0009"),
    ("parametre_validation", "ajout_seul"),
    ("parametre_validation", "ajout_seul_troncature"),
    ("parametre_validation", "rang_du_dossier"),
    ("registre", "ajout_seul"),
    ("registre", "ajout_seul_troncature"),
    ("registre", "chainage"),
];

const PRIVS_TABLE: &[&str] = &[
    "SELECT",
    "INSERT",
    "UPDATE",
    "DELETE",
    "TRUNCATE",
    "REFERENCES",
    "TRIGGER",
];
const PRIVS_COLONNE: &[&str] = &["SELECT", "INSERT", "UPDATE", "REFERENCES"];

/// Schémas non système : tout schéma hors `pg_*` et `information_schema`.
const NON_SYSTEME: &str = "n.nspname NOT LIKE 'pg\\_%' AND n.nspname <> 'information_schema'";

/// Une valeur par défaut d'ACL (`pg_default_acl`) qui vise le rôle ou `PUBLIC`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DefautAcl {
    /// Rôle qui a posé le défaut.
    pub role: String,
    /// Schéma visé, s'il y en a un.
    pub schema: Option<String>,
    /// Type d'objet (`r` tables, `S` séquences, `f` fonctions, `T` types, `n` schémas).
    pub objet: String,
    /// Privilège (`SELECT`, `INSERT`…).
    pub privilege: String,
}

/// Politique relevée : (table, nom, rôles, propriétaire de la table, condition `WITH CHECK`).
pub type PolitiqueRelevee = (String, String, Vec<String>, String, Option<String>);

/// Faits relevés dans le catalogue pour le rôle connecté. [`analyser`] les compare à la liste
/// blanche ; un test peut aussi les construire à la main pour simuler une configuration
/// dangereuse que les droits de test ne permettent pas de poser (superutilisateur requis).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EtatRole {
    /// Rôle connecté.
    pub role: String,
    /// Base courante.
    pub base: String,
    /// Attributs : superutilisateur, createrole, createdb, replication, bypassrls, inherit.
    pub attributs: [bool; 6],
    /// Rôles dont il est membre, directement ou non.
    pub membre_de: Vec<String>,
    /// Rôles qui sont membres de lui.
    pub accorde_a: Vec<String>,
    /// (base, privilège) pour `CREATE` et `TEMPORARY`.
    pub droits_bases: Vec<(String, String)>,
    /// `CONNECT` sur la base courante.
    pub connect: bool,
    /// Tablespaces où il peut créer.
    pub tablespaces: Vec<String>,
    /// (schéma, CREATE, USAGE).
    pub schemas: Vec<(String, bool, bool)>,
    /// Objets qu'il possède.
    pub proprietes: Vec<String>,
    /// Relations du schéma de libre-paie : (nom, genre, RLS activée, RLS forcée).
    pub tables: Vec<(String, String, bool, bool)>,
    /// (`schéma.relation`, privilège) effectifs.
    pub privileges: BTreeSet<(String, String)>,
    /// Colonnes des relations non système : (`schéma.relation`, colonne).
    pub colonnes: Vec<(String, String)>,
    /// (`schéma.relation`, colonne, privilège) effectifs.
    pub privileges_colonnes: BTreeSet<(String, String, String)>,
    /// Fonctions exécutables (`schéma.nom`).
    pub fonctions: BTreeSet<String>,
    /// ACL explicites de type (`schéma.type (privilège)`).
    pub acl_types: Vec<String>,
    /// Privilèges par défaut qui le visent.
    pub defauts: Vec<DefautAcl>,
    /// Privilèges sur paramètres (`nom (privilège)`).
    pub acl_parametres: Vec<String>,
    /// Politiques du schéma.
    pub politiques: Vec<PolitiqueRelevee>,
    /// Déclencheurs actifs : (table, nom).
    pub declencheurs: BTreeSet<(String, String)>,
    /// Paramètres par défaut applicables à ses sessions : (`rôle / base`, `paramètre=valeur`).
    pub parametres_defaut: Vec<(String, String)>,
    /// Nombre de grands objets présents dans la base.
    pub grands_objets: i64,
    /// `lo_compat_privileges` activé : les droits des grands objets ne sont plus vérifiés.
    pub lo_compat_privileges: bool,
}

type Paires = BTreeSet<(String, String)>;
type Triplets = BTreeSet<(String, String, String)>;

fn attendus_tables(l: &ListeBlanche, s: &NomSchema) -> Paires {
    l.tables
        .iter()
        .flat_map(|d| {
            d.table_privs
                .iter()
                .map(move |p| (format!("{s}.{}", d.table), (*p).to_owned()))
        })
        .collect()
}

fn attendus_colonnes(l: &ListeBlanche, s: &NomSchema, colonnes: &[(String, String)]) -> Triplets {
    let mut attendus = BTreeSet::new();
    for (table, colonne) in colonnes {
        let Some(d) = l
            .tables
            .iter()
            .find(|d| format!("{s}.{}", d.table) == *table)
        else {
            continue;
        };
        let mut ajoute = |p: &str| {
            attendus.insert((table.clone(), colonne.clone(), p.to_owned()));
        };
        for p in d.table_privs {
            if PRIVS_COLONNE.contains(p) {
                ajoute(p);
            }
        }
        if d.colonnes_select.contains(&colonne.as_str()) {
            ajoute("SELECT");
        }
        if d.colonnes_update.contains(&colonne.as_str()) {
            ajoute("UPDATE");
        }
    }
    attendus
}

fn ecarts<T: Ord + Clone>(
    quoi: &str,
    reels: &BTreeSet<T>,
    attendus: &BTreeSet<T>,
    f: impl Fn(&T) -> String,
) -> Vec<String> {
    let mut c: Vec<String> = reels
        .difference(attendus)
        .map(|x| format!("{quoi} en trop : {}", f(x)))
        .collect();
    c.extend(
        attendus
            .difference(reels)
            .map(|x| format!("{quoi} manquant : {}", f(x))),
    );
    c
}

/// Compare `etat` à `liste` pour le schéma `schema`. Fonction pure.
///
/// # Errors
/// [`crate::ErreurStockage::RoleNonConforme`] avec la liste des manquements.
#[allow(clippy::too_many_lines)]
pub fn analyser(etat: &EtatRole, liste: &ListeBlanche, schema: &NomSchema) -> Resultat<()> {
    let mut constats = Vec::new();

    if etat.role != liste.role {
        constats.push(format!(
            "connecté en {}, alors que la vérification porte sur {}",
            etat.role, liste.role
        ));
    }
    let [sup, createrole, createdb, replication, bypass, inherit] = etat.attributs;
    for (actif, attribut) in [
        (sup, "SUPERUSER"),
        (createrole, "CREATEROLE"),
        (createdb, "CREATEDB"),
        (replication, "REPLICATION"),
        (bypass, "BYPASSRLS"),
    ] {
        if actif {
            constats.push(format!("attribut de rôle {attribut}"));
        }
    }
    if inherit {
        constats.push("attribut de rôle INHERIT (NOINHERIT attendu)".to_owned());
    }
    for r in &etat.membre_de {
        constats.push(format!("membre du rôle {r}"));
    }
    for r in &etat.accorde_a {
        constats.push(format!("rôle accordé à {r}"));
    }

    for (base, privilege) in &etat.droits_bases {
        constats.push(format!("droit sur la base {base} ({privilege})"));
    }
    if !etat.connect {
        constats.push("droit CONNECT manquant sur la base".to_owned());
    }
    for t in &etat.tablespaces {
        constats.push(format!("droit CREATE sur le tablespace {t}"));
    }

    for (nsp, create, usage) in &etat.schemas {
        if *create {
            constats.push(format!("droit CREATE sur le schéma {nsp}"));
        }
        if *usage && nsp != schema.nom() && nsp != "public" {
            constats.push(format!("droit USAGE sur le schéma {nsp}"));
        }
    }
    if !etat.schemas.iter().any(|(n, _, u)| n == schema.nom() && *u) {
        constats.push(format!(
            "droit USAGE manquant sur le schéma {schema} (ou schéma absent)"
        ));
    }

    for o in &etat.proprietes {
        constats.push(format!("propriétaire (ou membre du propriétaire) de {o}"));
    }

    let reelles: BTreeSet<String> = etat.tables.iter().map(|t| t.0.clone()).collect();
    let attendues: BTreeSet<String> = TABLES_METIER.iter().map(|t| (*t).to_owned()).collect();
    constats.extend(ecarts(
        &format!("relation de {schema}"),
        &reelles,
        &attendues,
        |t| format!("{schema}.{t}"),
    ));
    for (t, genre, active, forcee) in &etat.tables {
        if (genre == "r" || genre == "p") && !(*active && *forcee) {
            constats.push(format!("RLS non forcée sur {schema}.{t}"));
        }
    }

    constats.extend(ecarts(
        "privilège",
        &etat.privileges,
        &attendus_tables(liste, schema),
        |(t, p)| format!("{p} sur {t}"),
    ));
    constats.extend(ecarts(
        "privilège de colonne",
        &etat.privileges_colonnes,
        &attendus_colonnes(liste, schema, &etat.colonnes),
        |(t, c, p)| format!("{p} sur {t}.{c}"),
    ));
    let attendues: BTreeSet<String> = liste
        .fonctions
        .iter()
        .map(|f| format!("{schema}.{f}"))
        .collect();
    constats.extend(ecarts(
        "droit EXECUTE",
        &etat.fonctions,
        &attendues,
        Clone::clone,
    ));

    for t in &etat.acl_types {
        constats.push(format!("ACL explicite sur le type {t}"));
    }
    for d in &etat.defauts {
        constats.push(format!(
            "privilège par défaut {} / {} / {} ({})",
            d.role,
            d.schema.as_deref().unwrap_or("*"),
            d.objet,
            d.privilege
        ));
    }
    for p in &etat.acl_parametres {
        constats.push(format!("privilège sur le paramètre {p}"));
    }
    for (portee, parametre) in &etat.parametres_defaut {
        let admis = parametre
            .split_once('=')
            .is_some_and(|(nom, _)| PARAMETRES_DEFAUT_ADMIS.contains(&nom));
        if !admis {
            constats.push(format!("paramètre par défaut {portee} : {parametre}"));
        }
    }
    if etat.grands_objets != 0 {
        constats.push(format!(
            "grands objets présents dans la base : {}",
            etat.grands_objets
        ));
    }
    if etat.lo_compat_privileges {
        constats.push("paramètre lo_compat_privileges activé".to_owned());
    }

    let reelles: Paires = etat
        .politiques
        .iter()
        .map(|(t, p, ..)| (t.clone(), p.clone()))
        .collect();
    let attendues: Paires = POLITIQUES
        .iter()
        .map(|(t, p)| ((*t).to_owned(), (*p).to_owned()))
        .collect();
    constats.extend(ecarts("politique", &reelles, &attendues, |(t, p)| {
        format!("{p} sur {schema}.{t}")
    }));
    for (t, p, roles, proprietaire, with_check) in &etat.politiques {
        let reels: BTreeSet<&str> = roles.iter().map(String::as_str).collect();
        let effacement = p == "administration_effacement";
        let creation = p == CREATION_DOSSIER;
        let attendus: BTreeSet<&str> = if effacement {
            BTreeSet::from(["lp_administration"])
        } else if creation || p == CLE_CONTEXTE {
            BTreeSet::from([proprietaire.as_str()])
        } else {
            BTreeSet::from(["lp_execution", proprietaire.as_str()])
        };
        if reels != attendus {
            constats.push(format!(
                "politique {p} sur {schema}.{t} : rôles {reels:?}, attendus {attendus:?}"
            ));
        }
        let condition = if effacement {
            Some(EFFACEMENT_WITH_CHECK)
        } else if creation {
            Some(CREATION_DOSSIER_WITH_CHECK)
        } else {
            None
        };
        if let Some(attendue) = condition
            && with_check.as_deref() != Some(attendue)
        {
            constats.push(format!(
                "politique {p} sur {schema}.{t} : condition {with_check:?} inattendue"
            ));
        }
    }
    for (t, d) in DECLENCHEURS {
        if !etat
            .declencheurs
            .contains(&((*t).to_owned(), (*d).to_owned()))
        {
            constats.push(format!(
                "déclencheur {d} sur {schema}.{t} absent ou désactivé"
            ));
        }
    }

    ensure!(constats.is_empty(), RoleNonConformeSnafu { constats });
    Ok(())
}

async fn noms(conn: &mut PgConnection, sql: &'static str) -> Resultat<Vec<String>> {
    let lignes: Vec<(String,)> = sqlx::query_as(sql)
        .fetch_all(&mut *conn)
        .await
        .context(BaseSnafu)?;
    Ok(lignes.into_iter().map(|l| l.0).collect())
}

/// Relève dans le catalogue les faits utiles sur le rôle connecté, pour le schéma `schema`.
///
/// # Errors
/// Erreur de base.
#[allow(clippy::too_many_lines)]
pub async fn collecter(conn: &mut PgConnection, schema: &NomSchema) -> Resultat<EtatRole> {
    type Attributs = (String, String, bool, bool, bool, bool, bool, bool, i32);
    let s = schema.nom();
    let mut e = EtatRole::default();
    let (role, base, a0, a1, a2, a3, a4, a5, version): Attributs = sqlx::query_as(
        "SELECT rolname::text, current_database()::text, rolsuper, rolcreaterole, rolcreatedb,
                rolreplication, rolbypassrls, rolinherit,
                current_setting('server_version_num')::int
         FROM pg_catalog.pg_roles WHERE rolname = current_user",
    )
    .fetch_one(&mut *conn)
    .await
    .context(BaseSnafu)?;
    e.role = role;
    e.base = base;
    e.attributs = [a0, a1, a2, a3, a4, a5];

    e.membre_de = noms(
        conn,
        "SELECT r.rolname::text FROM pg_catalog.pg_roles r
         WHERE r.rolname <> current_user AND pg_catalog.pg_has_role(current_user, r.oid, 'MEMBER')
         UNION
         SELECT g.rolname::text FROM pg_catalog.pg_auth_members m
         JOIN pg_catalog.pg_roles g ON g.oid = m.roleid
         JOIN pg_catalog.pg_roles u ON u.oid = m.member
         WHERE u.rolname = current_user
         ORDER BY 1",
    )
    .await?;
    e.accorde_a = noms(
        conn,
        "SELECT u.rolname::text FROM pg_catalog.pg_auth_members m
         JOIN pg_catalog.pg_roles g ON g.oid = m.roleid
         JOIN pg_catalog.pg_roles u ON u.oid = m.member
         WHERE g.rolname = current_user ORDER BY 1",
    )
    .await?;
    e.droits_bases = sqlx::query_as(
        "SELECT d.datname::text, p.priv FROM pg_catalog.pg_database d
         CROSS JOIN unnest(ARRAY['CREATE', 'TEMPORARY']) AS p(priv)
         WHERE d.datallowconn AND pg_catalog.has_database_privilege(d.oid, p.priv) ORDER BY 1, 2",
    )
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    e.connect = sqlx::query_scalar(
        "SELECT pg_catalog.has_database_privilege(current_database(), 'CONNECT')",
    )
    .fetch_one(&mut *conn)
    .await
    .context(BaseSnafu)?;
    e.tablespaces = noms(
        conn,
        "SELECT spcname::text FROM pg_catalog.pg_tablespace
         WHERE pg_catalog.has_tablespace_privilege(oid, 'CREATE') ORDER BY 1",
    )
    .await?;
    e.schemas = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT n.nspname::text, pg_catalog.has_schema_privilege(n.oid, 'CREATE'),
                pg_catalog.has_schema_privilege(n.oid, 'USAGE')
         FROM pg_catalog.pg_namespace n WHERE {NON_SYSTEME} ORDER BY 1"
    )))
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    e.proprietes = noms(
        conn,
        "SELECT 'base ' || datname FROM pg_catalog.pg_database
           WHERE pg_catalog.pg_has_role(current_user, datdba, 'MEMBER')
         UNION ALL
         SELECT 'schéma ' || nspname FROM pg_catalog.pg_namespace
           WHERE pg_catalog.pg_has_role(current_user, nspowner, 'MEMBER')
         UNION ALL
         SELECT 'relation ' || n.nspname || '.' || c.relname FROM pg_catalog.pg_class c
           JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
           WHERE pg_catalog.pg_has_role(current_user, c.relowner, 'MEMBER')
         UNION ALL
         SELECT 'fonction ' || n.nspname || '.' || p.proname FROM pg_catalog.pg_proc p
           JOIN pg_catalog.pg_namespace n ON n.oid = p.pronamespace
           WHERE pg_catalog.pg_has_role(current_user, p.proowner, 'MEMBER')
         UNION ALL
         SELECT 'type ' || n.nspname || '.' || t.typname FROM pg_catalog.pg_type t
           JOIN pg_catalog.pg_namespace n ON n.oid = t.typnamespace
           WHERE pg_catalog.pg_has_role(current_user, t.typowner, 'MEMBER')
         ORDER BY 1",
    )
    .await?;
    e.tables = sqlx::query_as(
        "SELECT c.relname::text, c.relkind::text, c.relrowsecurity, c.relforcerowsecurity
         FROM pg_catalog.pg_class c JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
         WHERE n.nspname = $1 AND c.relkind IN ('r', 'p', 'v', 'm', 'f', 'S')
         ORDER BY 1",
    )
    .bind(s)
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    let privs: Vec<(String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT n.nspname || '.' || c.relname, p.priv
         FROM pg_catalog.pg_class c
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
         CROSS JOIN unnest($1::text[]) AS p(priv)
         WHERE {NON_SYSTEME} AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
           AND pg_catalog.has_table_privilege(c.oid, p.priv)
         UNION ALL
         SELECT n.nspname || '.' || c.relname, p.priv
         FROM pg_catalog.pg_class c
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
         CROSS JOIN unnest(ARRAY['USAGE', 'SELECT', 'UPDATE']) AS p(priv)
         WHERE {NON_SYSTEME} AND c.relkind = 'S'
           AND pg_catalog.has_sequence_privilege(c.oid, p.priv)
         UNION ALL
         SELECT n.nspname || '.' || c.relname, 'MAINTAIN'
         FROM pg_catalog.pg_class c
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
         WHERE {NON_SYSTEME} AND c.relkind IN ('r', 'p', 'm') AND $2 >= 170000
           AND pg_catalog.has_table_privilege(c.oid, 'MAINTAIN')"
    )))
    .bind(PRIVS_TABLE)
    .bind(version)
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    e.privileges = privs.into_iter().collect();
    e.colonnes = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT n.nspname || '.' || c.relname, a.attname::text FROM pg_catalog.pg_attribute a
         JOIN pg_catalog.pg_class c ON c.oid = a.attrelid
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
         WHERE {NON_SYSTEME} AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
           AND a.attnum > 0 AND NOT a.attisdropped"
    )))
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    let privs_col: Vec<(String, String, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT n.nspname || '.' || c.relname, a.attname::text, p.priv FROM pg_catalog.pg_attribute a
         JOIN pg_catalog.pg_class c ON c.oid = a.attrelid
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
         CROSS JOIN unnest($1::text[]) AS p(priv)
         WHERE {NON_SYSTEME} AND c.relkind IN ('r', 'p', 'v', 'm', 'f')
           AND a.attnum > 0 AND NOT a.attisdropped
           AND pg_catalog.has_column_privilege(c.oid, a.attnum, p.priv)"
    )))
    .bind(PRIVS_COLONNE)
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    e.privileges_colonnes = privs_col.into_iter().collect();
    e.fonctions = noms(
        conn,
        "SELECT DISTINCT n.nspname || '.' || p.proname FROM pg_catalog.pg_proc p
         JOIN pg_catalog.pg_namespace n ON n.oid = p.pronamespace
         WHERE n.nspname NOT LIKE 'pg\\_%' AND n.nspname <> 'information_schema'
           AND pg_catalog.has_function_privilege(p.oid, 'EXECUTE')",
    )
    .await?
    .into_iter()
    .collect();
    e.acl_types = noms(
        conn,
        "SELECT DISTINCT n.nspname || '.' || t.typname || ' (' || a.privilege_type || ')'
         FROM pg_catalog.pg_type t
         JOIN pg_catalog.pg_namespace n ON n.oid = t.typnamespace
         CROSS JOIN LATERAL aclexplode(t.typacl) a
         WHERE t.typacl IS NOT NULL
           AND CASE WHEN a.grantee = 0 THEN true
                    ELSE pg_catalog.pg_has_role(current_user, a.grantee, 'MEMBER') END
           AND n.nspname NOT LIKE 'pg\\_%' AND n.nspname <> 'information_schema'
         ORDER BY 1",
    )
    .await?;
    let defauts: Vec<(String, Option<String>, String, String)> = sqlx::query_as(
        "SELECT DISTINCT pg_catalog.pg_get_userbyid(d.defaclrole)::text,
                (SELECT nspname::text FROM pg_catalog.pg_namespace WHERE oid = d.defaclnamespace),
                d.defaclobjtype::text, a.privilege_type::text
         FROM pg_catalog.pg_default_acl d
         CROSS JOIN LATERAL aclexplode(d.defaclacl) a
         WHERE pg_catalog.pg_has_role(current_user, d.defaclrole, 'MEMBER')
            OR CASE WHEN a.grantee = 0 THEN true
                    ELSE pg_catalog.pg_has_role(current_user, a.grantee, 'MEMBER') END
         ORDER BY 1, 2, 3, 4",
    )
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    e.defauts = defauts
        .into_iter()
        .map(|(role, schema, objet, privilege)| DefautAcl {
            role,
            schema,
            objet,
            privilege,
        })
        .collect();
    if version >= 150_000 {
        e.acl_parametres = noms(
            conn,
            "SELECT DISTINCT p.parname || ' (' || a.privilege_type || ')'
             FROM pg_catalog.pg_parameter_acl p
             CROSS JOIN LATERAL aclexplode(p.paracl) a
             WHERE CASE WHEN a.grantee = 0 THEN true
                        ELSE pg_catalog.pg_has_role(current_user, a.grantee, 'MEMBER') END
             ORDER BY 1",
        )
        .await?;
    }
    e.politiques = sqlx::query_as(
        "SELECT p.tablename::text, p.policyname::text, p.roles::text[],
                pg_catalog.pg_get_userbyid(c.relowner)::text, p.with_check
         FROM pg_catalog.pg_policies p
         JOIN pg_catalog.pg_namespace n ON n.nspname = p.schemaname
         JOIN pg_catalog.pg_class c ON c.relnamespace = n.oid AND c.relname = p.tablename
         WHERE p.schemaname = $1",
    )
    .bind(s)
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    let declencheurs: Vec<(String, String)> = sqlx::query_as(
        "SELECT c.relname::text, t.tgname::text FROM pg_catalog.pg_trigger t
         JOIN pg_catalog.pg_class c ON c.oid = t.tgrelid
         JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
         WHERE n.nspname = $1 AND NOT t.tgisinternal AND t.tgenabled IN ('O', 'A')",
    )
    .bind(s)
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    e.declencheurs = declencheurs.into_iter().collect();
    e.parametres_defaut = sqlx::query_as(
        "SELECT CASE WHEN s.setrole = 0 THEN 'tous les rôles'
                     ELSE pg_catalog.pg_get_userbyid(s.setrole)::text END
                || ' / '
                || CASE WHEN s.setdatabase = 0 THEN 'toutes les bases'
                        ELSE (SELECT d.datname::text FROM pg_catalog.pg_database d
                              WHERE d.oid = s.setdatabase) END,
                c.parametre
         FROM pg_catalog.pg_db_role_setting s
         CROSS JOIN LATERAL unnest(s.setconfig) AS c(parametre)
         WHERE (s.setrole = 0 OR pg_catalog.pg_has_role(current_user, s.setrole, 'MEMBER'))
           AND (s.setdatabase = 0 OR s.setdatabase =
                (SELECT d.oid FROM pg_catalog.pg_database d WHERE d.datname = current_database()))
         ORDER BY 1, 2",
    )
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    e.grands_objets = sqlx::query_scalar("SELECT count(*) FROM pg_catalog.pg_largeobject_metadata")
        .fetch_one(&mut *conn)
        .await
        .context(BaseSnafu)?;
    e.lo_compat_privileges =
        sqlx::query_scalar("SELECT pg_catalog.current_setting('lo_compat_privileges')::bool")
            .fetch_one(&mut *conn)
            .await
            .context(BaseSnafu)?;
    Ok(e)
}

/// Vérifie le rôle connecté contre `liste` (voir l'en-tête du module).
///
/// # Errors
/// [`crate::ErreurStockage::RoleNonConforme`] avec la liste des manquements.
pub async fn verifier_role(
    conn: &mut PgConnection,
    liste: &ListeBlanche,
    schema: &NomSchema,
) -> Resultat<()> {
    let etat = collecter(conn, schema).await?;
    analyser(&etat, liste, schema)
}

/// Vérifie `lp_execution`, connecté en `lp_execution`.
///
/// # Errors
/// [`crate::ErreurStockage::RoleNonConforme`] avec la liste des manquements.
pub async fn verifier_role_execution(conn: &mut PgConnection, schema: &NomSchema) -> Resultat<()> {
    verifier_role(conn, &LISTE_EXECUTION, schema).await
}

/// Vérifie `lp_administration`, connecté en `lp_administration`.
///
/// # Errors
/// [`crate::ErreurStockage::RoleNonConforme`] avec la liste des manquements.
pub async fn verifier_role_administration(
    conn: &mut PgConnection,
    schema: &NomSchema,
) -> Resultat<()> {
    verifier_role(conn, &LISTE_ADMINISTRATION, schema).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schema() -> NomSchema {
        NomSchema::paie()
    }

    /// État conforme de `lp_execution`, construit à la main.
    fn conforme() -> EtatRole {
        let s = schema();
        let mut e = EtatRole {
            role: "lp_execution".into(),
            base: "libre_paie".into(),
            connect: true,
            schemas: vec![("paie".into(), false, true), ("public".into(), false, true)],
            tables: TABLES_METIER
                .iter()
                .map(|t| ((*t).into(), "r".into(), true, true))
                .collect(),
            privileges: attendus_tables(&LISTE_EXECUTION, &s),
            fonctions: LISTE_EXECUTION
                .fonctions
                .iter()
                .map(|f| format!("paie.{f}"))
                .collect(),
            declencheurs: DECLENCHEURS
                .iter()
                .map(|(t, d)| ((*t).into(), (*d).into()))
                .collect(),
            ..EtatRole::default()
        };
        e.colonnes = vec![("paie.dossier".into(), "raison_sociale".into())];
        e.privileges_colonnes = attendus_colonnes(&LISTE_EXECUTION, &s, &e.colonnes);
        e.politiques = POLITIQUES
            .iter()
            .map(|(t, p)| {
                let roles = if *p == "administration_effacement" {
                    vec!["lp_administration".to_owned()]
                } else if *p == CREATION_DOSSIER || *p == CLE_CONTEXTE {
                    vec!["lp_migrations".to_owned()]
                } else {
                    vec!["lp_execution".to_owned(), "lp_migrations".to_owned()]
                };
                let wc = match *p {
                    "administration_effacement" => Some(EFFACEMENT_WITH_CHECK.to_owned()),
                    CREATION_DOSSIER => Some(CREATION_DOSSIER_WITH_CHECK.to_owned()),
                    _ => None,
                };
                (
                    (*t).to_owned(),
                    (*p).to_owned(),
                    roles,
                    "lp_migrations".to_owned(),
                    wc,
                )
            })
            .collect();
        e
    }

    fn constats(e: &EtatRole) -> Vec<String> {
        match analyser(e, &LISTE_EXECUTION, &schema()) {
            Err(crate::ErreurStockage::RoleNonConforme { constats }) => constats,
            Ok(()) => panic!("refus attendu, accepté"),
            Err(autre) => panic!("{autre:?}"),
        }
    }

    #[test]
    fn sec_liste_blanche_etat_conforme() {
        analyser(&conforme(), &LISTE_EXECUTION, &schema()).unwrap();
    }

    #[test]
    fn sec_liste_blanche_parametres_defaut_admis() {
        let mut e = conforme();
        for (portee, parametre) in [
            ("lp_execution / libre_paie", "statement_timeout=30s"),
            (
                "lp_execution / toutes les bases",
                "idle_in_transaction_session_timeout=1min",
            ),
            ("tous les rôles / libre_paie", "lock_timeout=5s"),
        ] {
            e.parametres_defaut.push((portee.into(), parametre.into()));
        }
        analyser(&e, &LISTE_EXECUTION, &schema()).unwrap();
    }

    #[test]
    fn sec_liste_blanche_attaques_simulees() {
        type Attaque = (&'static str, fn(&mut EtatRole));
        let attaques: [Attaque; 27] = [
            (
                "paramètre par défaut lp_execution / libre_paie : work_mem=1GB",
                |e| {
                    e.parametres_defaut
                        .push(("lp_execution / libre_paie".into(), "work_mem=1GB".into()));
                },
            ),
            (
                "paramètre par défaut tous les rôles / libre_paie : Statement_Timeout=1s",
                |e| {
                    e.parametres_defaut.push((
                        "tous les rôles / libre_paie".into(),
                        "Statement_Timeout=1s".into(),
                    ));
                },
            ),
            (
                "paramètre par défaut lp_execution / toutes les bases : lock_timeout",
                |e| {
                    e.parametres_defaut.push((
                        "lp_execution / toutes les bases".into(),
                        "lock_timeout".into(),
                    ));
                },
            ),
            ("grands objets présents dans la base : 1", |e| {
                e.grands_objets = 1
            }),
            ("paramètre lo_compat_privileges activé", |e| {
                e.lo_compat_privileges = true
            }),
            (
                "privilège sur le paramètre session_replication_role (SET)",
                |e| {
                    e.acl_parametres
                        .push("session_replication_role (SET)".into());
                },
            ),
            (
                "privilège sur le paramètre work_mem (ALTER SYSTEM)",
                |e| {
                    e.acl_parametres.push("work_mem (ALTER SYSTEM)".into());
                },
            ),
            ("membre du rôle pg_read_server_files", |e| {
                e.membre_de.push("pg_read_server_files".into())
            }),
            ("rôle accordé à intrus", |e| {
                e.accorde_a.push("intrus".into())
            }),
            ("connecté en lp_migrations", |e| {
                e.role = "lp_migrations".into()
            }),
            ("attribut de rôle SUPERUSER", |e| e.attributs[0] = true),
            ("attribut de rôle CREATEROLE", |e| e.attributs[1] = true),
            ("attribut de rôle CREATEDB", |e| e.attributs[2] = true),
            ("attribut de rôle REPLICATION", |e| e.attributs[3] = true),
            ("attribut de rôle BYPASSRLS", |e| e.attributs[4] = true),
            ("attribut de rôle INHERIT", |e| e.attributs[5] = true),
            ("tablespace pg_default", |e| {
                e.tablespaces.push("pg_default".into())
            }),
            ("droit sur la base libre_paie (CREATE)", |e| {
                e.droits_bases.push(("libre_paie".into(), "CREATE".into()))
            }),
            ("droit sur la base postgres (TEMPORARY)", |e| {
                e.droits_bases.push(("postgres".into(), "TEMPORARY".into()))
            }),
            ("droit CONNECT manquant", |e| e.connect = false),
            ("droit USAGE manquant sur le schéma paie", |e| {
                e.schemas[0].2 = false
            }),
            ("droit CREATE sur le schéma paie", |e| {
                e.schemas[0].1 = true
            }),
            ("droit CREATE sur le schéma public", |e| {
                e.schemas[1].1 = true
            }),
            ("droit USAGE sur le schéma autre", |e| {
                e.schemas.push(("autre".into(), false, true))
            }),
            (
                "privilège par défaut lp_migrations / paie / r (SELECT)",
                |e| {
                    e.defauts.push(DefautAcl {
                        role: "lp_migrations".into(),
                        schema: Some("paie".into()),
                        objet: "r".into(),
                        privilege: "SELECT".into(),
                    });
                },
            ),
            (
                "privilège par défaut postgres / public / r (TRUNCATE)",
                |e| {
                    e.defauts.push(DefautAcl {
                        role: "postgres".into(),
                        schema: Some("public".into()),
                        objet: "r".into(),
                        privilege: "TRUNCATE".into(),
                    });
                },
            ),
            ("ACL explicite sur le type paie.t (USAGE)", |e| {
                e.acl_types.push("paie.t (USAGE)".into())
            }),
        ];
        for (attendu, attaque) in attaques {
            let mut e = conforme();
            attaque(&mut e);
            let c = constats(&e);
            assert!(c.iter().any(|k| k.contains(attendu)), "{attendu} : {c:?}");
        }
    }

    #[test]
    fn listes_attendues_explicites() {
        let s = schema();
        let t = attendus_tables(&LISTE_EXECUTION, &s);
        assert_eq!(t.len(), 22);
        for (table, p) in [
            ("paie.registre", "INSERT"),
            ("paie.registre", "SELECT"),
            ("paie.dossier", "SELECT"),
            ("paie.utilisateur", "SELECT"),
        ] {
            assert!(t.contains(&(table.to_owned(), p.to_owned())), "{table} {p}");
        }
        assert!(attendus_tables(&LISTE_ADMINISTRATION, &s).is_empty());
        let colonnes = vec![
            ("paie.dossier".to_owned(), "raison_sociale".to_owned()),
            ("paie.dossier".to_owned(), "siren".to_owned()),
            ("paie.cle_dossier".to_owned(), "detruite_le".to_owned()),
            ("paie.cle_dossier".to_owned(), "dek_enveloppee".to_owned()),
        ];
        let c = |p: &str, t: &str, col: &str| (t.to_owned(), col.to_owned(), p.to_owned());
        assert_eq!(
            attendus_colonnes(&LISTE_EXECUTION, &s, &colonnes),
            BTreeSet::from([
                c("SELECT", "paie.dossier", "raison_sociale"),
                c("UPDATE", "paie.dossier", "raison_sociale"),
                c("SELECT", "paie.dossier", "siren"),
                c("SELECT", "paie.cle_dossier", "detruite_le"),
                c("SELECT", "paie.cle_dossier", "dek_enveloppee"),
            ])
        );
        assert_eq!(
            attendus_colonnes(&LISTE_ADMINISTRATION, &s, &colonnes),
            BTreeSet::from([
                c("SELECT", "paie.cle_dossier", "detruite_le"),
                c("UPDATE", "paie.cle_dossier", "detruite_le"),
                c("UPDATE", "paie.cle_dossier", "dek_enveloppee"),
            ])
        );
    }

    #[test]
    fn sec_liste_blanche_catalogue_de_paie() {
        type Attaque = (&'static str, fn(&mut EtatRole));
        let attaques: [Attaque; 16] = [
            // Clé de contexte (ADR-0024) : illisible par lp_execution, politique réservée au
            // propriétaire, installation réservée au propriétaire, vérification exécutable.
            ("privilège en trop : SELECT sur paie.cle_contexte", |e| {
                e.privileges
                    .insert(("paie.cle_contexte".into(), "SELECT".into()));
            }),
            (
                "politique cle_contexte_proprietaire sur paie.cle_contexte : rôles",
                |e| {
                    for p in &mut e.politiques {
                        if p.1 == "cle_contexte_proprietaire" {
                            p.2.push("lp_execution".into());
                        }
                    }
                },
            ),
            ("droit EXECUTE en trop : paie.installer_cle_contexte", |e| {
                e.fonctions.insert("paie.installer_cle_contexte".into());
            }),
            ("droit EXECUTE manquant : paie.contexte_verifie", |e| {
                e.fonctions.remove("paie.contexte_verifie");
            }),
            ("RLS non forcée sur paie.cle_contexte", |e| {
                for t in &mut e.tables {
                    if t.0 == "cle_contexte" {
                        t.3 = false;
                    }
                }
            }),
            (
                "politique creation_dossier sur paie.dossier : rôles",
                |e| {
                    for p in &mut e.politiques {
                        if p.1 == "creation_dossier" {
                            p.2.push("lp_execution".into());
                        }
                    }
                },
            ),
            (
                "politique creation_dossier sur paie.dossier : condition Some(\"true\") inattendue",
                |e| {
                    for p in &mut e.politiques {
                        if p.1 == "creation_dossier" {
                            p.4 = Some("true".into());
                        }
                    }
                },
            ),
            ("RLS non forcée sur paie.registre", |e| {
                for t in &mut e.tables {
                    if t.0 == "registre" {
                        t.3 = false;
                    }
                }
            }),
            ("relation de paie en trop : paie.oubliee", |e| {
                e.tables.push(("oubliee".into(), "r".into(), true, true))
            }),
            ("relation de paie manquant : paie.mandat", |e| {
                e.tables.retain(|t| t.0 != "mandat")
            }),
            ("privilège en trop : DELETE sur paie.registre", |e| {
                e.privileges
                    .insert(("paie.registre".into(), "DELETE".into()));
            }),
            ("privilège manquant : INSERT sur paie.registre", |e| {
                e.privileges
                    .remove(&("paie.registre".to_owned(), "INSERT".to_owned()));
            }),
            ("droit EXECUTE en trop : paie.f", |e| {
                e.fonctions.insert("paie.f".into());
            }),
            ("politique en trop : p sur paie.registre", |e| {
                e.politiques.push((
                    "registre".into(),
                    "p".into(),
                    vec!["lp_execution".into(), "lp_migrations".into()],
                    "lp_migrations".into(),
                    None,
                ))
            }),
            ("politique dossier_courant sur paie.salarie : rôles", |e| {
                for p in &mut e.politiques {
                    if p.0 == "salarie" {
                        p.2 = vec!["public".into()];
                    }
                }
            }),
            ("déclencheur chainage sur paie.registre absent", |e| {
                e.declencheurs
                    .remove(&("registre".to_owned(), "chainage".to_owned()));
            }),
        ];
        for (attendu, attaque) in attaques {
            let mut e = conforme();
            attaque(&mut e);
            let c = constats(&e);
            assert!(c.iter().any(|k| k.contains(attendu)), "{attendu} : {c:?}");
        }
        // Une table partitionnée suit la même règle ; une vue n'a pas de RLS (relation en trop).
        let mut e = conforme();
        e.tables
            .push(("partitionnee".into(), "p".into(), true, false));
        e.tables.push(("vue".into(), "v".into(), false, false));
        let c = constats(&e);
        assert!(
            c.iter()
                .any(|k| k == "RLS non forcée sur paie.partitionnee"),
            "{c:?}"
        );
        assert!(
            !c.iter().any(|k| k == "RLS non forcée sur paie.vue"),
            "{c:?}"
        );
        assert!(c.iter().any(|k| k.contains("en trop : paie.vue")), "{c:?}");
        // Condition de la politique d'effacement : seule la forme exacte est admise.
        let mut e = conforme();
        for p in &mut e.politiques {
            if p.1 == "administration_effacement" {
                p.4 = Some("true".into());
            }
        }
        let c = constats(&e);
        assert!(
            c.iter()
                .any(|k| k.contains("condition Some(\"true\") inattendue")),
            "{c:?}"
        );
    }
}
