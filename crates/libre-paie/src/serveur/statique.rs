//! Ressources statiques incluses dans le binaire : feuille de style, htmx vendoré, polices
//! auto-hébergées. Rien n'est chargé depuis Internet.

use axum::extract::Path;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

/// Chemin public de htmx (version figée dans le nom).
pub(crate) const HTMX: &str = "/statique/js/htmx-2.0.11.min.js";
/// Chemin public de la feuille de style.
pub(crate) const CSS: &str = "/statique/app.css";

/// Chemins publics des icônes (source : `docs/assets/logo/`).
pub(crate) const FAVICON_SVG: &str = "/statique/favicon.svg";
pub(crate) const FAVICON_PNG: &str = "/statique/favicon-32.png";
pub(crate) const APPLE_TOUCH: &str = "/statique/apple-touch-icon.png";

/// Fichiers servis : (chemin sous `/statique/`, type MIME, contenu).
pub(crate) const FICHIERS: &[(&str, &str, &[u8])] = &[
    (
        "app.css",
        "text/css; charset=utf-8",
        include_bytes!("../../statique/app.css"),
    ),
    (
        "favicon.svg",
        "image/svg+xml",
        include_bytes!("../../statique/favicon.svg"),
    ),
    (
        "favicon-32.png",
        "image/png",
        include_bytes!("../../statique/favicon-32.png"),
    ),
    (
        "apple-touch-icon.png",
        "image/png",
        include_bytes!("../../statique/apple-touch-icon.png"),
    ),
    (
        "js/htmx-2.0.11.min.js",
        "text/javascript; charset=utf-8",
        include_bytes!("../../statique/js/htmx-2.0.11.min.js"),
    ),
    (
        "polices/source-sans-3-latin-wght-normal.woff2",
        "font/woff2",
        include_bytes!("../../statique/polices/source-sans-3-latin-wght-normal.woff2"),
    ),
    (
        "polices/source-sans-3-latin-wght-italic.woff2",
        "font/woff2",
        include_bytes!("../../statique/polices/source-sans-3-latin-wght-italic.woff2"),
    ),
    (
        "polices/spectral-latin-400-normal.woff2",
        "font/woff2",
        include_bytes!("../../statique/polices/spectral-latin-400-normal.woff2"),
    ),
    (
        "polices/spectral-latin-400-italic.woff2",
        "font/woff2",
        include_bytes!("../../statique/polices/spectral-latin-400-italic.woff2"),
    ),
    (
        "polices/spectral-latin-600-normal.woff2",
        "font/woff2",
        include_bytes!("../../statique/polices/spectral-latin-600-normal.woff2"),
    ),
    (
        "polices/spectral-latin-600-italic.woff2",
        "font/woff2",
        include_bytes!("../../statique/polices/spectral-latin-600-italic.woff2"),
    ),
];

/// `GET /statique/{*chemin}`.
pub(crate) async fn servir(Path(chemin): Path<String>) -> Response {
    match FICHIERS.iter().find(|(c, _, _)| *c == chemin) {
        Some((_, mime, octets)) => (
            [
                (header::CONTENT_TYPE, *mime),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            *octets,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
