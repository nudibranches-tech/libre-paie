//! Fournisseur d'identité : découverte, JWKS en cache, échange du code.
//!
//! [`Fournisseur::initialiser`] est appelé **au démarrage** : document de découverte lu et
//! validé, JWKS joignable avec au moins une clé de signature. Un échec empêche le serveur de
//! démarrer (garde-fou d'exposition).

use std::sync::{Arc, RwLock};

use serde::Deserialize;
use snafu::Snafu;
use url::Url;

use super::config::{ConfigOidc, VAR_HOTES_ADMIS, hote_port};
use super::jeton::{self, Attendus, Identite, Jwks, RefusJeton};
use super::transport::{RequeteHttp, Transport};

use super::bornes::DUREE_JWKS;
/// Intervalle minimal entre deux relectures du JWKS (clé inconnue), en secondes.
const INTERVALLE_RELECTURE: u64 = 60;

/// Erreur du fournisseur.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub(crate) enum ErreurFournisseur {
    /// Le fournisseur ne répond pas.
    #[snafu(display("{source}"))]
    Injoignable {
        /// Cause.
        source: super::transport::ErreurTransport,
    },
    /// Réponse refusée.
    #[snafu(display("réponse du fournisseur refusée : {raison}"))]
    Reponse {
        /// Cause, dans une liste fermée (publiable dans le journal d'audit).
        cause: &'static str,
        /// Raison (message de démarrage ; jamais journalisée dans l'audit).
        raison: String,
    },
    /// ID token refusé.
    #[snafu(display("ID token refusé : {}", motif.code()))]
    Jeton {
        /// Motif.
        motif: RefusJeton,
    },
}

impl ErreurFournisseur {
    /// Cause, dans une liste fermée, publiable dans le journal d'audit : aucun contenu reçu,
    /// aucun jeton, aucune donnée personnelle.
    pub(crate) fn cause(&self) -> &'static str {
        match self {
            Self::Injoignable { .. } => "fournisseur_injoignable",
            Self::Reponse { cause, .. } => cause,
            Self::Jeton { motif } => motif.code(),
        }
    }
}

/// Codes d'erreur du point de jeton reconnus (RFC 6749, § 5.2).
const ERREURS_POINT_DE_JETON: [&str; 6] = [
    "invalid_request",
    "invalid_client",
    "invalid_grant",
    "unauthorized_client",
    "unsupported_grant_type",
    "invalid_scope",
];

#[derive(Deserialize)]
struct ErreurOAuth {
    error: String,
}

/// Cause d'une réponse non 200 : code d'erreur OAuth reconnu, sinon classe du statut.
fn cause_statut(statut: u16, corps: &[u8]) -> &'static str {
    let code = serde_json::from_slice::<ErreurOAuth>(corps)
        .ok()
        .and_then(|e| {
            ERREURS_POINT_DE_JETON
                .iter()
                .find(|c| **c == e.error)
                .copied()
        });
    let classe = axum::http::StatusCode::from_u16(statut).ok();
    match code {
        Some(c) => c,
        None if classe.is_some_and(|s| s.is_client_error()) => "statut_4xx",
        None if classe.is_some_and(|s| s.is_server_error()) => "statut_5xx",
        None => "statut_inattendu",
    }
}

/// Document de découverte, réduit à ce que libre-paie utilise.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Metadonnees {
    /// Émetteur.
    pub(crate) issuer: String,
    /// Point d'autorisation.
    pub(crate) authorization_endpoint: Url,
    /// Point de jeton.
    pub(crate) token_endpoint: Url,
    /// JWKS.
    pub(crate) jwks_uri: Url,
    /// Point de déconnexion (RP-initiated logout), s'il existe.
    #[serde(default)]
    pub(crate) end_session_endpoint: Option<Url>,
    /// Méthodes PKCE annoncées.
    #[serde(default)]
    pub(crate) code_challenge_methods_supported: Option<Vec<String>>,
    /// Méthodes d'authentification du client au point de jeton (absent : `client_secret_basic`,
    /// OpenID Connect Discovery 1.0, § 3).
    #[serde(default)]
    pub(crate) token_endpoint_auth_methods_supported: Option<Vec<String>>,
}

