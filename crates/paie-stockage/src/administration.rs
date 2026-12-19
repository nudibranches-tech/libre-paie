//! Opérations d'administration, hors de l'application.
//!
//! Elles s'exécutent connectées en **`lp_administration`**, un rôle que l'application
//! n'utilise jamais (son URL n'est pas injectée dans le conteneur d'exécution). Ce rôle ne
//! peut que détruire une DEK : il lit `dossier_id` et `detruite_le` de `cle_dossier`
//! et ne peut écrire que `dek_enveloppee = NULL` avec `detruite_le` renseigné (politique
//! `administration_effacement`). Il ne voit aucune autre table.

use paie_types::DossierId;
use snafu::{OptionExt, ResultExt};
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

use crate::schema::NomSchema;
use crate::stockage::options_schema;
use uuid::Uuid;

use crate::erreur::{BaseSnafu, CleAbsenteSnafu, Resultat};

/// Accès d'administration, connecté en `lp_administration`.
#[derive(Debug, Clone)]
pub struct Administration {
    pool: PgPool,
}

impl Administration {
    /// Ouvre l'accès, connecté en `lp_administration`, sur le schéma `schema`.
    ///
    /// # Errors
    /// Connexion impossible.
    pub async fn connecter(
        options: PgConnectOptions,
        schema: &NomSchema,
        connexions_max: u32,
    ) -> Resultat<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(connexions_max)
            .connect_with(options_schema(options, schema))
            .await
            .context(BaseSnafu)?;
        Ok(Self { pool })
    }

    /// Détruit la DEK d'un dossier (effacement RGPD) : ses champs chiffrés et le contenu de
    /// son registre deviennent indéchiffrables. Irréversible. La vérification de la durée de
    /// conservation légale reste à la charge de l'appelant (voir le README).
    ///
    /// # Errors
    /// [`crate::ErreurStockage::CleAbsente`] si le dossier n'a pas de clé ; refus de la base
    /// (`LPK01`) si elle est déjà détruite ; base.
    pub async fn detruire_cle_dossier(&self, dossier: DossierId) -> Resultat<()> {
        let detruite: Option<Uuid> = sqlx::query_scalar(
            "UPDATE cle_dossier SET dek_enveloppee = NULL, detruite_le = now()
             WHERE dossier_id = $1 RETURNING dossier_id",
        )
        .bind(Uuid::from_bytes(dossier.octets()))
        .fetch_optional(&self.pool)
        .await
        .context(BaseSnafu)?;
        detruite.map(|_| ()).context(CleAbsenteSnafu)
    }
}
