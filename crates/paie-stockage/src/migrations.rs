//! Migrations SQL versionnées, embarquées dans le binaire.
//!
//! Elles sont lancées par le rôle propriétaire `lp_migrations`, jamais par
//! `lp_execution`, dans le schéma cible (`paie` en production). Le journal vit dans le
//! schéma `<cible>_migrations`, auquel `lp_execution` n'a pas accès. Une migration déjà
//! appliquée dont le texte a changé est refusée (empreinte SHA-256).
//!
//! Le lanceur refuse un schéma cible ou de journal qui existe déjà sans appartenir à
//! `lp_migrations` : un rôle qui a pu créer un schéma (droit `CREATE` sur la base) y aurait
//! préparé des objets (fonction, table, opérateur) que les migrations utiliseraient ensuite.
//!
//! Il refuse aussi de migrer sous un autre rôle que `lp_migrations`, ou si ce rôle est
//! superutilisateur ou `BYPASSRLS` : les politiques visent le rôle qui migre, et la RLS forcée
//! sur le propriétaire n'a de sens que s'il ne la contourne pas.

use sha2::{Digest, Sha256};
use snafu::{ResultExt, ensure};
use sqlx::{Connection, PgConnection};

use crate::erreur::{
    BaseSnafu, MigrationInconnueSnafu, MigrationModifieeSnafu, MigrationSnafu, Resultat,
    RoleNonConformeSnafu, SchemaUsurpeSnafu,
};
use crate::schema::NomSchema;

/// Une migration : version, nom, texte SQL.
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    /// Version, strictement croissante.
    pub version: i64,
    /// Nom court.
    pub nom: &'static str,
    /// Texte SQL.
    pub sql: &'static str,
}

/// Les migrations, dans l'ordre.
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        nom: "schema",
        sql: include_str!("../migrations/0001_schema.sql"),
    },
    Migration {
        version: 2,
        nom: "contexte_rls",
        sql: include_str!("../migrations/0002_contexte_rls.sql"),
    },
    Migration {
        version: 3,
        nom: "integrite",
        sql: include_str!("../migrations/0003_integrite.sql"),
    },
    Migration {
        version: 4,
        nom: "saisie",
        sql: include_str!("../migrations/0004_saisie.sql"),
    },
    Migration {
        version: 5,
        nom: "contexte_signe",
        sql: include_str!("../migrations/0005_contexte_signe.sql"),
    },
];

/// Seul propriétaire admis des schémas cible et journal.
const PROPRIETAIRE: &str = "lp_migrations";

// Clé du verrou consultatif qui sérialise les migrations concurrentes.
const VERROU_MIGRATIONS: i64 = 0x6c70_6d69_6772;

/// Refuse un rôle de migration autre que [`PROPRIETAIRE`], superutilisateur ou `BYPASSRLS`.
pub(crate) async fn verifier_role_migrations(conn: &mut PgConnection) -> Resultat<()> {
    let (role, superutilisateur, bypassrls): (String, bool, bool) = sqlx::query_as(
        "SELECT rolname::text, rolsuper, rolbypassrls
         FROM pg_catalog.pg_roles WHERE rolname = current_user",
    )
    .fetch_one(&mut *conn)
    .await
    .context(BaseSnafu)?;
    let mut constats = Vec::new();
    if role != PROPRIETAIRE {
        constats.push(format!(
            "migrations lancées en {role}, alors que {PROPRIETAIRE} est attendu"
        ));
    }
    if superutilisateur {
        constats.push(format!("attribut de rôle SUPERUSER sur {role}"));
    }
    if bypassrls {
        constats.push(format!("attribut de rôle BYPASSRLS sur {role}"));
    }
    ensure!(constats.is_empty(), RoleNonConformeSnafu { constats });
    Ok(())
}

