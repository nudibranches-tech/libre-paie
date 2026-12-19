//! Validation de l'ID token : chaque refus a son contrôle positif (le même jeton, sans le
//! défaut, est accepté). Signatures réelles (RS256, ES256) par le fournisseur simulé.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

pub(crate) mod idp_simule;

use jsonwebtoken::{EncodingKey, Header, encode};
use serde_json::{Value, json};

use self::idp_simule::{CLIENT, EMETTEUR, IdpSimule, Signataire, jwks_json, signer_revendications};
use crate::serveur::auth::jeton::{AGE_MAX, Attendus, Jwks, RefusJeton, TOLERANCE, valider};

const T: u64 = 1_800_000_000;
const NONCE: &str = "nonce-du-flux";

fn base() -> Value {
    json!({ "iss": EMETTEUR, "sub": "sujet-1", "aud": CLIENT, "azp": CLIENT,
            "exp": T + 300, "iat": T, "nonce": NONCE, "acr": "mfa" })
}

fn verdict(
    idp: &IdpSimule,
    r: &Value,
    s: Signataire,
    maintenant: u64,
) -> Result<String, RefusJeton> {
    let jwks = Jwks::depuis_json(&jwks_json(idp)).unwrap();
    let a = Attendus {
        emetteur: EMETTEUR,
        client_id: CLIENT,
        nonce: NONCE,
        maintenant,
    };
    valider(&signer_revendications(idp, r, s), &jwks, &a).map(|i| i.sujet)
}

fn avec(f: impl Fn(&mut Value)) -> Value {
    let mut r = base();
    f(&mut r);
    r
}

