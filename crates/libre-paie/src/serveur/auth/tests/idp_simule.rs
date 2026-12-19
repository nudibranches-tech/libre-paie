//! Fournisseur d'identité **simulé, en processus** : découverte, JWKS, point de jeton. Aucun
//! réseau : il implémente [`Transport`]. Il vérifie lui-même PKCE (S256), le client, l'URL de
//! redirection et l'usage unique du code, puis signe l'ID token avec la clé choisie par le test.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair};
use serde_json::{Value, json};
use url::Url;

use crate::serveur::auth::aleatoire::defi_pkce;
use crate::serveur::auth::transport::{
    ErreurTransport, Futur, ReponseHttp, RequeteHttp, Transport,
};

/// Émetteur simulé.
pub(crate) const EMETTEUR: &str = "https://idp.test/emetteur";
/// Client simulé.
pub(crate) const CLIENT: &str = "client-libre-paie";
/// Secret du client simulé.
pub(crate) const SECRET: &str = "secret-de-test";
/// URL publique de l'application simulée.
pub(crate) const PUBLIQUE: &str = "https://paie.test";

const CLE_RSA: &[u8] = include_bytes!("fixtures/cle-rsa-test.der");
const JWK_RSA: &str = include_str!("fixtures/jwk-rsa-test.json");

/// Clé qui signe le prochain ID token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signataire {
    /// RSA du JWKS (`rsa-1`, RS256), comme un fournisseur courant.
    Rsa,
    /// ECDSA P-256 du JWKS (`ec-1`, ES256).
    Ec,
    /// ECDSA P-256 **hors JWKS**, annoncée sous le `kid` `ec-1` (signature invalide).
    Etrangere,
    /// Clé ECDSA inconnue, `kid` absent du JWKS.
    KidInconnu,
    /// `alg: none`, sans signature.
    Aucune,
}

/// Modification des revendications avant signature.
pub(crate) type Retouche = Arc<dyn Fn(&mut Value) + Send + Sync>;

#[derive(Debug, Clone)]
struct Autorisation {
    nonce: String,
    defi: String,
    redirect_uri: String,
    sujet: String,
    acr: Option<String>,
}

struct Etat {
    decouverte: Option<Retouche>,
    codes: HashMap<String, Autorisation>,
    signataire: Signataire,
    retouche: Option<Retouche>,
    appels_jwks: usize,
    joignable: bool,
    suivant: u64,
    methode_vue: Option<&'static str>,
}

/// Le fournisseur simulé.
pub(crate) struct IdpSimule {
    etat: Mutex<Etat>,
    ec: Vec<u8>,
    ec_publique: Vec<u8>,
    etrangere: Vec<u8>,
    /// Horloge partagée avec l'application (secondes Unix).
    pub(crate) horloge: Arc<AtomicU64>,
}

impl std::fmt::Debug for IdpSimule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("IdpSimule")
    }
}

fn cle_ec() -> (Vec<u8>, Vec<u8>) {
    let rng = SystemRandom::new();
    let pkcs8 = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &rng).unwrap();
    let paire =
        EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref(), &rng).unwrap();
    (
        pkcs8.as_ref().to_vec(),
        paire.public_key().as_ref().to_vec(),
    )
}

fn b64(o: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(o)
}

fn json_200(v: &Value) -> ReponseHttp {
    ReponseHttp {
        statut: 200,
        corps: serde_json::to_vec(v).unwrap(),
    }
}

fn erreur(statut: u16, code: &str) -> ReponseHttp {
    ReponseHttp {
        statut,
        corps: serde_json::to_vec(&json!({ "error": code })).unwrap(),
    }
}

impl IdpSimule {
    /// Fournisseur neuf, horloge à `maintenant`.
    pub(crate) fn nouveau(maintenant: u64) -> Arc<Self> {
        let (ec, ec_publique) = cle_ec();
        let (etrangere, _) = cle_ec();
        Arc::new(Self {
            etat: Mutex::new(Etat {
                decouverte: None,
                codes: HashMap::new(),
                signataire: Signataire::Rsa,
                retouche: None,
                appels_jwks: 0,
                joignable: true,
                suivant: 0,
                methode_vue: None,
            }),
            ec,
            ec_publique,
            etrangere,
            horloge: Arc::new(AtomicU64::new(maintenant)),
        })
    }

    /// Heure courante.
    pub(crate) fn maintenant(&self) -> u64 {
        self.horloge.load(Ordering::SeqCst)
    }