/// Authentification du client au point de jeton, choisie au démarrage parmi les méthodes
/// annoncées.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MethodeClient {
    /// `client_secret_basic` : en-tête `Authorization` (préférée, RFC 6749, § 2.3.1).
    Basic,
    /// `client_secret_post` : `client_id` et `client_secret` dans le corps.
    Post,
    /// `none` : client public (PKCE seul).
    Aucune,
}

/// Choisit la méthode : un client confidentiel prend `client_secret_basic` si elle est annoncée
/// (ou si la liste est absente), sinon `client_secret_post` ; un client public exige `none`
/// quand la liste est donnée. Aucune méthode compatible : refus au démarrage.
fn choisir_methode(
    secret: bool,
    annoncees: Option<&[String]>,
) -> Result<MethodeClient, ErreurFournisseur> {
    let annoncee = |m: &str| annoncees.is_none_or(|l| l.iter().any(|x| x == m));
    match secret {
        true if annoncee("client_secret_basic") => Ok(MethodeClient::Basic),
        true if annoncees.is_some_and(|l| l.iter().any(|x| x == "client_secret_post")) => {
            Ok(MethodeClient::Post)
        }
        false if annoncee("none") => Ok(MethodeClient::Aucune),
        _ => Err(ErreurFournisseur::Reponse {
            cause: "decouverte",
            raison: "aucune méthode d'authentification du client compatible avec token_endpoint_auth_methods_supported".to_owned(),
        }),
    }
}

/// Le point `u` est-il sur l'hôte de l'émetteur, ou sur un hôte admis par la configuration ?
fn hote_admis(u: &Url, config: &ConfigOidc, quoi: &str) -> Result<(), ErreurFournisseur> {
    let emetteur = Url::parse(&config.emetteur).ok();
    let hote = hote_port(u);
    let admis = hote.is_some()
        && (hote == emetteur.as_ref().and_then(hote_port)
            || hote
                .as_ref()
                .is_some_and(|h| config.hotes_admis.contains(h)));
    if admis {
        Ok(())
    } else {
        Err(ErreurFournisseur::Reponse {
            cause: "decouverte",
            raison: format!(
                "{quoi} hors de l'hôte de l'émetteur (ajoutez son hôte à {VAR_HOTES_ADMIS} s'il est légitime)"
            ),
        })
    }
}

#[derive(Debug)]
struct Cache {
    jwks: Jwks,
    lu_a: u64,
}

/// Fournisseur validé au démarrage.
#[derive(Debug)]
pub(crate) struct Fournisseur {
    config: ConfigOidc,
    meta: Metadonnees,
    methode: MethodeClient,
    transport: Arc<dyn Transport>,
    cache: RwLock<Cache>,
}

fn https(u: &Url, quoi: &str) -> Result<(), ErreurFournisseur> {
    if u.scheme() == "https" && u.host_str().is_some() {
        Ok(())
    } else {
        Err(ErreurFournisseur::Reponse {
            cause: "decouverte",
            raison: format!("{quoi} doit être en https"),
        })
    }
}

async fn lire_json(
    transport: &dyn Transport,
    requete: RequeteHttp,
    quoi: &str,
) -> Result<Vec<u8>, ErreurFournisseur> {
    let r = transport
        .envoyer(requete)
        .await
        .map_err(|source| ErreurFournisseur::Injoignable { source })?;
    if r.statut != axum::http::StatusCode::OK.as_u16() {
        return Err(ErreurFournisseur::Reponse {
            cause: cause_statut(r.statut, &r.corps),
            raison: format!("{quoi} : statut HTTP {}", r.statut),
        });
    }
    Ok(r.corps)
}

#[derive(Deserialize)]
struct ReponseJeton {
    id_token: String,
    token_type: String,
}

