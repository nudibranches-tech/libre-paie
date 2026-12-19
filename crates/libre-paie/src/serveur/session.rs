//! Session et authentification.
//!
//! **Pas encore d'authentification** : la couche [`authentifier`] injecte une session fixe (le
//! gestionnaire fictif du cabinet de démonstration) dans chaque requête. C'est **le point
//! d'insertion d'OIDC** : TODO(oidc) valider le jeton, lire le cabinet et le rôle dans ses
//! revendications, refuser (401) toute requête sans session valide.

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use super::depot::Tenant;

/// Rôle de l'utilisateur (seul le gestionnaire existe pour les écrans 01 à 06).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// Gestionnaire de paie d'un cabinet.
    Gestionnaire,
}

impl Role {
    /// Libellé affiché.
    pub(crate) fn libelle(self) -> &'static str {
        match self {
            Self::Gestionnaire => "Gestionnaire",
        }
    }
}

/// Session authentifiée d'une requête.
#[derive(Debug, Clone)]
pub(crate) struct Session {
    /// Nom affiché.
    pub(crate) utilisateur: String,
    /// Rôle.
    pub(crate) role: Role,
    /// Contexte tenant : toute lecture du dépôt passe par lui.
    pub(crate) tenant: Tenant,
}

/// Source des sessions. Aujourd'hui une session fixe ; demain la validation OIDC.
#[derive(Debug, Clone)]
pub(crate) struct SessionFixe(pub(crate) Session);

/// Couche d'authentification : place la [`Session`] dans les extensions de la requête.
pub(crate) async fn authentifier(
    State(source): State<SessionFixe>,
    mut requete: Request,
    suite: Next,
) -> Response {
    // TODO(oidc) : remplacer la session fixe par la validation d'un jeton OIDC ; sans jeton
    // valide, répondre 401 (échec fermé, jamais de cabinet par défaut).
    requete.extensions_mut().insert(source.0);
    suite.run(requete).await
}