#[test]
fn jwks_ignore_les_cles_inutilisables() {
    let idp = IdpSimule::nouveau(T);
    assert_eq!(
        Jwks::depuis_json(&jwks_json(&idp)).unwrap().len(),
        2,
        "clé de chiffrement ignorée"
    );
    assert!(Jwks::depuis_json(br#"{"keys":[]}"#).is_err());
    assert!(
        Jwks::depuis_json(br#"{"keys":[{"kty":"oct","k":"AAAA"}]}"#).is_err(),
        "clé symétrique"
    );
    assert!(Jwks::depuis_json(b"pas du json").is_err());
}

#[test]
fn controle_positif_rs256_et_es256() {
    let idp = IdpSimule::nouveau(T);
    assert_eq!(
        verdict(&idp, &base(), Signataire::Rsa, T),
        Ok("sujet-1".to_owned())
    );
    assert_eq!(
        verdict(&idp, &base(), Signataire::Ec, T),
        Ok("sujet-1".to_owned())
    );
}

#[test]
fn signature_refusee() {
    let idp = IdpSimule::nouveau(T);
    assert_eq!(
        verdict(&idp, &base(), Signataire::Etrangere, T),
        Err(RefusJeton::Signature)
    );
    assert_eq!(
        verdict(&idp, &base(), Signataire::KidInconnu, T),
        Err(RefusJeton::CleInconnue)
    );
    assert!(matches!(
        verdict(&idp, &base(), Signataire::Aucune, T),
        Err(RefusJeton::Format | RefusJeton::Algorithme)
    ));
    // Charge altérée après signature.
    let jeton = signer_revendications(&idp, &base(), Signataire::Rsa);
    let mut parties: Vec<String> = jeton.split('.').map(str::to_owned).collect();
    parties[1] = signer_revendications(
        &idp,
        &avec(|r| r["sub"] = json!("sujet-2")),
        Signataire::Rsa,
    )
    .split('.')
    .nth(1)
    .unwrap()
    .to_owned();
    let jwks = Jwks::depuis_json(&jwks_json(&idp)).unwrap();
    let a = Attendus {
        emetteur: EMETTEUR,
        client_id: CLIENT,
        nonce: NONCE,
        maintenant: T,
    };
    assert_eq!(
        valider(&parties.join("."), &jwks, &a),
        Err(RefusJeton::Signature)
    );
    assert!(valider(&jeton, &jwks, &a).is_ok(), "contrôle positif");
}

/// Confusion d'algorithme : un HS256 signé avec la clé publique RSA comme secret.
#[test]
fn hmac_refuse() {
    let idp = IdpSimule::nouveau(T);
    let jwk: Value = serde_json::from_str(include_str!("fixtures/jwk-rsa-test.json")).unwrap();
    let mut h = Header::new(jsonwebtoken::Algorithm::HS256);
    h.kid = Some("rsa-1".to_owned());
    let jeton = encode(
        &h,
        &base(),
        &EncodingKey::from_secret(jwk["n"].as_str().unwrap().as_bytes()),
    )
    .unwrap();
    let jwks = Jwks::depuis_json(&jwks_json(&idp)).unwrap();
    let a = Attendus {
        emetteur: EMETTEUR,
        client_id: CLIENT,
        nonce: NONCE,
        maintenant: T,
    };
    assert_eq!(valider(&jeton, &jwks, &a), Err(RefusJeton::Algorithme));
}

#[test]
fn emetteur_refuse() {
    let idp = IdpSimule::nouveau(T);
    for iss in [
        "https://autre.test/emetteur",
        "https://idp.test/emetteur/",
        "https://IDP.test/emetteur",
    ] {
        assert_eq!(
            verdict(&idp, &avec(|r| r["iss"] = json!(iss)), Signataire::Rsa, T),
            Err(RefusJeton::Emetteur),
            "{iss}"
        );
    }
}

#[test]
fn audience_refusee() {
    let idp = IdpSimule::nouveau(T);
    let cas: [(&str, Value); 4] = [
        ("autre client", avec(|r| r["aud"] = json!("autre-client"))),
        (
            "azp d'un autre client",
            avec(|r| r["azp"] = json!("autre-client")),
        ),
        (
            "plusieurs audiences sans azp",
            avec(|r| {
                r["aud"] = json!([CLIENT, "autre-client"]);
                r.as_object_mut().unwrap().remove("azp");
            }),
        ),
        ("audience vide", avec(|r| r["aud"] = json!([]))),
    ];
    for (nom, r) in cas {
        assert_eq!(
            verdict(&idp, &r, Signataire::Rsa, T),
            Err(RefusJeton::Audience),
            "{nom}"
        );
    }
    let ok = avec(|r| r["aud"] = json!([CLIENT, "autre-client"]));
    assert!(
        verdict(&idp, &ok, Signataire::Rsa, T).is_ok(),
        "contrôle positif : azp présent"
    );
}

#[test]
fn expiration_et_emission() {
    let idp = IdpSimule::nouveau(T);
    let exp = T + 300;
    assert!(
        verdict(&idp, &base(), Signataire::Rsa, exp + TOLERANCE - 1).is_ok(),
        "contrôle positif"
    );
    assert_eq!(
        verdict(&idp, &base(), Signataire::Rsa, exp + TOLERANCE),
        Err(RefusJeton::Expire)
    );
    let futur = avec(|r| {
        r["iat"] = json!(T + TOLERANCE + 1);
        r["exp"] = json!(T + 3600);
    });
    assert_eq!(
        verdict(&idp, &futur, Signataire::Rsa, T),
        Err(RefusJeton::Emission)
    );
    let ancien = avec(|r| r["exp"] = json!(T + 10 * AGE_MAX));
    assert_eq!(
        verdict(&idp, &ancien, Signataire::Rsa, T + AGE_MAX + TOLERANCE + 1),
        Err(RefusJeton::Emission)
    );
    assert!(
        verdict(&idp, &ancien, Signataire::Rsa, T + AGE_MAX + TOLERANCE).is_ok(),
        "contrôle positif, à la limite"
    );
}

#[test]
fn nonce_et_sujet_refuses() {
    let idp = IdpSimule::nouveau(T);
    let autre = avec(|r| r["nonce"] = json!("nonce-d-un-autre-flux"));
    assert_eq!(
        verdict(&idp, &autre, Signataire::Rsa, T),
        Err(RefusJeton::Nonce)
    );
    let sans = avec(|r| {
        r.as_object_mut().unwrap().remove("nonce");
    });
    assert_eq!(
        verdict(&idp, &sans, Signataire::Rsa, T),
        Err(RefusJeton::Nonce)
    );
    for sub in [json!(null), json!("")] {
        let r = avec(|r| r["sub"] = sub.clone());
        assert!(matches!(
            verdict(&idp, &r, Signataire::Rsa, T),
            Err(RefusJeton::Sujet | RefusJeton::Format)
        ));
    }
    let r = avec(|r| {
        r.as_object_mut().unwrap().remove("sub");
    });
    assert_eq!(
        verdict(&idp, &r, Signataire::Rsa, T),
        Err(RefusJeton::Sujet)
    );
}

/// Le contexte tenant porte l'utilisateur et le cabinet ; une action sensible est journalisée
/// avant l'exécution, un refus aussi.
#[tokio::test]
async fn tenant_porte_l_utilisateur_et_audit_des_actions() {
    use std::sync::Arc;

    use paie_types::CabinetId;

    use crate::serveur::auth::Session;
    use crate::serveur::auth::audit::{Evenement, JournalMemoire};
    use crate::serveur::auth::autorisation::{Action, Habilitation};

    let c = CabinetId::depuis_octets([7; 16]);
    let journal = Arc::new(JournalMemoire::default());
    let s = Session::pour_test(
        "u-x",
        vec![Habilitation::Gestionnaire { cabinet: c }],
        journal.clone(),
    );
    let t = s
        .autoriser(Action::LancerCalcul { dossier: "alpha" })
        .await
        .unwrap();
    assert_eq!((t.cabinet(), t.utilisateur().as_str()), (c, "u-x"));
    assert!(
        s.autoriser(Action::GererCongesEquipe {
            dossier: "alpha",
            salarie: "a"
        })
        .await
        .is_err()
    );
    let e: Vec<_> = journal.entrees().into_iter().map(|e| e.evenement).collect();
    assert!(
        matches!(&e[0], Evenement::ActionSensible { action, .. } if action == "lancer_calcul dossier=alpha")
    );
    assert!(matches!(
        &e[1],
        Evenement::AccesRefuse {
            refus: "action_interdite",
            ..
        }
    ));
    assert_eq!(e.len(), 2);
}

/// M1 : un jeton pas encore valide (`nbf` au-delà de la tolérance) est refusé.
#[test]
fn nbf_futur_refuse() {
    let idp = IdpSimule::nouveau(T);
    for nbf in [T + TOLERANCE + 1, T + 3600] {
        let r = avec(|r| r["nbf"] = json!(nbf));
        assert_eq!(
            verdict(&idp, &r, Signataire::Rsa, T),
            Err(RefusJeton::PasEncoreValide),
            "{nbf}"
        );
    }
    let illisible = avec(|r| r["nbf"] = json!("demain"));
    assert_eq!(
        verdict(&idp, &illisible, Signataire::Rsa, T),
        Err(RefusJeton::Format)
    );
    for nbf in [json!(T + TOLERANCE), json!(T - 10)] {
        let r = avec(|r| r["nbf"] = nbf.clone());
        assert_eq!(
            verdict(&idp, &r, Signataire::Rsa, T),
            Ok("sujet-1".to_owned()),
            "contrôle positif : {nbf}"
        );
    }
}

/// Jetons forgés à la main : `alg` hors liste, signature vide ou factice.
#[test]
fn jetons_forges_refuses() {
    use base64::Engine;
    let e = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let idp = IdpSimule::nouveau(T);
    let jwks = Jwks::depuis_json(&jwks_json(&idp)).unwrap();
    let a = Attendus {
        emetteur: EMETTEUR,
        client_id: CLIENT,
        nonce: NONCE,
        maintenant: T,
    };
    for h in [
        r#"{"alg":"none"}"#,
        r#"{"alg":"None"}"#,
        r#"{"alg":"HS256"}"#,
        r#"{"alg":"RS512"}"#,
        r#"{"alg":"EdDSA"}"#,
        r#"{"alg":"RS256","kid":"rsa-1"}"#,
    ] {
        for signature in ["", "AAAA"] {
            let j = format!(
                "{}.{}.{signature}",
                e.encode(h),
                e.encode(base().to_string())
            );
            assert!(valider(&j, &jwks, &a).is_err(), "{h} {signature:?}");
        }
    }
}

/// Chemins de retour : seul un chemin local en ASCII imprimable est conservé.
#[test]
fn retour_local_refuse_les_chemins_douteux() {
    use crate::serveur::auth::retour_local;
    for v in [
        "//evil.example",
        "/\\evil.example",
        "\\\\evil.example",
        "https://evil.example",
        "/\t/evil.example",
        "/auth/retour",
        "evil",
        "/\u{0}x",
        "/\u{a0}x",
        "/é",
        "/ /evil",
        "/\u{7f}",
    ] {
        assert_eq!(retour_local(Some(v)), "/", "{v:?}");
    }
    for v in ["/dossiers/a?x=1#f", "/%2F%2Fevil.example", "/%C2%A0x"] {
        assert_eq!(retour_local(Some(v)), v, "contrôle positif : {v:?}");
    }
}

/// Une redirection porte toujours un `Location` : une destination invalide ramène à `/`.
#[test]
fn redirection_toujours_avec_location() {
    use axum::http::header::LOCATION;

    use crate::serveur::auth::redirection;
    for (vers, attendu) in [
        ("/a\nb", "/"),
        ("/\u{a0}x", "/"),
        ("/dossiers/a", "/dossiers/a"),
    ] {
        assert_eq!(redirection(vers).headers()[LOCATION], attendu, "{vers:?}");
    }
}

/// Un cookie présent deux fois (par exemple injecté par un sous-domaine) n'est pas lu.
#[test]
fn cookie_en_double_refuse() {
    use axum::http::{HeaderMap, HeaderValue, header::COOKIE};

    use crate::serveur::auth::{COOKIE_SESSION, lire_cookie};
    let mut h = HeaderMap::new();
    h.insert(
        COOKIE,
        HeaderValue::from_str(&format!("a=1; {COOKIE_SESSION}=x")).unwrap(),
    );
    assert_eq!(
        lire_cookie(&h, COOKIE_SESSION).as_deref(),
        Some("x"),
        "contrôle positif"
    );
    h.append(
        COOKIE,
        HeaderValue::from_str(&format!("{COOKIE_SESSION}=y")).unwrap(),
    );
    assert_eq!(lire_cookie(&h, COOKIE_SESSION), None);
}
