//! Tests du serveur : routes (statut, contenu clé), accessibilité de base, absence de toute
//! ressource externe, isolation des tenants, échec fermé, montants identiques aux bulletins de
//! référence. Aucun réseau : les requêtes passent directement par le routeur (`oneshot`).

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use paie_types::CabinetId;
use tower::ServiceExt;

mod conges_dsn;
pub(super) mod declaratif;
mod explication;
mod oidc;
#[cfg(feature = "test-pg")]
mod pg;
mod saisie;

use super::auth::annuaire::{AnnuaireMemoire, Utilisateur};
use super::auth::audit::JournalMemoire;
use super::auth::autorisation::{Habilitation, UtilisateurId};
use super::auth::{Authentification, Mode, sessions::Magasin};
use super::calcul::Calculateur;
use super::dsn::OutilsDsn;
use super::garde::{Garde, verifier_exposition};
use super::memoire::{DepotMemoire, DonneesCabinet};
use super::statique::FICHIERS;
use super::{Etat, Horloge, UTILISATEUR_DEMO, demo, routeur};
use paie_referentiel::instant_exact;
use paie_referentiel::time::OffsetDateTime;

pub(super) fn racine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub(super) fn calculateur() -> Calculateur {
    static C: OnceLock<Calculateur> = OnceLock::new();
    C.get_or_init(|| {
        Calculateur::nouveau(demo::referentiel_demo(&racine().join("referentiel")).unwrap())
    })
    .clone()
}

/// Le cabinet de démonstration (chargé une fois : les acquisitions de congés appellent Catala).
pub(super) fn cabinet() -> DonneesCabinet {
    static C: OnceLock<DonneesCabinet> = OnceLock::new();
    C.get_or_init(|| demo::cabinet_demo(calculateur().referentiel()).unwrap())
        .clone()
}

/// Identifiant de l'autre cabinet des tests d'isolation.
pub(super) const AUTRE_CABINET: CabinetId = CabinetId::depuis_octets([0x0e; 16]);

/// Un autre cabinet : le dossier `delta` de la démonstration, renommé `omega`, avec ses données
/// DSN, son paramétrage et ses comptes de congés.
pub(super) fn autre_cabinet() -> DonneesCabinet {
    let mut autre = cabinet();
    autre.cabinet.id = AUTRE_CABINET;
    autre.cabinet.nom = "Autre cabinet (fictif)".to_owned();
    autre.dossiers.retain(|(d, _)| d.code == "delta");
    for (d, _) in &mut autre.dossiers {
        d.code = "omega".to_owned();
    }
    autre.dsn = autre
        .dsn
        .into_iter()
        .filter(|(k, _)| k == "delta")
        .map(|(_, v)| ("omega".to_owned(), v))
        .collect();
    autre.conges = autre
        .conges
        .into_iter()
        .filter(|(k, _)| k == "delta")
        .map(|(_, v)| ("omega".to_owned(), v))
        .collect();
    autre.comptes = autre
        .comptes
        .into_iter()
        .filter(|((d, _), _)| d == "delta")
        .map(|((_, s), v)| (("omega".to_owned(), s), v))
        .collect();
    autre
}

/// Catalogue DSN et table de correspondance, chargés une fois.
pub(super) fn outils_dsn() -> Arc<OutilsDsn> {
    static O: OnceLock<Arc<OutilsDsn>> = OnceLock::new();
    Arc::clone(O.get_or_init(|| Arc::new(OutilsDsn::p27v01().unwrap())))
}

/// Catalogue de la DPAE, chargé une fois.
pub(super) fn outils_dpae() -> Arc<super::dpae::OutilsDpae> {
    static O: OnceLock<Arc<super::dpae::OutilsDpae>> = OnceLock::new();
    Arc::clone(O.get_or_init(|| Arc::new(super::dpae::OutilsDpae::p27v01().unwrap())))
}

/// Instant fixe des tests : le 20 décembre 2026 à 10 h UTC.
pub(super) fn maintenant_test() -> OffsetDateTime {
    instant_exact("2026-12-20T10:00:00Z").unwrap()
}

