//! Mois incomplets : un refus d'acquisition ne bloque que sa période de référence, se régularise
//! depuis l'écran 09 (gestionnaire, motif, journal), se relance après la déclaration tardive de la
//! date d'ancienneté ; la reprise d'une période est bornée par l'entrée du salarié.
//!
//! Sources des attendus (calculés à la main, sans le serveur ni `paie-conges`) : C. trav.
//! L. 3141-3, L. 3141-4, L. 3141-5, L. 3141-7, L. 3141-24 (base LEGI de la DILA, mises à jour
//! jusqu'au 18/12/2026, `fixtures/sources/regles/legi-articles.txt`, lue le 23/12/2026) ; CCN
//! Syntec art. 5.1, 2. et 5.5 (base KALI, `fixtures/sources/regles/kali-syntec-articles.txt`).

use super::*;
use crate::serveur::depot::{CompteConges, ParametrageConges, PartsMois, Salarie};
use crate::serveur::reprise_conges;
use paie_conges::{Exercice, RepriseExercice};
use paie_moteur::Nombre;
use paie_types::{Montant, Periode};

fn d(a: i32, m: u8, j: u8) -> Date {
    Date::from_calendar_date(a, Month::try_from(m).unwrap(), j).unwrap()
}

fn r(s: &str) -> num_rational::BigRational {
    paie_referentiel::rationnel(s).unwrap()
}

fn m(s: &str) -> Montant {
    s.parse().unwrap()
}

fn donnees(dossier: &str, salarie: &str) -> (Salarie, ParametrageConges) {
    let c = cabinet();
    let (_, sal) = c
        .dossiers
        .iter()
        .find(|(x, _)| x.code == dossier)
        .unwrap()
        .clone();
    let s = sal.into_iter().find(|x| x.code == salarie).unwrap();
    (s, c.conges.get(dossier).unwrap().clone())
}

fn acte(role: Role) -> Acte {
    Acte {
        date: d(2026, 4, 15),
        utilisateur: "u".to_owned(),
        role,
    }
}

/// Compte de g-0009 : période 2025-2026 reprise en entier (12 mois jusqu'en mai 2026 : 12 × 2,5 =
/// 30 jours ouvrables, × 5/6 = 25 jours ouvrés de droit ; `pris` jours déjà pris ; 37 200,00 €),
/// puis juillet 2026 refusé par la clôture : la période 2026-2027 est incomplète.
fn compte_periode_suivante_incomplete(
    p: &ParametrageConges,
    s: &Salarie,
    pris: &str,
) -> CompteConges {
    let mut c = conges::compte_vide(p);
    c.journal
        .reprendre_exercice(&RepriseExercice {
            date: d(2025, 6, 1),
            exercice: Exercice(2025),
            droit: r("25"),
            supplementaires: r("0"),
            pris: r(pris),
            couverture: paie_conges::Couverture {
                jusqu_a: Periode::new(2026, 5).unwrap(),
                cumul: paie_conges::CumulMois {
                    travail_effectif: Nombre(r("12")),
                    arret_non_professionnel: Nombre::zero(),
                    arret_avec_maintien: Nombre::zero(),
                },
            },
            motif: "reprise".to_owned(),
            auteur: "g".to_owned(),
        })
        .unwrap();
    c.remunerations
        .push(crate::serveur::depot::RemunerationReference {
            exercice: Exercice(2025),
            brut: m("37200.00"),
            arrets_non_professionnels: m("0.00"),
            origine: crate::serveur::depot::OrigineRemuneration::Reprise {
                jusqu_a: Periode::new(2026, 5).unwrap(),
                le: d(2025, 6, 1),
                par: "g".to_owned(),
                motif: "reprise".to_owned(),
            },
        });
    let texte = conges::acquerir_mois_clos(
        &mut c,
        p,
        calculateur().referentiel(),
        maintenant_test(),
        Periode::new(2026, 7).unwrap(),
        &s.entrees.contrat,
        Err("absence dans le mois".to_owned()),
    );
    assert!(texte.contains("acquisition de 2026-07 refusée"), "{texte}");
    assert!(c.refus_ouvert(Exercice(2026)).is_some());
    assert!(c.refus_ouvert(Exercice(2025)).is_none());
    c
}

