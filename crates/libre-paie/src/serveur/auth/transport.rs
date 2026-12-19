//! Transport HTTP vers le fournisseur d'identité : découverte, JWKS, point de jeton.
//!
//! Un trait, pour que les tests branchent un fournisseur simulé **en processus** (aucun réseau).
//! L'implémentation réelle ([`TransportHttps`]) n'accepte que `https`, passe par rustls avec le
//! fournisseur cryptographique ring et les racines de confiance du système, borne la durée
//! (10 s) et la taille des réponses (1 Mio).

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Bytes;
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use snafu::Snafu;
use url::Url;

use super::config::SecretClient;

/// Future en boîte, `Send` : rend les traits de ce module utilisables en objets (`dyn`), sans
/// `async_trait`.
pub(crate) type Futur<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Taille maximale d'une réponse du fournisseur.
const TAILLE_MAX: usize = 1 << 20;
/// Durée maximale d'un échange avec le fournisseur.
const DELAI: Duration = Duration::from_secs(10);

/// Requête vers le fournisseur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RequeteHttp {
    /// `GET` d'un document JSON (découverte, JWKS).
    Get(Url),
    /// `POST` d'un formulaire `application/x-www-form-urlencoded` (point de jeton).
    Formulaire {
        /// Destination.
        url: Url,
        /// Champs (le secret du client y figure en `client_secret_post` : ce type n'est jamais
        /// journalisé).
        champs: Vec<(String, String)>,
        /// En-tête `Authorization` (`client_secret_basic`), masqué.
        autorisation: Option<SecretClient>,
    },
}

/// Réponse du fournisseur.
#[derive(Debug, Clone)]
pub(crate) struct ReponseHttp {
    /// Statut HTTP.
    pub(crate) statut: u16,
    /// Corps.
    pub(crate) corps: Vec<u8>,
}

/// Échec du transport.
#[derive(Debug, Snafu)]
#[snafu(display("fournisseur d'identité injoignable : {raison}"))]
pub(crate) struct ErreurTransport {
    /// Raison (sans contenu de requête).
    pub(crate) raison: String,
}

/// Transport vers le fournisseur.
pub(crate) trait Transport: Send + Sync + fmt::Debug + 'static {
    /// Envoie `requete`.
    fn envoyer(&self, requete: RequeteHttp) -> Futur<'_, Result<ReponseHttp, ErreurTransport>>;
}

/// Transport réel : HTTPS seulement, rustls + ring, racines du système.
pub(crate) struct TransportHttps {
    client: Client<HttpsConnector<HttpConnector>, Full<Bytes>>,
}

impl fmt::Debug for TransportHttps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TransportHttps")
    }
}

impl TransportHttps {
    /// Client HTTPS. Échoue si les racines de confiance du système sont illisibles.
    // Le fournisseur ring est déprécié par rustls faute d'échange de clés post-quantique ; c'est
    // le seul fournisseur admis par `deny.toml` (aws-lc-sys interdit).
    #[allow(deprecated)]
    pub(crate) fn nouveau() -> Result<Self, ErreurTransport> {
        let connecteur = hyper_rustls::HttpsConnectorBuilder::new()
            .with_provider_and_native_roots(rustls::crypto::ring::default_provider())
            .map_err(|e| ErreurTransport {
                raison: format!("racines de confiance : {e}"),
            })?
            .https_only()
            .enable_http1()
            .build();
        Ok(Self {
            client: Client::builder(TokioExecutor::new()).build(connecteur),
        })
    }

    async fn echanger(&self, requete: RequeteHttp) -> Result<ReponseHttp, ErreurTransport> {
        let erreur = |raison: String| ErreurTransport { raison };
        let (url, construite) = match requete {
            RequeteHttp::Get(url) => {
                let r = hyper::Request::get(url.as_str())
                    .header(hyper::header::ACCEPT, "application/json")
                    .body(Full::new(Bytes::new()));
                (url, r)
            }
            RequeteHttp::Formulaire {
                url,
                champs,
                autorisation,
            } => {
                let corps = url::form_urlencoded::Serializer::new(String::new())
                    .extend_pairs(champs.iter())
                    .finish();
                let mut r = hyper::Request::post(url.as_str())
                    .header(
                        hyper::header::CONTENT_TYPE,
                        "application/x-www-form-urlencoded",
                    )
                    .header(hyper::header::ACCEPT, "application/json");
                if let Some(a) = &autorisation {
                    r = r.header(hyper::header::AUTHORIZATION, a.exposer());
                }
                let r = r.body(Full::new(Bytes::from(corps)));
                (url, r)
            }
        };
        if url.scheme() != "https" {
            return Err(erreur("https exigé".to_owned()));
        }
        let requete = construite.map_err(|e| erreur(format!("requête : {e}")))?;
        let reponse = self
            .client
            .request(requete)
            .await
            .map_err(|e| erreur(format!("{e}")))?;
        let statut = reponse.status().as_u16();
        let corps = Limited::new(reponse.into_body(), TAILLE_MAX)
            .collect()
            .await
            .map_err(|_| erreur("réponse illisible ou trop grande".to_owned()))?
            .to_bytes()
            .to_vec();
        Ok(ReponseHttp { statut, corps })
    }
}

impl Transport for TransportHttps {
    fn envoyer(&self, requete: RequeteHttp) -> Futur<'_, Result<ReponseHttp, ErreurTransport>> {
        Box::pin(async move {
            tokio::time::timeout(DELAI, self.echanger(requete))
                .await
                .map_err(|_| ErreurTransport {
                    raison: "délai dépassé".to_owned(),
                })?
        })
    }
}
