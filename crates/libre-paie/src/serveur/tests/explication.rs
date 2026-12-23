//! Explication du bulletin (ADR-0024) : sans IA par défaut, IA locale sous garde-fou pour les
//! rôles du cabinet, explication déterministe pour les autres lecteurs, isolation des tenants,
//! journal d'audit sans donnée personnelle. La passerelle est **simulée en processus** (HTTP sur la
//! boucle locale) : aucun réseau, aucun vrai modèle.

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::http::{Method, StatusCode};
use paie_types::CabinetId;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;
use crate::serveur::auth::audit::{Evenement, JournalMemoire};

const MODELE: &str = "modele-de-test-ouvert";
const BULLETIN: &str = "/dossiers/alpha/salaries/a-0007/bulletin";
const EXPLIQUER: &str = "/dossiers/alpha/salaries/a-0007/bulletin/explication";

#[derive(Clone)]
enum Reponse {
    /// Réponse « idéale » : pour chaque ligne reçue, un texte fait de jetons de cette ligne.
    Ideale,
    /// Contenu fixe du message de l'assistant.
    Fixe(String),
}

type Recues = Arc<Mutex<Vec<String>>>;

fn ideale(corps: &Value) -> Value {
    let entree: Value =
        serde_json::from_str(corps["messages"][1]["content"].as_str().unwrap()).unwrap();
    let explications: Vec<Value> = entree["lignes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let jetons: Vec<&str> = l["champs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c["jeton"].as_str().unwrap())
                .filter(|j| *j != "{{libelle}}")
                .collect();
            let texte = if jetons.is_empty() {
                "La ligne {{libelle}} est reprise du bulletin.".to_owned()
            } else {
                format!(
                    "La ligne {{{{libelle}}}} se lit ainsi : {}.",
                    jetons.join(", ")
                )
            };
            json!({ "cle": l["cle"], "texte": texte })
        })
        .collect();
    json!({ "explications": explications })
}

/// Passerelle simulée : écoute sur 127.0.0.1, consigne chaque corps reçu.
async fn passerelle_simulee(r: Reponse) -> (String, Recues) {
    let ecoute = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let adresse = ecoute.local_addr().unwrap();
    let recues: Recues = Arc::default();
    let consigne = Arc::clone(&recues);
    tokio::spawn(async move {
        while let Ok((mut flux, _)) = ecoute.accept().await {
            let r = r.clone();
            let consigne = Arc::clone(&consigne);
            tokio::spawn(async move {
                let mut lu = Vec::new();
                let mut tampon = [0_u8; 8192];
                let (fin, longueur) = loop {
                    let n = flux.read(&mut tampon).await.unwrap();
                    assert!(n > 0);
                    lu.extend_from_slice(&tampon[..n]);
                    if let Some(fin) = lu.windows(4).position(|w| w == b"\r\n\r\n") {
                        let tete = String::from_utf8_lossy(&lu[..fin]).to_lowercase();
                        let longueur = tete
                            .lines()
                            .find_map(|l| l.strip_prefix("content-length:"))
                            .map(|v| v.trim().parse::<usize>().unwrap())
                            .unwrap();
                        break (fin + 4, longueur);
                    }
                };
                while lu.len() < fin + longueur {
                    let n = flux.read(&mut tampon).await.unwrap();
                    lu.extend_from_slice(&tampon[..n]);
                }
                let corps = String::from_utf8(lu[fin..].to_vec()).unwrap();
                consigne.lock().unwrap().push(corps.clone());
                let contenu = match r {
                    Reponse::Ideale => ideale(&serde_json::from_str(&corps).unwrap()).to_string(),
                    Reponse::Fixe(c) => c,
                };
                let reponse = json!({
                    "model": MODELE,
                    "choices": [{ "message": { "role": "assistant", "content": contenu }, "finish_reason": "stop" }],
                    "usage": { "total_tokens": 42 }
                })
                .to_string();
                let tete = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                    reponse.len()
                );
                flux.write_all(tete.as_bytes()).await.unwrap();
                flux.write_all(reponse.as_bytes()).await.unwrap();
                let _ = flux.shutdown().await;
            });
        }
    });
    (format!("http://{adresse}/v1/chat/completions"), recues)
}