/// Applique les migrations manquantes, chacune dans sa transaction.
///
/// # Errors
/// Rôle de migration non conforme (autre que `lp_migrations`, superutilisateur ou
/// `BYPASSRLS`), migration en échec, migration appliquée modifiée, migration inconnue en base.
pub async fn appliquer_migrations(
    conn: &mut PgConnection,
    schema: &NomSchema,
) -> Resultat<Vec<i64>> {
    verifier_role_migrations(conn).await?;
    sqlx::query("SELECT pg_advisory_lock($1)")
        .bind(VERROU_MIGRATIONS)
        .execute(&mut *conn)
        .await
        .context(BaseSnafu)?;
    let resultat = appliquer_sous_verrou(conn, schema).await;
    let liberation = sqlx::query("SELECT pg_advisory_unlock($1)")
        .bind(VERROU_MIGRATIONS)
        .execute(&mut *conn)
        .await
        .context(BaseSnafu);
    let appliquees = resultat?;
    liberation?;
    Ok(appliquees)
}

/// Refuse tout schéma `noms` qui existe sans appartenir à [`PROPRIETAIRE`].
async fn verifier_proprietaires(conn: &mut PgConnection, noms: [&str; 2]) -> Resultat<()> {
    let existants: Vec<(String, String)> = sqlx::query_as(
        "SELECT nspname::text, pg_catalog.pg_get_userbyid(nspowner)::text
         FROM pg_catalog.pg_namespace WHERE nspname = ANY($1) ORDER BY 1",
    )
    .bind(noms.as_slice())
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    for (schema, proprietaire) in existants {
        ensure!(
            proprietaire == PROPRIETAIRE,
            SchemaUsurpeSnafu {
                schema,
                proprietaire,
                attendu: PROPRIETAIRE
            }
        );
    }
    Ok(())
}

async fn appliquer_sous_verrou(conn: &mut PgConnection, schema: &NomSchema) -> Resultat<Vec<i64>> {
    let (cible, journal) = (schema.nom(), schema.journal());
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "CREATE SCHEMA IF NOT EXISTS \"{cible}\";
         CREATE SCHEMA IF NOT EXISTS \"{journal}\";"
    )))
    .execute(&mut *conn)
    .await
    .context(BaseSnafu)?;
    // `IF NOT EXISTS` ne change pas le propriétaire d'un schéma déjà créé par un autre rôle.
    verifier_proprietaires(conn, [cible, &journal]).await?;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "REVOKE ALL ON SCHEMA \"{journal}\" FROM PUBLIC;
         CREATE TABLE IF NOT EXISTS \"{journal}\".applique (
             version bigint PRIMARY KEY,
             nom text NOT NULL,
             empreinte bytea NOT NULL,
             applique_le timestamptz NOT NULL DEFAULT now());"
    )))
    .execute(&mut *conn)
    .await
    .context(BaseSnafu)?;

    let deja: Vec<(i64, Vec<u8>)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT version, empreinte FROM \"{journal}\".applique ORDER BY version"
    )))
    .fetch_all(&mut *conn)
    .await
    .context(BaseSnafu)?;
    for (version, _) in &deja {
        ensure!(
            MIGRATIONS.iter().any(|m| m.version == *version),
            MigrationInconnueSnafu { version: *version }
        );
    }

    let mut appliquees = Vec::new();
    for m in MIGRATIONS {
        let empreinte = Sha256::digest(m.sql.as_bytes()).to_vec();
        if let Some((_, existante)) = deja.iter().find(|(v, _)| *v == m.version) {
            ensure!(
                *existante == empreinte,
                MigrationModifieeSnafu { version: m.version }
            );
            continue;
        }
        let mut tx = conn.begin().await.context(BaseSnafu)?;
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "SET LOCAL search_path = {}",
            schema.search_path()
        )))
        .execute(&mut *tx)
        .await
        .context(BaseSnafu)?;
        sqlx::raw_sql(m.sql)
            .execute(&mut *tx)
            .await
            .context(MigrationSnafu { version: m.version })?;
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "INSERT INTO \"{journal}\".applique (version, nom, empreinte) VALUES ($1, $2, $3)"
        )))
        .bind(m.version)
        .bind(m.nom)
        .bind(&empreinte)
        .execute(&mut *tx)
        .await
        .context(BaseSnafu)?;
        tx.commit().await.context(BaseSnafu)?;
        appliquees.push(m.version);
    }
    Ok(appliquees)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_croissantes() {
        assert!(MIGRATIONS.windows(2).all(|w| w[0].version < w[1].version));
        assert_eq!(MIGRATIONS[0].version, 1);
    }
}
