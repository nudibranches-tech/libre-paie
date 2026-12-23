//! Tests de la DSN d'essai (écran 07) et des congés (écrans 08 et 09) : routes, essai seulement,
//! téléchargement, refus expliqués, workflow des demandes (états et transitions interdites),
//! rôles, CSRF, isolation des cabinets (`tenant_*` et contrôles positifs), échec fermé du bulletin.

use axum::http::HeaderMap;

use super::*;
use crate::serveur::conges::{self, Acte, Decision};
use crate::serveur::depot::{Depot, ErreurDepot, Tenant};
use crate::serveur::dsn::expliquer_avertissements;
use paie_conges::PeriodeConge;
use paie_conges::demande::{Role, TypeConge};
use paie_referentiel::time::{Date, Month};

const C: CabinetId = demo::CABINET_DEMO;

fn gestionnaire() -> Habilitation {
    Habilitation::Gestionnaire { cabinet: C }
}

fn employeur(dossier: &str) -> Habilitation {
    Habilitation::Employeur {
        cabinet: C,
        dossier: dossier.to_owned(),
    }
}

/// Routeur neuf (démonstration et autre cabinet) pour une session de ces habilitations.
fn routeur_avec(habilitations: Vec<Habilitation>) -> Router {
    routeur(
        etat(DepotMemoire::avec(vec![cabinet(), autre_cabinet()])),
        auth_habilitations(habilitations),
        garde_locale(),
    )
}

/// `POST` d'un formulaire urlencodé, comme le navigateur, avec ou sans le jeton CSRF.
async fn poster(
    r: &Router,
    uri: &str,
    champs: &[(&str, &str)],
    avec_csrf: bool,
) -> (StatusCode, HeaderMap, String) {
    let mut corps = url::form_urlencoded::Serializer::new(String::new());
    if avec_csrf {
        corps.append_pair("_csrf", CSRF);
    }
    for (k, v) in champs {
        corps.append_pair(k, v);
    }
    let origine = format!("http://{HOTE}");
    let requete = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("host", HOTE)
        .header("origin", &origine)
        .header("sec-fetch-site", "same-origin")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(corps.finish()))
        .unwrap();
    let reponse = r.clone().oneshot(requete).await.unwrap();
    let statut = reponse.status();
    let entetes = reponse.headers().clone();
    let octets = to_bytes(reponse.into_body(), usize::MAX).await.unwrap();
    (
        statut,
        entetes,
        String::from_utf8_lossy(&octets).into_owned(),
    )
}

async fn get_octets(r: &Router, uri: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    let reponse = r
        .clone()
        .oneshot(
            Request::builder()
                .uri(uri)
                .header("host", HOTE)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let statut = reponse.status();
    let entetes = reponse.headers().clone();
    let octets = to_bytes(reponse.into_body(), usize::MAX).await.unwrap();
    (statut, entetes, octets.to_vec())
}

/// Clôt la saisie de Gamma et lance son calcul (deux salariés déclarables : cas 04 et 07).
async fn calculer_gamma(r: &Router) {
    for s in ["g-0002", "g-0009"] {
        let (st, _, _) = poster(
            r,
            &format!("/dossiers/gamma/variables/{s}/confirmer"),
            &[],
            true,
        )
        .await;
        assert_eq!(st, StatusCode::SEE_OTHER, "{s}");
    }
    let (st, _, _) = poster(r, "/dossiers/gamma/calcul", &[], true).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
}

fn sha256(octets: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, octets)
        .as_ref()
        .iter()
        .map(|o| format!("{o:02x}"))
        .collect()
}

