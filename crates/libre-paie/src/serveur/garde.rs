//! Garde-fous du serveur tant que l'authentification OIDC n'existe pas. Tous échouent
//! fermés.
//!
//! - **Exposition** : le serveur refuse de démarrer sur une adresse qui n'est pas une boucle locale,
//!   sauf avec le drapeau explicite `--demonstration-sans-authentification` (jamais par défaut,
//!   jamais par variable d'environnement, jamais dans le Terraform). Ce mode affiche un bandeau
//!   d'alerte sur chaque page.
//! - **`Host`** : chaque requête doit viser un hôte de la liste blanche (adresse d'écoute, et
//!   `localhost` pour une boucle locale) ; sinon 421. Cela bloque le rebinding DNS.
//! - **Requêtes non sûres** (`POST`…) : refusées (403) si `Sec-Fetch-Site` n'est pas
//!   `same-origin`, si `Origin` ne désigne pas l'hôte servi, ou si aucun des deux n'est présent.
//!   Le jeton CSRF lié à la session viendra avec l'authentification OIDC.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// Drapeau qui autorise l'écoute hors boucle locale sans authentification (démonstration).
pub(crate) const DRAPEAU_EXPOSITION: &str = "--demonstration-sans-authentification";

/// Configuration des garde-fous d'une instance.
#[derive(Debug, Clone)]
pub(crate) struct Garde {
    /// Valeurs exactes admises pour l'en-tête `Host` (`hôte:port`).
    pub(crate) hotes: Vec<String>,
    /// Le serveur écoute hors boucle locale sans authentification (mode démonstration explicite).
    pub(crate) exposee_sans_authentification: bool,
}

/// Vérifie qu'on peut écouter sur `adresse` : une boucle locale, ou le mode démonstration
/// explicite. Sans authentification, toute autre adresse est refusée.
pub(crate) fn verifier_exposition(adresse: SocketAddr, demonstration: bool) -> Result<(), String> {
    if adresse.ip().is_loopback() || demonstration {
        Ok(())
    } else {
        Err(format!(
            "refus d'écouter sur {adresse} : le serveur n'a pas d'authentification (OIDC à venir). Écoutez sur une boucle locale (127.0.0.1, [::1]) ou, pour une démonstration sans aucune donnée réelle, ajoutez {DRAPEAU_EXPOSITION}."
        ))
    }
}

impl Garde {
    /// Garde-fous d'un serveur qui écoute sur `adresse`, avec les hôtes supplémentaires `hotes`
    /// (`hôte:port`, par exemple le nom public d'une démonstration).
    pub(crate) fn pour(adresse: SocketAddr, hotes: &[String], demonstration: bool) -> Self {
        let port = adresse.port();
        let mut liste = vec![adresse.to_string()];
        if adresse.ip().is_loopback() {
            liste.push(format!("localhost:{port}"));
            liste.push(format!("127.0.0.1:{port}"));
            liste.push(format!("[::1]:{port}"));
        }
        liste.extend(hotes.iter().cloned());
        liste.sort();
        liste.dedup();
        Self {
            hotes: liste,
            exposee_sans_authentification: demonstration && !adresse.ip().is_loopback(),
        }
    }

    /// L'en-tête `Host` est-il dans la liste blanche ?
    pub(crate) fn hote_admis(&self, entetes: &HeaderMap) -> Option<String> {
        let hote = entetes.get(header::HOST)?.to_str().ok()?;
        self.hotes
            .iter()
            .any(|h| h.eq_ignore_ascii_case(hote))
            .then(|| hote.to_owned())
    }
}

/// Une requête non sûre vient-elle de la même origine que l'hôte servi ?
pub(crate) fn meme_origine(entetes: &HeaderMap, hote: &str) -> bool {
    let site = entetes
        .get("sec-fetch-site")
        .map(|v| v.to_str().unwrap_or("invalide"));
    let origine = entetes
        .get(header::ORIGIN)
        .map(|v| v.to_str().unwrap_or("invalide"));
    if let Some(s) = site
        && s != "same-origin"
    {
        return false;
    }
    match origine {
        Some(o) => {
            o.eq_ignore_ascii_case(&format!("http://{hote}"))
                || o.eq_ignore_ascii_case(&format!("https://{hote}"))
        }
        None => site == Some("same-origin"),
    }
}

/// Couche des garde-fous : `Host` en liste blanche, puis même origine pour les méthodes non sûres.
pub(crate) async fn garder(
    State(garde): State<Arc<Garde>>,
    requete: Request,
    suite: Next,
) -> Response {
    let Some(hote) = garde.hote_admis(requete.headers()) else {
        return (
            StatusCode::MISDIRECTED_REQUEST,
            "Hôte non admis par ce serveur.",
        )
            .into_response();
    };
    if !requete.method().is_safe() && !meme_origine(requete.headers(), &hote) {
        return (
            StatusCode::FORBIDDEN,
            "Requête refusée : elle ne vient pas d'une page de ce serveur.",
        )
            .into_response();
    }
    suite.run(requete).await
}