/// Un compteur incomplet sur la période 2026-2027 (juillet refusé) ne bloque plus un congé pris sur
/// la période antérieure 2025-2026, close et complète : demandé, validé et payé par le bulletin.
/// Attendu recalculé depuis L. 3141-24 I : dixième = 37 200 × 0,1 × 5 / 25 = 744,00 € pour le
/// congé du 12 au 16/10/2026 (5 jours ouvrés), supérieur au maintien du II
/// (2 600 × 5 / 22 = 590,91 €, 22 jours ouvrés en octobre 2026).
#[test]
fn regle_conge_sur_periode_anterieure_complete_paye_malgre_periode_incomplete() {
    let (s, p) = donnees("gamma", "g-0009");
    let c = compte_periode_suivante_incomplete(&p, &s, "0");
    let periode = PeriodeConge {
        debut: d(2026, 10, 12),
        fin: d(2026, 10, 16),
        demi_debut: false,
        demi_fin: false,
    };
    let c = conges::soumettre(
        &c,
        &p,
        TypeConge::CongesPayes,
        periode,
        &acte(Role::Gestionnaire),
    )
    .unwrap();
    let c = conges::decider(&c, &p, 1, &Decision::ValiderEmployeur, &acte(Role::Manager)).unwrap();
    let c = conges::decider(
        &c,
        &p,
        1,
        &Decision::ValiderGestionnaire,
        &acte(Role::Gestionnaire),
    )
    .unwrap();
    let repris = reprise_conges::preparer(
        Periode::new(2026, 10).unwrap(),
        &s,
        Some(&c),
        Some(&p),
        calculateur().referentiel(),
    )
    .unwrap()
    .unwrap();
    let cp = repris.entrees.variables.conges_pris.unwrap();
    assert_eq!(cp.jours.valeur(), &r("5"));
    assert_eq!(cp.jours_droit.valeur(), &r("25"));
    assert_eq!(cp.remuneration_reference, m("37200.00"));
    assert_eq!(cp.remuneration_maintien, m("590.91"));
    let ind = paie_conges::indemnite(
        &paie_conges::ParametresIndemnite {
            fraction_indemnite: r("0.1"),
            prise_en_compte_arrets: r("0.8"),
            valeurs_non_validees: Vec::new(),
        },
        cp.jours.valeur(),
        cp.jours_droit.valeur(),
        &r("0"),
        &paie_conges::RemunerationsReference {
            reference: cp.remuneration_reference,
            arrets_non_professionnels: m("0.00"),
            maintien: cp.remuneration_maintien,
        },
    )
    .unwrap();
    assert_eq!(ind.indemnite, m("744.00"));
}

