//! Validation de l'ID token : fonctions **pures** (l'heure est un paramètre).
//!
//! Contrôles, tous en échec fermé :
//! - algorithme dans une liste fermée (`RS256`, `PS256`, `ES256`) ; jamais `none` ni HMAC ;
//! - clé trouvée dans le JWKS par `kid` **et** algorithme, signature vérifiée (ring) ;
//! - `iss` égal à l'émetteur configuré, octet pour octet ;
//! - `aud` contient le client ; si plusieurs audiences, `azp` est exigé ; `azp`, s'il est
//!   présent, désigne le client ;
//! - `exp` non dépassé, `iat` ni dans le futur ni trop ancien, `nbf` (s'il est présent) atteint
//!   (tolérance d'horloge : 60 s) ;
//! - `nonce` égal à celui du flux, comparé en temps constant ;
//! - `sub` présent.
//!
//! Les revendications ne servent qu'à **identifier** : rôles et rattachements viennent de
//! l'annuaire de libre-paie, jamais du jeton.

use std::collections::HashSet;
use std::fmt;

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use serde::Deserialize;

use super::aleatoire::egaux;

/// Tolérance d'horloge entre le fournisseur et ce serveur, en secondes.
pub(crate) const TOLERANCE: u64 = 60;
pub(crate) use super::bornes::AGE_MAX;

/// Algorithmes de signature admis.
pub(crate) const ALGORITHMES: [Algorithm; 3] =
    [Algorithm::RS256, Algorithm::PS256, Algorithm::ES256];

/// Motif d'un refus d'ID token (publiable dans le journal : aucun contenu du jeton).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RefusJeton {
    /// Jeton ou en-tête illisible.
    Format,
    /// Algorithme hors liste.
    Algorithme,
    /// Aucune clé du JWKS ne correspond.
    CleInconnue,
    /// Signature invalide.
    Signature,
    /// `iss` différent de l'émetteur configuré.
    Emetteur,
    /// Le client n'est pas dans `aud`, ou `azp` désigne un autre client.
    Audience,
    /// Jeton expiré.
    Expire,
    /// `iat` dans le futur ou trop ancien.
    Emission,
    /// `nbf` dans le futur : jeton pas encore valide.
    PasEncoreValide,
    /// `nonce` absent ou différent de celui du flux.
    Nonce,
    /// `sub` absent ou mal formé.
    Sujet,
}

impl RefusJeton {
    /// Code stable, pour le journal d'audit.
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Format => "jeton_format",
            Self::Algorithme => "jeton_algorithme",
            Self::CleInconnue => "jeton_cle_inconnue",
            Self::Signature => "jeton_signature",
            Self::Emetteur => "jeton_emetteur",
            Self::Audience => "jeton_audience",
            Self::Expire => "jeton_expire",
            Self::Emission => "jeton_emission",
            Self::PasEncoreValide => "jeton_pas_encore_valide",
            Self::Nonce => "jeton_nonce",
            Self::Sujet => "jeton_sujet",
        }
    }
}

/// Clé publique du fournisseur.
#[derive(Clone)]
pub(crate) struct Cle {
    kid: Option<String>,
    alg: Algorithm,
    cle: DecodingKey,
}

impl fmt::Debug for Cle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cle({:?}, {:?})", self.kid, self.alg)
    }
}

/// Jeu de clés publiques (JWKS), réduit aux clés de signature utilisables.
#[derive(Debug, Clone, Default)]
pub(crate) struct Jwks(Vec<Cle>);

#[derive(Deserialize)]
struct JwkBrut {
    kty: String,
    #[serde(default)]
    kid: Option<String>,
    #[serde(default, rename = "use")]
    usage: Option<String>,
    #[serde(default)]
    alg: Option<String>,
    #[serde(default)]
    n: Option<String>,
    #[serde(default)]
    e: Option<String>,
    #[serde(default)]
    crv: Option<String>,
    #[serde(default)]
    x: Option<String>,
    #[serde(default)]
    y: Option<String>,
}

#[derive(Deserialize)]
struct JwksBrut {
    keys: Vec<JwkBrut>,
}

fn algorithme(nom: &str) -> Option<Algorithm> {
    match nom {
        "RS256" => Some(Algorithm::RS256),
        "PS256" => Some(Algorithm::PS256),
        "ES256" => Some(Algorithm::ES256),
        _ => None,
    }
}

