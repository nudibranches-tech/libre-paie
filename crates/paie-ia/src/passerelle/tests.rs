//! Tests de la passerelle contre une passerelle **simulée en processus** (HTTP sur la boucle
//! locale, aucun réseau, aucun vrai modèle) : chemin nominal, garde-fou, délai, taille, statut,
//! modèle inattendu, et configuration (désactivée par défaut, échec fermé).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;
use crate::explication::Issue;
use crate::garde::Rejet;
use crate::modele::expliquer;
use crate::tests::bulletin;

const MODELE: &str = "modele-de-test-ouvert";
const CLE: &str = "cle-de-test-non-secrete";

#[derive(Clone)]
enum Comportement {
    Repondre(u16, Vec<u8>),
    Attendre(Duration),
    Enorme,
}

type Recues = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

/// Passerelle simulée : écoute sur 127.0.0.1 (port libre), consigne chaque requête reçue.
async fn simulee(c: Comportement) -> (String, Recues) {
    let ecoute = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let adresse = ecoute.local_addr().unwrap();
    let recues: Recues = Arc::default();
    let r = Arc::clone(&recues);
    tokio::spawn(async move {
        loop {
            let Ok((mut flux, _)) = ecoute.accept().await else {
                return;
            };
            let c = c.clone();
            let r = Arc::clone(&r);
            tokio::spawn(async move {
                let mut lu = Vec::new();
                let mut tampon = [0_u8; 4096];
                let (tete, longueur) = loop {
                    let n = flux.read(&mut tampon).await.unwrap();
                    if n == 0 {
                        return;
                    }
                    lu.extend_from_slice(&tampon[..n]);
                    if let Some(fin) = lu.windows(4).position(|w| w == b"\r\n\r\n") {
                        let tete = String::from_utf8_lossy(&lu[..fin]).to_string();
                        let longueur = tete
                            .lines()
                            .find_map(|l| {
                                l.to_lowercase()
                                    .strip_prefix("content-length:")
                                    .map(|v| v.trim().parse::<usize>().unwrap())
                            })
                            .unwrap_or(0);
                        lu.drain(..fin + 4);
                        break (tete, longueur);
                    }
                };
                while lu.len() < longueur {
                    let n = flux.read(&mut tampon).await.unwrap();
                    lu.extend_from_slice(&tampon[..n]);
                }
                r.lock().unwrap().push((tete, lu));
                let (statut, corps) = match c {
                    Comportement::Repondre(s, corps) => (s, corps),
                    Comportement::Attendre(d) => {
                        tokio::time::sleep(d).await;
                        (200, Vec::new())
                    }
                    Comportement::Enorme => (200, vec![b' '; TAILLE_MAX + 1]),
                };
                let entete = format!(
                    "HTTP/1.1 {statut} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    corps.len()
                );
                let _ = flux.write_all(entete.as_bytes()).await;
                let _ = flux.write_all(&corps).await;
                let _ = flux.shutdown().await;
            });
        }
    });
    (format!("http://{adresse}/v1/chat/completions"), recues)
}

fn config_avec(vars: &[(&str, &str)]) -> Result<Option<ConfigIa>, String> {
    let vars: Vec<(String, String)> = vars
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    lire_config(
        &|k| vars.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()),
        &|p| {
            if p == Path::new("/secrets/cle-ia") {
                Ok(format!("{CLE}\n"))
            } else {
                Err(std::io::Error::other("absent"))
            }
        },
    )
}

fn passerelle(url: &str, delai: &str) -> Passerelle {
    let c = config_avec(&[
        ("LIBRE_PAIE_IA", "passerelle"),
        ("LIBRE_PAIE_IA_URL", url),
        ("LIBRE_PAIE_IA_MODELE", MODELE),
        ("LIBRE_PAIE_IA_CLE_FILE", "/secrets/cle-ia"),
        ("LIBRE_PAIE_IA_DELAI", delai),
    ])
    .unwrap()
    .unwrap();
    Passerelle::nouvelle(c).unwrap()
}