impl Fournisseur {
    /// Lit la découverte et le JWKS, et les valide. `maintenant` : secondes Unix.
    pub(crate) async fn initialiser(
        config: ConfigOidc,
        transport: Arc<dyn Transport>,
        maintenant: u64,
    ) -> Result<Self, ErreurFournisseur> {
        let url = Url::parse(&format!(
            "{}/.well-known/openid-configuration",
            config.emetteur.trim_end_matches('/')
        ))
        .map_err(|_| ErreurFournisseur::Reponse {
            cause: "decouverte",
            raison: "URL de découverte invalide".to_owned(),
        })?;
        let corps = lire_json(transport.as_ref(), RequeteHttp::Get(url), "découverte").await?;
        let meta: Metadonnees =
            serde_json::from_slice(&corps).map_err(|_| ErreurFournisseur::Reponse {
                cause: "decouverte",
                raison: "document de découverte illisible".to_owned(),
            })?;
        if meta.issuer != config.emetteur {
            return Err(ErreurFournisseur::Reponse {
                cause: "decouverte",
                raison: "l'émetteur annoncé diffère de l'émetteur configuré".to_owned(),
            });
        }
        https(&meta.authorization_endpoint, "authorization_endpoint")?;
        https(&meta.token_endpoint, "token_endpoint")?;
        https(&meta.jwks_uri, "jwks_uri")?;
        if let Some(u) = &meta.end_session_endpoint {
            https(u, "end_session_endpoint")?;
        }
        hote_admis(
            &meta.authorization_endpoint,
            &config,
            "authorization_endpoint",
        )?;
        hote_admis(&meta.token_endpoint, &config, "token_endpoint")?;
        hote_admis(&meta.jwks_uri, &config, "jwks_uri")?;
        if let Some(u) = &meta.end_session_endpoint {
            hote_admis(u, &config, "end_session_endpoint")?;
        }
        let methode = choisir_methode(
            config.client_secret.is_some(),
            meta.token_endpoint_auth_methods_supported.as_deref(),
        )?;
        if let Some(m) = &meta.code_challenge_methods_supported
            && !m.iter().any(|x| x == "S256")
        {
            return Err(ErreurFournisseur::Reponse {
                cause: "decouverte",
                raison: "PKCE S256 non pris en charge".to_owned(),
            });
        }
        let jwks = Self::lire_jwks(transport.as_ref(), &meta.jwks_uri).await?;
        Ok(Self {
            config,
            meta,
            methode,
            transport,
            cache: RwLock::new(Cache {
                jwks,
                lu_a: maintenant,
            }),
        })
    }

    async fn lire_jwks(transport: &dyn Transport, url: &Url) -> Result<Jwks, ErreurFournisseur> {
        let corps = lire_json(transport, RequeteHttp::Get(url.clone()), "JWKS").await?;
        Jwks::depuis_json(&corps).map_err(|r| ErreurFournisseur::Reponse {
            cause: "jwks_illisible",
            raison: r.to_owned(),
        })
    }

    /// Méthode d'authentification du client retenue au démarrage.
    #[cfg(test)]
    pub(crate) fn methode(&self) -> MethodeClient {
        self.methode
    }

    /// Configuration.
    pub(crate) fn config(&self) -> &ConfigOidc {
        &self.config
    }

    /// Nombre de clés en cache (contrôle de démarrage).
    pub(crate) fn nombre_de_cles(&self) -> usize {
        self.cache.read().map(|c| c.jwks.len()).unwrap_or(0)
    }

    fn jwks(&self) -> Result<(Jwks, u64), ErreurFournisseur> {
        self.cache
            .read()
            .map(|c| (c.jwks.clone(), c.lu_a))
            .map_err(|_| ErreurFournisseur::Reponse {
                cause: "cache_jwks",
                raison: "cache JWKS empoisonné".to_owned(),
            })
    }

    async fn relire(&self, maintenant: u64) -> Result<Jwks, ErreurFournisseur> {
        let jwks = Self::lire_jwks(self.transport.as_ref(), &self.meta.jwks_uri).await?;
        if let Ok(mut c) = self.cache.write() {
            c.jwks = jwks.clone();
            c.lu_a = maintenant;
        }
        Ok(jwks)
    }

    /// URL d'autorisation (code + PKCE S256), avec `acr_values` si la politique MFA en donne.
    pub(crate) fn url_autorisation(&self, state: &str, nonce: &str, defi: &str) -> Url {
        let mut u = self.meta.authorization_endpoint.clone();
        {
            let mut q = u.query_pairs_mut();
            q.append_pair("response_type", "code")
                .append_pair("client_id", &self.config.client_id)
                .append_pair("redirect_uri", &self.config.url_retour())
                .append_pair("scope", &self.config.portees)
                .append_pair("state", state)
                .append_pair("nonce", nonce)
                .append_pair("code_challenge", defi)
                .append_pair("code_challenge_method", "S256");
            if !self.config.mfa.acr.is_empty() {
                let acr: Vec<&str> = self.config.mfa.acr.iter().map(String::as_str).collect();
                q.append_pair("acr_values", &acr.join(" "));
            }
        }
        u
    }