    /// Avance l'horloge de `secondes`.
    pub(crate) fn avancer(&self, secondes: u64) {
        self.horloge.fetch_add(secondes, Ordering::SeqCst);
    }

    /// Clé du prochain ID token.
    pub(crate) fn signer_avec(&self, s: Signataire) {
        self.etat.lock().unwrap().signataire = s;
    }

    /// Modifie les revendications des prochains ID tokens.
    pub(crate) fn retoucher(&self, r: impl Fn(&mut Value) + Send + Sync + 'static) {
        self.etat.lock().unwrap().retouche = Some(Arc::new(r));
    }

    /// Modifie le document de découverte servi.
    pub(crate) fn retoucher_decouverte(&self, r: impl Fn(&mut Value) + Send + Sync + 'static) {
        self.etat.lock().unwrap().decouverte = Some(Arc::new(r));
    }

    /// Rend le fournisseur injoignable (ou de nouveau joignable).
    pub(crate) fn joignable(&self, oui: bool) {
        self.etat.lock().unwrap().joignable = oui;
    }

    /// Méthode d'authentification du client vue au dernier appel du point de jeton.
    pub(crate) fn methode_vue(&self) -> Option<&'static str> {
        self.etat.lock().unwrap().methode_vue
    }

    /// Nombre de lectures du JWKS.
    pub(crate) fn appels_jwks(&self) -> usize {
        self.etat.lock().unwrap().appels_jwks
    }

    /// L'utilisateur `sujet` s'authentifie (niveau `acr`) sur l'URL d'autorisation `url` : le
    /// fournisseur vérifie la requête et rend le `code` et le `state` à renvoyer à l'application.
    pub(crate) fn authentifier(
        &self,
        url: &str,
        sujet: &str,
        acr: Option<&str>,
    ) -> (String, String) {
        let u = Url::parse(url).unwrap();
        assert_eq!(u.origin().ascii_serialization(), "https://idp.test");
        assert_eq!(u.path(), "/emetteur/protocol/openid-connect/auth");
        let q: HashMap<String, String> = u.query_pairs().into_owned().collect();
        assert_eq!(q["response_type"], "code");
        assert_eq!(q["client_id"], CLIENT);
        assert_eq!(q["code_challenge_method"], "S256");
        assert_eq!(q["redirect_uri"], format!("{PUBLIQUE}/auth/retour"));
        assert!(q["scope"].split(' ').any(|p| p == "openid"));
        let mut e = self.etat.lock().unwrap();
        e.suivant += 1;
        let code = format!("code-{}", e.suivant);
        e.codes.insert(
            code.clone(),
            Autorisation {
                nonce: q["nonce"].clone(),
                defi: q["code_challenge"].clone(),
                redirect_uri: q["redirect_uri"].clone(),
                sujet: sujet.to_owned(),
                acr: acr.map(str::to_owned),
            },
        );
        (code, q["state"].clone())
    }

    fn jwks(&self) -> Value {
        let pk = &self.ec_publique;
        let rsa: Value = serde_json::from_str(JWK_RSA).unwrap();
        json!({ "keys": [
            rsa,
            { "kty": "EC", "kid": "ec-1", "use": "sig", "alg": "ES256", "crv": "P-256",
              "x": b64(&pk[1..33]), "y": b64(&pk[33..65]) },
            { "kty": "RSA", "kid": "chiffrement", "use": "enc", "n": "AQAB", "e": "AQAB" },
        ]})
    }

    fn signer(&self, revendications: &Value, s: Signataire) -> String {
        let (alg, kid, cle) = match s {
            Signataire::Rsa => (
                Algorithm::RS256,
                "rsa-1",
                EncodingKey::from_rsa_der(CLE_RSA),
            ),
            Signataire::Ec => (Algorithm::ES256, "ec-1", EncodingKey::from_ec_der(&self.ec)),
            Signataire::Etrangere => (
                Algorithm::ES256,
                "ec-1",
                EncodingKey::from_ec_der(&self.etrangere),
            ),
            Signataire::KidInconnu => (
                Algorithm::ES256,
                "ec-2",
                EncodingKey::from_ec_der(&self.etrangere),
            ),
            Signataire::Aucune => {
                let entete = b64(br#"{"alg":"none","typ":"JWT","kid":"rsa-1"}"#);
                let corps = b64(&serde_json::to_vec(revendications).unwrap());
                return format!("{entete}.{corps}.");
            }
        };
        let mut h = Header::new(alg);
        h.kid = Some(kid.to_owned());
        encode(&h, revendications, &cle).unwrap()
    }

    /// Point de jeton : le client s'authentifie par `client_secret_basic` (en-tête) ou
    /// `client_secret_post` (corps), jamais les deux (RFC 6749, § 2.3.1).
    fn jeton(&self, champs: &HashMap<String, String>, basic: Option<&str>) -> ReponseHttp {
        let mut e = self.etat.lock().unwrap();
        let attendu = format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(format!("{CLIENT}:{SECRET}"))
        );
        let methode = match basic {
            Some(b) if b == attendu && !champs.contains_key("client_secret") => {
                "client_secret_basic"
            }
            None if champs.get("client_id").map(String::as_str) == Some(CLIENT)
                && champs.get("client_secret").map(String::as_str) == Some(SECRET) =>
            {
                "client_secret_post"
            }
            _ => return erreur(401, "invalid_client"),
        };
        e.methode_vue = Some(methode);
        if champs.get("grant_type").map(String::as_str) != Some("authorization_code") {
            return erreur(400, "unsupported_grant_type");
        }
        let Some(a) = champs.get("code").and_then(|c| e.codes.remove(c)) else {
            return erreur(400, "invalid_grant");
        };
        let verificateur = champs.get("code_verifier").cloned().unwrap_or_default();
        if defi_pkce(&verificateur) != a.defi || champs.get("redirect_uri") != Some(&a.redirect_uri)
        {
            return erreur(400, "invalid_grant");
        }
        let maintenant = self.maintenant();
        let mut r = json!({
            "iss": EMETTEUR, "sub": a.sujet, "aud": CLIENT, "azp": CLIENT,
            "exp": maintenant + 300, "iat": maintenant, "nonce": a.nonce,
            "name": "Nom ignoré par libre-paie", "roles": ["responsable"],
        });
        if let Some(acr) = a.acr {
            r["acr"] = json!(acr);
        }
        if let Some(f) = &e.retouche {
            f(&mut r);
        }
        let signataire = e.signataire;
        drop(e);
        json_200(&json!({
            "access_token": "jeton-d-acces-jamais-conserve",
            "token_type": "Bearer",
            "id_token": self.signer(&r, signataire),
        }))
    }
}