fn passerelle(url: &str) -> Arc<paie_ia::Passerelle> {
    let vars = [
        ("LIBRE_PAIE_IA", "passerelle"),
        ("LIBRE_PAIE_IA_URL", url),
        ("LIBRE_PAIE_IA_MODELE", MODELE),
        ("LIBRE_PAIE_IA_CLE_FILE", "/secrets/cle-ia"),
        ("LIBRE_PAIE_IA_DELAI", "5"),
    ];
    let c = paie_ia::lire_config(
        &|k| {
            vars.iter()
                .find(|(x, _)| *x == k)
                .map(|(_, v)| (*v).to_owned())
        },
        &|_| Ok("cle-de-test-non-secrete".to_owned()),
    )
    .unwrap()
    .unwrap();
    Arc::new(paie_ia::Passerelle::nouvelle(c).unwrap())
}

/// Routeur avec ces habilitations, la passerelle simulée et un journal d'audit lisible.
fn routeur_ia(
    habilitations: Vec<Habilitation>,
    ia: Option<Arc<paie_ia::Passerelle>>,
) -> (Router, Arc<JournalMemoire>) {
    let journal = Arc::new(JournalMemoire::default());
    let annuaire = AnnuaireMemoire::vide();
    let id = UtilisateurId::nouveau(UTILISATEUR_DEMO).unwrap();
    annuaire.inscrire(
        "demonstration-locale",
        UTILISATEUR_DEMO,
        Utilisateur {
            id: id.clone(),
            nom: "test".to_owned(),
            actif: true,
            habilitations,
        },
    );
    let auth = Arc::new(Authentification {
        mode: Mode::DemonstrationLocale {
            utilisateur: id,
            csrf: CSRF.to_owned(),
        },
        annuaire: Arc::new(annuaire),
        journal: journal.clone(),
        magasin: Magasin::nouveau().unwrap(),
        horloge: Arc::new(|| 0),
        bruit: crate::serveur::auth::audit::LimiteurAnonyme::default(),
    });
    // Dans l'autre cabinet, un nom sans mot commun avec les libellés du bulletin (« HEURES
    // Karim » ferait refuser l'IA par la pseudonymisation, voir le dernier test).
    let mut autre = autre_cabinet();
    for (_, salaries) in &mut autre.dossiers {
        for s in salaries {
            s.nom = "OMEGA Zoé".to_owned();
        }
    }
    let mut e = etat(DepotMemoire::avec(vec![cabinet(), autre]));
    e.ia = ia;
    (routeur(e, auth, garde_locale()), journal)
}

fn gestionnaire() -> Vec<Habilitation> {
    vec![Habilitation::Gestionnaire {
        cabinet: demo::CABINET_DEMO,
    }]
}

async fn post(r: &Router, uri: &str) -> (StatusCode, String) {
    let (s, _, b) = requete(r, Method::POST, uri).await;
    (s, b)
}

fn explications(journal: &JournalMemoire) -> Vec<Value> {
    journal
        .entrees()
        .into_iter()
        .filter(|e| matches!(e.evenement, Evenement::ExplicationBulletin { .. }))
        .map(|e| serde_json::to_value(&e).unwrap())
        .collect()
}

#[tokio::test]
async fn bouton_et_explication_sans_ia_par_defaut() {
    let r = routeur_neuf();
    let (s, page) = get(&r, BULLETIN).await;
    assert_eq!(s, StatusCode::OK);
    assert!(page.contains("Expliquer ce bulletin"));
    assert!(page.contains(&format!("hx-post=\"{EXPLIQUER}\"")));
    assert!(page.contains("<div id=\"explication\"></div>"));
    let (s, page) = post(&r, EXPLIQUER).await;
    assert_eq!(s, StatusCode::OK);
    assert!(page.contains("Explication du bulletin"));
    assert!(page.contains(paie_ia::MENTION_SANS_IA));
    assert!(!page.contains(paie_ia::MENTION_IA));
    assert!(page.contains("Sources") && page.contains("LEGIARTI"));
    assert!(page.contains("La ligne « Salaire de base »"));
}