/// État du serveur sur ce dépôt, horloge fixe.
pub(super) fn etat<D>(depot: D) -> Etat<D> {
    Etat {
        depot,
        calculateur: calculateur(),
        dsn: outils_dsn(),
        dpae: outils_dpae(),
        horloge: Horloge(Arc::new(maintenant_test)),
        ia: None,
    }
}

/// Hôte servi par les routeurs de test (en-tête `Host` de chaque requête).
const HOTE: &str = "127.0.0.1:8080";

/// Jeton CSRF de la démonstration locale des tests.
const CSRF: &str = "csrf-demo-test";

fn garde_locale() -> Garde {
    Garde::pour(HOTE.parse().unwrap(), &[], false)
}

/// Démonstration locale : le gestionnaire fictif, habilité sur `cabinet`.
fn auth_locale(cabinet: CabinetId) -> Arc<Authentification> {
    auth_habilitations(vec![Habilitation::Gestionnaire { cabinet }])
}

/// Démonstration locale : l'utilisateur `utilisateur`, habilité gestionnaire de `cabinet`.
#[cfg_attr(not(feature = "test-pg"), allow(dead_code))]
fn auth_pour(cabinet: CabinetId, utilisateur: &str) -> Arc<Authentification> {
    auth_utilisateur(utilisateur, vec![Habilitation::Gestionnaire { cabinet }])
}

/// Démonstration locale : l'utilisateur fictif, avec ces habilitations.
fn auth_habilitations(habilitations: Vec<Habilitation>) -> Arc<Authentification> {
    auth_utilisateur(UTILISATEUR_DEMO, habilitations)
}

/// Démonstration locale : `utilisateur`, avec ces habilitations.
fn auth_utilisateur(utilisateur: &str, habilitations: Vec<Habilitation>) -> Arc<Authentification> {
    let annuaire = AnnuaireMemoire::vide();
    let id = UtilisateurId::nouveau(utilisateur).unwrap();
    annuaire.inscrire(
        "demonstration-locale",
        utilisateur,
        Utilisateur {
            id: id.clone(),
            nom: "test".to_owned(),
            actif: true,
            habilitations,
        },
    );
    Arc::new(Authentification {
        mode: Mode::DemonstrationLocale {
            utilisateur: id,
            csrf: CSRF.to_owned(),
        },
        annuaire: Arc::new(annuaire),
        journal: Arc::new(JournalMemoire::default()),
        magasin: Magasin::nouveau().unwrap(),
        horloge: Arc::new(|| 0),
        bruit: crate::serveur::auth::audit::LimiteurAnonyme::default(),
    })
}

/// Routeur neuf (dépôt de démonstration neuf), calculs partagés entre les tests.
fn routeur_neuf() -> Router {
    let depot = DepotMemoire::avec(vec![cabinet()]);
    routeur(etat(depot), auth_locale(demo::CABINET_DEMO), garde_locale())
}