impl Transport for IdpSimule {
    fn envoyer(&self, requete: RequeteHttp) -> Futur<'_, Result<ReponseHttp, ErreurTransport>> {
        Box::pin(async move {
            if !self.etat.lock().unwrap().joignable {
                return Err(ErreurTransport {
                    raison: "simulé injoignable".to_owned(),
                });
            }
            Ok(match requete {
                RequeteHttp::Get(u)
                    if u.as_str() == format!("{EMETTEUR}/.well-known/openid-configuration") =>
                {
                    let base = format!("{EMETTEUR}/protocol/openid-connect");
                    let mut d = json!({
                        "issuer": EMETTEUR,
                        "authorization_endpoint": format!("{base}/auth"),
                        "token_endpoint": format!("{base}/token"),
                        "jwks_uri": format!("{base}/certs"),
                        "end_session_endpoint": format!("{base}/logout"),
                        "code_challenge_methods_supported": ["plain", "S256"],
                    });
                    if let Some(f) = &self.etat.lock().unwrap().decouverte {
                        f(&mut d);
                    }
                    json_200(&d)
                }
                RequeteHttp::Get(u)
                    if u.as_str() == format!("{EMETTEUR}/protocol/openid-connect/certs") =>
                {
                    self.etat.lock().unwrap().appels_jwks += 1;
                    json_200(&self.jwks())
                }
                RequeteHttp::Formulaire {
                    url,
                    champs,
                    autorisation,
                } if url.as_str() == format!("{EMETTEUR}/protocol/openid-connect/token") => self
                    .jeton(
                        &champs.into_iter().collect(),
                        autorisation.as_ref().map(|a| a.exposer()),
                    ),
                _ => erreur(404, "not_found"),
            })
        })
    }
}

/// Signe des revendications arbitraires (tests unitaires de la validation).
pub(crate) fn signer_revendications(idp: &IdpSimule, r: &Value, s: Signataire) -> String {
    idp.signer(r, s)
}

/// JWKS servi par le fournisseur simulé.
pub(crate) fn jwks_json(idp: &IdpSimule) -> Vec<u8> {
    serde_json::to_vec(&idp.jwks()).unwrap()
}
