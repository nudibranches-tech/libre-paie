//! Bout en bout avec le fournisseur d'identité **simulé en processus** (aucun réseau) : flux
//! « code et PKCE », refus (signature, `iss`, `aud`, expiration, `nonce` rejoué, utilisateur inconnu ou
//! désactivé, MFA, autre tenant, salarié qui lit le bulletin d'un autre, CSRF), chacun avec son
//! contrôle positif ; journal d'audit sans secret.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use paie_types::CabinetId;
use serde_json::json;
use tower::ServiceExt;

use super::calculateur;
use crate::serveur::auth::annuaire::{AnnuaireMemoire, Utilisateur};
use crate::serveur::auth::audit::{Evenement, JournalMemoire, MotifEchec};
use crate::serveur::auth::autorisation::{Habilitation, UtilisateurId};
use crate::serveur::auth::config::{self, ConfigOidc};
use crate::serveur::auth::fournisseur::Fournisseur;
use crate::serveur::auth::sessions::{INACTIVITE_MAX, Magasin};
use crate::serveur::auth::tests::idp_simule::{
    CLIENT, EMETTEUR, IdpSimule, PUBLIQUE, SECRET, Signataire,
};
use crate::serveur::auth::{Authentification, COOKIE_FLUX, COOKIE_SESSION, Mode};
use crate::serveur::garde::Garde;
use crate::serveur::memoire::DepotMemoire;
use crate::serveur::{Etat, demo, routeur};

const T0: u64 = 1_800_000_000;
const HOTE: &str = "paie.test";
const AUTRE_CABINET: CabinetId = CabinetId::depuis_octets([0x0e; 16]);

fn config() -> ConfigOidc {
    let env: BTreeMap<&str, &str> = [
        (config::VAR_EMETTEUR, EMETTEUR),
        (config::VAR_CLIENT_ID, CLIENT),
        (config::VAR_CLIENT_SECRET, SECRET),
        (config::VAR_PORTEES, "openid profile"),
        (config::VAR_URL_PUBLIQUE, PUBLIQUE),
        (config::VAR_MFA_ACR, "mfa"),
    ]
    .into_iter()
    .collect();
    config::lire_config(&|k| env.get(k).map(|v| (*v).to_owned()))
        .unwrap()
        .unwrap()
}

fn h(role: &str) -> Habilitation {
    let c = demo::CABINET_DEMO;
    match role {
        "gestionnaire" => Habilitation::Gestionnaire { cabinet: c },
        "responsable" => Habilitation::Responsable { cabinet: c },
        "autre" => Habilitation::Gestionnaire {
            cabinet: AUTRE_CABINET,
        },
        "employeur" => Habilitation::Employeur {
            cabinet: c,
            dossier: "alpha".to_owned(),
        },
        "salarie" => Habilitation::Salarie {
            cabinet: c,
            dossier: "alpha".to_owned(),
            salarie: "a-0007".to_owned(),
        },
        _ => unreachable!(),
    }
}

fn inscrire(a: &AnnuaireMemoire, sujet: &str, id: &str, actif: bool, habs: Vec<Habilitation>) {
    a.inscrire(
        EMETTEUR,
        sujet,
        Utilisateur {
            id: UtilisateurId::nouveau(id).unwrap(),
            nom: format!("{id} (fictif)"),
            actif,
            habilitations: habs,
        },
    );
}

struct Banc {
    r: Router,
    idp: Arc<IdpSimule>,
    journal: Arc<JournalMemoire>,
    annuaire: Arc<AnnuaireMemoire>,
}

async fn banc() -> Banc {
    let idp = IdpSimule::nouveau(T0);
    let fournisseur = Fournisseur::initialiser(config(), idp.clone(), T0)
        .await
        .unwrap();
    let annuaire = Arc::new(AnnuaireMemoire::vide());
    inscrire(&annuaire, "s-gest", "u-gest", true, vec![h("gestionnaire")]);
    inscrire(&annuaire, "s-resp", "u-resp", true, vec![h("responsable")]);
    inscrire(&annuaire, "s-autre", "u-autre", true, vec![h("autre")]);
    inscrire(&annuaire, "s-emp", "u-emp", true, vec![h("employeur")]);
    inscrire(&annuaire, "s-sal", "u-sal", true, vec![h("salarie")]);
    inscrire(&annuaire, "s-off", "u-off", false, vec![h("gestionnaire")]);
    let journal = Arc::new(JournalMemoire::default());
    let horloge = idp.horloge.clone();
    let auth = Arc::new(Authentification {
        mode: Mode::Oidc(Arc::new(fournisseur)),
        annuaire: annuaire.clone(),
        journal: journal.clone(),
        magasin: Magasin::nouveau().unwrap(),
        horloge: Arc::new(move || horloge.load(Ordering::SeqCst)),
        bruit: crate::serveur::auth::audit::LimiteurAnonyme::default(),
    });
    let mut autre = demo::cabinet_demo().unwrap();
    autre.cabinet.id = AUTRE_CABINET;
    autre.cabinet.nom = "Autre cabinet (fictif)".to_owned();
    autre.dossiers.retain(|(d, _)| d.code == "delta");
    for (d, _) in &mut autre.dossiers {
        d.code = "omega".to_owned();
    }
    let r = routeur(
        Etat {
            depot: DepotMemoire::avec(vec![demo::cabinet_demo().unwrap(), autre]),
            calculateur: calculateur(),
        },
        auth,
        Garde::pour("127.0.0.1:8080".parse().unwrap(), &[HOTE.to_owned()], true),
    );
    Banc {
        r,
        idp,
        journal,
        annuaire,
    }
}

struct Reponse {
    statut: StatusCode,
    entetes: HeaderMap,
    corps: String,
}

impl Reponse {
    fn location(&self) -> &str {
        self.entetes[header::LOCATION].to_str().unwrap()
    }
    fn cookies(&self) -> Vec<String> {
        self.entetes
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|v| v.to_str().unwrap().to_owned())
            .collect()
    }
    fn cookie(&self, nom: &str) -> Option<String> {
        self.cookies().into_iter().find_map(|c| {
            c.split(';')
                .next()
                .and_then(|kv| kv.split_once('='))
                .filter(|(n, v)| *n == nom && !v.is_empty())
                .map(|(_, v)| v.to_owned())
        })
    }
}

