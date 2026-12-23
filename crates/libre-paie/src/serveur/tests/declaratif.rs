//! Données déclaratives, paramétrage des congés et DPAE d'essai saisis à l'écran (ADR-0022), sur
//! le dépôt en mémoire : parcours complet jusqu'à la DSN et à la DPAE d'essai, refus sans valeur
//! par défaut, CSRF, isolation des cabinets en écriture (au niveau des routes et du dépôt),
//! écriture à version attendue, essai forcé pour la DPAE.
//!
//! Toutes les données sont **fictives** : SIREN 999999980 et SIRET 99999998000017 (absents des
//! registres, voir `crates/libre-paie/demo/README.md`), NIR de forme valide d'une personne née à
//! l'étranger (département 99), domaine `.invalid` réservé.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use tower::ServiceExt;

use super::saisie::{
    A, B, envoyer, etablissement_de, fiche, identite, paires, poster, routeur_saisie,
};
use super::{HOTE, get, locale, valeurs_d_attribut, verifier_accessibilite};
use crate::serveur::saisie::tests::{DOSSIER_OK, ETAB_OK, PSC_OK};

/// NIR fictif : commune 999 de Paris, qui n'existe pas (les arrondissements vont de 101 à 120),
/// clé 97 − (1800175999001 mod 97) = 37. Le NIR des autres tests de saisie (département 99, neuf
/// chiffres 9 en fin) est refusé par la DSN (`S21.G00.30.001/CCH-16`, NIR de forme provisoire).
pub(crate) const NIR: &str = "180017599900137";

/// Déclarant fictif : l'entreprise émet elle-même.
pub(crate) const DECLARANT_OK: &[(&str, &str)] = &[
    ("emetteur_siren", "999999980"),
    ("emetteur_nic", "00017"),
    ("emetteur_raison_sociale", "SOCIETE SAISIE EXEMPLE"),
    ("emetteur_voie", "1 RUE DE L EXEMPLE"),
    ("emetteur_code_postal", "75008"),
    ("emetteur_localite", "PARIS"),
    ("contact_nom", "CONTACT FICTIF"),
    ("contact_mel", "contact@exemple.invalid"),
    ("contact_telephone", "0100000000"),
    ("contact_objet_dpae", "08"),
    ("siege_nic", "00017"),
    ("siege_voie", "1 RUE DE L EXEMPLE"),
    ("siege_code_postal", "75008"),
    ("siege_localite", "PARIS"),
    ("point_depot", "01"),
    ("type_envoi", "01"),
    ("numero_ordre", "1"),
    ("date_versement", "2026-12-31"),
];

/// Établissement déclaré : organismes fictifs (identifiants de la démonstration).
pub(crate) const ETAB_DSN_OK: &[(&str, &str)] = &[
    ("voie", "1 RUE DE L EXEMPLE"),
    ("code_postal", "75008"),
    ("localite", "PARIS"),
    ("urssaf_identifiant", "78861779300013"),
    ("urssaf_entite", ""),
    ("urssaf_mode_paiement", "02"),
    ("retraite_identifiant", "77568291700015"),
    ("retraite_entite", ""),
    ("retraite_mode_paiement", "02"),
];

/// Salarié déclaré : technicien ETAM en CDI, né à Paris (cohérent avec le NIR fictif [`NIR`]).
pub(crate) const SALARIE_DSN_OK: &[(&str, &str)] = &[
    ("date_naissance", "1980-01-15"),
    ("sexe", "01"),
    ("nom_usage", ""),
    ("lieu_naissance", "PARIS"),
    ("departement_naissance", "75"),
    ("pays_naissance", "FR"),
    ("libelle_pays_naissance", ""),
    ("codification_ue", "01"),
    ("voie", "3 RUE DE LA FIXTURE"),
    ("code_postal", "33000"),
    ("localite", "BORDEAUX"),
    ("numero_contrat", "C2026-0001"),
    ("statut_conventionnel", "05"),
    ("statut_categoriel", "04"),
    ("pcs_ese", "478a"),
    ("libelle_emploi", "TECHNICIEN SUPPORT"),
    ("nature_contrat", "01"),
    ("dispositif", "99"),
    ("quotite_reference", "151,67"),
    ("quotite", "151,67"),
    ("modalite_temps", "10"),
    ("complement_regime", "99"),
    ("regime_maladie", "200"),
    ("lieu_travail", "99999998000017"),
    ("regime_vieillesse", "200"),
    ("travailleur_etranger", "99"),
    ("statut_emploi", "99"),
    ("emplois_multiples", "01"),
    ("employeurs_multiples", "01"),
    ("regime_at", "200"),
    ("code_risque_at", "723ZAB"),
    ("code_regime_retraite", "RUAA"),
    ("anciennete_type", "07"),
    ("anciennete_unite", "02"),
    ("anciennete_valeur", "1"),
    ("identifiant_taux_pas", ""),
    ("heures_remunerees", "151,67"),
    ("heure_embauche", "09:00"),
    ("periode_essai_jours", "60"),
    ("sante_travail", "SPST0001"),
];

