//! Adaptateur de production du port [`LlmBackend`] : la passerelle LLM de la plateforme
//! d'hébergement, compatible OpenAI (`chat/completions`). Configuration par l'environnement,
//! **désactivée par défaut**.
//!
//! | Variable | Rôle |
//! |---|---|
//! | `LIBRE_PAIE_IA` | `desactivee` (défaut) ou `passerelle` |
//! | `LIBRE_PAIE_IA_URL` | URL complète du point `chat/completions` ; `https` exigé, sauf `http` vers `127.0.0.1` ou `[::1]` |
//! | `LIBRE_PAIE_IA_MODELE` | nom **réel** du modèle épinglé (jamais un alias) ; toute réponse d'un autre modèle est refusée |
//! | `LIBRE_PAIE_IA_CLE_FILE` | fichier qui contient la clé d'API (secret monté par la plateforme), jamais la clé elle-même |
//! | `LIBRE_PAIE_IA_DELAI` | délai d'un échange, en secondes (défaut [`DELAI_PAR_DEFAUT`], de 1 à [`DELAI_MAX`]) |
//!
//! Échec fermé : une variable `LIBRE_PAIE_IA_*` posée sans `LIBRE_PAIE_IA=passerelle`, ou une
//! configuration incomplète, arrête le démarrage. Client rustls + ring, racines du système,
//! réponse bornée à [`TAILLE_MAX`] octets. La clé et l'URL ne sont jamais écrites (ni `Debug`, ni
//! message d'erreur, ni journal).

use std::fmt;
use std::path::Path;
use std::time::Duration;

use http_body_util::{BodyExt, Full, Limited};
use hyper::Uri;
use hyper::body::Bytes;
use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue};
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use ring::hmac;
use serde::Deserialize;

use crate::explication::MotifRepli;
use crate::modele::{LlmBackend, ReponseChat};

/// Variables de la configuration.
pub const VARIABLES: [&str; 5] = [
    "LIBRE_PAIE_IA",
    "LIBRE_PAIE_IA_URL",
    "LIBRE_PAIE_IA_MODELE",
    "LIBRE_PAIE_IA_CLE_FILE",
    "LIBRE_PAIE_IA_DELAI",
];

/// Délai par défaut d'un échange, en secondes.
pub const DELAI_PAR_DEFAUT: u64 = 20;
/// Délai maximal admis, en secondes.
pub const DELAI_MAX: u64 = 2 * 60;
/// Taille maximale d'une réponse, en octets.
pub const TAILLE_MAX: usize = 1 << 18;
/// Longueur maximale du nom de modèle.
const MODELE_MAX: usize = 1 << 8;

/// Clé d'API : jamais affichée.
#[derive(Clone)]
pub struct CleApi(String);

impl fmt::Debug for CleApi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CleApi(masquée)")
    }
}

/// Configuration de la passerelle.
#[derive(Clone)]
pub struct ConfigIa {
    url: Uri,
    modele: String,
    cle: CleApi,
    delai: Duration,
}

impl fmt::Debug for ConfigIa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigIa")
            .field("modele", &self.modele)
            .field("delai", &self.delai)
            .finish_non_exhaustive()
    }
}

impl ConfigIa {
    /// Nom du modèle épinglé.
    #[must_use]
    pub fn modele(&self) -> &str {
        &self.modele
    }
}

/// Vérifie l'URL : `https` vers un hôte nommé, ou `http` vers la boucle locale en adresse IP
/// littérale (serveur simulé des tests, relais local) ; ni identifiants ni fragment.
fn url_verifiee(texte: &str) -> Result<Uri, String> {
    let url: Uri = texte
        .parse()
        .map_err(|_| "LIBRE_PAIE_IA_URL illisible".to_owned())?;
    let autorite = url.authority().ok_or("LIBRE_PAIE_IA_URL : hôte absent")?;
    if autorite.as_str().contains('@') {
        return Err(
            "LIBRE_PAIE_IA_URL : identifiants dans l'URL refusés (clé par LIBRE_PAIE_IA_CLE_FILE)"
                .to_owned(),
        );
    }
    let hote = autorite.host();
    match url.scheme_str() {
        Some("https") if !hote.is_empty() => Ok(url),
        Some("http") if matches!(hote, "127.0.0.1" | "[::1]" | "::1") => Ok(url),
        Some("http") => Err(
            "LIBRE_PAIE_IA_URL : https exigé hors de la boucle locale (127.0.0.1, [::1])"
                .to_owned(),
        ),
        _ => Err("LIBRE_PAIE_IA_URL : schéma https attendu".to_owned()),
    }
}