async fn envoyer(
    r: &Router,
    methode: Method,
    uri: &str,
    cookies: &[(&str, &str)],
    corps: Option<&str>,
    extra: &[(&str, &str)],
) -> Reponse {
    let mut b = Request::builder()
        .method(methode.clone())
        .uri(uri)
        .header("host", HOTE);
    if !methode.is_safe() {
        if !extra.iter().any(|(n, _)| *n == "origin") {
            b = b.header("origin", PUBLIQUE);
        }
        b = b
            .header("sec-fetch-site", "same-origin")
            .header("content-type", "application/x-www-form-urlencoded");
    }
    if !cookies.is_empty() {
        let c: Vec<String> = cookies.iter().map(|(n, v)| format!("{n}={v}")).collect();
        b = b.header(header::COOKIE, c.join("; "));
    }
    for (n, v) in extra {
        b = b.header(*n, *v);
    }
    let rep = r
        .clone()
        .oneshot(b.body(Body::from(corps.unwrap_or("").to_owned())).unwrap())
        .await
        .unwrap();
    let statut = rep.status();
    let entetes = rep.headers().clone();
    let octets = to_bytes(rep.into_body(), usize::MAX).await.unwrap();
    Reponse {
        statut,
        entetes,
        corps: String::from_utf8_lossy(&octets).into_owned(),
    }
}

async fn get(r: &Router, uri: &str, session: &str) -> Reponse {
    envoyer(r, Method::GET, uri, &[(COOKIE_SESSION, session)], None, &[]).await
}

/// Démarre un flux : rend l'URL d'autorisation et le cookie de flux.
async fn demarrer(b: &Banc) -> (String, String) {
    let rep = envoyer(
        &b.r,
        Method::GET,
        "/auth/connexion?retour=%2F",
        &[],
        None,
        &[],
    )
    .await;
    assert_eq!(rep.statut, StatusCode::SEE_OTHER);
    (rep.location().to_owned(), rep.cookie(COOKIE_FLUX).unwrap())
}

/// Flux complet ; rend la réponse du retour (303 et cookie de session si accepté).
async fn connecter(b: &Banc, sujet: &str, acr: Option<&str>) -> Reponse {
    let (url, flux) = demarrer(b).await;
    let (code, state) = b.idp.authentifier(&url, sujet, acr);
    envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?code={code}&state={state}"),
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await
}

async fn session(b: &Banc, sujet: &str) -> String {
    let rep = connecter(b, sujet, Some("mfa")).await;
    assert_eq!(rep.statut, StatusCode::SEE_OTHER, "{}", rep.corps);
    rep.cookie(COOKIE_SESSION).unwrap()
}