/// Requête avec des en-têtes choisis (sans `Host` ni `Origin` implicites).
async fn requete_brute(
    r: &Router,
    methode: Method,
    uri: &str,
    entetes: &[(&str, &str)],
) -> (StatusCode, header::HeaderMap, String) {
    let mut b = Request::builder().method(methode).uri(uri);
    for (n, v) in entetes {
        b = b.header(*n, *v);
    }
    let reponse = r
        .clone()
        .oneshot(b.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let statut = reponse.status();
    let entetes = reponse.headers().clone();
    let octets = to_bytes(reponse.into_body(), usize::MAX).await.unwrap();
    (
        statut,
        entetes,
        String::from_utf8_lossy(&octets).into_owned(),
    )
}

/// Requête d'une page de ce serveur, comme l'enverrait le navigateur (`Host`, et pour une méthode
/// non sûre `Origin`, `Sec-Fetch-Site: same-origin` et le jeton CSRF de la session).
async fn requete(
    r: &Router,
    methode: Method,
    uri: &str,
) -> (StatusCode, header::HeaderMap, String) {
    let origine = format!("http://{HOTE}");
    let entetes: Vec<(&str, &str)> = if methode.is_safe() {
        vec![("host", HOTE)]
    } else {
        vec![
            ("host", HOTE),
            ("origin", &origine),
            ("sec-fetch-site", "same-origin"),
            ("x-csrf-token", CSRF),
        ]
    };
    requete_brute(r, methode, uri, &entetes).await
}

async fn get(r: &Router, uri: &str) -> (StatusCode, String) {
    let (s, _, b) = requete(r, Method::GET, uri).await;
    (s, b)
}

/// Les six écrans (et une variante par écran utile), avec un contenu clé attendu.
const ECRANS: &[(&str, &[&str])] = &[
    (
        "/",
        &[
            "Dossiers du cabinet",
            "Société Exemple Alpha SAS",
            "Zêta Logiciels SAS",
            "Bloquée",
        ],
    ),
    ("/?etat=bloquee", &["2 dossiers sur 6"]),
    (
        "/dossiers/alpha",
        &["Établissements", "Agence Nord", "Manquant", "EXEMPLE Alice"],
    ),
    (
        "/dossiers/alpha/salaries/a-0007",
        &["EXEMPLE Alice", "Contrat", "forfait de 218 jours par an"],
    ),
    (
        "/dossiers/gamma/variables",
        &[
            "Variables du mois",
            "0 salarié confirmé sur 2",
            "Confirmer la saisie",
        ],
    ),
    (
        "/dossiers/alpha/controle",
        &[
            "Contrôle de la paie",
            "Calcul refusé",
            "at-mp-taux",
            "Pourquoi ces montants ?",
            "Texte applicable",
        ],
    ),
    (
        "/dossiers/delta/salaries/d-0004/bulletin",
        &[
            "Bulletin de HEURES Karim",
            "NON ÉMISSIBLE — pour contrôle",
            "Net à payer au salarié",
            "conservez ce bulletin",
        ],
    ),
    (
        "/dossiers/alpha/dsn",
        &[
            "DSN mensuelle d'essai",
            "Essai uniquement : rien n'est transmis",
            "SORTANT Inès",
            "S21.G00.62",
            "DÉMO Daniel",
        ],
    ),
    (
        "/dossiers/alpha/salaries/a-0007/dpae",
        &[
            "DPAE d'essai de EXEMPLE Alice",
            "Essai seulement : rien n'est transmis",
            "salarié de démonstration",
        ],
    ),
    (
        "/dossiers/gamma/conges",
        &["Congés du dossier", "jours ouvrés", "PARTIEL Camille"],
    ),
    (
        "/dossiers/epsilon/conges",
        &["Congés du dossier", "PLAFOND Marc", "Incomplet"],
    ),
    (
        "/dossiers/gamma/salaries/g-0002/conges",
        &[
            "Congés de PARTIEL Camille",
            "Acquisition de juin 2026",
            "Prise, demande n° 1",
            "Nouvelle demande",
        ],
    ),
];

#[tokio::test]
async fn routes_des_six_ecrans() {
    let r = routeur_neuf();
    for (uri, attendus) in ECRANS {
        let (s, corps) = get(&r, uri).await;
        assert_eq!(s, StatusCode::OK, "{uri}");
        for a in *attendus {
            assert!(corps.contains(a), "{uri} : « {a} » absent");
        }
    }
}

#[tokio::test]
async fn routes_introuvables() {
    let r = routeur_neuf();
    for uri in [
        "/dossiers/inconnu",
        "/dossiers/alpha/salaries/inconnu",
        "/dossiers/inconnu/controle",
        "/statique/inconnu.css",
    ] {
        assert_eq!(get(&r, uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[tokio::test]
async fn pdf_du_bulletin() {
    let r = routeur_neuf();
    let (s, h, corps) = requete(
        &r,
        Method::GET,
        "/dossiers/delta/salaries/d-0004/bulletin.pdf",
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(h[header::CONTENT_TYPE], "application/pdf");
    assert!(corps.starts_with("%PDF-"));
}

/// Les montants affichés sont ceux des bulletins de référence (calculés à la main) : l'écran de
/// contrôle affiche le net à payer attendu de chaque cas, sans aucun calcul de l'interface.
#[tokio::test]
async fn regle_golden_montants_affiches_par_le_controle() {
    let r = routeur_neuf();
    let cabinet = cabinet();
    let mut verifies = 0;
    for (d, salaries) in &cabinet.dossiers {
        if d.cycle != super::depot::Cycle::Calcule {
            continue;
        }
        let (_, page) = get(&r, &format!("/dossiers/{}/controle", d.code)).await;
        for s in salaries {
            let cas = s.cas_reference.as_ref().unwrap();
            let texte =
                std::fs::read_to_string(racine().join(format!("tests/golden/cas/{cas}.toml")))
                    .unwrap();
            let t: toml::Table = toml::from_str(&texte).unwrap();
            let Some(net) = t["attendu"].get("net_a_payer").and_then(|v| v.as_str()) else {
                continue;
            };
            if d.etablissement(&s.etablissement).unwrap().at_mp.is_none() {
                continue;
            }
            let attendu = super::format::montant(net.parse().unwrap());
            assert!(
                page.contains(&attendu),
                "{} ({cas}) : net {attendu} absent",
                s.nom
            );
            verifies += 1;
        }
    }
    assert!(verifies >= 8, "{verifies} cas vérifiés");
}

#[tokio::test]
async fn echec_ferme_taux_at_mp_manquant_et_parametre_2027_absent() {
    let r = routeur_neuf();
    let (_, alpha) = get(&r, "/dossiers/alpha/controle").await;
    assert!(alpha.contains("DÉMO Daniel") && alpha.contains("at-mp-taux"));
    let (_, zeta) = get(&r, "/dossiers/zeta/controle").await;
    assert!(zeta.contains("rgdu-smic-reference-horaire"));
    let (s, _) = get(&r, "/dossiers/alpha/salaries/a-0044/bulletin").await;
    assert_eq!(
        s,
        StatusCode::CONFLICT,
        "pas de bulletin pour un calcul refusé"
    );
    let (s, _) = get(&r, "/dossiers/alpha/salaries/a-0044/bulletin.pdf").await;
    assert_eq!(s, StatusCode::CONFLICT);
}

#[tokio::test]
async fn calcul_refuse_tant_que_la_saisie_n_est_pas_confirmee() {
    let r = routeur_neuf();
    let (s, _, _) = requete(&r, Method::POST, "/dossiers/gamma/calcul").await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert_eq!(
        get(&r, "/dossiers/gamma/salaries/g-0002/bulletin").await.0,
        StatusCode::CONFLICT
    );
    for sal in ["g-0002", "g-0009"] {
        let (s, h, _) = requete(
            &r,
            Method::POST,
            &format!("/dossiers/gamma/variables/{sal}/confirmer"),
        )
        .await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert_eq!(h[header::LOCATION], "/dossiers/gamma/variables");
    }
    let (s, h, _) = requete(&r, Method::POST, "/dossiers/gamma/calcul").await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    assert_eq!(h[header::LOCATION], "/dossiers/gamma/controle");
    let (_, page) = get(&r, "/dossiers/gamma/controle").await;
    assert!(page.contains("TEST Chloé") && page.contains("Non émissible"));
    let (s, _, _) = requete(
        &r,
        Method::POST,
        "/dossiers/gamma/variables/g-0002/confirmer",
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "saisie close");
}

// ---------- Isolation des tenants ----------

fn routeur_avec_session(cabinet: CabinetId) -> Router {
    let depot = DepotMemoire::avec(vec![self::cabinet(), autre_cabinet()]);
    routeur(etat(depot), auth_locale(cabinet), garde_locale())
}

#[tokio::test]
async fn tenant_un_cabinet_ne_voit_pas_les_dossiers_d_un_autre() {
    let autre = routeur_avec_session(CabinetId::depuis_octets([0x0e; 16]));
    for uri in [
        "/dossiers/alpha",
        "/dossiers/alpha/controle",
        "/dossiers/alpha/variables",
        "/dossiers/alpha/salaries/a-0007",
        "/dossiers/alpha/salaries/a-0007/bulletin",
        "/dossiers/alpha/salaries/a-0007/bulletin.pdf",
    ] {
        assert_eq!(get(&autre, uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
    let (s, _, _) = requete(&autre, Method::POST, "/dossiers/gamma/calcul").await;
    assert_eq!(
        s,
        StatusCode::NOT_FOUND,
        "calcul d'un dossier d'un autre cabinet"
    );
    let (s, h, _) = requete(
        &autre,
        Method::POST,
        "/dossiers/gamma/variables/g-0002/confirmer",
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "{h:?}");
    let (_, liste) = get(&autre, "/").await;
    assert!(!liste.contains("Société Exemple Alpha"));
    let demo_ = routeur_avec_session(demo::CABINET_DEMO);
    assert_eq!(
        get(&demo_, "/dossiers/omega").await.0,
        StatusCode::NOT_FOUND
    );
}

/// Contrôle positif : chaque cabinet voit bien ses propres dossiers par les mêmes routes.
#[tokio::test]
async fn tenant_controle_positif() {
    let autre = routeur_avec_session(CabinetId::depuis_octets([0x0e; 16]));
    assert_eq!(get(&autre, "/dossiers/omega").await.0, StatusCode::OK);
    assert_eq!(
        get(&autre, "/dossiers/omega/controle").await.0,
        StatusCode::OK
    );
    let demo_ = routeur_avec_session(demo::CABINET_DEMO);
    assert_eq!(get(&demo_, "/dossiers/alpha").await.0, StatusCode::OK);
    assert_eq!(
        get(&demo_, "/dossiers/alpha/salaries/a-0007/bulletin")
            .await
            .0,
        StatusCode::OK
    );
    let sans_cabinet = routeur_avec_session(CabinetId::depuis_octets([0x0f; 16]));
    assert_eq!(get(&sans_cabinet, "/").await.0, StatusCode::NOT_FOUND);
}

// ---------- Aucune ressource externe ----------

fn valeurs_d_attribut<'a>(html: &'a str, attribut: &str) -> Vec<&'a str> {
    let motif = format!(" {attribut}=\"");
    html.match_indices(&motif)
        .map(|(i, _)| {
            let debut = i + motif.len();
            let fin = html[debut..].find('"').unwrap() + debut;
            &html[debut..fin]
        })
        .collect()
}

/// Une valeur d'attribut désigne-t-elle une ressource de ce serveur ? Chemin absolu local (ni `//`
/// ni `\`, que les navigateurs lisent comme `/`), ou ancre.
fn locale(v: &str) -> bool {
    v.starts_with('#') || (v.starts_with('/') && !v.contains('\\') && !v.starts_with("//"))
}

/// Politique attendue, écrite en dur ici (pas reprise de la constante du serveur).
const CSP_ATTENDUE: &str = "default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'";

/// Chaque source de chaque directive est dans la liste blanche fermée `'self'`, `'none'`.
fn csp_fermee(csp: &str) -> Result<(), String> {
    for directive in csp.split(';') {
        let mut morceaux = directive.split_whitespace();
        let Some(nom) = morceaux.next() else {
            return Err(format!("directive vide : {directive:?}"));
        };
        let sources: Vec<&str> = morceaux.collect();
        if sources.is_empty() {
            return Err(format!("{nom} sans source"));
        }
        for src in sources {
            if src != "'self'" && src != "'none'" {
                return Err(format!("{nom} : source ouverte {src}"));
            }
        }
    }
    Ok(())
}

#[tokio::test]
async fn csp_exacte_et_fermee() {
    let r = routeur_neuf();
    let mut uris: Vec<String> = ECRANS.iter().map(|(u, _)| (*u).to_owned()).collect();
    uris.extend(FICHIERS.iter().map(|(c, _, _)| format!("/statique/{c}")));
    uris.extend(["/sante".to_owned(), "/dossiers/inconnu".to_owned()]);
    for uri in &uris {
        let (_, h, _) = requete(&r, Method::GET, uri).await;
        let csp = h[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
        assert_eq!(csp, CSP_ATTENDUE, "{uri}");
        csp_fermee(csp).unwrap();
    }
}

/// Contrôle positif : une source ouverte est refusée, même dans une directive qui finit par `'self'`.
#[test]
fn csp_controle_positif() {
    csp_fermee(CSP_ATTENDUE).unwrap();
    for mutee in [
        CSP_ATTENDUE.replace("script-src 'self'", "script-src 'unsafe-inline' 'self'"),
        CSP_ATTENDUE.replace(
            "script-src 'self'",
            "script-src 'unsafe-inline' 'unsafe-eval' * 'self'",
        ),
        CSP_ATTENDUE.replace("style-src 'self'", "style-src 'self' 'unsafe-inline'"),
        CSP_ATTENDUE.replace("default-src 'self'", "default-src *"),
        CSP_ATTENDUE.replace("font-src 'self'", "font-src 'self' https://fonts.example"),
    ] {
        assert!(csp_fermee(&mutee).is_err(), "acceptée à tort : {mutee}");
        assert_ne!(mutee, CSP_ATTENDUE);
    }
}

#[tokio::test]
async fn aucune_url_externe() {
    let r = routeur_neuf();
    for (uri, _) in ECRANS {
        let (s, h, corps) = requete(&r, Method::GET, uri).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(h[header::CONTENT_SECURITY_POLICY], CSP_ATTENDUE, "{uri}");
        for attribut in [
            "src", "href", "action", "hx-get", "hx-post", "data", "poster", "srcset",
        ] {
            for v in valeurs_d_attribut(&corps, attribut) {
                assert!(
                    locale(v),
                    "{uri} : {attribut}=\"{v}\" n'est pas une ressource de ce serveur"
                );
            }
        }
        assert!(!corps.contains("@import"), "{uri}");
    }
    for (chemin, mime, octets) in FICHIERS {
        let (s, h, _) = requete(&r, Method::GET, &format!("/statique/{chemin}")).await;
        assert_eq!(s, StatusCode::OK, "{chemin}");
        assert_eq!(h[header::CONTENT_TYPE], *mime);
        assert_eq!(h[header::CONTENT_SECURITY_POLICY], CSP_ATTENDUE);
        if mime.starts_with("text/") {
            let texte = std::str::from_utf8(octets).unwrap();
            assert!(
                !texte.contains("http://") && !texte.contains("https://"),
                "{chemin} cite une URL"
            );
            for (i, _) in texte.match_indices("url(") {
                let suite = texte[i + 4..].trim_start_matches(['"', '\'']);
                assert!(
                    suite.starts_with("/statique/"),
                    "{chemin} : url({suite:.30})"
                );
            }
        }
    }
}

/// Contrôle positif du test précédent : il refuse bien une ressource externe.
#[test]
fn aucune_url_externe_controle_positif() {
    let page = r#"<link rel="stylesheet" href="https://fonts.example/x.css"><script src="/statique/a.js"></script><img src="//cdn.example/i.png"><a href="/\evil.example">x</a>"#;
    let refusees: Vec<&str> = valeurs_d_attribut(page, "href")
        .into_iter()
        .chain(valeurs_d_attribut(page, "src"))
        .filter(|v| !locale(v))
        .collect();
    assert_eq!(
        refusees,
        [
            "https://fonts.example/x.css",
            "/\\evil.example",
            "//cdn.example/i.png"
        ]
    );
}

// ---------- Accessibilité de base ----------

fn niveaux_de_titres(html: &str) -> Vec<u8> {
    html.match_indices("<h")
        .filter_map(|(i, _)| {
            let c = html.as_bytes().get(i + 2)?;
            let apres = html.as_bytes().get(i + 3)?;
            (c.is_ascii_digit() && (*apres == b' ' || *apres == b'>')).then(|| c - b'0')
        })
        .collect()
}

fn verifier_accessibilite(uri: &str, html: &str) {
    assert!(html.contains("<html lang=\"fr\">"), "{uri} : langue");
    assert!(
        html.contains("href=\"#contenu\"") && html.contains("<main id=\"contenu\""),
        "{uri} : lien d'évitement"
    );
    assert!(
        html.contains("<header") && html.contains("<nav") && html.contains("<footer"),
        "{uri} : repères"
    );
    let titres = niveaux_de_titres(html);
    assert_eq!(
        titres.iter().filter(|n| **n == 1).count(),
        1,
        "{uri} : un seul h1"
    );
    assert_eq!(
        titres.first(),
        Some(&1),
        "{uri} : le premier titre est le h1"
    );
    for paire in titres.windows(2) {
        assert!(
            paire[1] <= paire[0] + 1,
            "{uri} : saut de niveau de titre {paire:?}"
        );
    }
    for balise in ["<input", "<select", "<textarea"] {
        for (i, _) in html.match_indices(balise) {
            let fin = html[i..].find('>').unwrap() + i;
            let element = &html[i..fin];
            if element.contains("type=\"hidden\"") {
                continue;
            }
            let id = valeurs_d_attribut(element, "id");
            let id = id
                .first()
                .unwrap_or_else(|| panic!("{uri} : champ sans id {element}"));
            assert!(
                html.contains(&format!("<label for=\"{id}\"")),
                "{uri} : champ {id} sans étiquette"
            );
        }
    }
    assert_eq!(
        html.matches("<table").count(),
        html.matches("<caption").count(),
        "{uri} : chaque tableau a une légende"
    );
    for (i, _) in html.match_indices("<th") {
        let element = &html[i..html[i..].find('>').unwrap() + i];
        if element.starts_with("<thead") {
            continue;
        }
        assert!(
            element.contains("scope="),
            "{uri} : en-tête sans scope {element}"
        );
    }
    for (i, _) in html.match_indices("<button") {
        let fin = html[i..].find("</button>").unwrap() + i;
        let texte: String = html[i..fin].split('>').skip(1).collect::<Vec<_>>().join("");
        assert!(
            texte.chars().any(char::is_alphabetic),
            "{uri} : bouton sans texte"
        );
    }
}

#[tokio::test]
async fn accessibilite_de_base_des_six_ecrans() {
    let r = routeur_neuf();
    for (uri, _) in ECRANS {
        let (_, corps) = get(&r, uri).await;
        verifier_accessibilite(uri, &corps);
    }
    let (_, erreur) = get(&r, "/dossiers/inconnu").await;
    verifier_accessibilite("404", &erreur);
}

/// Contrôle positif : la vérification refuse un champ sans étiquette et un saut de titre.
#[test]
#[should_panic(expected = "sans étiquette")]
fn accessibilite_controle_positif_etiquette() {
    verifier_accessibilite(
        "t",
        r##"<html lang="fr"><header></header><nav></nav><a href="#contenu"></a><main id="contenu"><h1>T</h1><input id="x"></main><footer></footer>"##,
    );
}

#[test]
#[should_panic(expected = "saut de niveau")]
fn accessibilite_controle_positif_titres() {
    verifier_accessibilite(
        "t",
        r##"<html lang="fr"><header></header><nav></nav><a href="#contenu"></a><main id="contenu"><h1>T</h1><h3>U</h3></main><footer></footer>"##,
    );
}

/// Le test cité par la chaîne de preuve existe bien dans le harnais des bulletins de référence.
#[test]
fn nom_du_test_golden() {
    assert_eq!(
        super::vues::controle::test_golden("02-etam-35h-au-smic"),
        "regle_golden_etam_35h_au_smic"
    );
    let harnais =
        std::fs::read_to_string(racine().join("crates/paie-moteur/tests/golden.rs")).unwrap();
    for (d, salaries) in cabinet().dossiers {
        for s in salaries {
            let nom = super::vues::controle::test_golden(s.cas_reference.as_ref().unwrap());
            assert!(
                harnais.contains(&format!("fn {nom}()")),
                "{}/{} : {nom} absent",
                d.code,
                s.code
            );
        }
    }
}

// ---------- Garde-fous : exposition, Host, même origine ----------

#[test]
fn exposition_refusee_hors_boucle_locale_sans_oidc() {
    for a in ["0.0.0.0:8080", "[::]:8080", "192.0.2.10:8080"] {
        assert!(
            verifier_exposition(a.parse().unwrap(), false).is_err(),
            "{a}"
        );
        assert!(
            verifier_exposition(a.parse().unwrap(), true).is_ok(),
            "contrôle positif, OIDC validé : {a}"
        );
    }
    for a in ["127.0.0.1:8080", "[::1]:8080"] {
        assert!(
            verifier_exposition(a.parse().unwrap(), false).is_ok(),
            "{a}"
        );
    }
}

#[tokio::test]
async fn hote_hors_liste_blanche_refuse() {
    let r = routeur_neuf();
    for hote in [
        "evil.example",
        "evil.example:8080",
        "127.0.0.1:9999",
        "localhost",
    ] {
        let (s, _, _) = requete_brute(&r, Method::GET, "/", &[("host", hote)]).await;
        assert_eq!(s, StatusCode::MISDIRECTED_REQUEST, "{hote}");
    }
    let (s, _, _) = requete_brute(&r, Method::GET, "/sante", &[]).await;
    assert_eq!(s, StatusCode::MISDIRECTED_REQUEST, "sans Host");
    for hote in ["127.0.0.1:8080", "localhost:8080", "[::1]:8080"] {
        let (s, _, _) = requete_brute(&r, Method::GET, "/sante", &[("host", hote)]).await;
        assert_eq!(s, StatusCode::OK, "contrôle positif {hote}");
    }
}

#[tokio::test]
async fn post_d_une_autre_origine_refuse() {
    let r = routeur_neuf();
    let uri = "/dossiers/gamma/variables/g-0002/confirmer";
    let refus: [&[(&str, &str)]; 6] = [
        &[("host", HOTE)],
        &[("host", HOTE), ("origin", "https://evil.example")],
        &[("host", HOTE), ("origin", "null")],
        &[("host", HOTE), ("sec-fetch-site", "cross-site")],
        &[
            ("host", HOTE),
            ("sec-fetch-site", "same-site"),
            ("origin", "http://127.0.0.1:8080"),
        ],
        &[
            ("host", HOTE),
            ("sec-fetch-site", "same-origin"),
            ("origin", "http://evil.example"),
        ],
    ];
    for entetes in refus {
        // Jeton CSRF valide : seul le contrôle d'origine peut refuser.
        let mut avec_csrf = entetes.to_vec();
        avec_csrf.push(("x-csrf-token", CSRF));
        let (s, _, corps) = requete_brute(&r, Method::POST, uri, &avec_csrf).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{entetes:?}");
        assert!(
            corps.contains("ne vient pas d'une page de ce serveur"),
            "{corps}"
        );
    }
    let (_, page) = get(&r, "/dossiers/gamma/variables").await;
    assert!(
        page.contains("0 salarié confirmé sur 2"),
        "aucune action exécutée"
    );
    // Contrôle positif : la même requête, de la même origine, passe.
    let (s, _, _) = requete_brute(
        &r,
        Method::POST,
        uri,
        &[
            ("host", HOTE),
            ("origin", "http://127.0.0.1:8080"),
            ("x-csrf-token", CSRF),
        ],
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (s, _, _) = requete_brute(
        &r,
        Method::POST,
        "/dossiers/gamma/variables/g-0009/confirmer",
        &[
            ("host", HOTE),
            ("sec-fetch-site", "same-origin"),
            ("x-csrf-token", CSRF),
        ],
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (_, page) = get(&r, "/dossiers/gamma/variables").await;
    assert!(page.contains("2 salariés confirmés sur 2"));
}
