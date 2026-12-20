//! Saisie de bout en bout sur le dépôt en mémoire : dossier, établissement, salarié et contrat,
//! confirmation, calcul, bulletin. Validation côté serveur, CSRF, échappement, lecture seule de
//! la démonstration, isolation des cabinets en écriture.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use paie_types::CabinetId;
use tower::ServiceExt;

use super::{CSRF, HOTE, auth_locale, garde_locale, get, verifier_accessibilite};
use crate::serveur::depot::Cabinet;
use crate::serveur::memoire::{DepotMemoire, DonneesCabinet};
use crate::serveur::{demo, routeur};

/// Cabinet vide (`id`), plus le cabinet de démonstration.
pub(super) fn routeur_saisie(session: CabinetId, cabinets: &[CabinetId]) -> Router {
    let mut donnees = vec![super::cabinet()];
    for c in cabinets {
        donnees.push(DonneesCabinet {
            cabinet: Cabinet {
                id: *c,
                nom: format!("Cabinet {} (fictif)", c.octets()[0]),
            },
            dossiers: Vec::new(),
            dsn: std::collections::BTreeMap::new(),
            conges: std::collections::BTreeMap::new(),
            comptes: std::collections::BTreeMap::new(),
            clotures: std::collections::BTreeMap::new(),
            identites: std::collections::BTreeMap::new(),
            declaratifs: std::collections::BTreeMap::new(),
        });
    }
    routeur(
        super::etat(DepotMemoire::avec(donnees)),
        auth_locale(session),
        garde_locale(),
    )
}

pub(super) const A: CabinetId = CabinetId::depuis_octets([0x0a; 16]);
pub(super) const B: CabinetId = CabinetId::depuis_octets([0x0b; 16]);

fn encoder(champs: &[(&str, &str)]) -> String {
    let mut s = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in champs {
        s.append_pair(k, v);
    }
    s.finish()
}

/// `POST` d'un formulaire comme le navigateur (origine, jeton CSRF dans le champ `_csrf`).
pub(super) async fn poster(
    r: &Router,
    uri: &str,
    champs: &[(&str, &str)],
    jeton: Option<&str>,
) -> (StatusCode, Option<String>, String) {
    let mut tous: Vec<(&str, &str)> = champs.to_vec();
    if let Some(j) = jeton {
        tous.push(("_csrf", j));
    }
    let requete = Request::builder()
        .method("POST")
        .uri(uri)
        .header("host", HOTE)
        .header("origin", format!("http://{HOTE}"))
        .header("sec-fetch-site", "same-origin")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(encoder(&tous)))
        .unwrap();
    let reponse = r.clone().oneshot(requete).await.unwrap();
    let statut = reponse.status();
    let lieu = reponse
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    let corps = to_bytes(reponse.into_body(), usize::MAX).await.unwrap();
    (statut, lieu, String::from_utf8_lossy(&corps).into_owned())
}

pub(super) async fn envoyer(
    r: &Router,
    uri: &str,
    champs: &[(&str, &str)],
) -> (StatusCode, Option<String>, String) {
    poster(r, uri, champs, Some(CSRF)).await
}

use crate::serveur::saisie::tests::{DOSSIER_OK, ETAB_OK, FICHE_OK, PSC_OK};

pub(super) fn identite() -> Vec<(&'static str, String)> {
    // Identité fictive ; NIR de format valide, département 99 (né à l'étranger), pays 999.
    vec![
        ("nom", "Fictif".to_owned()),
        ("prenoms", "Camille".to_owned()),
        ("nir", "180019999999940".to_owned()),
    ]
}

/// Code du premier établissement saisissable du dossier, lu dans le formulaire de salarié
/// (le code est le SIRET en mémoire, l'UUID sur PostgreSQL).
pub(super) async fn etablissement_de(r: &Router, d: &str) -> String {
    let (_, page) = get(r, &format!("/dossiers/{d}/salaries/nouveau")).await;
    let debut = page.find("<select id=\"etablissement\"").unwrap();
    let reste = &page[debut..];
    let marque = "<option value=\"";
    let mut it = reste.match_indices(marque).map(|(i, _)| i + marque.len());
    it.next();
    let i = it.next().unwrap();
    let fin = reste[i..].find('"').unwrap();
    reste[i..i + fin].to_owned()
}

/// Fiche `FICHE_OK` affectée à `etab`, avec des champs remplacés.
pub(super) fn fiche(etab: &str, remplacer: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    FICHE_OK
        .iter()
        .map(|(k, v)| {
            let v = remplacer
                .iter()
                .find(|(x, _)| x == k)
                .map_or(*v, |(_, n)| *n);
            (
                *k,
                if *k == "etablissement" {
                    etab.to_owned()
                } else {
                    v.to_owned()
                },
            )
        })
        .collect()
}