/// Paramétrage des congés : jours ouvrés du lundi au vendredi, période du 1er juin.
pub(crate) const CONGES_OK: &[(&str, &str)] = &[
    ("unite", "ouvres"),
    ("politique_solde", "signaler"),
    ("debut_periode", "01/06"),
    ("stipulation_fractionnement", "non"),
    ("jour_lundi", "oui"),
    ("jour_mardi", "oui"),
    ("jour_mercredi", "oui"),
    ("jour_jeudi", "oui"),
    ("jour_vendredi", "oui"),
    ("annees_calendrier", "2026, 2027"),
    ("feries_chomes", "2026-12-25\n2027-01-01"),
];

/// Embauche du lundi 21 décembre 2026 : la DPAE, déclarée par l'horloge des tests (dimanche 20
/// décembre à 11 h, heure de Paris), est dans le délai. Les heures du 1er au 18 décembre (14 jours
/// ouvrés de 7 heures) sont hors contrat.
pub(super) const EMBAUCHE: &[(&str, &str)] =
    &[("date_debut", "2026-12-21"), ("unites_hors_contrat", "98")];

/// Embauche du 21 décembre 2026 en CDD, au taux PAS transmis par la DGFiP (le CDD au barème est
/// refusé tant que l'identifiant du taux S21.G00.50.008 n'est pas tranché).
pub(super) const EMBAUCHE_CDD: &[(&str, &str)] = &[
    ("date_debut", "2026-12-21"),
    ("unites_hors_contrat", "98"),
    ("pas", "personnalise"),
    ("taux_pas", "7,5"),
];

/// Fin prévisionnelle du CDD fictif, au format de saisie, et sa forme `JJMMAAAA` dans les
/// fichiers (type date de la norme, cahier CT2027.1.3).
pub(crate) const CDD_FIN: &str = "2027-06-20";
pub(crate) const CDD_FIN_NORME: &str = "20062027";

/// Salarié déclaré en CDD de droit privé : le salarié de [`SALARIE_DSN_OK`], nature 02, fin
/// prévisionnelle [`CDD_FIN`], motif 02 (accroissement temporaire d'activité), identifiant du
/// taux PAS fictif, période d'essai de 14 jours.
pub(crate) fn salarie_cdd() -> Vec<(&'static str, &'static str)> {
    let mut v: Vec<(&'static str, &'static str)> = SALARIE_DSN_OK
        .iter()
        .map(|&(k, x)| match k {
            "nature_contrat" => (k, "02"),
            "identifiant_taux_pas" => (k, "100000002"),
            "periode_essai_jours" => (k, "14"),
            _ => (k, x),
        })
        .collect();
    v.push(("fin_previsionnelle", CDD_FIN));
    v.push(("motif_recours", "02"));
    v
}

/// Saisit les quatre formulaires, le salarié en CDD.
pub(super) async fn declarer_cdd(r: &Router, d: &str, e: &str, s: &str) {
    let cdd = salarie_cdd();
    for (uri, champs) in [
        (format!("/dossiers/{d}/declarations"), DECLARANT_OK),
        (
            format!("/dossiers/{d}/etablissements/{e}/declarations"),
            ETAB_DSN_OK,
        ),
        (format!("/dossiers/{d}/salaries/{s}/declarations"), &cdd[..]),
        (format!("/dossiers/{d}/conges/parametrage"), CONGES_OK),
    ] {
        let (st, _, corps) = envoyer(r, &uri, champs).await;
        assert_eq!(st, StatusCode::SEE_OTHER, "{uri} : {corps}");
    }
}