fn reponse(modele: &str, contenu: &Value, fin: &str) -> Vec<u8> {
    json!({
        "id": "x",
        "object": "chat.completion",
        "model": modele,
        "choices": [{ "index": 0, "message": { "role": "assistant", "content": contenu.to_string() }, "finish_reason": fin }],
        "usage": { "prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15 }
    })
    .to_string()
    .into_bytes()
}

fn sortie_valide() -> Value {
    json!({ "explications": [
        { "cle": "salaire_base", "texte": "Le salaire de base prévu au contrat : {{montant}}." },
        { "cle": "maladie", "texte": "Cotisation patronale d'assurance maladie : {{part_employeur_montant}}, soit {{part_employeur_taux}} de {{base}}." }
    ]})
}

async fn expliquer_avec(c: Comportement) -> (crate::Explication, Recues) {
    let (url, recues) = simulee(c).await;
    let p = passerelle(&url, "2");
    let e = expliquer(&p, &bulletin(), &p.sel("cabinet", "alpha")).await;
    (e, recues)
}

#[tokio::test]
async fn nominal_texte_genere_accepte_et_requete_conforme() {
    let (e, recues) = expliquer_avec(Comportement::Repondre(
        200,
        reponse(MODELE, &sortie_valide(), "stop"),
    ))
    .await;
    assert_eq!(
        e.issue,
        Issue::Ia {
            modele: MODELE.to_owned(),
            jetons: Some(15)
        }
    );
    let salaire = &e.lignes[0];
    assert!(salaire.generee);
    assert_eq!(
        salaire.texte,
        "Le salaire de base prévu au contrat : 3\u{a0}200,00 (montant)."
    );
    assert!(
        !salaire.sources.is_empty(),
        "les sources sont affichées par le code"
    );
    // Ligne sensible et ligne omise : gabarit.
    assert!(!e.lignes[1].generee && e.lignes[1].cle == "absence_maladie");
    assert!(!e.lignes[3].generee);
    assert!(e.contient_texte_genere());

    let recues = recues.lock().unwrap();
    assert_eq!(recues.len(), 1);
    let (tete, corps) = &recues[0];
    assert!(tete.starts_with("POST /v1/chat/completions HTTP/1.1"));
    assert!(
        tete.to_lowercase()
            .contains(&format!("authorization: bearer {CLE}"))
    );
    let corps: Value = serde_json::from_slice(corps).unwrap();
    assert_eq!(corps["model"], MODELE);
    assert_eq!(corps["temperature"], 0);
    assert_eq!(corps["response_format"]["type"], "json_schema");
    assert!(corps.get("tools").is_none(), "aucun outil");
    assert_eq!(corps["cache_salt"].as_str().unwrap().len(), 64);
    let prompt = corps["messages"][1]["content"].as_str().unwrap();
    assert!(prompt.contains("salaire_base") && prompt.contains("{{montant}}"));
}

#[tokio::test]
async fn sec_ia_rubrique_sante_hors_prompt_et_sans_identite() {
    let (_, recues) = expliquer_avec(Comportement::Repondre(
        200,
        reponse(MODELE, &sortie_valide(), "stop"),
    ))
    .await;
    let corps = String::from_utf8(recues.lock().unwrap()[0].1.clone()).unwrap();
    assert!(
        !corps.contains("absence_maladie") && !corps.contains("412,37"),
        "ligne de santé transmise : {corps}"
    );
    assert!(
        !corps.contains("EXEMPLE") && !corps.contains("LEGIARTI"),
        "identité ou source transmise"
    );
    // Contrôle positif : la ligne de cotisation maladie (non sensible) est bien transmise.
    assert!(corps.contains(r#"\"cle\":\"maladie\""#), "{corps}");
}

#[tokio::test]
async fn sec_ia_nombre_invente_rejete_et_remplace_par_le_gabarit() {
    let sortie = json!({ "explications": [
        { "cle": "salaire_base", "texte": "Le salaire de base vaut 3 500,00 ce mois-ci." }
    ]});
    let (e, _) = expliquer_avec(Comportement::Repondre(
        200,
        reponse(MODELE, &sortie, "stop"),
    ))
    .await;
    assert_eq!(e.issue, Issue::Repli(MotifRepli::Garde(Rejet::Chiffre)));
    assert!(!e.contient_texte_genere());
    assert!(e.lignes.iter().all(|l| !l.texte.contains("500")));
    assert!(e.lignes[0].texte.contains("3\u{a0}200,00"));
}

#[tokio::test]
async fn une_seule_faute_rejette_toute_la_reponse() {
    let mut s = sortie_valide();
    s["explications"].as_array_mut().unwrap().push(json!({ "cle": "retraite_complementaire_ceg_et_cet_t1", "texte": "Le salarié est performant." }));
    let (e, _) = expliquer_avec(Comportement::Repondre(200, reponse(MODELE, &s, "stop"))).await;
    assert_eq!(e.issue, Issue::Repli(MotifRepli::Garde(Rejet::Sujet)));
    assert!(!e.contient_texte_genere());
}

#[tokio::test]
async fn sec_ia_entree_refusee_rien_n_est_transmis() {
    let (url, recues) = simulee(Comportement::Repondre(
        200,
        reponse(MODELE, &sortie_valide(), "stop"),
    ))
    .await;
    let p = passerelle(&url, "2");
    let mut lignes = bulletin().lignes().to_vec();
    lignes[0].libelle = "Prime de EXEMPLE Zoé".to_owned();
    let entree = crate::BulletinPseudonymise::nouveau(lignes, &["EXEMPLE Zoé"], &[]);
    let e = expliquer(&p, &entree, "sel").await;
    assert_eq!(e.issue, Issue::Repli(MotifRepli::EntreeRefusee));
    assert_eq!(
        e.lignes.len(),
        4,
        "l'explication déterministe reste complète"
    );
    assert!(recues.lock().unwrap().is_empty());
}

#[tokio::test]
async fn cle_inconnue_en_double_ou_sensible_rejetee() {
    for sortie in [
        json!({ "explications": [{ "cle": "inconnue", "texte": "Texte." }] }),
        json!({ "explications": [{ "cle": "absence_maladie", "texte": "Texte." }] }),
        json!({ "explications": [{ "cle": "maladie", "texte": "Texte." }, { "cle": "maladie", "texte": "Texte." }] }),
    ] {
        let (e, _) = expliquer_avec(Comportement::Repondre(
            200,
            reponse(MODELE, &sortie, "stop"),
        ))
        .await;
        assert_eq!(e.issue, Issue::Repli(MotifRepli::CleInvalide), "{sortie}");
    }
}

#[tokio::test]
async fn sortie_hors_schema_rejetee() {
    for contenu in [
        json!({ "explications": [{ "cle": "maladie", "texte": "Texte.", "montant": "1,00" }] }),
        json!({ "explications": [], "autre": true }),
        json!({ "explications": [{ "cle": "maladie", "texte": 3 }] }),
    ] {
        let (e, _) = expliquer_avec(Comportement::Repondre(
            200,
            reponse(MODELE, &contenu, "stop"),
        ))
        .await;
        assert_eq!(
            e.issue,
            Issue::Repli(MotifRepli::ReponseIllisible),
            "{contenu}"
        );
    }
    let (e, _) = expliquer_avec(Comportement::Repondre(
        200,
        reponse(MODELE, &sortie_valide(), "length"),
    ))
    .await;
    assert_eq!(e.issue, Issue::Repli(MotifRepli::ReponseIllisible));
    let (e, _) = expliquer_avec(Comportement::Repondre(200, b"pas du json".to_vec())).await;
    assert_eq!(e.issue, Issue::Repli(MotifRepli::ReponseIllisible));
}

#[tokio::test]
async fn modele_inattendu_rejete() {
    let (e, _) = expliquer_avec(Comportement::Repondre(
        200,
        reponse("autre-modele", &sortie_valide(), "stop"),
    ))
    .await;
    assert_eq!(e.issue, Issue::Repli(MotifRepli::ModeleInattendu));
}

#[tokio::test]
async fn statut_taille_delai_et_transport() {
    let (e, _) = expliquer_avec(Comportement::Repondre(500, b"{}".to_vec())).await;
    assert_eq!(e.issue, Issue::Repli(MotifRepli::Statut));
    let (e, _) = expliquer_avec(Comportement::Enorme).await;
    assert_eq!(e.issue, Issue::Repli(MotifRepli::Taille));

    let (url, _) = simulee(Comportement::Attendre(Duration::from_secs(5))).await;
    let p = passerelle(&url, "1");
    let debut = std::time::Instant::now();
    let e = expliquer(&p, &bulletin(), "sel").await;
    assert_eq!(e.issue, Issue::Repli(MotifRepli::Delai));
    assert!(debut.elapsed() < Duration::from_secs(3), "délai borné");

    // Port fermé : rien n'écoute.
    let ecoute = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let adresse = ecoute.local_addr().unwrap();
    drop(ecoute);
    let p = passerelle(&format!("http://{adresse}/v1/chat/completions"), "2");
    assert_eq!(
        expliquer(&p, &bulletin(), "sel").await.issue,
        Issue::Repli(MotifRepli::Transport)
    );
}

#[test]
fn configuration_desactivee_par_defaut() {
    assert!(config_avec(&[]).unwrap().is_none());
    assert!(
        config_avec(&[("LIBRE_PAIE_IA", "desactivee")])
            .unwrap()
            .is_none()
    );
}

#[test]
fn configuration_contradictoire_ou_incomplete_refusee() {
    assert!(
        config_avec(&[(
            "LIBRE_PAIE_IA_URL",
            "https://passerelle.exemple.invalid/v1/chat/completions"
        )])
        .is_err()
    );
    assert!(
        config_avec(&[
            ("LIBRE_PAIE_IA", "desactivee"),
            ("LIBRE_PAIE_IA_MODELE", MODELE)
        ])
        .is_err()
    );
    assert!(config_avec(&[("LIBRE_PAIE_IA", "autre")]).is_err());
    let complete = [
        ("LIBRE_PAIE_IA", "passerelle"),
        (
            "LIBRE_PAIE_IA_URL",
            "https://passerelle.exemple.invalid/v1/chat/completions",
        ),
        ("LIBRE_PAIE_IA_MODELE", MODELE),
        ("LIBRE_PAIE_IA_CLE_FILE", "/secrets/cle-ia"),
    ];
    let c = config_avec(&complete).unwrap().unwrap();
    assert_eq!(c.modele(), MODELE);
    assert_eq!(c.delai, Duration::from_secs(DELAI_PAR_DEFAUT));
    for i in 1..complete.len() {
        let mut v = complete.to_vec();
        v.remove(i);
        assert!(config_avec(&v).is_err(), "sans {}", complete[i].0);
    }
    let mut v = complete.to_vec();
    v[3] = ("LIBRE_PAIE_IA_CLE_FILE", "/secrets/absente");
    assert!(config_avec(&v).is_err());
    for d in ["0", "121", "x"] {
        let mut v = complete.to_vec();
        v.push(("LIBRE_PAIE_IA_DELAI", d));
        assert!(config_avec(&v).is_err(), "délai {d}");
    }
}

#[test]
fn sec_ia_https_exige_hors_boucle_locale() {
    let avec = |url: &str| {
        config_avec(&[
            ("LIBRE_PAIE_IA", "passerelle"),
            ("LIBRE_PAIE_IA_URL", url),
            ("LIBRE_PAIE_IA_MODELE", MODELE),
            ("LIBRE_PAIE_IA_CLE_FILE", "/secrets/cle-ia"),
        ])
    };
    for refusee in [
        "http://passerelle.exemple.invalid/v1/chat/completions",
        "http://localhost:8000/v1/chat/completions",
        "http://10.0.0.1/v1/chat/completions",
        "https://utilisateur:motdepasse@passerelle.exemple.invalid/v1",
        "ftp://passerelle.exemple.invalid/",
        "passerelle.exemple.invalid",
    ] {
        assert!(avec(refusee).is_err(), "{refusee}");
    }
    for admise in [
        "https://passerelle.exemple.invalid/v1/chat/completions",
        "http://127.0.0.1:8000/v1/chat/completions",
        "http://[::1]:8000/v1/chat/completions",
    ] {
        assert!(avec(admise).is_ok(), "{admise}");
    }
}

#[test]
fn sec_ia_cle_jamais_affichee() {
    let p = passerelle(
        "https://passerelle.exemple.invalid/v1/chat/completions",
        "2",
    );
    let d = format!("{p:?}");
    assert!(!d.contains(CLE) && !d.contains("passerelle.exemple"), "{d}");
}

#[test]
fn sec_ia_cache_salt_par_dossier() {
    let p = passerelle(
        "https://passerelle.exemple.invalid/v1/chat/completions",
        "2",
    );
    let a = p.sel("cabinet", "alpha");
    assert_eq!(a, p.sel("cabinet", "alpha"));
    assert_ne!(a, p.sel("cabinet", "beta"));
    assert_ne!(a, p.sel("autre", "alpha"));
    assert!(!a.contains("alpha"));
}