pub(super) fn paires<'a>(v: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
    v.iter().map(|(k, x)| (*k, x.as_str())).collect()
}

/// Crée dossier, établissement et salarié ; renvoie (code du dossier, code du salarié).
pub(super) async fn saisir_tout(r: &Router) -> (String, String) {
    let (s, lieu, corps) = envoyer(r, "/dossiers", DOSSIER_OK).await;
    assert_eq!(s, StatusCode::SEE_OTHER, "{corps}");
    let dossier = lieu.unwrap();
    let (s, _, corps) = envoyer(r, &format!("{dossier}/etablissements"), ETAB_OK).await;
    assert_eq!(s, StatusCode::SEE_OTHER, "{corps}");
    let (s, _, corps) = envoyer(r, &format!("{dossier}/protection-sociale"), PSC_OK).await;
    assert_eq!(s, StatusCode::SEE_OTHER, "{corps}");
    let code_d = dossier.trim_start_matches("/dossiers/").to_owned();
    let etab = etablissement_de(r, &code_d).await;
    let mut champs = identite();
    champs.extend(fiche(&etab, &[]));
    let champs: Vec<(&str, &str)> = champs.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let (s, lieu, corps) = envoyer(r, &format!("{dossier}/salaries"), &champs).await;
    assert_eq!(s, StatusCode::SEE_OTHER, "{corps}");
    let salarie = lieu.unwrap();
    let code_s = salarie.rsplit('/').next().unwrap().to_owned();
    (code_d, code_s)
}