#[tokio::test]
async fn explication_ia_gestionnaire_sous_garde_fou_et_journal_sans_donnee_personnelle() {
    let (url, recues) = passerelle_simulee(Reponse::Ideale).await;
    let (r, journal) = routeur_ia(gestionnaire(), Some(passerelle(&url)));
    let (s, page) = post(&r, EXPLIQUER).await;
    assert_eq!(s, StatusCode::OK);
    assert!(page.contains(paie_ia::MENTION_IA), "mention visible");
    assert!(page.contains("pastille pastille--info\">IA"));
    assert!(!page.contains("écartée par le contrôle"));
    let recues = recues.lock().unwrap().clone();
    assert_eq!(recues.len(), 1);
    for interdit in [
        "EXEMPLE",
        "Alice",
        "a-0007",
        "Société Exemple Alpha",
        "LEGIARTI",
    ] {
        assert!(!recues[0].contains(interdit), "{interdit} transmis");
    }
    let ex = explications(&journal);
    assert_eq!(ex.len(), 1);
    assert_eq!(ex[0]["issue"], "ia_acceptee");
    assert_eq!(ex[0]["modele"], MODELE);
    assert_eq!(ex[0]["gabarit"], paie_ia::VERSION_GABARIT);
    assert_eq!(ex[0]["jetons"], 42);
    let ligne = ex[0].to_string();
    assert!(
        !ligne.contains("Alice") && !ligne.contains("Salaire"),
        "{ligne}"
    );
    // L'action est aussi journalisée avant l'appel (action sensible).
    assert!(journal.entrees().iter().any(|e| matches!(
        &e.evenement,
        Evenement::ActionSensible { action, .. } if action.starts_with("expliquer_bulletin_ia")
    )));
}

#[tokio::test]
async fn sec_ia_nombre_invente_remplace_par_l_explication_du_logiciel() {
    let invente =
        json!({ "explications": [{ "cle": "salaire_base", "texte": "Le salaire vaut 9 999,99." }] })
            .to_string();
    let (url, _) = passerelle_simulee(Reponse::Fixe(invente)).await;
    let (r, journal) = routeur_ia(gestionnaire(), Some(passerelle(&url)));
    let (s, page) = post(&r, EXPLIQUER).await;
    assert_eq!(s, StatusCode::OK);
    assert!(!page.contains("9\u{a0}999,99") && !page.contains("9 999,99"));
    assert!(page.contains(paie_ia::MENTION_SANS_IA));
    assert!(page.contains("écartée par le contrôle"));
    let ex = explications(&journal);
    assert_eq!(ex[0]["issue"], "repli");
    assert_eq!(ex[0]["motif"], "chiffre");
}