fn texte(html: &str) -> String {
    let mut sortie = String::new();
    let mut dans_balise = false;
    for c in html.chars() {
        match c {
            '<' => dans_balise = true,
            '>' => {
                dans_balise = false;
                sortie.push(' ');
            }
            _ if !dans_balise => sortie.push(c),
            _ => {}
        }
    }
    sortie
        .replace("&#39;", "'")
        .replace("&quot;", "\"")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------- DSN d'essai ----------

/// Parcours de bout en bout : saisie close, calcul, DSN d'essai sans anomalie bloquante,
/// non-émissibilité expliquée, téléchargement des octets exacts (empreinte affichée), envoi
/// d'essai (`S10.G00.00.005 = 01`), jamais mis en cache.
#[tokio::test]
async fn dsn_bout_en_bout_saisie_calcul_essai_telechargement() {
    let r = routeur_avec(vec![gestionnaire()]);
    let (s, page) = get(&r, "/dossiers/gamma/dsn").await;
    assert_eq!(s, StatusCode::OK);
    assert!(page.contains("La paie du mois n'est pas calculée"));
    assert!(!page.contains("Télécharger le fichier d'essai"));
    let (s, _, _) = get_octets(&r, "/dossiers/gamma/dsn/siege/fichier").await;
    assert_eq!(s, StatusCode::CONFLICT, "pas de fichier avant le calcul");

    calculer_gamma(&r).await;
    let (s, page) = get(&r, "/dossiers/gamma/dsn").await;
    assert_eq!(s, StatusCode::OK);
    verifier_accessibilite("/dossiers/gamma/dsn", &page);
    let t = texte(&page);
    for attendu in [
        "Fichier d'essai produit",
        "2 salariés déclarés",
        "0 anomalie bloquante",
        "Périmètre de calcul incomplet",
        "PERIMETRE_INCOMPLET",
        "Règles de calcul non validées",
        "Table de correspondance DSN non validée",
        "Contrôles du cahier non évalués",
        "PARTIEL Camille : bulletin non émissible",
    ] {
        assert!(t.contains(attendu), "« {attendu} » absent : {t}");
    }
    assert!(
        !t.contains("salarié n° 1"),
        "le rang est remplacé par le nom"
    );

    let (s, h, octets) = get_octets(&r, "/dossiers/gamma/dsn/siege/fichier").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(h[header::CONTENT_TYPE], "application/octet-stream");
    assert_eq!(h[header::CACHE_CONTROL], "no-store");
    assert_eq!(
        h[header::CONTENT_DISPOSITION],
        "attachment; filename=\"DSN-ESSAI-99999995600017-202610.dsn\""
    );
    let empreinte = sha256(&octets);
    assert!(
        page.contains(&empreinte),
        "l'empreinte affichée est celle des octets téléchargés"
    );
    let fichier: String = octets.iter().map(|o| char::from(*o)).collect();
    assert!(fichier.starts_with("S10.G00.00.001,'LIBRE-PAIE'"));
    assert!(
        fichier.contains("S10.G00.00.005,'01'\n"),
        "code d'envoi : essai"
    );
    assert!(
        fichier.contains("S20.G00.05.005,'01102026'"),
        "mois déclaré"
    );
    assert!(
        fichier.contains("S20.G00.05.007,'20122026'"),
        "date de constitution : horloge de la bordure"
    );
}

/// Le réel est inaccessible : aucune route ni aucun champ ne le demande, une requête qui
/// voudrait le demander ne change rien, et le fichier reste un essai.
#[tokio::test]
async fn dsn_mode_reel_inaccessible() {
    let r = routeur_avec(vec![gestionnaire()]);
    calculer_gamma(&r).await;
    let (_, page) = get(&r, "/dossiers/gamma/dsn").await;
    assert!(!page.contains("<form"), "aucun formulaire sur l'écran DSN");
    assert!(!page.to_lowercase().contains("envoi réel"));
    for uri in ["/dossiers/gamma/dsn", "/dossiers/gamma/dsn/siege/fichier"] {
        let (s, _, _) = poster(&r, uri, &[("demande_envoi_reel", "true")], true).await;
        assert_eq!(s, StatusCode::METHOD_NOT_ALLOWED, "{uri}");
    }
    let (s, _, octets) = get_octets(
        &r,
        "/dossiers/gamma/dsn/siege/fichier?demande_envoi_reel=true&reel=1",
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let fichier: String = octets.iter().map(|o| char::from(*o)).collect();
    assert!(fichier.contains("S10.G00.00.005,'01'\n"));
    assert!(!fichier.contains("S10.G00.00.005,'02'"));
}

/// Refus expliqués : salarié non déclarable nommé (le générateur ne donne que son rang),
/// bulletin refusé, établissement inconnu, téléchargement impossible.
#[tokio::test]
async fn dsn_refus_expliques_et_sans_fichier() {
    let r = routeur_avec(vec![gestionnaire()]);
    let (_, page) = get(&r, "/dossiers/alpha/dsn").await;
    let t = texte(&page);
    assert!(
        t.contains("DSN refusée par le générateur SORTANT Inès : ce bulletin n'est pas déclarable")
    );
    assert!(t.contains(
        "Pas de DSN : des bulletins de cet établissement ne sont pas calculés DÉMO Daniel"
    ));
    for (uri, attendu) in [
        ("/dossiers/alpha/dsn/siege/fichier", StatusCode::CONFLICT),
        (
            "/dossiers/alpha/dsn/agence-nord/fichier",
            StatusCode::CONFLICT,
        ),
        ("/dossiers/alpha/dsn/inconnu/fichier", StatusCode::NOT_FOUND),
        ("/dossiers/inconnu/dsn", StatusCode::NOT_FOUND),
    ] {
        assert_eq!(get_octets(&r, uri).await.0, attendu, "{uri}");
    }
    let (_, page) = get(&r, "/dossiers/epsilon/dsn").await;
    assert!(texte(&page).contains("catégories d'effectif différentes"));
}

/// La DSN contient les NIR : seuls les rôles du cabinet la préparent (employeur et salarié : 403).
#[tokio::test]
async fn dsn_reservee_au_cabinet() {
    for h in [
        employeur("gamma"),
        Habilitation::Salarie {
            cabinet: C,
            dossier: "gamma".to_owned(),
            salarie: "g-0002".to_owned(),
        },
    ] {
        let r = routeur_avec(vec![h.clone()]);
        assert_eq!(
            get(&r, "/dossiers/gamma/dsn").await.0,
            StatusCode::FORBIDDEN,
            "{h:?}"
        );
        assert_eq!(
            get_octets(&r, "/dossiers/gamma/dsn/siege/fichier").await.0,
            StatusCode::FORBIDDEN,
            "{h:?}"
        );
    }
}

#[tokio::test]
async fn tenant_dsn_autre_cabinet_introuvable() {
    let autre = routeur_avec(vec![Habilitation::Gestionnaire {
        cabinet: AUTRE_CABINET,
    }]);
    for uri in [
        "/dossiers/alpha/dsn",
        "/dossiers/gamma/dsn/siege/fichier",
        "/dossiers/alpha/dsn/siege/fichier",
    ] {
        assert_eq!(
            get_octets(&autre, uri).await.0,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    let demo_ = routeur_avec(vec![gestionnaire()]);
    assert_eq!(
        get(&demo_, "/dossiers/omega/dsn").await.0,
        StatusCode::NOT_FOUND
    );
}

/// Contrôle positif : chaque cabinet prépare la DSN de son propre dossier par la même route.
#[tokio::test]
async fn tenant_dsn_controle_positif() {
    let autre = routeur_avec(vec![Habilitation::Gestionnaire {
        cabinet: AUTRE_CABINET,
    }]);
    let (s, page) = get(&autre, "/dossiers/omega/dsn").await;
    assert_eq!(s, StatusCode::OK);
    assert!(texte(&page).contains("HEURES Karim"));
    let demo_ = routeur_avec(vec![gestionnaire()]);
    assert_eq!(get(&demo_, "/dossiers/alpha/dsn").await.0, StatusCode::OK);
}

#[test]
fn dsn_explications_groupees_et_nommees() {
    let salaries = cabinet().dossiers[2].1.clone();
    let g = expliquer_avertissements(
        &[
            format!(
                "salarié n° 2 : bulletin non émissible : {}",
                paie_moteur::PERIMETRE_INCOMPLET[0]
            ),
            "correspondance non validée : code de cotisation 100".to_owned(),
            "salarié n° 9 : autre chose".to_owned(),
        ],
        &salaries,
    );
    let titres: Vec<&str> = g.iter().map(|e| e.titre).collect();
    assert_eq!(
        titres,
        [
            "Périmètre de calcul incomplet",
            "Table de correspondance DSN non validée",
            "Autres motifs"
        ]
    );
    assert!(g[0].details[0].starts_with("TEST Chloé : bulletin non émissible"));
    assert_eq!(
        g[2].details[0], "salarié n° 9 : autre chose",
        "rang inconnu : laissé tel quel"
    );
}

mod cloture;
mod mois_incomplet;

// ---------- Congés ----------

/// Compteurs affichés : ceux de `paie-conges`. Gamma, PARTIEL Camille : reprise de 2025-2026
/// (25 jours de droit, 15 déjà pris dans l'ancien logiciel) ; acquisitions de juin à septembre 2026 ; 5 jours pris du 17 au 21 août 2026 sur
/// la période la plus ancienne. Attendus refaits à la main : 4 mois × 2,5 = 10 jours ouvrables
/// (C. trav. L. 3141-3), soit 10 × 5/6 = 8,3333 jours ouvrés (équivalence Syntec 5.1 du
/// référentiel) ; 2025-2026 : 25 acquis, 15 + 5 = 20 pris, solde 5 ; disponible : 13,3333.
#[tokio::test]
async fn conges_compteurs_du_salarie() {
    let r = routeur_avec(vec![gestionnaire()]);
    let (s, page) = get(&r, "/dossiers/gamma/salaries/g-0002/conges").await;
    assert_eq!(s, StatusCode::OK);
    let t = texte(&page);
    assert!(
        t.contains("Disponible au 20/12/2026 : ≈ 13,3333 jours ouvrés"),
        "{t}"
    );
    assert!(
        t.contains("du 01/06/2025 au 31/05/2026 25 20 5 31/05/2027"),
        "{t}"
    );
    assert!(
        t.contains("du 01/06/2026 au 31/05/2027 ≈ 8,3333 0 ≈ 8,3333 31/05/2028"),
        "{t}"
    );
    // Alpha, EXEMPLE Alice : 2025-2026 repris jusqu'en avril (22,5 jours de droit, 17 pris),
    // mai 2026 acquis (3 jours ouvrables × 5/6 = 2,5) et 1 jour d'ancienneté Syntec (entrée le
    // 01/03/2021, 5 ans révolus au 01/05/2026, CCN 5.1, 2.) : 22,5 + 2,5 + 1 = 26 acquis,
    // 17 pris, solde 9.
    let (_, page) = get(&r, "/dossiers/alpha/salaries/a-0007/conges").await;
    let t = texte(&page);
    assert!(!t.contains("Compteur incomplet"), "{t}");
    assert!(
        t.contains("Congés d'ancienneté Syntec, 5 an(s) au 01/05/2026"),
        "{t}"
    );
    assert!(
        t.contains("du 01/06/2025 au 31/05/2026 26 17 9 31/05/2027"),
        "{t}"
    );
    // Epsilon, PLAFOND Marc : date d'ancienneté non déclarée, mai 2026 refusé (échec fermé).
    let (_, page) = get(&r, "/dossiers/epsilon/salaries/e-0002/conges").await;
    let t = texte(&page);
    assert!(
        t.contains("Compteur incomplet pour la période 2025–2026 : mai 2026 non acquis"),
        "{t}"
    );
    assert!(
        t.contains("date d'ancienneté du salarié non déclarée"),
        "{t}"
    );
}

/// Workflow complet : saisie, mauvais ordre refusé, employeur, gestionnaire (prise au journal),
/// annulation avant le début (contre-passation), puis annulation d'un état final refusée.
#[tokio::test]
async fn conges_workflow_complet_et_transitions_interdites() {
    let r = routeur_avec(vec![gestionnaire(), employeur("gamma")]);
    let base = "/dossiers/gamma/salaries/g-0002/conges";
    let (s, h, _) = poster(
        &r,
        &format!("{base}/demandes"),
        &[
            ("type_conge", "conges_payes"),
            ("du", "2027-02-15"),
            ("au", "2027-02-19"),
        ],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    assert_eq!(h[header::LOCATION], base);
    let (_, page) = get(&r, base).await;
    assert!(
        texte(&page).contains("3 Congés payés 15/02/2027 – 19/02/2027 5 en attente de l'employeur")
    );

    // Le gestionnaire ne peut pas valider avant l'employeur : rien ne change.
    let (s, _, page) = poster(
        &r,
        &format!("{base}/demandes/3/valider-gestionnaire"),
        &[],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(texte(&page).contains("Action refusée, rien n'a été enregistré"));
    // Un refus sans motif est refusé.
    let (s, _, _) = poster(
        &r,
        &format!("{base}/demandes/3/refuser-employeur"),
        &[("motif", "  ")],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (_, page) = get(&r, base).await;
    assert!(texte(&page).contains("5 en attente de l'employeur"));

    let (s, _, _) = poster(
        &r,
        &format!("{base}/demandes/3/valider-employeur"),
        &[],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (s, _, _) = poster(
        &r,
        &format!("{base}/demandes/3/valider-gestionnaire"),
        &[],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (_, page) = get(&r, base).await;
    let t = texte(&page);
    assert!(t.contains("5 validée"), "{t}");
    // « N-1 puis N » : la prise consomme d'abord la période 2025-2026 (solde 5).
    assert!(
        t.contains("15/02/2027 01/06/2025–31/05/2026 Prise, demande n° 3 −5"),
        "{t}"
    );
    assert!(
        t.contains("du 01/06/2025 au 31/05/2026 25 25 0 31/05/2027"),
        "{t}"
    );

    // Annulation avant le début : la prise est contre-passée.
    let (s, _, _) = poster(&r, &format!("{base}/demandes/3/annuler"), &[], true).await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (_, page) = get(&r, base).await;
    let t = texte(&page);
    assert!(t.contains("annulée par le gestionnaire"), "{t}");
    assert!(t.contains("Annulation de la prise, demande n° 3 5"), "{t}");
    assert!(
        t.contains("du 01/06/2025 au 31/05/2026 25 20 5 31/05/2027"),
        "{t}"
    );

    // États finaux et congé commencé : refus, rien ne change.
    for (uri, motif) in [
        (
            format!("{base}/demandes/3/annuler"),
            "« annuler » n'est pas possible : la demande est annulée par le gestionnaire",
        ),
        (format!("{base}/demandes/1/annuler"), "le congé a commencé"),
        (
            format!("{base}/demandes/2/valider-employeur"),
            "« valider (employeur) » n'est pas possible : la demande est annulée",
        ),
        (
            format!("{base}/demandes/99/annuler"),
            "aucune demande n° 99",
        ),
    ] {
        let (s, _, page) = poster(&r, &uri, &[], true).await;
        assert_eq!(s, StatusCode::CONFLICT, "{uri}");
        assert!(texte(&page).contains(motif), "{uri} : {motif}");
    }
    assert_eq!(
        poster(&r, &format!("{base}/demandes/1/approuver"), &[], true)
            .await
            .0,
        StatusCode::NOT_FOUND,
        "décision inconnue"
    );
}

/// Saisies illisibles ou interdites : type inconnu, date illisible, calendrier non déclaré,
/// chevauchement, compteur incomplet (congés payés seulement).
#[tokio::test]
async fn conges_saisies_refusees() {
    let r = routeur_avec(vec![gestionnaire()]);
    let demande = |s: &'static str, t: &'static str, du: &'static str, au: &'static str| {
        let r = r.clone();
        async move {
            poster(
                &r,
                &format!("/dossiers/{s}/conges/demandes"),
                &[("type_conge", t), ("du", du), ("au", au)],
                true,
            )
            .await
        }
    };
    let cas = [
        (
            "gamma/salaries/g-0002",
            "rtt",
            "2027-02-15",
            "2027-02-16",
            StatusCode::BAD_REQUEST,
            "Type de congé inconnu",
        ),
        (
            "gamma/salaries/g-0002",
            "conges_payes",
            "15/02/2027",
            "2027-02-16",
            StatusCode::BAD_REQUEST,
            "date illisible",
        ),
        (
            "gamma/salaries/g-0002",
            "conges_payes",
            "2027-12-27",
            "2028-01-04",
            StatusCode::CONFLICT,
            "calendrier des jours fériés chômés de 2028",
        ),
        (
            "gamma/salaries/g-0002",
            "conges_payes",
            "2026-08-20",
            "2026-08-24",
            StatusCode::CONFLICT,
            "chevauche la demande n° 1",
        ),
        (
            "gamma/salaries/g-0002",
            "conges_payes",
            "2027-02-19",
            "2027-02-15",
            StatusCode::CONFLICT,
            "précède",
        ),
        (
            "epsilon/salaries/e-0002",
            "conges_payes",
            "2027-02-15",
            "2027-02-16",
            StatusCode::CONFLICT,
            "période de référence dont le compteur est incomplet",
        ),
    ];
    for (s, t, du, au, statut, motif) in cas {
        let (st, _, page) = demande(s, t, du, au).await;
        assert_eq!(st, statut, "{s} {t} {du} {au}");
        assert!(texte(&page).contains(motif), "{s} {t} {du} {au} : {motif}");
    }
    let (st, _, _) = demande(
        "epsilon/salaries/e-0002",
        "conge_sans_solde",
        "2027-02-15",
        "2027-02-16",
    )
    .await;
    assert_eq!(
        st,
        StatusCode::SEE_OTHER,
        "les autres types restent possibles"
    );
}

/// Rôles : le salarié saisit et annule ses demandes, ne décide pas ; l'employeur et le manager
/// décident au premier niveau seulement ; le gestionnaire ne décide pas à la place de l'employeur.
#[tokio::test]
async fn conges_roles() {
    let base = "/dossiers/gamma/salaries/g-0002/conges";
    let salarie = routeur_avec(vec![Habilitation::Salarie {
        cabinet: C,
        dossier: "gamma".to_owned(),
        salarie: "g-0002".to_owned(),
    }]);
    let (s, page) = get(&salarie, base).await;
    assert_eq!(s, StatusCode::OK);
    assert!(!page.contains("valider-gestionnaire"));
    let (s, _, _) = poster(
        &salarie,
        &format!("{base}/demandes"),
        &[
            ("type_conge", "conges_payes"),
            ("du", "2027-03-01"),
            ("au", "2027-03-02"),
        ],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (_, page) = get(&salarie, base).await;
    assert!(texte(&page).contains("Saisie de la demande (salarié"));
    for decision in ["valider-gestionnaire", "valider-employeur"] {
        let (s, _, _) = poster(
            &salarie,
            &format!("{base}/demandes/3/{decision}"),
            &[],
            true,
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{decision}");
    }
    assert_eq!(
        get(&salarie, "/dossiers/gamma/salaries/g-0009/conges")
            .await
            .0,
        StatusCode::NOT_FOUND,
        "un autre salarié"
    );
    assert_eq!(
        get(&salarie, "/dossiers/gamma/conges").await.0,
        StatusCode::FORBIDDEN
    );
    let (s, _, _) = poster(&salarie, &format!("{base}/demandes/3/annuler"), &[], true).await;
    assert_eq!(s, StatusCode::SEE_OTHER, "le salarié annule sa demande");
    let (_, page) = get(&salarie, base).await;
    assert!(texte(&page).contains("annulée par le salarié"));

    let gestion = routeur_avec(vec![gestionnaire()]);
    let (s, _, _) = poster(
        &gestion,
        &format!("{base}/demandes/2/valider-employeur"),
        &[],
        true,
    )
    .await;
    assert_eq!(
        s,
        StatusCode::FORBIDDEN,
        "le gestionnaire ne décide pas pour l'employeur"
    );

    let emp = routeur_avec(vec![employeur("gamma")]);
    assert_eq!(get(&emp, "/dossiers/gamma/conges").await.0, StatusCode::OK);
    let (s, _, _) = poster(
        &emp,
        &format!("{base}/demandes"),
        &[
            ("type_conge", "conges_payes"),
            ("du", "2027-03-01"),
            ("au", "2027-03-02"),
        ],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "l'employeur ne saisit pas");
    assert_eq!(
        get(&emp, "/dossiers/alpha/salaries/a-0012/conges").await.0,
        StatusCode::NOT_FOUND,
        "un autre dossier"
    );
    let emp_alpha = routeur_avec(vec![employeur("alpha")]);
    let (s, _, _) = poster(
        &emp_alpha,
        "/dossiers/alpha/salaries/a-0044/conges/demandes/1/valider-employeur",
        &[],
        true,
    )
    .await;
    assert_eq!(
        s,
        StatusCode::SEE_OTHER,
        "l'employeur décide au premier niveau"
    );
    let (s, _, _) = poster(
        &emp_alpha,
        "/dossiers/alpha/salaries/a-0044/conges/demandes/1/valider-gestionnaire",
        &[],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "mais pas au second");
    let manager = routeur_avec(vec![Habilitation::Manager {
        cabinet: C,
        dossier: "alpha".to_owned(),
        equipe: vec!["a-0044".to_owned()],
    }]);
    let (s, _, _) = poster(
        &manager,
        "/dossiers/alpha/salaries/a-0044/conges/demandes/1/valider-employeur",
        &[],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER, "le manager de l'équipe décide");
    let (s, _, _) = poster(
        &manager,
        "/dossiers/alpha/salaries/a-0012/conges/demandes/1/refuser-employeur",
        &[("motif", "x")],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND, "hors de son équipe");
}

#[tokio::test]
async fn conges_csrf_exige() {
    let r = routeur_avec(vec![gestionnaire()]);
    let uri = "/dossiers/gamma/salaries/g-0002/conges/demandes";
    let champs = [
        ("type_conge", "conges_payes"),
        ("du", "2027-03-01"),
        ("au", "2027-03-02"),
    ];
    assert_eq!(
        poster(&r, uri, &champs, false).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        poster(&r, uri, &champs, true).await.0,
        StatusCode::SEE_OTHER
    );
}

#[tokio::test]
async fn tenant_conges_autre_cabinet_introuvable() {
    let autre = routeur_avec(vec![Habilitation::Gestionnaire {
        cabinet: AUTRE_CABINET,
    }]);
    for uri in [
        "/dossiers/gamma/conges",
        "/dossiers/gamma/salaries/g-0002/conges",
    ] {
        assert_eq!(get(&autre, uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
    for (uri, champs) in [
        (
            "/dossiers/gamma/salaries/g-0002/conges/demandes",
            vec![
                ("type_conge", "conges_payes"),
                ("du", "2027-03-01"),
                ("au", "2027-03-02"),
            ],
        ),
        (
            "/dossiers/alpha/salaries/a-0012/conges/demandes/1/valider-gestionnaire",
            vec![],
        ),
        (
            "/dossiers/alpha/salaries/a-0044/conges/demandes/1/annuler",
            vec![],
        ),
    ] {
        assert_eq!(
            poster(&autre, uri, &champs, true).await.0,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    // Rien n'a changé chez le cabinet de démonstration.
    let demo_ = routeur_avec(vec![gestionnaire()]);
    assert_eq!(
        get(&demo_, "/dossiers/omega/conges").await.0,
        StatusCode::NOT_FOUND
    );
}

/// Contrôle positif : chaque cabinet lit et modifie ses propres congés par les mêmes routes.
#[tokio::test]
async fn tenant_conges_controle_positif() {
    let autre = routeur_avec(vec![Habilitation::Gestionnaire {
        cabinet: AUTRE_CABINET,
    }]);
    assert_eq!(
        get(&autre, "/dossiers/omega/conges").await.0,
        StatusCode::OK
    );
    let (s, _, _) = poster(
        &autre,
        "/dossiers/omega/salaries/d-0004/conges/demandes",
        &[
            ("type_conge", "conges_payes"),
            ("du", "2027-03-01"),
            ("au", "2027-03-02"),
        ],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let demo_ = routeur_avec(vec![gestionnaire()]);
    let (s, _, _) = poster(
        &demo_,
        "/dossiers/alpha/salaries/a-0012/conges/demandes/1/valider-gestionnaire",
        &[],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
}

/// Échec fermé : un congé validé dans la période de paie que le bulletin ne sait pas reprendre
/// (ici un congé sans solde : absence non rémunérée refusée par le moteur) refuse le calcul du
/// salarié (bulletin, contrôle, DSN), jamais un bulletin qui l'ignore. Les congés payés du cas
/// couvert sont repris : voir `cloture::conges_valide_produit_le_bulletin`.
#[tokio::test]
async fn conges_valide_dans_la_periode_bloque_bulletin_et_dsn() {
    let r = routeur_avec(vec![gestionnaire(), employeur("gamma")]);
    calculer_gamma(&r).await;
    assert_eq!(
        get(&r, "/dossiers/gamma/salaries/g-0002/bulletin").await.0,
        StatusCode::OK,
        "contrôle positif : bulletin calculé avant le congé"
    );
    let base = "/dossiers/gamma/salaries/g-0002/conges";
    let (s, _, _) = poster(
        &r,
        &format!("{base}/demandes"),
        &[
            ("type_conge", "conge_sans_solde"),
            ("du", "2026-10-26"),
            ("au", "2026-10-27"),
        ],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    for d in ["valider-employeur", "valider-gestionnaire"] {
        assert_eq!(
            poster(&r, &format!("{base}/demandes/3/{d}"), &[], true)
                .await
                .0,
            StatusCode::SEE_OTHER
        );
    }
    let (s, page) = get(&r, "/dossiers/gamma/salaries/g-0002/bulletin").await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(texte(&page).contains("calcul refusé à l'étape « congés »"));
    let (_, page) = get(&r, "/dossiers/gamma/dsn").await;
    assert!(texte(&page).contains(
        "Pas de DSN : des bulletins de cet établissement ne sont pas calculés PARTIEL Camille"
    ));
    assert_eq!(
        get_octets(&r, "/dossiers/gamma/dsn/siege/fichier").await.0,
        StatusCode::CONFLICT
    );
    let (_, page) = get(&r, "/dossiers/gamma/controle").await;
    assert!(texte(&page).contains("congé validé (congé sans solde) du 26/10/2026 au 27/10/2026"));
}

/// Écriture concurrente : une version lue périmée est refusée et ne change rien.
#[tokio::test]
async fn conges_ecriture_concurrente_refusee() {
    let depot = DepotMemoire::avec(vec![cabinet()]);
    let t = Tenant::nouveau(C, UtilisateurId::nouveau(UTILISATEUR_DEMO).unwrap());
    let p = depot
        .parametrage_conges(&t, "gamma")
        .await
        .unwrap()
        .unwrap();
    let lu = depot
        .compte_conges(&t, "gamma", "g-0002")
        .await
        .unwrap()
        .unwrap();
    let acte = Acte {
        date: Date::from_calendar_date(2026, Month::December, 20).unwrap(),
        utilisateur: "u".to_owned(),
        role: Role::Gestionnaire,
    };
    let periode = PeriodeConge {
        debut: Date::from_calendar_date(2027, Month::March, 1).unwrap(),
        fin: Date::from_calendar_date(2027, Month::March, 2).unwrap(),
        demi_debut: false,
        demi_fin: false,
    };
    let a = conges::soumettre(&lu, &p, TypeConge::CongesPayes, periode, &acte).unwrap();
    let b = conges::decider(&lu, &p, 1, &Decision::Annuler, &acte);
    assert!(b.is_err(), "congé commencé");
    depot
        .enregistrer_compte_conges(&t, "gamma", "g-0002", a.clone())
        .await
        .unwrap();
    match depot
        .enregistrer_compte_conges(&t, "gamma", "g-0002", a)
        .await
    {
        Err(ErreurDepot::Concurrence { .. }) => {}
        autre => panic!("concurrence attendue : {autre:?}"),
    }
    let apres = depot
        .compte_conges(&t, "gamma", "g-0002")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(apres.version, lu.version + 1);
    assert_eq!(apres.demandes.len(), 3);
}

/// Le dépôt lui-même cloisonne : chaque nouvelle méthode, appelée avec le contexte d'un autre
/// cabinet, répond « introuvable » pour un dossier qui n'est pas le sien.
#[tokio::test]
async fn tenant_depot_dsn_et_conges() {
    let depot = DepotMemoire::avec(vec![cabinet(), autre_cabinet()]);
    let u = || UtilisateurId::nouveau(UTILISATEUR_DEMO).unwrap();
    let autre = Tenant::nouveau(AUTRE_CABINET, u());
    let introuvable = |r: Result<bool, ErreurDepot>, quoi: &str| match r {
        Err(ErreurDepot::Introuvable { .. }) => {}
        autre => panic!("{quoi} : introuvable attendu, obtenu {autre:?}"),
    };
    introuvable(
        depot
            .parametres_dsn(&autre, "alpha")
            .await
            .map(|x| x.is_some()),
        "paramètres DSN",
    );
    introuvable(
        depot
            .parametrage_conges(&autre, "alpha")
            .await
            .map(|x| x.is_some()),
        "paramétrage des congés",
    );
    introuvable(
        depot
            .compte_conges(&autre, "alpha", "a-0012")
            .await
            .map(|x| x.is_some()),
        "compte de congés",
    );
    let demo_ = Tenant::nouveau(C, u());
    let compte = depot
        .compte_conges(&demo_, "alpha", "a-0012")
        .await
        .unwrap()
        .unwrap();
    introuvable(
        depot
            .enregistrer_compte_conges(&autre, "alpha", "a-0012", compte.clone())
            .await
            .map(|()| true),
        "écriture d'un compte",
    );
    // Contrôle positif : mêmes appels, bon cabinet.
    assert!(
        depot
            .parametres_dsn(&demo_, "alpha")
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        depot
            .parametrage_conges(&demo_, "alpha")
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        depot
            .parametres_dsn(&autre, "omega")
            .await
            .unwrap()
            .is_some()
    );
    depot
        .enregistrer_compte_conges(&demo_, "alpha", "a-0012", compte)
        .await
        .unwrap();
}