/// De la saisie au bulletin. Les entrées assemblées depuis les formulaires sont exactement celles
/// du bulletin de référence 02 (ETAM 35 h au SMIC de décembre 2026, calculé à la main), dont le
/// harnais du moteur rejoue les montants : la saisie ne perd ni n'invente aucune donnée.
#[tokio::test]
async fn saisie_de_bout_en_bout_jusqu_au_bulletin() {
    let r = routeur_saisie(A, &[A]);
    let (d, s) = saisir_tout(&r).await;
    // Fiche du salarié.
    let (st, fiche) = get(&r, &format!("/dossiers/{d}/salaries/{s}")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(fiche.contains("FICTIF Camille") && fiche.contains("Position 1.1, coefficient 230"));
    let (_, vars) = get(&r, &format!("/dossiers/{d}/variables")).await;
    assert!(vars.contains("0 salarié confirmé sur 1"), "{vars}");
    // Calcul refusé tant que la saisie n'est pas confirmée.
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/calcul"), &[]).await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/variables/{s}/confirmer"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let (st, lieu, _) = envoyer(&r, &format!("/dossiers/{d}/calcul"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    assert_eq!(lieu.unwrap(), format!("/dossiers/{d}/controle"));
    let (st, bulletin) = get(&r, &format!("/dossiers/{d}/salaries/{s}/bulletin")).await;
    assert_eq!(st, StatusCode::OK, "{bulletin}");
    assert!(bulletin.contains("Net à payer au salarié"));
    assert!(bulletin.contains("NON ÉMISSIBLE"), "référentiel non validé");
    assert!(
        bulletin.contains("Démonstration : données fictives"),
        "dépôt en mémoire : bandeau de démonstration"
    );
    let (st, _) = get(&r, &format!("/dossiers/{d}/salaries/{s}/bulletin.pdf")).await;
    assert_eq!(st, StatusCode::OK);
    // Les entrées assemblées depuis les formulaires ont l'empreinte de celles du cas 02.
    let (attendues, _) = demo::lire_cas("02-etam-35h-au-smic").unwrap();
    let empreinte = paie_moteur::empreinte_entrees(&attendues).unwrap();
    let (_, controle) = get(&r, &format!("/dossiers/{d}/controle?salarie={s}")).await;
    assert!(
        controle.contains(&empreinte.to_string()),
        "l'empreinte des entrées saisies est celle du cas 02"
    );
}

#[tokio::test]
async fn saisie_refusee_sans_valeur_par_defaut() {
    let r = routeur_saisie(A, &[A]);
    let sans_siren: Vec<(&str, &str)> = DOSSIER_OK
        .iter()
        .copied()
        .filter(|(k, _)| *k != "siren" && *k != "categorie_effectif")
        .collect();
    let (s, _, corps) = envoyer(&r, "/dossiers", &sans_siren).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(corps.contains("La saisie est refusée : 2 points à corriger."));
    assert!(corps.contains("id=\"siren-erreur\""));
    assert!(corps.contains("id=\"categorie_effectif-erreur\""));
    // Les valeurs saisies sont gardées.
    assert!(corps.contains("Société Saisie Exemple SAS (fictive)"));
    verifier_accessibilite("formulaire refusé", &corps);
    let (_, liste) = get(&r, "/").await;
    assert!(!liste.contains("Société Saisie Exemple"), "rien n'est créé");
    // Champ inconnu ou en double : requête refusée.
    let mut inconnu = DOSSIER_OK.to_vec();
    inconnu.push(("taux_at_mp", "0.9"));
    assert_eq!(
        envoyer(&r, "/dossiers", &inconnu).await.0,
        StatusCode::BAD_REQUEST
    );
    let mut double = DOSSIER_OK.to_vec();
    double.push(("siren", "999999964"));
    assert_eq!(
        envoyer(&r, "/dossiers", &double).await.0,
        StatusCode::BAD_REQUEST
    );
    // Contrôle positif : le même formulaire complet est accepté.
    assert_eq!(
        envoyer(&r, "/dossiers", DOSSIER_OK).await.0,
        StatusCode::SEE_OTHER
    );
    // SIREN déjà présent : refusé, formulaire réaffiché.
    let (s, _, corps) = envoyer(&r, "/dossiers", DOSSIER_OK).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(corps.contains("SIREN déjà enregistré"));
}

#[tokio::test]
async fn matricule_en_double_refuse() {
    let r = routeur_saisie(A, &[A]);
    let (d, _) = saisir_tout(&r).await;
    let etab = etablissement_de(&r, &d).await;
    let mut champs = identite();
    champs.extend(fiche(&etab, &[("matricule", "s-0001")]));
    let (st, _, corps) = envoyer(&r, &format!("/dossiers/{d}/salaries"), &paires(&champs)).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(corps.contains("matricule déjà présent"));
    let mut champs = identite();
    champs.extend(fiche(&etab, &[("matricule", "S-0002")]));
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/salaries"), &paires(&champs)).await;
    assert_eq!(st, StatusCode::SEE_OTHER, "contrôle positif");
}

#[tokio::test]
async fn saisie_exige_le_jeton_csrf() {
    let r = routeur_saisie(A, &[A]);
    let (s, _, _) = poster(&r, "/dossiers", DOSSIER_OK, None).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _, _) = poster(&r, "/dossiers", DOSSIER_OK, Some("jeton-faux")).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (_, liste) = get(&r, "/").await;
    assert!(!liste.contains("Société Saisie Exemple"));
    // Contrôle positif.
    let (s, _, _) = poster(&r, "/dossiers", DOSSIER_OK, Some(CSRF)).await;
    assert_eq!(s, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn saisie_echappee_a_l_affichage() {
    let r = routeur_saisie(A, &[A]);
    let mut champs = DOSSIER_OK.to_vec();
    champs.retain(|(k, _)| *k != "raison_sociale");
    champs.push(("raison_sociale", "<script>alert(1)</script> & Cie"));
    let (s, lieu, _) = envoyer(&r, "/dossiers", &champs).await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (_, page) = get(&r, &lieu.unwrap()).await;
    assert!(!page.contains("<script>alert(1)"));
    assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt; &amp; Cie"));
}

#[tokio::test]
async fn demonstration_en_lecture_seule() {
    let r = routeur_saisie(demo::CABINET_DEMO, &[]);
    for uri in [
        "/dossiers/alpha/modifier",
        "/dossiers/alpha/etablissements/nouveau",
        "/dossiers/alpha/salaries/nouveau",
        "/dossiers/alpha/salaries/a-0007/modifier",
    ] {
        assert_eq!(get(&r, uri).await.0, StatusCode::CONFLICT, "{uri}");
    }
    let (s, _, _) = envoyer(&r, "/dossiers/alpha/etablissements", ETAB_OK).await;
    assert_eq!(s, StatusCode::CONFLICT);
    // Contrôle positif : le formulaire de création est servi.
    let (s, page) = get(&r, "/dossiers/nouveau").await;
    assert_eq!(s, StatusCode::OK);
    verifier_accessibilite("/dossiers/nouveau", &page);
}

/// Formulaires servis et accessibles (structure), y compris en modification.
#[tokio::test]
async fn formulaires_accessibles() {
    let r = routeur_saisie(A, &[A]);
    let (d, s) = saisir_tout(&r).await;
    for uri in [
        format!("/dossiers/{d}/modifier"),
        format!("/dossiers/{d}/protection-sociale"),
        format!("/dossiers/{d}/etablissements/nouveau"),
        format!("/dossiers/{d}/etablissements/99999998000017/modifier"),
        format!("/dossiers/{d}/salaries/nouveau"),
        format!("/dossiers/{d}/salaries/{s}/modifier"),
    ] {
        let (st, page) = get(&r, &uri).await;
        assert_eq!(st, StatusCode::OK, "{uri}");
        verifier_accessibilite(&uri, &page);
        assert!(page.contains("name=\"_csrf\""), "{uri} : jeton CSRF");
    }
    // Pré-remplissage : le taux AT/MP est rendu en pourcentage.
    let (_, page) = get(
        &r,
        &format!("/dossiers/{d}/etablissements/99999998000017/modifier"),
    )
    .await;
    assert!(page.contains("value=\"0.9\""));
}

/// Une modification rouvre la saisie : le calcul est annulé et la confirmation retirée.
#[tokio::test]
async fn modification_rouvre_la_saisie() {
    let r = routeur_saisie(A, &[A]);
    let (d, s) = saisir_tout(&r).await;
    envoyer(&r, &format!("/dossiers/{d}/variables/{s}/confirmer"), &[]).await;
    envoyer(&r, &format!("/dossiers/{d}/calcul"), &[]).await;
    assert_eq!(
        get(&r, &format!("/dossiers/{d}/salaries/{s}/bulletin"))
            .await
            .0,
        StatusCode::OK
    );
    let mut fiche = FICHE_OK.to_vec();
    fiche.retain(|(k, _)| *k != "salaire_base");
    fiche.push(("salaire_base", "2500,00"));
    let (st, _, corps) = envoyer(&r, &format!("/dossiers/{d}/salaries/{s}/modifier"), &fiche).await;
    assert_eq!(st, StatusCode::SEE_OTHER, "{corps}");
    let (_, page) = get(&r, &format!("/dossiers/{d}/salaries/{s}")).await;
    assert!(
        page.contains(&crate::serveur::format::euros(
            paie_types::Montant::depuis_centimes(250_000)
        )),
        "salaire modifié affiché"
    );
    assert_eq!(
        get(&r, &format!("/dossiers/{d}/salaries/{s}/bulletin"))
            .await
            .0,
        StatusCode::CONFLICT,
        "plus de bulletin : la saisie est rouverte"
    );
    let (_, vars) = get(&r, &format!("/dossiers/{d}/variables")).await;
    assert!(vars.contains("0 salarié confirmé sur 1"));
    // L'identité ne se modifie pas par ce formulaire : un champ d'identité est refusé.
    let mut avec_nom = FICHE_OK.to_vec();
    avec_nom.push(("nom", "Autre"));
    assert_eq!(
        envoyer(
            &r,
            &format!("/dossiers/{d}/salaries/{s}/modifier"),
            &avec_nom
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    // Un SIREN envoyé dans la modification est ignoré : celui du dossier fait foi.
    let mut autre_siren = DOSSIER_OK.to_vec();
    autre_siren.retain(|(k, _)| *k != "siren");
    autre_siren.push(("siren", "999999964"));
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/modifier"), &autre_siren).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let (_, page) = get(&r, &format!("/dossiers/{d}")).await;
    assert!(page.contains("999 999 980") || page.contains("999999980"));
}

/// Isolation en écriture : le cabinet B ne crée rien dans un dossier de A et ne le modifie pas ;
/// il ne voit pas le dossier créé par A. Contrôle positif : A le peut, par les mêmes routes.
#[tokio::test]
async fn tenant_saisie_d_un_autre_cabinet_refusee() {
    let depot = DepotMemoire::avec(vec![
        DonneesCabinet {
            cabinet: Cabinet {
                id: A,
                nom: "Cabinet A (fictif)".to_owned(),
            },
            dossiers: Vec::new(),
            dsn: std::collections::BTreeMap::new(),
            conges: std::collections::BTreeMap::new(),
            comptes: std::collections::BTreeMap::new(),
            clotures: std::collections::BTreeMap::new(),
            identites: std::collections::BTreeMap::new(),
            declaratifs: std::collections::BTreeMap::new(),
        },
        DonneesCabinet {
            cabinet: Cabinet {
                id: B,
                nom: "Cabinet B (fictif)".to_owned(),
            },
            dossiers: Vec::new(),
            dsn: std::collections::BTreeMap::new(),
            conges: std::collections::BTreeMap::new(),
            comptes: std::collections::BTreeMap::new(),
            clotures: std::collections::BTreeMap::new(),
            identites: std::collections::BTreeMap::new(),
            declaratifs: std::collections::BTreeMap::new(),
        },
    ]);
    let etat = std::sync::Arc::new(depot);
    let r_a = routeur_partage(&etat, A);
    let r_b = routeur_partage(&etat, B);
    let (d, s) = saisir_tout(&r_a).await;
    // B ne voit ni ne modifie rien de A.
    let (_, liste_b) = get(&r_b, "/").await;
    assert!(!liste_b.contains("Société Saisie Exemple"));
    for uri in [
        format!("/dossiers/{d}"),
        format!("/dossiers/{d}/modifier"),
        format!("/dossiers/{d}/salaries/nouveau"),
        format!("/dossiers/{d}/salaries/{s}/modifier"),
    ] {
        assert_eq!(get(&r_b, &uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
    let mut fiche = FICHE_OK.to_vec();
    fiche.retain(|(k, _)| *k != "salaire_base");
    fiche.push(("salaire_base", "9999,00"));
    for (uri, champs) in [
        (format!("/dossiers/{d}/modifier"), DOSSIER_OK.to_vec()),
        (format!("/dossiers/{d}/etablissements"), ETAB_OK.to_vec()),
        (
            format!("/dossiers/{d}/salaries/{s}/modifier"),
            fiche.clone(),
        ),
    ] {
        assert_eq!(
            envoyer(&r_b, &uri, &champs).await.0,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    let (_, page_a) = get(&r_a, &format!("/dossiers/{d}/salaries/{s}")).await;
    assert!(!page_a.contains(&neuf_mille()), "B n'a rien écrit");
    // Contrats de protection sociale (route d'écriture ajoutée ensuite) : B ne les lit ni ne les
    // écrit ; A les relit intacts, puis les modifie par la même route (contrôle positif).
    let psc = format!("/dossiers/{d}/protection-sociale");
    assert_eq!(get(&r_b, &psc).await.0, StatusCode::NOT_FOUND);
    let pirate: Vec<(&str, &str)> = PSC_OK
        .iter()
        .map(|(k, v)| {
            if *k == "reference" {
                (*k, "Contrats PIRATES")
            } else {
                (*k, *v)
            }
        })
        .collect();
    assert_eq!(envoyer(&r_b, &psc, &pirate).await.0, StatusCode::NOT_FOUND);
    let (st, form_a) = get(&r_a, &psc).await;
    assert_eq!(st, StatusCode::OK);
    assert!(!form_a.contains("PIRATES") && form_a.contains("aucun organisme réel"));
    let bis: Vec<(&str, &str)> = PSC_OK
        .iter()
        .map(|(k, v)| {
            if *k == "reference" {
                (*k, "Contrats A bis (fictifs)")
            } else {
                (*k, *v)
            }
        })
        .collect();
    assert_eq!(envoyer(&r_a, &psc, &bis).await.0, StatusCode::SEE_OTHER);
    assert!(get(&r_a, &psc).await.1.contains("Contrats A bis (fictifs)"));
    // Contrôle positif : A modifie son salarié par la même route.
    let (st, _, _) = envoyer(
        &r_a,
        &format!("/dossiers/{d}/salaries/{s}/modifier"),
        &fiche,
    )
    .await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let (_, page_a) = get(&r_a, &format!("/dossiers/{d}/salaries/{s}")).await;
    assert!(page_a.contains(&neuf_mille()));
    // Et B crée son propre dossier, de même SIREN, sans voir celui de A.
    assert_eq!(
        envoyer(&r_b, "/dossiers", DOSSIER_OK).await.0,
        StatusCode::SEE_OTHER
    );
}

/// Deux routeurs (deux sessions) sur le même dépôt.
fn routeur_partage(depot: &std::sync::Arc<DepotMemoire>, session: CabinetId) -> Router {
    routeur(
        super::etat(std::sync::Arc::clone(depot)),
        auth_locale(session),
        garde_locale(),
    )
}

fn neuf_mille() -> String {
    crate::serveur::format::euros(paie_types::Montant::depuis_centimes(999_900))
}

/// B3 : chaque type qui porte des données personnelles ou de paie a un `Debug` masqué. On formate
/// chacun seul et on cherche ses valeurs : nom, prénoms, NIR, salaire, emploi, dates de congé.
#[tokio::test]
async fn debug_masque_sur_chaque_type_personnel() {
    use crate::serveur::documents::{CompteStocke, Fiche};
    use crate::serveur::saisie::{Champs, tests as fx, valider_fiche, valider_identite};

    let mut champs = Champs::default();
    for (k, v) in identite() {
        champs.poser(k, v);
    }
    for (k, v) in FICHE_OK {
        champs.poser(k, *v);
    }
    let d = fx::dossier_saisi();
    let instant = paie_referentiel::instant_exact("2026-12-19T15:00:00Z").unwrap();
    let fiche = valider_fiche(&champs, &d, instant).unwrap();
    let identite = valider_identite(&champs).unwrap();
    let salarie = crate::serveur::depot::Salarie {
        code: "s-1".to_owned(),
        nom: identite.nom_affiche(),
        matricule: fiche.matricule.clone(),
        emploi: fiche.emploi.clone(),
        classification: Some(fiche.classification()),
        etablissement: fiche.etablissement.clone(),
        entrees: fiche.entrees(&d).unwrap(),
        connu_a: instant,
        conge: None,
        variables_confirmees: false,
        cas_reference: None,
        saisie: Some(fiche.clone()),
    };
    let stockee = Fiche::depuis(&fiche, false);
    let cabinet = super::cabinet();
    let compte = cabinet
        .comptes
        .values()
        .find(|c| !c.demandes.is_empty())
        .unwrap()
        .clone();
    let demande = compte.demandes[0].clone();
    let trace = demande.historique[0].clone();
    let debut = paie_moteur::nombre::ecrire_date(demande.demande.periode.debut);
    let rendus = [
        ("Champs", format!("{champs:?}")),
        ("IdentiteSaisie", format!("{identite:?}")),
        ("SaisieSalarie", format!("{fiche:?}")),
        ("Salarie", format!("{salarie:?}")),
        ("Fiche", format!("{stockee:?}")),
        ("CompteConges", format!("{compte:?}")),
        ("DemandeConge", format!("{demande:?}")),
        ("Trace", format!("{trace:?}")),
        (
            "CompteStocke",
            format!("{:?}", CompteStocke::depuis(&compte)),
        ),
    ];
    let secrets = [
        "Fictif",
        "FICTIF",
        "Camille",
        "180019999999940",
        "1897",
        "Technicien",
        "151",
        debut.as_str(),
        &trace.utilisateur,
    ];
    for (type_, texte) in &rendus {
        for secret in &secrets {
            assert!(
                !texte.contains(secret),
                "{type_} laisse voir {secret:?} : {texte}"
            );
        }
    }
    // Contrôle positif : les champs du formulaire sont nommés, et le test trouverait une valeur.
    assert!(rendus[0].1.contains("nir"));
    assert!(format!("{:?}", fiche.contrat).contains("1897"));
}

/// Sans contrats de prévoyance et de frais de santé saisis, le calcul est refusé (échec fermé,
/// aucune valeur par défaut) ; une fois saisis, il aboutit (contrôle positif).
#[tokio::test]
async fn calcul_refuse_sans_contrats_psc() {
    let r = routeur_saisie(A, &[A]);
    let (s, lieu, _) = envoyer(&r, "/dossiers", DOSSIER_OK).await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let dossier = lieu.unwrap();
    let d = dossier.trim_start_matches("/dossiers/").to_owned();
    envoyer(&r, &format!("{dossier}/etablissements"), ETAB_OK).await;
    let etab = etablissement_de(&r, &d).await;
    let mut champs = identite();
    champs.extend(fiche(&etab, &[]));
    let (_, lieu, _) = envoyer(&r, &format!("{dossier}/salaries"), &paires(&champs)).await;
    let sal = lieu.unwrap().rsplit('/').next().unwrap().to_owned();
    envoyer(&r, &format!("{dossier}/variables/{sal}/confirmer"), &[]).await;
    envoyer(&r, &format!("{dossier}/calcul"), &[]).await;
    let (st, page) = get(&r, &format!("{dossier}/salaries/{sal}/bulletin")).await;
    assert_eq!(st, StatusCode::CONFLICT, "{page}");
    assert!(page.contains("calcul refusé"), "{page}");
    // Contrôle positif : contrats saisis, fiche reconfirmée, recalcul.
    let (st, _, _) = envoyer(&r, &format!("{dossier}/protection-sociale"), PSC_OK).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let (_, vars) = get(&r, &format!("{dossier}/variables")).await;
    assert!(
        vars.contains("0 salarié confirmé sur 1"),
        "les contrats rouvrent la saisie"
    );
    envoyer(&r, &format!("{dossier}/variables/{sal}/confirmer"), &[]).await;
    envoyer(&r, &format!("{dossier}/calcul"), &[]).await;
    assert_eq!(
        get(&r, &format!("{dossier}/salaries/{sal}/bulletin"))
            .await
            .0,
        StatusCode::OK
    );
}

/// Rôles, route par route (P1) : l'employeur, le salarié et le manager du dossier reçoivent 403 sur
/// **chaque** route de saisie, en lecture du formulaire comme en écriture, et rien n'est écrit ;
/// le gestionnaire du cabinet y accède (contrôle positif : 200 ou 303).
#[tokio::test]
async fn roles_sur_chaque_route_de_saisie() {
    use crate::serveur::auth::autorisation::Habilitation;

    let depot = std::sync::Arc::new(DepotMemoire::avec(vec![DonneesCabinet {
        cabinet: Cabinet {
            id: A,
            nom: "Cabinet A (fictif)".to_owned(),
        },
        dossiers: Vec::new(),
        dsn: std::collections::BTreeMap::new(),
        conges: std::collections::BTreeMap::new(),
        comptes: std::collections::BTreeMap::new(),
        clotures: std::collections::BTreeMap::new(),
        identites: std::collections::BTreeMap::new(),
        declaratifs: std::collections::BTreeMap::new(),
    }]));
    let gestionnaire = routeur_partage(&depot, A);
    let (d, s) = saisir_tout(&gestionnaire).await;
    let e = etablissement_de(&gestionnaire, &d).await;
    let avec = |h: Habilitation| {
        routeur(
            super::etat(std::sync::Arc::clone(&depot)),
            super::auth_habilitations(vec![h]),
            garde_locale(),
        )
    };
    let roles = [
        (
            "employeur",
            avec(Habilitation::Employeur {
                cabinet: A,
                dossier: d.clone(),
            }),
        ),
        (
            "salarié",
            avec(Habilitation::Salarie {
                cabinet: A,
                dossier: d.clone(),
                salarie: s.clone(),
            }),
        ),
        (
            "manager",
            avec(Habilitation::Manager {
                cabinet: A,
                dossier: d.clone(),
                equipe: vec![s.clone()],
            }),
        ),
    ];
    let formulaires = [
        "/dossiers/nouveau".to_owned(),
        format!("/dossiers/{d}/modifier"),
        format!("/dossiers/{d}/protection-sociale"),
        format!("/dossiers/{d}/etablissements/nouveau"),
        format!("/dossiers/{d}/etablissements/{e}/modifier"),
        format!("/dossiers/{d}/salaries/nouveau"),
        format!("/dossiers/{d}/salaries/{s}/modifier"),
        // Données déclaratives, congés et DPAE d'essai (ADR-0021).
        format!("/dossiers/{d}/declarations"),
        format!("/dossiers/{d}/etablissements/{e}/declarations"),
        format!("/dossiers/{d}/salaries/{s}/declarations"),
        format!("/dossiers/{d}/conges/parametrage"),
        format!("/dossiers/{d}/salaries/{s}/dpae"),
    ];
    let marque = "Refusée (fictive)";
    let mut dossier_refuse = DOSSIER_OK.to_vec();
    dossier_refuse.retain(|(k, _)| *k != "raison_sociale");
    dossier_refuse.push(("raison_sociale", marque));
    let fiche_e = fiche(&e, &[("emploi", marque)]);
    let mut salarie_neuf = identite();
    salarie_neuf.extend(fiche(&e, &[("matricule", "S-0009"), ("emploi", marque)]));
    let ecritures: Vec<(String, Vec<(&str, &str)>)> = vec![
        ("/dossiers".to_owned(), dossier_refuse.clone()),
        (format!("/dossiers/{d}/modifier"), dossier_refuse.clone()),
        (format!("/dossiers/{d}/protection-sociale"), PSC_OK.to_vec()),
        (format!("/dossiers/{d}/etablissements"), ETAB_OK.to_vec()),
        (
            format!("/dossiers/{d}/etablissements/{e}/modifier"),
            ETAB_OK.to_vec(),
        ),
        (format!("/dossiers/{d}/salaries"), paires(&salarie_neuf)),
        (
            format!("/dossiers/{d}/salaries/{s}/modifier"),
            paires(&fiche_e),
        ),
        (format!("/dossiers/{d}/variables/{s}/confirmer"), Vec::new()),
        (format!("/dossiers/{d}/calcul"), Vec::new()),
        // Routes de la clôture et des saisies du compte de congés (ADR-0020).
        (format!("/dossiers/{d}/cloture"), Vec::new()),
        (
            format!("/dossiers/{d}/salaries/{s}/conges/anciennete"),
            vec![("date_anciennete", "2020-02-03")],
        ),
        (
            format!("/dossiers/{d}/salaries/{s}/conges/reprise"),
            vec![
                ("exercice", "2025"),
                ("droit", "25"),
                ("supplementaires", "0"),
                ("pris", "0"),
                ("mois_acquis", "12"),
                ("jusqu_a", "2026-05"),
                ("remuneration", "30000"),
                ("arrets_non_professionnels", "0"),
                ("motif", "reprise"),
            ],
        ),
    ];
    use super::declaratif::{CONGES_OK, DECLARANT_OK, ETAB_DSN_OK, SALARIE_DSN_OK};
    let declarations: Vec<(String, Vec<(&str, &str)>)> = vec![
        (format!("/dossiers/{d}/declarations"), DECLARANT_OK.to_vec()),
        (
            format!("/dossiers/{d}/etablissements/{e}/declarations"),
            ETAB_DSN_OK.to_vec(),
        ),
        (
            format!("/dossiers/{d}/salaries/{s}/declarations"),
            SALARIE_DSN_OK.to_vec(),
        ),
        (
            format!("/dossiers/{d}/conges/parametrage"),
            CONGES_OK.to_vec(),
        ),
    ];
    let mut ecritures = ecritures;
    ecritures.extend(declarations.iter().cloned());
    for (nom, r) in &roles {
        assert_eq!(
            get(r, &format!("/dossiers/{d}/salaries/{s}/dpae/fichier"))
                .await
                .0,
            StatusCode::FORBIDDEN,
            "{nom} : fichier DPAE"
        );
        for uri in &formulaires {
            assert_eq!(
                get(r, uri).await.0,
                StatusCode::FORBIDDEN,
                "{nom} GET {uri}"
            );
        }
        for (uri, champs) in &ecritures {
            assert_eq!(
                envoyer(r, uri, champs).await.0,
                StatusCode::FORBIDDEN,
                "{nom} POST {uri}"
            );
        }
    }
    // Rien n'a été écrit par les refus.
    let (_, liste) = get(&gestionnaire, "/").await;
    assert!(!liste.contains(marque));
    let (_, page) = get(&gestionnaire, &format!("/dossiers/{d}/salaries/{s}")).await;
    assert!(!page.contains(marque));
    let (_, vars) = get(&gestionnaire, &format!("/dossiers/{d}/variables")).await;
    assert!(vars.contains("0 salarié confirmé sur 1"));
    let (_, page) = get(&gestionnaire, &format!("/dossiers/{d}")).await;
    assert_eq!(
        page.matches("À saisir").count(),
        4,
        "aucune donnée déclarative ni paramétrage écrits"
    );
    // Contrôle positif : le gestionnaire du cabinet, par les mêmes routes.
    for uri in &formulaires {
        assert_eq!(
            get(&gestionnaire, uri).await.0,
            StatusCode::OK,
            "gestionnaire GET {uri}"
        );
    }
    let mut autre_dossier = DOSSIER_OK.to_vec();
    autre_dossier.retain(|(k, _)| *k != "siren");
    autre_dossier.push(("siren", "999999964"));
    let mut etab_bis = ETAB_OK.to_vec();
    etab_bis.retain(|(k, _)| *k != "siret");
    etab_bis.push(("siret", "99999998000025"));
    let fiche_ok = fiche(&e, &[]);
    let positives: Vec<(String, Vec<(&str, &str)>)> = vec![
        ("/dossiers".to_owned(), autre_dossier),
        (format!("/dossiers/{d}/modifier"), DOSSIER_OK.to_vec()),
        (format!("/dossiers/{d}/protection-sociale"), PSC_OK.to_vec()),
        (format!("/dossiers/{d}/etablissements"), etab_bis),
        (
            format!("/dossiers/{d}/etablissements/{e}/modifier"),
            ETAB_OK.to_vec(),
        ),
        (format!("/dossiers/{d}/salaries"), paires(&salarie_neuf)),
        (
            format!("/dossiers/{d}/salaries/{s}/modifier"),
            paires(&fiche_ok),
        ),
        (format!("/dossiers/{d}/variables/{s}/confirmer"), Vec::new()),
    ];
    let mut positives = positives;
    positives.extend(declarations);
    for (uri, champs) in &positives {
        let (st, _, corps) = envoyer(&gestionnaire, uri, champs).await;
        assert_eq!(
            st,
            StatusCode::SEE_OTHER,
            "gestionnaire POST {uri} : {corps}"
        );
    }
}