/// Lit la configuration. `Ok(None)` : IA désactivée (défaut).
///
/// # Errors
/// Message (sans secret) si la configuration est incomplète ou contradictoire.
pub fn lire_config(
    lire: &dyn Fn(&str) -> Option<String>,
    lire_fichier: &dyn Fn(&Path) -> std::io::Result<String>,
) -> Result<Option<ConfigIa>, String> {
    let posee = |v: &str| lire(v).filter(|x| !x.is_empty());
    let autres: Vec<&str> = VARIABLES
        .iter()
        .skip(1)
        .copied()
        .filter(|v| posee(v).is_some())
        .collect();
    match posee("LIBRE_PAIE_IA").as_deref() {
        None | Some("desactivee") if autres.is_empty() => Ok(None),
        None | Some("desactivee") => Err(format!(
            "configuration de l'IA contradictoire : {} posée(s) sans LIBRE_PAIE_IA=passerelle",
            autres.join(", ")
        )),
        Some("passerelle") => {
            let url = url_verifiee(
                &posee("LIBRE_PAIE_IA_URL")
                    .ok_or("LIBRE_PAIE_IA=passerelle exige LIBRE_PAIE_IA_URL")?,
            )?;
            let modele = posee("LIBRE_PAIE_IA_MODELE")
                .ok_or("LIBRE_PAIE_IA=passerelle exige LIBRE_PAIE_IA_MODELE")?;
            if modele.len() > MODELE_MAX || modele.chars().any(char::is_control) {
                return Err("LIBRE_PAIE_IA_MODELE invalide".to_owned());
            }
            let chemin = posee("LIBRE_PAIE_IA_CLE_FILE")
                .ok_or("LIBRE_PAIE_IA=passerelle exige LIBRE_PAIE_IA_CLE_FILE")?;
            let cle = lire_fichier(Path::new(&chemin))
                .map_err(|_| "LIBRE_PAIE_IA_CLE_FILE illisible".to_owned())?
                .trim()
                .to_owned();
            if cle.is_empty() || HeaderValue::from_str(&format!("Bearer {cle}")).is_err() {
                return Err("LIBRE_PAIE_IA_CLE_FILE : clé vide ou invalide".to_owned());
            }
            let delai = match posee("LIBRE_PAIE_IA_DELAI") {
                Some(d) => d
                    .parse::<u64>()
                    .ok()
                    .filter(|d| (1..=DELAI_MAX).contains(d))
                    .ok_or(format!(
                        "LIBRE_PAIE_IA_DELAI : entier de 1 à {DELAI_MAX} attendu"
                    ))?,
                None => DELAI_PAR_DEFAUT,
            };
            Ok(Some(ConfigIa {
                url,
                modele,
                cle: CleApi(cle),
                delai: Duration::from_secs(delai),
            }))
        }
        Some(_) => Err("LIBRE_PAIE_IA : desactivee ou passerelle attendu".to_owned()),
    }
}

/// La passerelle : client HTTP et configuration.
pub struct Passerelle {
    config: ConfigIa,
    client: Client<HttpsConnector<HttpConnector>, Full<Bytes>>,
}

impl fmt::Debug for Passerelle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Passerelle")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

#[derive(Deserialize)]
struct Message {
    content: Option<String>,
}

#[derive(Deserialize)]
struct Choix {
    message: Message,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    total_tokens: Option<u64>,
}