fn csrf_de(page: &str) -> String {
    let i = page.find(r#"name="_csrf" value=""#).unwrap() + r#"name="_csrf" value=""#.len();
    page[i..].split('"').next().unwrap().to_owned()
}

fn evenements(b: &Banc) -> Vec<Evenement> {
    b.journal
        .entrees()
        .into_iter()
        .map(|e| e.evenement)
        .collect()
}

fn dernier_refus(b: &Banc) -> (MotifEchec, Option<&'static str>) {
    evenements(b)
        .into_iter()
        .rev()
        .find_map(|e| match e {
            Evenement::ConnexionRefusee { motif, detail, .. } => Some((motif, detail)),
            _ => None,
        })
        .unwrap()
}

// ---------- Flux nominal ----------

#[tokio::test]
async fn connexion_complete_cookie_de_session_sans_jeton() {
    let b = banc().await;
    let (url, flux) = demarrer(&b).await;
    assert!(url.contains("code_challenge_method=S256") && url.contains("acr_values=mfa"));
    let (code, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    let rep = envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?code={code}&state={state}"),
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(rep.statut, StatusCode::SEE_OTHER);
    assert_eq!(rep.location(), "/");
    let c = rep
        .cookies()
        .into_iter()
        .find(|c| c.starts_with(&format!("{COOKIE_SESSION}=")))
        .unwrap();
    for attribut in ["; Path=/", "; Secure", "; HttpOnly", "; SameSite=Lax"] {
        assert!(c.contains(attribut), "{c}");
    }
    assert!(!c.contains("Domain"), "préfixe __Host- : pas de Domain");
    assert!(
        rep.cookies().iter().all(|c| !c.contains("eyJ")),
        "aucun jeton dans un cookie"
    );
    let id = rep.cookie(COOKIE_SESSION).unwrap();
    let page = get(&b.r, "/", &id).await;
    assert_eq!(page.statut, StatusCode::OK);
    assert!(page.corps.contains("Dossiers du cabinet"));
    assert!(page.corps.contains("Se déconnecter"));
    assert!(!page.corps.contains("eyJ"), "aucun jeton dans la page");
    assert!(matches!(
        evenements(&b).last(),
        Some(Evenement::ConnexionReussie { utilisateur, .. }) if utilisateur == "u-gest"
    ));
}

#[tokio::test]
async fn sans_session_redirige_ou_refuse() {
    let b = banc().await;
    let rep = envoyer(&b.r, Method::GET, "/dossiers/alpha?x=1", &[], None, &[]).await;
    assert_eq!(rep.statut, StatusCode::SEE_OTHER);
    assert_eq!(
        rep.location(),
        "/auth/connexion?retour=%2Fdossiers%2Falpha%3Fx%3D1"
    );
    let rep = envoyer(&b.r, Method::GET, "/", &[], None, &[("hx-request", "true")]).await;
    assert_eq!(rep.statut, StatusCode::UNAUTHORIZED);
    assert_eq!(rep.entetes["hx-redirect"], "/auth/connexion");
    let rep = envoyer(&b.r, Method::POST, "/dossiers/gamma/calcul", &[], None, &[]).await;
    assert_eq!(rep.statut, StatusCode::UNAUTHORIZED);
    assert!(
        !rep.entetes.contains_key("hx-redirect"),
        "hors htmx : pas d'en-tête htmx"
    );
    let rep = get(&b.r, "/", "cookie-forge").await;
    assert_eq!(rep.statut, StatusCode::SEE_OTHER, "session inconnue");
    // Contrôle positif : le retour ramène à la page demandée.
    let (url, flux) = {
        let rep = envoyer(
            &b.r,
            Method::GET,
            "/auth/connexion?retour=%2Fdossiers%2Falpha",
            &[],
            None,
            &[],
        )
        .await;
        (rep.location().to_owned(), rep.cookie(COOKIE_FLUX).unwrap())
    };
    let (code, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    let rep = envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?code={code}&state={state}"),
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(rep.location(), "/dossiers/alpha");
}

#[test]
fn retour_local_seulement() {
    use crate::serveur::auth::retour_local;
    for mauvais in [
        "//evil.test",
        "https://evil.test",
        "/\\evil.test",
        "/auth/retour",
        "x",
        "/a\nb",
    ] {
        assert_eq!(retour_local(Some(mauvais)), "/", "{mauvais:?}");
    }
    assert_eq!(
        retour_local(Some("/dossiers/alpha?x=1")),
        "/dossiers/alpha?x=1"
    );
}

// ---------- Refus de l'ID token, avec contrôle positif ----------

#[tokio::test]
async fn jeton_refuse_signature_iss_aud_expire() {
    let b = banc().await;
    type Preparation = Box<dyn Fn(&Banc)>;
    let cas: [(&str, &str, Preparation); 5] = [
        (
            "signature",
            "jeton_signature",
            Box::new(|b| b.idp.signer_avec(Signataire::Etrangere)),
        ),
        (
            "alg none",
            "jeton_format",
            Box::new(|b| b.idp.signer_avec(Signataire::Aucune)),
        ),
        (
            "iss",
            "jeton_emetteur",
            Box::new(|b| {
                b.idp
                    .retoucher(|r| r["iss"] = json!("https://autre.test/emetteur"))
            }),
        ),
        (
            "aud",
            "jeton_audience",
            Box::new(|b| {
                b.idp.retoucher(|r| {
                    r["aud"] = json!("autre-client");
                    r["azp"] = json!("autre-client");
                })
            }),
        ),
        (
            "expiré",
            "jeton_expire",
            Box::new(|b| {
                b.idp.retoucher(|r| {
                    let i = r["iat"].as_u64().unwrap();
                    r["exp"] = json!(i - 120);
                })
            }),
        ),
    ];
    for (nom, code, preparer) in cas {
        preparer(&b);
        let rep = connecter(&b, "s-gest", Some("mfa")).await;
        assert_eq!(rep.statut, StatusCode::UNAUTHORIZED, "{nom}");
        assert!(rep.cookie(COOKIE_SESSION).is_none(), "{nom}");
        let (motif, detail) = dernier_refus(&b);
        assert_eq!(motif, MotifEchec::Jeton, "{nom}");
        assert!(
            detail == Some(code) || (nom == "alg none" && detail == Some("jeton_algorithme")),
            "{nom} : {detail:?}"
        );
        // Contrôle positif : même flux, jeton correct.
        b.idp.signer_avec(Signataire::Rsa);
        b.idp.retoucher(|_| {});
        assert_eq!(
            connecter(&b, "s-gest", Some("mfa")).await.statut,
            StatusCode::SEE_OTHER,
            "{nom}"
        );
    }
}

#[tokio::test]
async fn nonce_et_retour_rejoues_refuses() {
    let b = banc().await;
    let (url, flux) = demarrer(&b).await;
    let (code, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    let retour = format!("/auth/retour?code={code}&state={state}");
    let ok = envoyer(
        &b.r,
        Method::GET,
        &retour,
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(ok.statut, StatusCode::SEE_OTHER, "contrôle positif");
    let rejeu = envoyer(
        &b.r,
        Method::GET,
        &retour,
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(rejeu.statut, StatusCode::UNAUTHORIZED);
    assert_eq!(dernier_refus(&b).0, MotifEchec::FluxInconnu);
    // Un ID token qui porte le nonce d'un autre flux.
    b.idp
        .retoucher(|r| r["nonce"] = json!("nonce-d-un-flux-precedent"));
    assert_eq!(
        connecter(&b, "s-gest", Some("mfa")).await.statut,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(dernier_refus(&b), (MotifEchec::Jeton, Some("jeton_nonce")));
}

#[tokio::test]
async fn flux_lie_au_navigateur_et_borne_dans_le_temps() {
    let b = banc().await;
    let (url, _) = demarrer(&b).await;
    let (code, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    let (_, autre_flux) = demarrer(&b).await;
    let rep = envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?code={code}&state={state}"),
        &[(COOKIE_FLUX, &autre_flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(rep.statut, StatusCode::UNAUTHORIZED);
    assert_eq!(dernier_refus(&b).0, MotifEchec::FluxDuNavigateur);
    let (url, flux) = demarrer(&b).await;
    let (code, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    b.idp.avancer(crate::serveur::auth::sessions::DUREE_FLUX);
    let rep = envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?code={code}&state={state}"),
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(rep.statut, StatusCode::UNAUTHORIZED, "flux expiré");
    let rep = envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?error=access_denied&state={state}"),
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(rep.statut, StatusCode::UNAUTHORIZED);
}

// ---------- Utilisateurs, MFA ----------

#[tokio::test]
async fn utilisateur_inconnu_ou_desactive_refuse() {
    let b = banc().await;
    let rep = connecter(&b, "s-inconnu", Some("mfa")).await;
    assert_eq!(rep.statut, StatusCode::FORBIDDEN);
    assert!(rep.cookie(COOKIE_SESSION).is_none());
    let refus = b
        .journal
        .entrees()
        .into_iter()
        .rev()
        .find_map(|e| match e.evenement {
            Evenement::ConnexionRefusee {
                motif,
                sujet_empreinte,
                ..
            } => Some((motif, sujet_empreinte)),
            _ => None,
        });
    let (motif, empreinte) = refus.unwrap();
    assert_eq!(motif, MotifEchec::UtilisateurInconnu);
    assert_eq!(empreinte.unwrap().len(), 16, "empreinte, pas le sujet");
    assert_eq!(
        connecter(&b, "s-off", Some("mfa")).await.statut,
        StatusCode::FORBIDDEN
    );
    assert_eq!(dernier_refus(&b).0, MotifEchec::UtilisateurDesactive);
    // Le même sujet chez un autre émetteur n'est pas le même utilisateur.
    b.idp
        .retoucher(|r| r["iss"] = json!(EMETTEUR.replace("emetteur", "autre")));
    assert_eq!(
        connecter(&b, "s-gest", Some("mfa")).await.statut,
        StatusCode::UNAUTHORIZED
    );
    b.idp.retoucher(|_| {});
    // Contrôle positif, puis désactivation en cours de session.
    let id = session(&b, "s-gest").await;
    assert_eq!(get(&b.r, "/", &id).await.statut, StatusCode::OK);
    inscrire(
        &b.annuaire,
        "s-gest",
        "u-gest",
        false,
        vec![h("gestionnaire")],
    );
    let rep = get(&b.r, "/", &id).await;
    assert_eq!(rep.statut, StatusCode::SEE_OTHER);
    assert!(rep.location().starts_with("/auth/connexion"));
    assert!(evenements(&b).iter().any(|e| matches!(
        e,
        Evenement::SessionRevoquee {
            motif: MotifEchec::UtilisateurDesactive,
            ..
        }
    )));
    inscrire(
        &b.annuaire,
        "s-gest",
        "u-gest",
        true,
        vec![h("gestionnaire")],
    );
    assert_eq!(
        get(&b.r, "/", &id).await.statut,
        StatusCode::SEE_OTHER,
        "session fermée pour de bon"
    );
}

#[tokio::test]
async fn mfa_exigee_pour_gestionnaire_et_responsable() {
    let b = banc().await;
    for sujet in ["s-gest", "s-resp", "s-emp"] {
        for acr in [None, Some("1"), Some("MFA")] {
            let rep = connecter(&b, sujet, acr).await;
            assert_eq!(rep.statut, StatusCode::FORBIDDEN, "{sujet} {acr:?}");
            assert_eq!(dernier_refus(&b).0, MotifEchec::MfaAbsente);
        }
        assert_eq!(
            connecter(&b, sujet, Some("mfa")).await.statut,
            StatusCode::SEE_OTHER,
            "contrôle positif {sujet}"
        );
    }
    assert_eq!(
        connecter(&b, "s-sal", Some("1")).await.statut,
        StatusCode::SEE_OTHER,
        "salarié : MFA non exigée"
    );
    // Un salarié connecté sans MFA qui devient gestionnaire doit se reconnecter.
    let rep = connecter(&b, "s-sal", Some("1")).await;
    let id = rep.cookie(COOKIE_SESSION).unwrap();
    inscrire(&b.annuaire, "s-sal", "u-sal", true, vec![h("gestionnaire")]);
    assert_eq!(get(&b.r, "/", &id).await.statut, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn les_revendications_ne_donnent_aucun_role() {
    let b = banc().await;
    // Le fournisseur simulé ajoute `roles: ["responsable"]` : sans effet.
    let id = session(&b, "s-sal").await;
    assert_eq!(
        get(&b.r, "/dossiers/alpha", &id).await.statut,
        StatusCode::FORBIDDEN
    );
}

// ---------- Autorisations : tenant, salarié ----------

#[tokio::test]
async fn tenant_autre_cabinet_par_oidc() {
    let b = banc().await;
    let autre = session(&b, "s-autre").await;
    for uri in [
        "/dossiers/alpha",
        "/dossiers/alpha/salaries/a-0007/bulletin",
        "/dossiers/alpha/salaries/a-0007/bulletin.pdf",
    ] {
        assert_eq!(
            get(&b.r, uri, &autre).await.statut,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    assert_eq!(
        get(&b.r, "/dossiers/omega", &autre).await.statut,
        StatusCode::OK,
        "contrôle positif"
    );
    let gest = session(&b, "s-gest").await;
    assert_eq!(
        get(&b.r, "/dossiers/omega", &gest).await.statut,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        get(&b.r, "/dossiers/alpha", &gest).await.statut,
        StatusCode::OK,
        "contrôle positif"
    );
}

#[tokio::test]
async fn salarie_ne_lit_que_ses_bulletins() {
    let b = banc().await;
    let id = session(&b, "s-sal").await;
    let a = get(&b.r, "/dossiers/alpha/salaries/a-0007/bulletin", &id).await;
    assert_eq!(a.statut, StatusCode::OK, "contrôle positif : son bulletin");
    assert_eq!(
        get(&b.r, "/dossiers/alpha/salaries/a-0007/bulletin.pdf", &id)
            .await
            .statut,
        StatusCode::OK
    );
    for uri in [
        "/dossiers/alpha/salaries/a-0012/bulletin",
        "/dossiers/alpha/salaries/a-0012/bulletin.pdf",
        "/dossiers/beta/salaries/b-0003/bulletin",
    ] {
        assert_eq!(
            get(&b.r, uri, &id).await.statut,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    for uri in [
        "/dossiers/alpha",
        "/dossiers/alpha/controle",
        "/dossiers/alpha/salaries/a-0007",
    ] {
        assert_eq!(
            get(&b.r, uri, &id).await.statut,
            StatusCode::FORBIDDEN,
            "{uri}"
        );
    }
    let accueil = get(&b.r, "/", &id).await;
    assert_eq!(accueil.statut, StatusCode::SEE_OTHER);
    assert_eq!(
        accueil.location(),
        "/dossiers/alpha/salaries/a-0007/bulletin"
    );
    assert!(evenements(&b).iter().any(|e| matches!(
        e,
        Evenement::AccesRefuse {
            refus: "hors_perimetre",
            ..
        }
    )));
}

#[tokio::test]
async fn employeur_lit_son_dossier_sans_agir() {
    let b = banc().await;
    let id = session(&b, "s-emp").await;
    assert_eq!(
        get(&b.r, "/dossiers/alpha", &id).await.statut,
        StatusCode::OK
    );
    assert_eq!(
        get(&b.r, "/dossiers/beta", &id).await.statut,
        StatusCode::NOT_FOUND
    );
    let page = get(&b.r, "/dossiers/alpha/variables", &id).await;
    let csrf = csrf_de(&page.corps);
    let rep = envoyer(
        &b.r,
        Method::POST,
        "/dossiers/alpha/calcul",
        &[(COOKIE_SESSION, &id)],
        Some(&format!("_csrf={csrf}")),
        &[],
    )
    .await;
    assert_eq!(rep.statut, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn changement_de_role_journalise_et_applique() {
    let b = banc().await;
    let id = session(&b, "s-gest").await;
    assert_eq!(
        get(&b.r, "/dossiers/beta", &id).await.statut,
        StatusCode::OK
    );
    inscrire(&b.annuaire, "s-gest", "u-gest", true, vec![h("employeur")]);
    assert_eq!(
        get(&b.r, "/dossiers/beta", &id).await.statut,
        StatusCode::NOT_FOUND
    );
    let n = evenements(&b)
        .iter()
        .filter(|e| matches!(e, Evenement::HabilitationsModifiees { .. }))
        .count();
    assert_eq!(n, 1);
    get(&b.r, "/dossiers/alpha", &id).await;
    let n2 = evenements(&b)
        .iter()
        .filter(|e| matches!(e, Evenement::HabilitationsModifiees { .. }))
        .count();
    assert_eq!(n2, 1, "journalisé une seule fois");
}

// ---------- CSRF, session, déconnexion ----------

#[tokio::test]
async fn csrf_exige_sur_les_formulaires() {
    let b = banc().await;
    let id = session(&b, "s-gest").await;
    let autre = session(&b, "s-resp").await;
    let page = get(&b.r, "/dossiers/gamma/variables", &id).await;
    let csrf = csrf_de(&page.corps);
    let csrf_autre = csrf_de(&get(&b.r, "/dossiers/gamma/variables", &autre).await.corps);
    assert_ne!(csrf, csrf_autre);
    let uri = "/dossiers/gamma/variables/g-0002/confirmer";
    for corps in [
        String::new(),
        "_csrf=faux".to_owned(),
        format!("_csrf={csrf_autre}"),
        format!("_csrf={csrf}&_csrf={csrf}"),
    ] {
        let rep = envoyer(
            &b.r,
            Method::POST,
            uri,
            &[(COOKIE_SESSION, &id)],
            Some(&corps),
            &[],
        )
        .await;
        assert_eq!(rep.statut, StatusCode::FORBIDDEN, "{corps}");
    }
    assert!(
        evenements(&b)
            .iter()
            .any(|e| matches!(e, Evenement::CsrfRefuse { .. }))
    );
    assert!(
        get(&b.r, "/dossiers/gamma/variables", &id)
            .await
            .corps
            .contains("0 salarié confirmé sur 2")
    );
    let rep = envoyer(
        &b.r,
        Method::POST,
        uri,
        &[(COOKIE_SESSION, &id)],
        Some(&format!("_csrf={csrf}")),
        &[],
    )
    .await;
    assert_eq!(
        rep.statut,
        StatusCode::SEE_OTHER,
        "contrôle positif (formulaire)"
    );
    let rep = envoyer(
        &b.r,
        Method::POST,
        "/dossiers/gamma/variables/g-0009/confirmer",
        &[(COOKIE_SESSION, &id)],
        None,
        &[("x-csrf-token", &csrf)],
    )
    .await;
    assert_eq!(
        rep.statut,
        StatusCode::SEE_OTHER,
        "contrôle positif (en-tête htmx)"
    );
    assert!(evenements(&b).iter().any(|e| matches!(e, Evenement::ActionSensible { action, .. } if action.starts_with("confirmer_variables"))));
}

#[tokio::test]
async fn session_regeneree_expiree_et_fermee() {
    let b = banc().await;
    let premiere = session(&b, "s-gest").await;
    let (url, flux) = demarrer(&b).await;
    let (code, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    let rep = envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?code={code}&state={state}"),
        &[(COOKIE_FLUX, &flux), (COOKIE_SESSION, &premiere)],
        None,
        &[],
    )
    .await;
    let seconde = rep.cookie(COOKIE_SESSION).unwrap();
    assert_ne!(premiere, seconde, "identifiant régénéré à la connexion");
    assert_eq!(
        get(&b.r, "/", &premiere).await.statut,
        StatusCode::SEE_OTHER,
        "ancienne session fermée"
    );
    assert_eq!(get(&b.r, "/", &seconde).await.statut, StatusCode::OK);
    b.idp.avancer(INACTIVITE_MAX);
    assert_eq!(
        get(&b.r, "/", &seconde).await.statut,
        StatusCode::SEE_OTHER,
        "inactivité"
    );
    // Déconnexion.
    let id = session(&b, "s-gest").await;
    let csrf = csrf_de(&get(&b.r, "/", &id).await.corps);
    let rep = envoyer(
        &b.r,
        Method::POST,
        "/auth/deconnexion",
        &[(COOKIE_SESSION, &id)],
        Some(&format!("_csrf={csrf}")),
        &[],
    )
    .await;
    assert_eq!(rep.statut, StatusCode::SEE_OTHER);
    assert_eq!(
        rep.location(),
        "/auth/deconnecte",
        "redirection locale (form-action 'self')"
    );
    let fin = envoyer(&b.r, Method::GET, "/auth/deconnecte", &[], None, &[]).await;
    let lien = format!("{EMETTEUR}/protocol/openid-connect/logout?client_id={CLIENT}");
    assert!(
        fin.corps.contains(&format!("href=\"{lien}\"")),
        "déconnexion RP proposée"
    );
    assert!(
        !fin.corps.contains("id_token_hint"),
        "aucun jeton par le navigateur"
    );
    assert!(
        rep.cookies()
            .iter()
            .any(|c| c.starts_with(&format!("{COOKIE_SESSION}=;")) && c.contains("Max-Age=0"))
    );
    assert_eq!(get(&b.r, "/", &id).await.statut, StatusCode::SEE_OTHER);
    assert!(matches!(
        evenements(&b).last(),
        Some(Evenement::Deconnexion { .. })
    ));
    let rep = envoyer(
        &b.r,
        Method::POST,
        "/auth/deconnexion",
        &[(COOKIE_SESSION, &seconde)],
        None,
        &[],
    )
    .await;
    assert_eq!(
        rep.statut,
        StatusCode::UNAUTHORIZED,
        "déconnexion sans session"
    );
}

#[tokio::test]
async fn journal_sans_secret() {
    let b = banc().await;
    let (url, flux) = demarrer(&b).await;
    let (code, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    let rep = envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?code={code}&state={state}"),
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    let id = rep.cookie(COOKIE_SESSION).unwrap();
    connecter(&b, "s-inconnu", Some("mfa")).await;
    b.idp.signer_avec(Signataire::Etrangere);
    connecter(&b, "s-gest", Some("mfa")).await;
    let texte = serde_json::to_string(&b.journal.entrees()).unwrap();
    for interdit in [
        code.as_str(),
        state.as_str(),
        flux.as_str(),
        id.as_str(),
        SECRET,
        "eyJ",
        "s-inconnu",
        "jeton-d-acces",
    ] {
        assert!(!texte.contains(interdit), "{interdit} dans le journal");
    }
    assert!(
        texte.contains("connexion_reussie") && texte.contains("connexion_refusee"),
        "contrôle positif"
    );
}

// ---------- Démarrage ----------

#[tokio::test]
async fn demarrage_exige_un_fournisseur_valide() {
    let idp = IdpSimule::nouveau(T0);
    assert!(
        Fournisseur::initialiser(config(), idp.clone(), T0)
            .await
            .is_ok(),
        "contrôle positif"
    );
    idp.joignable(false);
    assert!(
        Fournisseur::initialiser(config(), idp.clone(), T0)
            .await
            .is_err(),
        "injoignable"
    );
    idp.joignable(true);
    let mut c = config();
    c.emetteur = format!("{EMETTEUR}/autre");
    assert!(
        Fournisseur::initialiser(c, idp.clone(), T0).await.is_err(),
        "émetteur différent"
    );
}

#[tokio::test]
async fn jwks_relu_une_fois_par_minute_au_plus() {
    let b = banc().await;
    let avant = b.idp.appels_jwks();
    b.idp.signer_avec(Signataire::KidInconnu);
    connecter(&b, "s-gest", Some("mfa")).await;
    assert_eq!(
        b.idp.appels_jwks(),
        avant,
        "pas de relecture avant une minute"
    );
    b.idp.avancer(61);
    assert_eq!(
        connecter(&b, "s-gest", Some("mfa")).await.statut,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(b.idp.appels_jwks(), avant + 1, "relecture après une minute");
    assert_eq!(
        dernier_refus(&b),
        (MotifEchec::Jeton, Some("jeton_cle_inconnue"))
    );
    // Cache périmé (1 h) : relu avant la validation, et la connexion aboutit.
    b.idp.signer_avec(Signataire::Rsa);
    b.idp.avancer(crate::serveur::auth::bornes::DUREE_JWKS);
    assert_eq!(
        connecter(&b, "s-gest", Some("mfa")).await.statut,
        StatusCode::SEE_OTHER
    );
    assert_eq!(b.idp.appels_jwks(), avant + 2, "relu car périmé");
}

/// Un utilisateur à la fois gestionnaire et employeur voit la liste des dossiers : la redirection
/// vers l'accueil ne vaut que pour qui ne peut pas lister.
#[tokio::test]
async fn plusieurs_roles_liste_des_dossiers() {
    let b = banc().await;
    inscrire(
        &b.annuaire,
        "s-mixte",
        "u-mixte",
        true,
        vec![h("employeur"), h("gestionnaire")],
    );
    let id = session(&b, "s-mixte").await;
    assert_eq!(get(&b.r, "/", &id).await.statut, StatusCode::OK);
    let emp = session(&b, "s-emp").await;
    let r = get(&b.r, "/", &emp).await;
    assert_eq!(r.statut, StatusCode::SEE_OTHER, "contrôle positif");
    assert_eq!(r.location(), "/dossiers/alpha");
}

/// Sans habilitation, ou avec des habilitations dans deux cabinets : connexion refusée, et une
/// session ouverte est fermée si l'annuaire passe dans cet état.
#[tokio::test]
async fn habilitations_vides_ou_de_deux_cabinets_refusees() {
    let b = banc().await;
    inscrire(&b.annuaire, "s-vide", "u-vide", true, vec![]);
    inscrire(
        &b.annuaire,
        "s-deux",
        "u-deux",
        true,
        vec![h("gestionnaire"), h("autre")],
    );
    for sujet in ["s-vide", "s-deux"] {
        assert_eq!(
            connecter(&b, sujet, Some("mfa")).await.statut,
            StatusCode::FORBIDDEN,
            "{sujet}"
        );
        assert_eq!(dernier_refus(&b).0, MotifEchec::SansHabilitation);
    }
    let id = session(&b, "s-gest").await;
    assert_eq!(
        get(&b.r, "/", &id).await.statut,
        StatusCode::OK,
        "contrôle positif"
    );
    inscrire(
        &b.annuaire,
        "s-gest",
        "u-gest",
        true,
        vec![h("gestionnaire"), h("autre")],
    );
    assert_eq!(get(&b.r, "/", &id).await.statut, StatusCode::SEE_OTHER);
}

/// Découverte refusée : point en http, PKCE S256 absent. Contrôles positifs : S256 seul, liste
/// absente.
#[tokio::test]
async fn decouverte_refusee_http_ou_sans_s256() {
    type Retouche = fn(&mut serde_json::Value);
    let refus: [(&str, Retouche); 5] = [
        ("point de jeton en http", |d| {
            d["token_endpoint"] = json!("http://idp.test/emetteur/protocol/openid-connect/token")
        }),
        ("JWKS en http", |d| {
            d["jwks_uri"] = json!("http://idp.test/emetteur/protocol/openid-connect/certs")
        }),
        ("autorisation en http", |d| {
            d["authorization_endpoint"] = json!("http://idp.test/auth")
        }),
        ("PKCE plain seulement", |d| {
            d["code_challenge_methods_supported"] = json!(["plain"])
        }),
        ("émetteur annoncé différent", |d| {
            d["issuer"] = json!("https://idp.test/autre")
        }),
    ];
    for (nom, r) in refus {
        let idp = IdpSimule::nouveau(T0);
        idp.retoucher_decouverte(r);
        assert!(
            Fournisseur::initialiser(config(), idp.clone(), T0)
                .await
                .is_err(),
            "{nom}"
        );
    }
    let positifs: [Retouche; 2] = [
        |d| d["code_challenge_methods_supported"] = json!(["S256"]),
        |d| {
            d.as_object_mut()
                .unwrap()
                .remove("code_challenge_methods_supported");
        },
    ];
    for r in positifs {
        let idp = IdpSimule::nouveau(T0);
        idp.retoucher_decouverte(r);
        assert!(
            Fournisseur::initialiser(config(), idp.clone(), T0)
                .await
                .is_ok()
        );
    }
}

// ---------- Non-régression de la revue de sécurité ----------

/// B1 : un anonyme qui ouvre des flux en masse n'empêche pas les autres de se connecter.
#[tokio::test]
async fn flux_d_un_tiers_n_empechent_pas_la_connexion() {
    let b = banc().await;
    for _ in 0..=crate::serveur::auth::bornes::FLUX_CONSOMMES_MAX {
        let rep = envoyer(&b.r, Method::GET, "/auth/connexion", &[], None, &[]).await;
        assert_eq!(rep.statut, StatusCode::SEE_OTHER);
    }
    let rep = connecter(&b, "s-gest", Some("mfa")).await;
    assert_eq!(rep.statut, StatusCode::SEE_OTHER, "{}", rep.corps);
    assert!(rep.cookie(COOKIE_SESSION).is_some());
}

/// M6 : un retour non ASCII est ramené à `/` ; une connexion réussie redirige toujours avec un
/// `Location`.
#[tokio::test]
async fn retour_non_ascii_ramene_a_la_racine() {
    let b = banc().await;
    let rep = envoyer(
        &b.r,
        Method::GET,
        "/auth/connexion?retour=%2F%C2%A0x",
        &[],
        None,
        &[],
    )
    .await;
    let (url, flux) = (rep.location().to_owned(), rep.cookie(COOKIE_FLUX).unwrap());
    let (code, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    let rep = envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?code={code}&state={state}"),
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(rep.statut, StatusCode::SEE_OTHER);
    assert_eq!(
        rep.entetes
            .get(header::LOCATION)
            .map(|v| v.to_str().unwrap()),
        Some("/")
    );
}

/// M2 : en mode OIDC, une requête non sûre d'origine `http://` est refusée.
#[tokio::test]
async fn origine_http_refusee_en_mode_oidc() {
    let b = banc().await;
    let id = session(&b, "s-gest").await;
    let csrf = csrf_de(&get(&b.r, "/", &id).await.corps);
    let corps = format!("_csrf={csrf}");
    let rep = envoyer(
        &b.r,
        Method::POST,
        "/auth/deconnexion",
        &[(COOKIE_SESSION, &id)],
        Some(&corps),
        &[("origin", &format!("http://{HOTE}"))],
    )
    .await;
    assert_eq!(rep.statut, StatusCode::FORBIDDEN);
    assert_eq!(
        get(&b.r, "/", &id).await.statut,
        StatusCode::OK,
        "session intacte"
    );
    let rep = envoyer(
        &b.r,
        Method::POST,
        "/auth/deconnexion",
        &[(COOKIE_SESSION, &id)],
        Some(&corps),
        &[],
    )
    .await;
    assert_eq!(
        rep.statut,
        StatusCode::SEE_OTHER,
        "contrôle positif : https"
    );
}

/// M3 : une valeur tirée du chemin entre bornée et normalisée dans le journal.
#[tokio::test]
async fn journal_borne_les_valeurs_du_client() {
    let b = banc().await;
    let id = session(&b, "s-sal").await;
    let long = format!("{}%0A%22x", "d".repeat(5000));
    get(&b.r, &format!("/dossiers/{long}"), &id).await;
    let gest = session(&b, "s-gest").await;
    envoyer(
        &b.r,
        Method::POST,
        &format!("/dossiers/{long}/calcul"),
        &[(COOKIE_SESSION, &gest)],
        None,
        &[],
    )
    .await;
    let e = evenements(&b);
    let refus = e
        .iter()
        .find_map(|e| match e {
            Evenement::AccesRefuse { action, .. } => Some(serde_json::to_string(action).unwrap()),
            _ => None,
        })
        .expect("refus journalisé");
    let csrf = e
        .iter()
        .find_map(|e| match e {
            Evenement::CsrfRefuse { chemin, .. } => Some(serde_json::to_string(chemin).unwrap()),
            _ => None,
        })
        .expect("CSRF journalisé");
    for v in [refus, csrf] {
        assert!(v.len() <= 200, "{} octets", v.len());
        assert!(!v.contains("\\n") && !v.contains("\\\""), "{v}");
    }
}

/// M4 : les retours invalides anonymes n'inondent pas le journal ; le premier est journalisé.
#[tokio::test]
async fn retours_invalides_anonymes_limites_dans_le_journal() {
    let b = banc().await;
    for i in 0..1000 {
        envoyer(
            &b.r,
            Method::GET,
            &format!("/auth/retour?state=s{i}&code=c"),
            &[],
            None,
            &[],
        )
        .await;
    }
    let n = evenements(&b).len();
    assert!(n >= 1, "contrôle positif : le premier refus est journalisé");
    assert!(n <= 100, "{n} lignes pour 1000 retours invalides");
    // Fenêtre suivante : le surplus écarté est compté en une ligne, puis le refus est journalisé.
    b.idp.avancer(crate::serveur::auth::bornes::FENETRE_BRUIT);
    envoyer(&b.r, Method::GET, "/auth/retour?state=s", &[], None, &[]).await;
    let e = evenements(&b);
    assert_eq!(e.len(), n + 2);
    assert_eq!(
        e[n],
        Evenement::RefusAnonymesEcartes {
            nombre: (1000 - n) as u64
        }
    );
    assert!(matches!(
        e[n + 1],
        Evenement::ConnexionRefusee {
            motif: MotifEchec::FluxInconnu,
            ..
        }
    ));
}

/// M5 : la cause d'un échec d'échange est journalisée (catégorie fermée).
#[tokio::test]
async fn cause_d_echec_du_fournisseur_journalisee() {
    let b = banc().await;
    let (url, flux) = demarrer(&b).await;
    let (code, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    b.idp.joignable(false);
    envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?code={code}&state={state}"),
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(
        dernier_refus(&b),
        (MotifEchec::Echange, Some("fournisseur_injoignable"))
    );
    b.idp.joignable(true);
    let (url, flux) = demarrer(&b).await;
    let (_, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?code=code-inconnu&state={state}"),
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(
        dernier_refus(&b),
        (MotifEchec::Echange, Some("invalid_grant"))
    );
    let (url, flux) = demarrer(&b).await;
    let (_, state) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    envoyer(
        &b.r,
        Method::GET,
        &format!("/auth/retour?error=access_denied&state={state}"),
        &[(COOKIE_FLUX, &flux)],
        None,
        &[],
    )
    .await;
    assert_eq!(
        dernier_refus(&b),
        (MotifEchec::RefusFournisseur, Some("access_denied"))
    );
}

/// M7 : les points annoncés doivent être sur l'hôte de l'émetteur.
#[tokio::test]
async fn decouverte_refusee_hors_de_l_hote_de_l_emetteur() {
    type Retouche = fn(&mut serde_json::Value);
    let refus: [(&str, Retouche); 4] = [
        ("point de jeton", |d| {
            d["token_endpoint"] = json!("https://autre.test/token")
        }),
        ("JWKS", |d| {
            d["jwks_uri"] = json!("https://autre.test/certs")
        }),
        ("autorisation", |d| {
            d["authorization_endpoint"] = json!("https://autre.test/auth")
        }),
        ("port différent", |d| {
            d["token_endpoint"] =
                json!("https://idp.test:8443/emetteur/protocol/openid-connect/token")
        }),
    ];
    for (nom, r) in refus {
        let idp = IdpSimule::nouveau(T0);
        idp.retoucher_decouverte(r);
        assert!(
            Fournisseur::initialiser(config(), idp.clone(), T0)
                .await
                .is_err(),
            "{nom}"
        );
    }
    // Contrôle positif : un hôte admis explicitement par la configuration.
    let idp = IdpSimule::nouveau(T0);
    idp.retoucher_decouverte(|d| d["end_session_endpoint"] = json!("https://autre.test/logout"));
    assert!(
        Fournisseur::initialiser(config(), idp.clone(), T0)
            .await
            .is_err()
    );
    let mut c = config();
    c.hotes_admis.insert("autre.test:443".to_owned());
    assert!(Fournisseur::initialiser(c, idp.clone(), T0).await.is_ok());
}

/// M7 : la méthode d'authentification du client est choisie parmi celles que le fournisseur
/// annonce ; aucune méthode compatible : refus au démarrage.
#[tokio::test]
async fn methode_d_authentification_du_client_annoncee() {
    use crate::serveur::auth::fournisseur::MethodeClient;
    type Retouche = fn(&mut serde_json::Value);
    let cas: [(&str, Retouche, bool, Option<MethodeClient>); 7] = [
        ("liste absente", |_| {}, true, Some(MethodeClient::Basic)),
        (
            "basic seul",
            |d| d["token_endpoint_auth_methods_supported"] = json!(["client_secret_basic"]),
            true,
            Some(MethodeClient::Basic),
        ),
        (
            "post seul",
            |d| d["token_endpoint_auth_methods_supported"] = json!(["client_secret_post"]),
            true,
            Some(MethodeClient::Post),
        ),
        (
            "clé privée seule",
            |d| d["token_endpoint_auth_methods_supported"] = json!(["private_key_jwt"]),
            true,
            None,
        ),
        (
            "client public sans none",
            |d| d["token_endpoint_auth_methods_supported"] = json!(["client_secret_basic"]),
            false,
            None,
        ),
        (
            "client public avec none",
            |d| d["token_endpoint_auth_methods_supported"] = json!(["none"]),
            false,
            Some(MethodeClient::Aucune),
        ),
        (
            "client public, liste absente",
            |_| {},
            false,
            Some(MethodeClient::Aucune),
        ),
    ];
    for (nom, r, secret, attendu) in cas {
        let idp = IdpSimule::nouveau(T0);
        idp.retoucher_decouverte(r);
        let mut c = config();
        if !secret {
            c.client_secret = None;
        }
        let f = Fournisseur::initialiser(c, idp.clone(), T0).await;
        assert_eq!(f.ok().map(|f| f.methode()), attendu, "{nom}");
    }
}

/// M7 : l'échange s'authentifie avec la méthode retenue, et elle seule.
#[tokio::test]
async fn echange_avec_la_methode_retenue() {
    let b = banc().await;
    assert!(!session(&b, "s-gest").await.is_empty());
    assert_eq!(b.idp.methode_vue(), Some("client_secret_basic"));
    b.idp.retoucher_decouverte(|d| {
        d["token_endpoint_auth_methods_supported"] = json!(["client_secret_post"])
    });
    let f = Fournisseur::initialiser(config(), b.idp.clone(), T0)
        .await
        .unwrap();
    let (url, _) = demarrer(&b).await;
    let (code, _) = b.idp.authentifier(&url, "s-gest", Some("mfa"));
    let q: std::collections::HashMap<String, String> = url::Url::parse(&url)
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect();
    let refus = f
        .echanger(&code, "verificateur-faux", &q["nonce"], T0)
        .await
        .unwrap_err();
    assert_eq!(b.idp.methode_vue(), Some("client_secret_post"));
    assert_eq!(refus.cause(), "invalid_grant", "vérificateur PKCE faux");
}
