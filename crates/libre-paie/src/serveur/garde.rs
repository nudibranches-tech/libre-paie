//! Garde-fous du serveur. Tous échouent fermés.
//!
//! - **Exposition** : le serveur n'écoute hors boucle locale que si l'authentification OIDC est
//!   configurée **et validée au démarrage** (découverte lue, émetteur conforme, JWKS joignable avec
//!   au moins une clé). Sans OIDC, seule une boucle locale est admise (démonstration locale).
//! - **`Host`** : chaque requête doit viser un hôte de la liste blanche (adresse d'écoute,
//!   `localhost` pour une boucle locale, hôte de l'URL publique) ; sinon 421. Cela bloque le
//!   rebinding DNS.
//! - **Requêtes non sûres** (`POST`…) : refusées (403) si `Sec-Fetch-Site` n'est pas
//!   `same-origin`, si `Origin` ne désigne pas l'hôte servi, ou si aucun des deux n'est présent.
//!   En mode OIDC, seule l'origine `https://` est admise (cookies `Secure`, URL publique en
//!   https) ; `http://` ne l'est qu'en démonstration locale.
//!   Le jeton CSRF de la session est vérifié ensuite, par la couche d'authentification.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// Configuration des garde-fous d'une instance.
#[derive(Debug, Clone)]
pub(crate) struct Garde {
    /// Valeurs exactes admises pour l'en-tête `Host` (`hôte:port`).
    pub(crate) hotes: Vec<String>,
    /// N'admettre que l'origine `https://` (mode OIDC).
    pub(crate) https_seul: bool,
}

/// Vérifie qu'on peut écouter sur `adresse` : une boucle locale, ou n'importe quelle adresse si
/// l'OIDC a été validé au démarrage (`oidc_valide`).
pub(crate) fn verifier_exposition(adresse: SocketAddr, oidc_valide: bool) -> Result<(), String> {
    if adresse.ip().is_loopback() || oidc_valide {
        Ok(())
    } else {
        Err(format!(
            "refus d'écouter sur {adresse} : l'authentification OIDC n'est pas configurée. Écoutez sur une boucle locale (127.0.0.1, [::1]) ou configurez OIDC_ISSUER_URL, OIDC_CLIENT_ID, OIDC_SCOPES, LIBRE_PAIE_URL_PUBLIQUE et LIBRE_PAIE_MFA_ACR ou LIBRE_PAIE_MFA_AMR."
        ))
    }
}

impl Garde {
    /// Garde-fous d'un serveur qui écoute sur `adresse`, avec les hôtes supplémentaires `hotes`
    /// (`hôte[:port]`, par exemple l'hôte de l'URL publique). `https_seul` : mode OIDC.
    pub(crate) fn pour(adresse: SocketAddr, hotes: &[String], https_seul: bool) -> Self {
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
            https_seul,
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

/// Une requête non sûre vient-elle de la même origine que l'hôte servi ? `https_seul` : seule
/// l'origine `https://` est admise.
pub(crate) fn meme_origine(entetes: &HeaderMap, hote: &str, https_seul: bool) -> bool {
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
            o.eq_ignore_ascii_case(&format!("https://{hote}"))
                || (!https_seul && o.eq_ignore_ascii_case(&format!("http://{hote}")))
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
    if !requete.method().is_safe() && !meme_origine(requete.headers(), &hote, garde.https_seul) {
        return (
            StatusCode::FORBIDDEN,
            "Requête refusée : elle ne vient pas d'une page de ce serveur.",
        )
            .into_response();
    }
    suite.run(requete).await
}