/// Le salarié, l'employeur et le manager lisent l'explication du logiciel, jamais un texte
/// généré : la passerelle n'est même pas appelée.
#[tokio::test]
async fn explication_hors_cabinet_sans_ia_meme_configuree() {
    let (url, recues) = passerelle_simulee(Reponse::Ideale).await;
    for h in [
        Habilitation::Salarie {
            cabinet: demo::CABINET_DEMO,
            dossier: "alpha".to_owned(),
            salarie: "a-0007".to_owned(),
        },
        Habilitation::Employeur {
            cabinet: demo::CABINET_DEMO,
            dossier: "alpha".to_owned(),
        },
    ] {
        let (r, journal) = routeur_ia(vec![h.clone()], Some(passerelle(&url)));
        let (s, page) = post(&r, EXPLIQUER).await;
        assert_eq!(s, StatusCode::OK, "{h:?}");
        assert!(page.contains(paie_ia::MENTION_SANS_IA), "{h:?}");
        assert!(!page.contains(paie_ia::MENTION_IA), "{h:?}");
        assert!(explications(&journal).is_empty());
    }
    assert!(recues.lock().unwrap().is_empty(), "passerelle appelée");
    // Un salarié ne fait pas expliquer le bulletin d'un collègue.
    let (r, _) = routeur_ia(
        vec![Habilitation::Salarie {
            cabinet: demo::CABINET_DEMO,
            dossier: "alpha".to_owned(),
            salarie: "a-0001".to_owned(),
        }],
        Some(passerelle(&url)),
    );
    assert_eq!(post(&r, EXPLIQUER).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn tenant_explication_d_un_autre_cabinet_introuvable() {
    let (url, recues) = passerelle_simulee(Reponse::Ideale).await;
    let (r, journal) = routeur_ia(
        vec![Habilitation::Gestionnaire {
            cabinet: AUTRE_CABINET,
        }],
        Some(passerelle(&url)),
    );
    let (s, page) = post(&r, EXPLIQUER).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert!(!page.contains("Salaire de base"));
    assert!(
        recues.lock().unwrap().is_empty(),
        "rien ne part vers le modèle"
    );
    assert!(explications(&journal).is_empty());
}

/// Contrôle positif : le même gestionnaire explique bien un bulletin de son propre cabinet.
#[tokio::test]
async fn tenant_explication_controle_positif() {
    let (url, recues) = passerelle_simulee(Reponse::Ideale).await;
    let (r, _) = routeur_ia(
        vec![Habilitation::Gestionnaire {
            cabinet: AUTRE_CABINET,
        }],
        Some(passerelle(&url)),
    );
    let (_, dossier) = get(&r, "/dossiers/omega").await;
    let code = dossier
        .split("/dossiers/omega/salaries/")
        .nth(1)
        .and_then(|x| x.split(['"', '/']).next())
        .unwrap()
        .to_owned();
    let (s, page) = post(
        &r,
        &format!("/dossiers/omega/salaries/{code}/bulletin/explication"),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(page.contains(paie_ia::MENTION_IA));
    assert_eq!(recues.lock().unwrap().len(), 1);
    assert_ne!(AUTRE_CABINET, CabinetId::depuis_octets([0; 16]));
}

/// Sur tous les bulletins de la démonstration (cas de référence), une réponse bien formée est
/// acceptée par le garde-fou (pas de faux refus), et aucune ligne de santé n'entre dans un prompt.
#[tokio::test]
async fn garde_fou_sans_faux_refus_sur_les_bulletins_de_reference() {
    let (url, recues) = passerelle_simulee(Reponse::Ideale).await;
    let (r, journal) = routeur_ia(gestionnaire(), Some(passerelle(&url)));
    let mut expliques = 0;
    for (d, salaries) in &cabinet().dossiers {
        for sal in salaries {
            let uri = format!(
                "/dossiers/{}/salaries/{}/bulletin/explication",
                d.code, sal.code
            );
            let (s, page) = post(&r, &uri).await;
            if s == StatusCode::CONFLICT {
                continue;
            }
            assert_eq!(
                s,
                StatusCode::OK,
                "{uri} : {}",
                page.split("<main")
                    .nth(1)
                    .unwrap_or(&page)
                    .chars()
                    .take(1500)
                    .collect::<String>()
            );
            expliques += 1;
        }
    }
    assert!(expliques >= 5, "{expliques} bulletins expliqués");
    // Le garde-fou n'écarte aucune réponse bien formée. Seule la pseudonymisation peut refuser
    // l'IA pour un bulletin : un mot du nom du salarié figure dans une ligne (« HEURES Karim »,
    // « Heures supplémentaires ») ; ce bulletin a son explication déterministe.
    let ex = explications(&journal);
    assert_eq!(ex.len(), expliques);
    for e in &ex {
        assert!(
            e["issue"] == "ia_acceptee" || e["motif"] == "entree_refusee",
            "{e}"
        );
    }
    assert!(ex.iter().filter(|e| e["issue"] == "ia_acceptee").count() >= 5);
    assert!(
        ex.iter().any(|e| e["motif"] == "entree_refusee"),
        "contrôle de la pseudonymisation"
    );
    for corps in recues.lock().unwrap().iter() {
        for sensible in [
            "absence_maladie",
            "maintien_maladie",
            "Indemnité complémentaire maladie",
        ] {
            assert!(!corps.contains(sensible), "{sensible} transmis");
        }
    }
}