/// Vérifie, après le calcul, la DSN et la DPAE d'essai d'un salarié en CDD : même nature et même
/// date de fin prévisionnelle dans les deux fichiers, motif de recours dans la DSN.
pub(super) async fn verifier_cdd(r: &Router, d: &str, e: &str, s: &str) {
    let (st, dsn) = get(r, &format!("/dossiers/{d}/dsn")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(dsn.contains("Fichier d'essai produit"), "{dsn}");
    assert!(dsn.contains("0 anomalie bloquante"), "{dsn}");
    let (st, _, octets) = telecharger(r, &format!("/dossiers/{d}/dsn/{e}/fichier")).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(rubrique(&octets, "S21.G00.40.007").as_deref(), Some("02"));
    assert_eq!(
        rubrique(&octets, "S21.G00.40.010").as_deref(),
        Some(CDD_FIN_NORME)
    );
    assert_eq!(rubrique(&octets, "S21.G00.40.021").as_deref(), Some("02"));
    assert_eq!(
        rubrique(&octets, "S21.G00.50.008").as_deref(),
        Some("100000002")
    );
    let (st, page) = get(r, &format!("/dossiers/{d}/salaries/{s}/dpae")).await;
    assert_eq!(st, StatusCode::OK, "{page}");
    assert!(page.contains("Fichier d'essai produit et relu"), "{page}");
    let (st, _, dpae) = telecharger(r, &format!("/dossiers/{d}/salaries/{s}/dpae/fichier")).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(rubrique(&dpae, "S21.G00.40.007").as_deref(), Some("02"));
    assert_eq!(
        rubrique(&dpae, "S21.G00.40.010").as_deref(),
        Some(CDD_FIN_NORME),
        "même fin prévisionnelle que la DSN"
    );
}

/// Saisit dossier, établissement, contrats de prévoyance et un salarié dont la fiche remplace
/// `remplacer` ; renvoie (dossier, établissement, salarié).
pub(super) async fn saisir(
    r: &Router,
    remplacer: &[(&'static str, &str)],
) -> (String, String, String) {
    let (s, lieu, corps) = envoyer(r, "/dossiers", DOSSIER_OK).await;
    assert_eq!(s, StatusCode::SEE_OTHER, "{corps}");
    let dossier = lieu.unwrap();
    let (s, _, corps) = envoyer(r, &format!("{dossier}/etablissements"), ETAB_OK).await;
    assert_eq!(s, StatusCode::SEE_OTHER, "{corps}");
    let (s, _, corps) = envoyer(r, &format!("{dossier}/protection-sociale"), PSC_OK).await;
    assert_eq!(s, StatusCode::SEE_OTHER, "{corps}");
    let d = dossier.trim_start_matches("/dossiers/").to_owned();
    let e = etablissement_de(r, &d).await;
    let mut champs: Vec<(&'static str, String)> = identite()
        .into_iter()
        .map(|(k, v)| (k, if k == "nir" { NIR.to_owned() } else { v }))
        .collect();
    let mut f = fiche(&e, remplacer);
    for &(k, v) in remplacer {
        if !f.iter().any(|(x, _)| *x == k) {
            f.push((k, v.to_owned()));
        }
    }
    champs.extend(f);
    let (s, lieu, corps) = envoyer(r, &format!("{dossier}/salaries"), &paires(&champs)).await;
    assert_eq!(s, StatusCode::SEE_OTHER, "{corps}");
    let sal = lieu.unwrap().rsplit('/').next().unwrap().to_owned();
    (d, e, sal)
}

/// Saisit les quatre formulaires de ce lot pour le dossier `d`.
pub(super) async fn declarer(r: &Router, d: &str, e: &str, s: &str) {
    for (uri, champs) in [
        (format!("/dossiers/{d}/declarations"), DECLARANT_OK),
        (
            format!("/dossiers/{d}/etablissements/{e}/declarations"),
            ETAB_DSN_OK,
        ),
        (
            format!("/dossiers/{d}/salaries/{s}/declarations"),
            SALARIE_DSN_OK,
        ),
        (format!("/dossiers/{d}/conges/parametrage"), CONGES_OK),
    ] {
        let (st, _, corps) = envoyer(r, &uri, champs).await;
        assert_eq!(st, StatusCode::SEE_OTHER, "{uri} : {corps}");
    }
}

/// `GET` brut : statut, en-têtes, octets.
pub(super) async fn telecharger(
    r: &Router,
    uri: &str,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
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
    let octets = to_bytes(reponse.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec();
    (statut, entetes, octets)
}

pub(super) fn sha256(octets: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, octets)
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Rubrique d'un fichier DSN (`S10.G00.00.005,'01'`) : sa valeur.
pub(super) fn rubrique(octets: &[u8], id: &str) -> Option<String> {
    let texte = String::from_utf8_lossy(octets);
    texte.lines().find_map(|l| {
        l.strip_prefix(&format!("{id},'"))
            .and_then(|x| x.strip_suffix('\''))
            .map(str::to_owned)
    })
}

/// Vérifie la DPAE d'essai produite : écran, fichier (octets exacts, empreinte, essai, nom sans
/// donnée personnelle ni date d'embauche : SIRET et date de constitution, `no-store`), mode réel
/// inaccessible.
pub(super) async fn verifier_dpae(r: &Router, d: &str, s: &str) {
    let (st, page) = get(r, &format!("/dossiers/{d}/salaries/{s}/dpae")).await;
    assert_eq!(st, StatusCode::OK, "{page}");
    assert!(page.contains("Fichier d'essai produit et relu"), "{page}");
    assert!(page.contains("0 anomalie bloquante"));
    assert!(page.contains("Dans le délai légal"));
    assert!(page.contains("d'ici là, la DPAE se fait à la main auprès de l'Urssaf"));
    assert!(page.contains("fiche n° 3300"));
    assert!(page.contains(crate::serveur::vues::dpae::QUESTION_R1221_1));
    assert!(page.contains("20/12/2026 à 11:00"), "heure légale de Paris");
    verifier_accessibilite("écran DPAE", &page);
    let uri = format!("/dossiers/{d}/salaries/{s}/dpae/fichier");
    let (st, h, octets) = telecharger(r, &uri).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(h[header::CACHE_CONTROL], "no-store");
    let disposition = h[header::CONTENT_DISPOSITION].to_str().unwrap();
    assert_eq!(
        disposition,
        "attachment; filename=\"DPAE-ESSAI-99999998000017-20261220.dsn\""
    );
    assert!(
        page.contains(&sha256(&octets)),
        "empreinte affichée = octets reçus"
    );
    assert_eq!(rubrique(&octets, "S20.G00.05.001").as_deref(), Some("10"));
    assert_eq!(
        rubrique(&octets, "S10.G00.00.005").as_deref(),
        Some("01"),
        "essai"
    );
    assert_eq!(
        rubrique(&octets, "S21.G00.30.001").as_deref(),
        Some("1800175999001"),
        "NIR imposé par l'identité, sans la clé"
    );
    assert_eq!(
        rubrique(&octets, "S21.G00.40.001").as_deref(),
        Some("21122026")
    );
    // Aucun paramètre ne demande le réel : mêmes octets, toujours l'essai ; aucune écriture.
    for q in ["?mode=reel", "?essai=non&reel=1"] {
        let (st, _, autre) = telecharger(r, &format!("{uri}{q}")).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(autre, octets, "{q}");
    }
    let (st, _, _) = envoyer(r, &uri, &[("mode", "reel")]).await;
    assert_eq!(st, StatusCode::METHOD_NOT_ALLOWED);
}

/// Le parcours complet sur le dépôt en mémoire : dossier et salarié créés à l'écran, déclarations
/// et congés saisis, calcul, DSN d'essai sans anomalie bloquante, DPAE d'essai.
#[tokio::test]
async fn parcours_saisie_dsn_et_dpae_en_memoire() {
    let r = routeur_saisie(A, &[A]);
    let (d, e, s) = saisir(&r, EMBAUCHE).await;
    // Avant : l'écran du dossier dit ce qui reste à saisir ; la DSN et la DPAE le refusent.
    let (_, page) = get(&r, &format!("/dossiers/{d}")).await;
    assert_eq!(page.matches("À saisir").count(), 4, "{page}");
    let (_, dpae) = get(&r, &format!("/dossiers/{d}/salaries/{s}/dpae")).await;
    assert!(dpae.contains("Données à saisir avant la DPAE"));
    assert_eq!(
        telecharger(&r, &format!("/dossiers/{d}/salaries/{s}/dpae/fichier"))
            .await
            .0,
        StatusCode::CONFLICT
    );
    declarer(&r, &d, &e, &s).await;
    let (_, page) = get(&r, &format!("/dossiers/{d}")).await;
    assert_eq!(page.matches("À saisir").count(), 0, "{page}");
    assert_eq!(page.matches("pastille--ok").count(), 4);
    // Calcul puis DSN d'essai.
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/variables/{s}/confirmer"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/calcul"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let (_, b) = get(&r, &format!("/dossiers/{d}/salaries/{s}/bulletin")).await;
    assert!(b.contains("Net à payer au salarié"), "{b}");
    let (st, dsn) = get(&r, &format!("/dossiers/{d}/dsn")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(dsn.contains("Fichier d'essai produit"), "{dsn}");
    assert!(dsn.contains("0 anomalie bloquante"), "{dsn}");
    let (st, h, octets) = telecharger(&r, &format!("/dossiers/{d}/dsn/{e}/fichier")).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(h[header::CACHE_CONTROL], "no-store");
    assert_eq!(rubrique(&octets, "S10.G00.00.005").as_deref(), Some("01"));
    assert_eq!(
        rubrique(&octets, "S21.G00.06.001").as_deref(),
        Some("999999980")
    );
    assert_eq!(
        rubrique(&octets, "S21.G00.11.001").as_deref(),
        Some("00017")
    );
    assert_eq!(rubrique(&octets, "S21.G00.11.022").as_deref(), Some("1486"));
    assert_eq!(
        rubrique(&octets, "S10.G00.00.001").as_deref(),
        Some("LIBRE-PAIE")
    );
    assert_eq!(
        rubrique(&octets, "S21.G00.30.002").as_deref(),
        Some("Fictif")
    );
    assert_eq!(
        rubrique(&octets, "S21.G00.30.006").as_deref(),
        Some("15011980")
    );
    assert_eq!(
        rubrique(&octets, "S21.G00.40.012").as_deref(),
        Some("151.67")
    );
    // DPAE d'essai.
    verifier_dpae(&r, &d, &s).await;
    // Les formulaires sont servis pré-remplis, accessibles, avec le jeton.
    for uri in [
        format!("/dossiers/{d}/declarations"),
        format!("/dossiers/{d}/etablissements/{e}/declarations"),
        format!("/dossiers/{d}/salaries/{s}/declarations"),
        format!("/dossiers/{d}/conges/parametrage"),
    ] {
        let (st, page) = get(&r, &uri).await;
        assert_eq!(st, StatusCode::OK, "{uri}");
        verifier_accessibilite(&uri, &page);
        assert!(page.contains("name=\"_csrf\""), "{uri}");
        assert!(
            !page.contains("1800175999001"),
            "{uri} : NIR jamais affiché"
        );
        for attribut in ["src", "href", "action"] {
            for v in valeurs_d_attribut(&page, attribut) {
                assert!(locale(v), "{uri} : {attribut}={v}");
            }
        }
    }
    let (_, page) = get(&r, &format!("/dossiers/{d}/declarations")).await;
    assert!(page.contains("value=\"contact@exemple.invalid\""));
    let (_, page) = get(&r, &format!("/dossiers/{d}/conges/parametrage")).await;
    assert!(page.contains("2026-12-25\n2027-01-01"));
    // Le paramétrage des congés touche la paie : l'enregistrer rouvre la saisie du mois.
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/conges/parametrage"), CONGES_OK).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    assert_eq!(
        get(&r, &format!("/dossiers/{d}/salaries/{s}/bulletin"))
            .await
            .0,
        StatusCode::CONFLICT,
        "calcul annulé"
    );
}

/// Un CDD saisi à l'écran (nature, fin prévisionnelle, motif de recours) est déclaré dans la DSN
/// d'essai et dans la DPAE d'essai, avec la même date de fin prévisionnelle ; le formulaire est
/// servi pré-rempli. Sans la date ou le motif, l'écran refuse sans valeur par défaut.
#[tokio::test]
async fn parcours_cdd_dsn_et_dpae_en_memoire() {
    let r = routeur_saisie(A, &[A]);
    let (d, e, s) = saisir(&r, EMBAUCHE_CDD).await;
    let uri = format!("/dossiers/{d}/salaries/{s}/declarations");
    for retire in ["fin_previsionnelle", "motif_recours"] {
        let incomplet: Vec<_> = salarie_cdd()
            .into_iter()
            .map(|(k, v)| (k, if k == retire { "" } else { v }))
            .collect();
        let (st, _, corps) = envoyer(&r, &uri, &incomplet).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{retire} : {corps}");
        assert!(corps.contains(&format!("{retire}-erreur")), "{retire}");
    }
    declarer_cdd(&r, &d, &e, &s).await;
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/variables/{s}/confirmer"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    let (st, _, _) = envoyer(&r, &format!("/dossiers/{d}/calcul"), &[]).await;
    assert_eq!(st, StatusCode::SEE_OTHER);
    verifier_cdd(&r, &d, &e, &s).await;
    let (st, page) = get(&r, &uri).await;
    assert_eq!(st, StatusCode::OK);
    verifier_accessibilite(&uri, &page);
    assert!(page.contains(&format!("value=\"{CDD_FIN}\"")), "{page}");
    assert!(page.contains("<option value=\"02\" selected>02 — accroissement temporaire"));
}

/// Le cabinet B ne peut ni lire ni écrire le contrat à terme d'un salarié de A (404, rien ne
/// change) ; A, par la même route, déclare le CDD (contrôle positif).
#[tokio::test]
async fn tenant_cdd_d_un_autre_cabinet() {
    use crate::serveur::memoire::{DepotMemoire, DonneesCabinet};
    let vide = |id| DonneesCabinet {
        cabinet: crate::serveur::depot::Cabinet {
            id,
            nom: "Cabinet (fictif)".to_owned(),
        },
        dossiers: Vec::new(),
        dsn: Default::default(),
        conges: Default::default(),
        comptes: Default::default(),
        clotures: Default::default(),
        identites: Default::default(),
        declaratifs: Default::default(),
    };
    let depot = std::sync::Arc::new(DepotMemoire::avec(vec![vide(A), vide(B)]));
    let ra = crate::serveur::routeur(
        super::etat(std::sync::Arc::clone(&depot)),
        super::auth_locale(A),
        super::garde_locale(),
    );
    let rb = crate::serveur::routeur(
        super::etat(std::sync::Arc::clone(&depot)),
        super::auth_locale(B),
        super::garde_locale(),
    );
    let (d, e, s) = saisir(&ra, EMBAUCHE_CDD).await;
    let uri = format!("/dossiers/{d}/salaries/{s}/declarations");
    let cdd = salarie_cdd();
    assert_eq!(envoyer(&rb, &uri, &cdd).await.0, StatusCode::NOT_FOUND);
    assert_eq!(get(&rb, &uri).await.0, StatusCode::NOT_FOUND);
    let (_, page) = get(&ra, &uri).await;
    assert!(!page.contains(CDD_FIN), "rien n'est écrit chez A");
    // Contrôle positif : A déclare le CDD et le relit.
    declarer_cdd(&ra, &d, &e, &s).await;
    let (_, page) = get(&ra, &uri).await;
    assert!(page.contains(CDD_FIN));
    assert_eq!(
        get(&rb, &uri).await.0,
        StatusCode::NOT_FOUND,
        "toujours 404"
    );
}

/// Embauche du 1er décembre déclarée le 20 : tardive, refusée par le délai légal ; pas de fichier.
/// (Contrôle positif : `parcours_saisie_dsn_et_dpae_en_memoire`, embauche du 21.)
#[tokio::test]
async fn dpae_tardive_refusee() {
    let r = routeur_saisie(A, &[A]);
    let (d, e, s) = saisir(&r, &[]).await;
    declarer(&r, &d, &e, &s).await;
    let (st, page) = get(&r, &format!("/dossiers/{d}/salaries/{s}/dpae")).await;
    assert_eq!(st, StatusCode::OK);
    assert!(page.contains("Tardive"), "{page}");
    assert!(page.contains("DPAE-DELAI-TARDIVE"));
    assert!(!page.contains("Fichier d'essai produit"));
    assert_eq!(
        telecharger(&r, &format!("/dossiers/{d}/salaries/{s}/dpae/fichier"))
            .await
            .0,
        StatusCode::CONFLICT
    );
}

/// Chaque formulaire : un champ obligatoire retiré est une erreur sur ce champ (422, formulaire
/// réaffiché, rien d'écrit) ; un champ inconnu refuse la requête ; un code hors de la norme est
/// refusé.
#[tokio::test]
async fn declarations_refusees_sans_valeur_par_defaut() {
    let r = routeur_saisie(A, &[A]);
    let (d, e, s) = saisir(&r, EMBAUCHE).await;
    let formulaires = [
        (
            format!("/dossiers/{d}/declarations"),
            DECLARANT_OK,
            "emetteur_siren",
        ),
        (
            format!("/dossiers/{d}/etablissements/{e}/declarations"),
            ETAB_DSN_OK,
            "urssaf_identifiant",
        ),
        (
            format!("/dossiers/{d}/salaries/{s}/declarations"),
            SALARIE_DSN_OK,
            "nature_contrat",
        ),
        (
            format!("/dossiers/{d}/conges/parametrage"),
            CONGES_OK,
            "unite",
        ),
    ];
    for (uri, ok, champ) in &formulaires {
        let sans: Vec<(&str, &str)> = ok.iter().copied().filter(|(k, _)| k != champ).collect();
        let (st, _, corps) = envoyer(&r, uri, &sans).await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
        assert!(corps.contains(&format!("id=\"{champ}-erreur\"")), "{uri}");
        verifier_accessibilite(uri, &corps);
        let mut inconnu = ok.to_vec();
        inconnu.push(("nir", "180019999999940"));
        assert_eq!(
            envoyer(&r, uri, &inconnu).await.0,
            StatusCode::BAD_REQUEST,
            "{uri}"
        );
    }
    let mut code_faux = SALARIE_DSN_OK.to_vec();
    code_faux.retain(|(k, _)| *k != "nature_contrat");
    code_faux.push(("nature_contrat", "77"));
    let (st, _, corps) = envoyer(&r, &formulaires[2].0, &code_faux).await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(corps.contains("code absent de la norme (rubrique S21.G00.40.007)"));
    // Rien n'a été écrit.
    let (_, page) = get(&r, &format!("/dossiers/{d}")).await;
    assert_eq!(page.matches("À saisir").count(), 4);
    // Contrôle positif.
    declarer(&r, &d, &e, &s).await;
}

#[tokio::test]
async fn declarations_exigent_le_jeton_csrf() {
    let r = routeur_saisie(A, &[A]);
    let (d, e, s) = saisir(&r, EMBAUCHE).await;
    for (uri, champs) in [
        (format!("/dossiers/{d}/declarations"), DECLARANT_OK),
        (
            format!("/dossiers/{d}/etablissements/{e}/declarations"),
            ETAB_DSN_OK,
        ),
        (
            format!("/dossiers/{d}/salaries/{s}/declarations"),
            SALARIE_DSN_OK,
        ),
        (format!("/dossiers/{d}/conges/parametrage"), CONGES_OK),
    ] {
        assert_eq!(
            poster(&r, &uri, champs, None).await.0,
            StatusCode::FORBIDDEN,
            "{uri}"
        );
        assert_eq!(
            poster(&r, &uri, champs, Some("jeton-faux")).await.0,
            StatusCode::FORBIDDEN,
            "{uri}"
        );
    }
    let (_, page) = get(&r, &format!("/dossiers/{d}")).await;
    assert_eq!(page.matches("À saisir").count(), 4, "rien n'est écrit");
    // Contrôle positif : avec le jeton.
    declarer(&r, &d, &e, &s).await;
}

/// Le cabinet B, par les mêmes routes, reçoit 404 sur les formulaires, les écritures et la DPAE
/// du dossier de A, et rien ne change ; A réussit (contrôle positif).
#[tokio::test]
async fn tenant_declarations_d_un_autre_cabinet() {
    use crate::serveur::memoire::{DepotMemoire, DonneesCabinet};
    let vide = |id| DonneesCabinet {
        cabinet: crate::serveur::depot::Cabinet {
            id,
            nom: "Cabinet (fictif)".to_owned(),
        },
        dossiers: Vec::new(),
        dsn: Default::default(),
        conges: Default::default(),
        comptes: Default::default(),
        clotures: Default::default(),
        identites: Default::default(),
        declaratifs: Default::default(),
    };
    let depot = std::sync::Arc::new(DepotMemoire::avec(vec![vide(A), vide(B)]));
    let ra = crate::serveur::routeur(
        super::etat(std::sync::Arc::clone(&depot)),
        super::auth_locale(A),
        super::garde_locale(),
    );
    let rb = crate::serveur::routeur(
        super::etat(std::sync::Arc::clone(&depot)),
        super::auth_locale(B),
        super::garde_locale(),
    );
    let (d, e, s) = saisir(&ra, EMBAUCHE).await;
    let routes = [
        (format!("/dossiers/{d}/declarations"), DECLARANT_OK),
        (
            format!("/dossiers/{d}/etablissements/{e}/declarations"),
            ETAB_DSN_OK,
        ),
        (
            format!("/dossiers/{d}/salaries/{s}/declarations"),
            SALARIE_DSN_OK,
        ),
        (format!("/dossiers/{d}/conges/parametrage"), CONGES_OK),
    ];
    for (uri, champs) in &routes {
        assert_eq!(get(&rb, uri).await.0, StatusCode::NOT_FOUND, "GET {uri}");
        assert_eq!(
            envoyer(&rb, uri, champs).await.0,
            StatusCode::NOT_FOUND,
            "POST {uri}"
        );
    }
    for uri in [
        format!("/dossiers/{d}/salaries/{s}/dpae"),
        format!("/dossiers/{d}/salaries/{s}/dpae/fichier"),
    ] {
        assert_eq!(get(&rb, &uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
    let (_, page) = get(&ra, &format!("/dossiers/{d}")).await;
    assert_eq!(
        page.matches("À saisir").count(),
        4,
        "rien n'a changé chez A"
    );
    // Contrôle positif : A, par les mêmes routes.
    declarer(&ra, &d, &e, &s).await;
    verifier_dpae(&ra, &d, &s).await;
}

/// Méthodes du dépôt, au niveau du dépôt : l'autre cabinet reçoit « introuvable » et n'écrit rien ;
/// une écriture à version périmée est refusée et ne change rien ; un établissement ou un salarié
/// hors du dossier est refusé ; le paramétrage qui change la tenue d'un compteur existant est
/// refusé. Contrôles positifs à chaque étape.
#[tokio::test]
async fn tenant_depot_declaratif_et_parametrage() {
    use crate::serveur::auth::autorisation::UtilisateurId;
    use crate::serveur::declaratif::{
        DonneesDeclaratives, Regles, valider_declarant, valider_parametrage_conges,
    };
    use crate::serveur::depot::{Depot, ErreurDepot, Tenant};
    use crate::serveur::memoire::{DepotMemoire, DonneesCabinet};
    use crate::serveur::saisie::tests::champs;

    let vide = |id| DonneesCabinet {
        cabinet: crate::serveur::depot::Cabinet {
            id,
            nom: "Cabinet (fictif)".to_owned(),
        },
        dossiers: Vec::new(),
        dsn: Default::default(),
        conges: Default::default(),
        comptes: Default::default(),
        clotures: Default::default(),
        identites: Default::default(),
        declaratifs: Default::default(),
    };
    let depot = std::sync::Arc::new(DepotMemoire::avec(vec![vide(A), vide(B)]));
    let ra = crate::serveur::routeur(
        super::etat(std::sync::Arc::clone(&depot)),
        super::auth_locale(A),
        super::garde_locale(),
    );
    let (d, _, s) = saisir(&ra, EMBAUCHE).await;
    let u = UtilisateurId::nouveau(crate::serveur::UTILISATEUR_DEMO).unwrap();
    let ta = Tenant::nouveau(A, u.clone());
    let tb = Tenant::nouveau(B, u);
    let dossier = depot.dossier(&ta, &d).await.unwrap();
    let norme = paie_dsn::Norme::p27v01().unwrap();
    let cat = paie_dpae::Catalogue::p27v01().unwrap();
    let table = paie_dsn::Correspondance::p27v01(&norme).unwrap();
    let r = Regles::new(&norme, &table.contrat, &cat);
    let declarant = valider_declarant(&champs(DECLARANT_OK), &r, &dossier).unwrap();
    let x = DonneesDeclaratives {
        declarant: Some(declarant),
        ..DonneesDeclaratives::default()
    };
    // L'autre cabinet : introuvable en lecture et en écriture.
    assert!(matches!(
        depot.donnees_declaratives(&tb, &d).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert!(matches!(
        depot
            .enregistrer_donnees_declaratives(&tb, &d, x.clone())
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    let p = valider_parametrage_conges(&champs(CONGES_OK)).unwrap();
    assert!(matches!(
        depot.enregistrer_parametrage_conges(&tb, &d, &p).await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert_eq!(
        depot.donnees_declaratives(&ta, &d).await.unwrap().version,
        0
    );
    assert!(depot.parametrage_conges(&ta, &d).await.unwrap().is_none());
    // Contrôle positif : A écrit la version 1.
    depot
        .enregistrer_donnees_declaratives(&ta, &d, x.clone())
        .await
        .unwrap();
    let lu = depot.donnees_declaratives(&ta, &d).await.unwrap();
    assert_eq!(lu.version, 1);
    assert_eq!(lu.declarant, x.declarant);
    // Version périmée : refusée, rien ne change.
    let mut perimee = x.clone();
    perimee.declarant = None;
    assert!(matches!(
        depot
            .enregistrer_donnees_declaratives(&ta, &d, perimee)
            .await,
        Err(ErreurDepot::Concurrence { .. })
    ));
    assert_eq!(depot.donnees_declaratives(&ta, &d).await.unwrap(), lu);
    // Établissement ou salarié hors du dossier : refusés.
    let mut etranger = lu.clone();
    etranger.salaries.insert(
        "s-999".to_owned(),
        crate::serveur::declaratif::valider_salarie_dsn(&champs(SALARIE_DSN_OK), &r).unwrap(),
    );
    assert!(matches!(
        depot
            .enregistrer_donnees_declaratives(&ta, &d, etranger)
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    let mut etab_etranger = lu.clone();
    etab_etranger.etablissements.insert(
        "99999998000025".to_owned(),
        crate::serveur::declaratif::valider_etablissement_dsn(&champs(ETAB_DSN_OK), &r).unwrap(),
    );
    assert!(matches!(
        depot
            .enregistrer_donnees_declaratives(&ta, &d, etab_etranger)
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    let mut a_lui = lu.clone();
    a_lui.salaries.insert(
        s.clone(),
        crate::serveur::declaratif::valider_salarie_dsn(&champs(SALARIE_DSN_OK), &r).unwrap(),
    );
    depot
        .enregistrer_donnees_declaratives(&ta, &d, a_lui)
        .await
        .unwrap();
    // Paramétrage : écrit, puis la tenue du compteur se fige dès qu'un compte existe.
    depot
        .enregistrer_parametrage_conges(&ta, &d, &p)
        .await
        .unwrap();
    let mut ouvrables = p.clone();
    ouvrables.config.unite = paie_conges::UniteJours::Ouvrables;
    depot
        .enregistrer_parametrage_conges(&ta, &d, &ouvrables)
        .await
        .unwrap();
    depot
        .enregistrer_parametrage_conges(&ta, &d, &p)
        .await
        .unwrap();
    let compte = crate::serveur::conges::compte_vide(&p);
    depot
        .enregistrer_compte_conges(&ta, &d, &s, compte)
        .await
        .unwrap();
    assert!(matches!(
        depot
            .enregistrer_parametrage_conges(&ta, &d, &ouvrables)
            .await,
        Err(ErreurDepot::Refuse { .. })
    ));
    assert_eq!(
        depot.parametrage_conges(&ta, &d).await.unwrap(),
        Some(p.clone())
    );
    // Ce qui ne change pas la tenue reste modifiable.
    let mut bloquer = p.clone();
    bloquer.config.politique_solde = paie_conges::PolitiqueSolde::Bloquer;
    depot
        .enregistrer_parametrage_conges(&ta, &d, &bloquer)
        .await
        .unwrap();
}

/// La démonstration reste en lecture seule pour ces formulaires ; la DPAE d'un salarié de
/// démonstration est refusée avec son motif.
#[tokio::test]
async fn demonstration_sans_declarations_saisies() {
    let r = routeur_saisie(crate::serveur::demo::CABINET_DEMO, &[]);
    for uri in [
        "/dossiers/alpha/declarations",
        "/dossiers/alpha/conges/parametrage",
        "/dossiers/alpha/salaries/a-0007/declarations",
    ] {
        assert_eq!(get(&r, uri).await.0, StatusCode::CONFLICT, "{uri}");
    }
    let (st, page) = get(&r, "/dossiers/alpha/salaries/a-0007/dpae").await;
    assert_eq!(st, StatusCode::OK);
    assert!(page.contains("salarié de démonstration"));
    verifier_accessibilite("DPAE de démonstration", &page);
}

/// Établissement hors de la métropole : son heure légale n'est pas prise en charge, la DPAE est
/// refusée avec son motif (contrôle positif : la même saisie en métropole, `verifier_dpae`).
#[tokio::test]
async fn dpae_refusee_hors_metropole() {
    let r = routeur_saisie(A, &[A]);
    let (d, e, s) = saisir(&r, EMBAUCHE).await;
    declarer(&r, &d, &e, &s).await;
    verifier_dpae(&r, &d, &s).await;
    let mut outre_mer = ETAB_OK.to_vec();
    outre_mer.retain(|(k, _)| *k != "territoire");
    outre_mer.push(("territoire", "antilles_reunion"));
    let (st, _, corps) = envoyer(
        &r,
        &format!("/dossiers/{d}/etablissements/{e}/modifier"),
        &outre_mer,
    )
    .await;
    assert_eq!(st, StatusCode::SEE_OTHER, "{corps}");
    let (_, page) = get(&r, &format!("/dossiers/{d}/salaries/{s}/dpae")).await;
    assert!(page.contains("hors de la métropole"), "{page}");
    assert_eq!(
        telecharger(&r, &format!("/dossiers/{d}/salaries/{s}/dpae/fichier"))
            .await
            .0,
        StatusCode::CONFLICT
    );
}

/// Le dépôt refuse lui-même d'écrire des données déclaratives ou un paramétrage dans un dossier de
/// démonstration (l'écran n'est pas le seul garde-fou).
#[tokio::test]
async fn demonstration_en_lecture_seule_au_niveau_du_depot() {
    use crate::serveur::auth::autorisation::UtilisateurId;
    use crate::serveur::declaratif::{DonneesDeclaratives, valider_parametrage_conges};
    use crate::serveur::depot::{Depot, ErreurDepot, Tenant};
    use crate::serveur::memoire::DepotMemoire;
    use crate::serveur::saisie::tests::champs;

    let depot = DepotMemoire::avec(vec![super::cabinet()]);
    let t = Tenant::nouveau(
        crate::serveur::demo::CABINET_DEMO,
        UtilisateurId::nouveau(crate::serveur::UTILISATEUR_DEMO).unwrap(),
    );
    assert!(matches!(
        depot
            .enregistrer_donnees_declaratives(&t, "alpha", DonneesDeclaratives::default())
            .await,
        Err(ErreurDepot::Refuse { .. })
    ));
    let p = valider_parametrage_conges(&champs(CONGES_OK)).unwrap();
    assert!(matches!(
        depot.enregistrer_parametrage_conges(&t, "alpha", &p).await,
        Err(ErreurDepot::Refuse { .. })
    ));
    // Les données DSN de la démonstration restent lues depuis ses fichiers.
    assert!(depot.parametres_dsn(&t, "alpha").await.unwrap().is_some());
}