/// Le même congé, quand il déborde sur la période incomplète (23 jours déjà pris sur 25 : 2 jours
/// sur 2025-2026, 3 sur 2026-2027), est refusé à la saisie comme à la validation, et rien n'est
/// inscrit ; un congé sans solde reste possible.
#[test]
fn conge_impute_sur_une_periode_incomplete_refuse() {
    let (s, p) = donnees("gamma", "g-0009");
    let c = compte_periode_suivante_incomplete(&p, &s, "23");
    let periode = PeriodeConge {
        debut: d(2026, 10, 12),
        fin: d(2026, 10, 16),
        demi_debut: false,
        demi_fin: false,
    };
    let r_ = conges::soumettre(
        &c,
        &p,
        TypeConge::CongesPayes,
        periode,
        &acte(Role::Gestionnaire),
    );
    assert!(
        matches!(&r_, Err(conges::RefusConges::CompteurIncomplet { motif }) if motif.contains("2026-07")),
        "{r_:?}"
    );
    // Demande saisie avant le refus de juillet : la validation est refusée et le journal intact.
    let mut avant = c.clone();
    avant.acquisitions_refusees.clear();
    let saisie = conges::soumettre(
        &avant,
        &p,
        TypeConge::CongesPayes,
        periode,
        &acte(Role::Gestionnaire),
    )
    .unwrap();
    let mut saisie = conges::decider(
        &saisie,
        &p,
        1,
        &Decision::ValiderEmployeur,
        &acte(Role::Manager),
    )
    .unwrap();
    saisie.acquisitions_refusees = c.acquisitions_refusees.clone();
    let r_ = conges::decider(
        &saisie,
        &p,
        1,
        &Decision::ValiderGestionnaire,
        &acte(Role::Gestionnaire),
    );
    assert!(
        matches!(r_, Err(conges::RefusConges::CompteurIncomplet { .. })),
        "{r_:?}"
    );
    assert!(
        conges::soumettre(
            &c,
            &p,
            TypeConge::CongeSansSolde,
            periode,
            &acte(Role::Gestionnaire)
        )
        .is_ok()
    );
}

/// Reprise antérieure à l'entrée, L. 3141-3 (« chez le même employeur ») : une reprise ne compte pas plus de mois que
/// ceux que le contrat couvre. Entrée le 15/09/2026, période 2026-2027 reprise jusqu'en
/// novembre 2026 : septembre, octobre, novembre, soit 3 mois au plus (le mois d'entrée compté
/// entier, borne haute). 4 mois : refusé ; 3 mois (7,5 jours ouvrables → 8, × 5/6 ≈ 6,6667 jours
/// ouvrés au plus, 6,25 au moins) : accepté. Une reprise qui finit avant l'entrée est refusée.
#[test]
fn regle_reprise_bornee_par_l_entree_l3141_3() {
    let (_, p) = donnees("gamma", "g-0009");
    let params = conges::parametres_du_mois(
        calculateur().referentiel(),
        maintenant_test(),
        Periode::new(2026, 11).unwrap(),
    )
    .unwrap();
    let saisie = |mois: &str, jusqu_a: (u16, u8), droit: &str| conges::SaisieReprise {
        exercice: Exercice(2026),
        droit: r(droit),
        supplementaires: r("0"),
        pris: r("0"),
        mois_acquis: r(mois),
        jusqu_a: Periode::new(jusqu_a.0, jusqu_a.1).unwrap(),
        remuneration: m("6000.00"),
        arrets_non_professionnels: m("0.00"),
        motif: "reprise".to_owned(),
    };
    let vide = conges::compte_vide(&p);
    let entree = d(2026, 9, 15);
    let en_cours = Periode::new(2026, 12).unwrap();
    let a = acte(Role::Gestionnaire);
    let refus = conges::reprendre_exercice(
        &vide,
        &p,
        &params,
        en_cours,
        entree,
        &saisie("4", (2026, 11), "8.33"),
        &a,
    )
    .unwrap_err()
    .to_string();
    assert!(
        refus.contains("entre 0 et les 3 mois de la période couverts par le contrat"),
        "{refus}"
    );
    let ok = conges::reprendre_exercice(
        &vide,
        &p,
        &params,
        en_cours,
        entree,
        &saisie("3", (2026, 11), "6.25"),
        &a,
    );
    assert!(ok.is_ok(), "{ok:?}");
    let refus = conges::reprendre_exercice(
        &vide,
        &p,
        &params,
        en_cours,
        entree,
        &saisie("2", (2026, 8), "4.17"),
        &a,
    )
    .unwrap_err()
    .to_string();
    assert!(
        refus.contains("précède l'entrée du salarié le 15/09/2026"),
        "{refus}"
    );
}

const EPSILON_MARC: &str = "/dossiers/epsilon/salaries/e-0002/conges";