#[derive(Deserialize)]
struct Reponse {
    model: String,
    choices: Vec<Choix>,
    usage: Option<Usage>,
}

/// Extrait la réponse du protocole : un seul choix, terminé normalement (`stop`), avec un contenu.
fn lire_reponse(octets: &[u8]) -> Result<ReponseChat, MotifRepli> {
    let r: Reponse = serde_json::from_slice(octets).map_err(|_| MotifRepli::ReponseIllisible)?;
    let [choix] = <[Choix; 1]>::try_from(r.choices).map_err(|_| MotifRepli::ReponseIllisible)?;
    if choix.finish_reason.as_deref() != Some("stop") {
        return Err(MotifRepli::ReponseIllisible);
    }
    let contenu = choix.message.content.ok_or(MotifRepli::ReponseIllisible)?;
    Ok(ReponseChat {
        modele: r.model,
        contenu,
        jetons: r.usage.and_then(|u| u.total_tokens),
    })
}

impl Passerelle {
    /// Client rustls + ring, racines de confiance du système.
    ///
    /// # Errors
    /// Message si les racines de confiance du système sont illisibles.
    // Le fournisseur ring est déprécié par rustls faute d'échange de clés post-quantique ; c'est
    // le seul fournisseur admis par `deny.toml` (aws-lc-sys interdit).
    #[allow(deprecated)]
    pub fn nouvelle(config: ConfigIa) -> Result<Self, String> {
        let connecteur = hyper_rustls::HttpsConnectorBuilder::new()
            .with_provider_and_native_roots(rustls::crypto::ring::default_provider())
            .map_err(|e| format!("racines de confiance : {e}"))?
            .https_or_http()
            .enable_http1()
            .build();
        Ok(Self {
            config,
            client: Client::builder(TokioExecutor::new()).build(connecteur),
        })
    }

    /// Sel de cache propre au dossier (`cache_salt`) : HMAC-SHA256 de l'identifiant du dossier,
    /// sous la clé d'API (secrète). Un autre client de la passerelle ne peut pas le deviner.
    #[must_use]
    pub fn sel(&self, cabinet: &str, dossier: &str) -> String {
        let cle = hmac::Key::new(hmac::HMAC_SHA256, self.config.cle.0.as_bytes());
        let message = format!("libre-paie/cache_salt\u{0}{cabinet}\u{0}{dossier}");
        hmac::sign(&cle, message.as_bytes())
            .as_ref()
            .iter()
            .map(|o| format!("{o:02x}"))
            .collect()
    }

    async fn echanger(&self, corps: Vec<u8>) -> Result<ReponseChat, MotifRepli> {
        let mut autorisation = HeaderValue::from_str(&format!("Bearer {}", self.config.cle.0))
            .map_err(|_| MotifRepli::Transport)?;
        autorisation.set_sensitive(true);
        let requete = hyper::Request::post(self.config.url.clone())
            .header(CONTENT_TYPE, "application/json")
            .header(AUTHORIZATION, autorisation)
            .body(Full::new(Bytes::from(corps)))
            .map_err(|_| MotifRepli::Transport)?;
        let reponse = self
            .client
            .request(requete)
            .await
            .map_err(|_| MotifRepli::Transport)?;
        if reponse.status() != hyper::StatusCode::OK {
            return Err(MotifRepli::Statut);
        }
        let octets = Limited::new(reponse.into_body(), TAILLE_MAX)
            .collect()
            .await
            .map_err(|_| MotifRepli::Taille)?
            .to_bytes();
        lire_reponse(&octets)
    }
}

impl LlmBackend for Passerelle {
    fn modele(&self) -> &str {
        &self.config.modele
    }

    async fn completer(&self, corps: Vec<u8>) -> Result<ReponseChat, MotifRepli> {
        tokio::time::timeout(self.config.delai, self.echanger(corps))
            .await
            .map_err(|_| MotifRepli::Delai)?
    }
}

#[cfg(test)]
mod tests;