impl Jwks {
    /// Lit un JWKS. Les clés de chiffrement, d'un type ou d'un algorithme non admis sont
    /// ignorées ; aucune clé utilisable est une erreur.
    pub(crate) fn depuis_json(octets: &[u8]) -> Result<Self, &'static str> {
        let brut: JwksBrut = serde_json::from_slice(octets).map_err(|_| "JWKS illisible")?;
        let mut cles = Vec::new();
        for k in brut.keys {
            if k.usage.as_deref().is_some_and(|u| u != "sig") {
                continue;
            }
            let alg = match (k.kty.as_str(), k.alg.as_deref()) {
                ("RSA", None) => Some(Algorithm::RS256),
                ("RSA", Some(a @ ("RS256" | "PS256"))) => algorithme(a),
                ("EC", None | Some("ES256")) if k.crv.as_deref() == Some("P-256") => {
                    Some(Algorithm::ES256)
                }
                _ => None,
            };
            let Some(alg) = alg else { continue };
            let cle = match (alg, &k.n, &k.e, &k.x, &k.y) {
                (Algorithm::RS256 | Algorithm::PS256, Some(n), Some(e), _, _) => {
                    DecodingKey::from_rsa_components(n, e).ok()
                }
                (Algorithm::ES256, _, _, Some(x), Some(y)) => {
                    DecodingKey::from_ec_components(x, y).ok()
                }
                _ => None,
            };
            if let Some(cle) = cle {
                cles.push(Cle {
                    kid: k.kid,
                    alg,
                    cle,
                });
            }
        }
        if cles.is_empty() {
            return Err("JWKS sans clé de signature utilisable");
        }
        Ok(Self(cles))
    }

    /// Nombre de clés utilisables.
    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    /// Clé pour `kid` et `alg`. Sans `kid`, seulement s'il n'y a qu'une clé de cet algorithme.
    pub(crate) fn trouver(&self, kid: Option<&str>, alg: Algorithm) -> Option<&DecodingKey> {
        let mut candidates = self
            .0
            .iter()
            .filter(|c| c.alg == alg && (kid.is_none() || c.kid.as_deref() == kid));
        let premiere = candidates.next()?;
        if kid.is_none() && candidates.next().is_some() {
            return None;
        }
        Some(&premiere.cle)
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Audience {
    Une(String),
    Plusieurs(Vec<String>),
}

#[derive(Deserialize)]
struct Revendications {
    iss: String,
    sub: Option<String>,
    aud: Audience,
    exp: u64,
    iat: u64,
    #[serde(default)]
    nbf: Option<u64>,
    #[serde(default)]
    nonce: Option<String>,
    #[serde(default)]
    azp: Option<String>,
    #[serde(default)]
    acr: Option<String>,
    #[serde(default)]
    amr: Option<Vec<String>>,
}

/// Ce que la validation attend.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Attendus<'a> {
    /// Émetteur configuré.
    pub(crate) emetteur: &'a str,
    /// Identifiant du client.
    pub(crate) client_id: &'a str,
    /// `nonce` du flux.
    pub(crate) nonce: &'a str,
    /// Heure courante (secondes depuis l'époque Unix).
    pub(crate) maintenant: u64,
}

/// Identité extraite d'un ID token valide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Identite {
    /// Émetteur.
    pub(crate) emetteur: String,
    /// Sujet chez l'émetteur.
    pub(crate) sujet: String,
    /// Niveau d'authentification (`acr`), s'il est fourni.
    pub(crate) acr: Option<String>,
    /// Méthodes d'authentification (`amr`), si elles sont fournies.
    pub(crate) amr: Vec<String>,
}

/// Valide l'ID token `jeton` contre les clés `jwks` et les valeurs `attendus`.
pub(crate) fn valider(jeton: &str, jwks: &Jwks, a: &Attendus<'_>) -> Result<Identite, RefusJeton> {
    let entete = decode_header(jeton).map_err(|_| RefusJeton::Format)?;
    if !ALGORITHMES.contains(&entete.alg) {
        return Err(RefusJeton::Algorithme);
    }
    let cle = jwks
        .trouver(entete.kid.as_deref(), entete.alg)
        .ok_or(RefusJeton::CleInconnue)?;
    // Signature seulement : les revendications sont contrôlées ci-dessous, avec l'heure fournie.
    let mut v = Validation::new(entete.alg);
    v.algorithms = vec![entete.alg];
    v.validate_exp = false;
    v.validate_nbf = false;
    v.validate_aud = false;
    v.required_spec_claims = HashSet::new();
    let r = decode::<Revendications>(jeton, cle, &v)
        .map_err(|e| match e.kind() {
            jsonwebtoken::errors::ErrorKind::InvalidSignature => RefusJeton::Signature,
            jsonwebtoken::errors::ErrorKind::InvalidAlgorithm => RefusJeton::Algorithme,
            _ => RefusJeton::Format,
        })?
        .claims;
    if r.iss != a.emetteur {
        return Err(RefusJeton::Emetteur);
    }
    let audiences = match r.aud {
        Audience::Une(x) => vec![x],
        Audience::Plusieurs(v) => v,
    };
    if !audiences.iter().any(|x| x == a.client_id) {
        return Err(RefusJeton::Audience);
    }
    match r.azp.as_deref() {
        Some(azp) if azp != a.client_id => return Err(RefusJeton::Audience),
        None if audiences.len() > 1 => return Err(RefusJeton::Audience),
        _ => {}
    }
    if a.maintenant >= r.exp.saturating_add(TOLERANCE) {
        return Err(RefusJeton::Expire);
    }
    if r.iat > a.maintenant.saturating_add(TOLERANCE)
        || r.iat.saturating_add(AGE_MAX).saturating_add(TOLERANCE) < a.maintenant
    {
        return Err(RefusJeton::Emission);
    }
    if r.nbf
        .is_some_and(|nbf| nbf > a.maintenant.saturating_add(TOLERANCE))
    {
        return Err(RefusJeton::PasEncoreValide);
    }
    match r.nonce.as_deref() {
        Some(n) if egaux(n, a.nonce) => {}
        _ => return Err(RefusJeton::Nonce),
    }
    let sujet = r.sub.unwrap_or_default();
    if sujet.is_empty()
        || sujet.len() > super::bornes::IDENTIFIANT_MAX
        || sujet.chars().any(char::is_control)
    {
        return Err(RefusJeton::Sujet);
    }
    Ok(Identite {
        emetteur: r.iss,
        sujet,
        acr: r.acr,
        amr: r.amr.unwrap_or_default(),
    })
}