/// Relance après la déclaration tardive de la date d'ancienneté. PLAFOND Marc (Epsilon, Syntec,
/// jours ouvrés) : mai 2026 refusé faute de date. Une relance sans date reste refusée, rien ne
/// change. La date déclarée (01/05/2016 : 10 ans révolus au 01/05/2026, CCN 5.1, 2.) relance mai :
/// 11 mois repris + mai = 12 mois × 2,5 = 30 jours ouvrables (L. 3141-3) × 5/6 = 25 jours ouvrés,
/// moins les 22,92 repris = 2,08 jours ouvrés ; 2 jours ouvrés d'ancienneté. Le refus reste
/// visible avec sa régularisation.
#[tokio::test]
async fn regle_relance_de_mai_apres_la_date_d_anciennete() {
    let r_ = routeur_avec(vec![gestionnaire()]);
    let (_, avant) = get(&r_, EPSILON_MARC).await;
    assert!(texte(&avant).contains("Compteur incomplet pour la période 2025–2026"));
    assert!(texte(&avant).contains("Relancer l'acquisition"));
    let (s, _, page) = poster(
        &r_,
        &format!("{EPSILON_MARC}/regularisation"),
        &[
            ("mois", "2026-05"),
            ("mode", "relancer"),
            ("motif", "essai"),
        ],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(
        texte(&page).contains("date d'ancienneté du salarié non déclarée"),
        "{}",
        texte(&page)
    );
    let (_, inchange) = get(&r_, EPSILON_MARC).await;
    assert_eq!(texte(&inchange), texte(&avant));
    let (s, _, _) = poster(
        &r_,
        &format!("{EPSILON_MARC}/anciennete"),
        &[("date_anciennete", "2016-05-01")],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (_, page) = get(&r_, EPSILON_MARC).await;
    let t = texte(&page);
    assert!(!t.contains("Compteur incomplet"), "{t}");
    assert!(t.contains("Mois régularisés : 1"), "{t}");
    assert!(
        t.contains("Acquisition de mai 2026 sur parts déclarées (règle Catala) : acquisition relancée après la déclaration de la date d'ancienneté (01/05/2016)"),
        "{t}"
    );
    assert!(
        t.contains("Congés d'ancienneté Syntec, 10 an(s) au 01/05/2026"),
        "{t}"
    );
    // 22,92 + 2,08 + 2 = 27 acquis sur 2025-2026, 2,5 pris.
    assert!(t.contains("du 01/06/2025 au 31/05/2026 27 2,5 24,5"), "{t}");
    // Une seconde régularisation du même mois est refusée.
    let (s, _, page) = poster(
        &r_,
        &format!("{EPSILON_MARC}/regularisation"),
        &[
            ("mois", "2026-05"),
            ("mode", "relancer"),
            ("motif", "encore"),
        ],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(texte(&page).contains("aucune acquisition refusée à régulariser pour mai 2026"));
}

/// Régularisation d'un mois avec absence (Bêta, b-0005, novembre 2026 : arrêt maladie, refusé par
/// la clôture). Parts déclarées : un demi-mois de travail et un demi-mois d'arrêt non
/// professionnel avec maintien de salaire conventionnel. Attendu (CCN Syntec 5.5 : l'arrêt avec
/// maintien compte comme du travail effectif ; L. 3141-3, L. 3141-7) : cumul de la période
/// 2026-2027 avant novembre, 5 mois (juin à octobre) → 12,5 → 13 jours ouvrables × 5/6 = 65/6 ;
/// après, 5,5 + 0,5 = 6 mois → 15 jours ouvrables × 5/6 = 12,5 ; novembre acquiert
/// 12,5 − 65/6 = 5/3 ≈ 1,6667 jour ouvré. Refus de saisie : motif vide, part hors de [0, 1],
/// relance sans parts établies, mode inconnu ; rien n'est inscrit.
#[tokio::test]
async fn regle_regularisation_d_un_mois_avec_arret_ccn_5_5() {
    let r_ = routeur_avec(vec![gestionnaire()]);
    let (s, _, _) = poster(&r_, "/dossiers/beta/cloture", &[], true).await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let base = "/dossiers/beta/salaries/b-0005/conges";
    let (_, avant) = get(&r_, base).await;
    let t = texte(&avant);
    assert!(t.contains("novembre 2026 non acquis"), "{t}");
    assert!(t.contains("Régulariser novembre 2026"), "{t}");
    assert!(!t.contains("Relancer l'acquisition"), "{t}");
    let champs = |travail: &'static str, motif: &'static str| {
        [
            ("mois", "2026-11"),
            ("mode", "declarer"),
            ("travail_effectif", travail),
            ("arret_non_professionnel", "0,5"),
            ("arret_avec_maintien", "0,5"),
            ("motif", motif),
        ]
    };
    for (corps, statut, motif) in [
        (
            champs("0,5", " ").to_vec(),
            StatusCode::CONFLICT,
            "exige un motif",
        ),
        (
            vec![
                ("mois", "2026-11"),
                ("mode", "declarer"),
                ("travail_effectif", "0"),
                ("arret_non_professionnel", "0"),
                ("arret_avec_maintien", "0"),
                ("motif", " "),
            ],
            StatusCode::CONFLICT,
            "exige un motif",
        ),
        (
            champs("1,5", "arrêt").to_vec(),
            StatusCode::CONFLICT,
            "entre 0 et 1",
        ),
        (
            vec![("mois", "2026-11"), ("mode", "relancer"), ("motif", "x")],
            StatusCode::CONFLICT,
            "la clôture n'a pas établi les parts de novembre 2026",
        ),
        (
            vec![("mois", "2026-11"), ("mode", "autre"), ("motif", "x")],
            StatusCode::BAD_REQUEST,
            "mode inconnu",
        ),
        (
            champs("trois", "arrêt").to_vec(),
            StatusCode::BAD_REQUEST,
            "nombre illisible",
        ),
    ] {
        let (s, _, page) = poster(&r_, &format!("{base}/regularisation"), &corps, true).await;
        assert_eq!(s, statut, "{motif}");
        assert!(texte(&page).contains(motif), "{motif} : {}", texte(&page));
    }
    let (_, inchange) = get(&r_, base).await;
    assert_eq!(texte(&inchange), t);
    let (s, _, _) = poster(
        &r_,
        &format!("{base}/regularisation"),
        &champs("0,5", "arrêt du 16 au 30/11 avec maintien Syntec"),
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (_, page) = get(&r_, base).await;
    let t = texte(&page);
    assert!(!t.contains("Compteur incomplet"), "{t}");
    assert!(
        t.contains("Acquisition de novembre 2026 sur parts déclarées (règle Catala) : arrêt du 16 au 30/11 avec maintien Syntec ≈ 1,6667"),
        "{t}"
    );
    assert!(t.contains("Mois régularisés : 1"), "{t}");
    verifier_accessibilite(base, &page);
}

/// La régularisation est réservée au cabinet (gestionnaire, responsable) : employeur, salarié et
/// manager reçoivent 403, l'envoi sans jeton CSRF aussi, et rien ne change ; le formulaire n'est
/// pas montré à l'employeur. Contrôle positif : le gestionnaire, même route, même corps.
#[tokio::test]
async fn regularisation_roles_et_csrf() {
    let corps = [
        ("mois", "2026-05"),
        ("mode", "relancer"),
        ("motif", "relance"),
    ];
    let uri = format!("{EPSILON_MARC}/regularisation");
    for h in [
        employeur("epsilon"),
        Habilitation::Salarie {
            cabinet: C,
            dossier: "epsilon".to_owned(),
            salarie: "e-0002".to_owned(),
        },
        Habilitation::Manager {
            cabinet: C,
            dossier: "epsilon".to_owned(),
            equipe: vec!["e-0002".to_owned()],
        },
    ] {
        let r_ = routeur_avec(vec![h]);
        let (s, _, _) = poster(&r_, &uri, &corps, true).await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }
    let r_ = routeur_avec(vec![employeur("epsilon")]);
    let (_, page) = get(&r_, EPSILON_MARC).await;
    assert!(!page.contains("/regularisation"));
    let r_ = routeur_avec(vec![gestionnaire()]);
    let (s, _, _) = poster(&r_, &uri, &corps, false).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (_, page) = get(&r_, EPSILON_MARC).await;
    assert!(texte(&page).contains("Compteur incomplet pour la période 2025–2026"));
    assert!(page.contains("/regularisation"));
    // Formulaires de régularisation et de relance : champs étiquetés, titres, tableaux.
    verifier_accessibilite(EPSILON_MARC, &page);
    // Contrôle positif : le gestionnaire passe la garde (refus métier : date toujours absente).
    let (s, _, _) = poster(&r_, &uri, &corps, true).await;
    assert_eq!(s, StatusCode::CONFLICT);
}

/// Isolation : le gestionnaire d'un autre cabinet reçoit 404 sur la régularisation d'un salarié de
/// la démonstration et rien ne change ; contrôle positif : la même route sur son propre dossier
/// (`omega`, copie de `delta`) passe la garde et répond par le refus métier (aucun mois refusé).
#[tokio::test]
async fn tenant_regularisation_d_un_autre_cabinet() {
    let autre = routeur_avec(vec![Habilitation::Gestionnaire {
        cabinet: AUTRE_CABINET,
    }]);
    let corps = [
        ("mois", "2026-05"),
        ("mode", "relancer"),
        ("motif", "intrusion"),
    ];
    let (s, _, _) = poster(
        &autre,
        &format!("{EPSILON_MARC}/regularisation"),
        &corps,
        true,
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let demo_ = routeur_avec(vec![gestionnaire()]);
    let (_, page) = get(&demo_, EPSILON_MARC).await;
    assert!(texte(&page).contains("Compteur incomplet pour la période 2025–2026"));
    let (s, _, page) = poster(
        &autre,
        "/dossiers/omega/salaries/d-0004/conges/regularisation",
        &corps,
        true,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(texte(&page).contains("aucune acquisition refusée à régulariser"));
}

/// Les parts établies par la clôture d'un mois d'entrée et la régularisation sont des données du
/// compte : elles passent par le document chiffré du dépôt PostgreSQL. Aller-retour exact de la
/// forme stockée (refus ouvert, refus régularisé), et refus de l'ancienne forme non rattachée.
#[test]
fn compte_avec_refus_aller_retour() {
    use crate::serveur::documents::CompteStocke;
    let (s, p) = donnees("gamma", "g-0009");
    let mut c = compte_periode_suivante_incomplete(&p, &s, "0");
    let mut regularise = c.acquisitions_refusees[0].clone();
    regularise.mois = Periode::new(2026, 8).unwrap();
    regularise.parts = Some(PartsMois::travail(Nombre(r("13/24"))));
    regularise.regularisation = Some(crate::serveur::depot::Regularisation {
        le: d(2026, 12, 23),
        par: "g".to_owned(),
        motif: "motif".to_owned(),
        parts: PartsMois::travail(Nombre(r("1/2"))),
        jours: Nombre(r("5/4")),
    });
    c.acquisitions_refusees.push(regularise);
    let json = serde_json::to_vec(&CompteStocke::depuis(&c)).unwrap();
    let relu: CompteStocke = serde_json::from_slice(&json).unwrap();
    let relu = relu.vers(c.version).unwrap();
    assert!(relu == c);
    let mut valeur: serde_json::Value = serde_json::from_slice(&json).unwrap();
    valeur["acquisition_refusee"] = serde_json::Value::String("ancien".to_owned());
    let ancien: CompteStocke = serde_json::from_value(valeur).unwrap();
    assert!(ancien.vers(0).is_err());
}