    /// URL de déconnexion chez le fournisseur (RP-initiated logout), si elle existe. Seul
    /// `client_id` est transmis : aucun jeton ne passe par le navigateur (`id_token_hint` n'est
    /// pas envoyé ; le fournisseur demande alors confirmation à l'utilisateur).
    pub(crate) fn url_deconnexion(&self) -> Option<Url> {
        let mut u = self.meta.end_session_endpoint.clone()?;
        u.query_pairs_mut()
            .append_pair("client_id", &self.config.client_id);
        Some(u)
    }

    /// Échange `code` contre l'ID token, et le valide. Le jeton d'accès est ignoré et jamais
    /// conservé.
    pub(crate) async fn echanger(
        &self,
        code: &str,
        verificateur: &str,
        nonce: &str,
        maintenant: u64,
    ) -> Result<Identite, ErreurFournisseur> {
        let mut champs = vec![
            ("grant_type".to_owned(), "authorization_code".to_owned()),
            ("code".to_owned(), code.to_owned()),
            ("redirect_uri".to_owned(), self.config.url_retour()),
            ("code_verifier".to_owned(), verificateur.to_owned()),
        ];
        let mut autorisation = None;
        match (self.methode, &self.config.client_secret) {
            (MethodeClient::Basic, Some(s)) => {
                autorisation = Some(s.entete_basic(&self.config.client_id));
            }
            (MethodeClient::Post, Some(s)) => {
                champs.push(("client_id".to_owned(), self.config.client_id.clone()));
                champs.push(("client_secret".to_owned(), s.exposer().to_owned()));
            }
            _ => champs.push(("client_id".to_owned(), self.config.client_id.clone())),
        }
        let corps = lire_json(
            self.transport.as_ref(),
            RequeteHttp::Formulaire {
                url: self.meta.token_endpoint.clone(),
                champs,
                autorisation,
            },
            "point de jeton",
        )
        .await?;
        let r: ReponseJeton =
            serde_json::from_slice(&corps).map_err(|_| ErreurFournisseur::Reponse {
                cause: "reponse_illisible",
                raison: "réponse du point de jeton illisible".to_owned(),
            })?;
        if !r.token_type.eq_ignore_ascii_case("bearer") {
            return Err(ErreurFournisseur::Reponse {
                cause: "type_de_jeton",
                raison: "type de jeton inattendu".to_owned(),
            });
        }
        let attendus = Attendus {
            emetteur: &self.config.emetteur,
            client_id: &self.config.client_id,
            nonce,
            maintenant,
        };
        let (mut jwks, mut lu_a) = self.jwks()?;
        if maintenant.saturating_sub(lu_a) >= DUREE_JWKS {
            // Cache périmé : relu avant usage, pour qu'une clé retirée cesse d'être acceptée.
            jwks = self.relire(maintenant).await?;
            lu_a = maintenant;
        }
        match jeton::valider(&r.id_token, &jwks, &attendus) {
            Err(RefusJeton::CleInconnue)
                if maintenant.saturating_sub(lu_a) >= INTERVALLE_RELECTURE =>
            {
                // Rotation des clés chez le fournisseur : une relecture, au plus une par minute.
                let jwks = self.relire(maintenant).await?;
                jeton::valider(&r.id_token, &jwks, &attendus)
            }
            autre => autre,
        }
        .map_err(|motif| ErreurFournisseur::Jeton { motif })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cause_statut_liste_fermee() {
        for (statut, corps, attendu) in [
            (400, &br#"{"error":"invalid_grant"}"#[..], "invalid_grant"),
            (401, br#"{"error":"invalid_client"}"#, "invalid_client"),
            (400, br#"{"error":"valeur-libre\n"}"#, "statut_4xx"),
            (503, b"<html>", "statut_5xx"),
            (302, b"", "statut_inattendu"),
        ] {
            assert_eq!(cause_statut(statut, corps), attendu, "{statut}");
        }
    }
}
