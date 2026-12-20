//! Reprise des congés validés dans le bulletin et clôture mensuelle.
//!
//! Sources des attendus (calculés à la main, sans le serveur ni `paie-conges`) : C. trav.
//! L. 3141-3, L. 3141-5, L. 3141-7, L. 3141-24 (base LEGI de la DILA, mises à jour jusqu'au
//! 18/12/2026, `fixtures/sources/regles/legi-articles.txt`, consultée le 20/12/2026) ; CCN Syntec
//! art. 5.1 (base KALI, `fixtures/sources/regles/kali-syntec-articles.txt`) ; bulletins de
//! référence 07 et 08 (`tests/golden/cas/`).

use std::collections::BTreeMap;

use super::*;
use crate::serveur::calcul::Issue;
use crate::serveur::cloture::{self, ActeCloture, RefusCloture};
use crate::serveur::depot::{
    Cloture, CompteConges, OrigineRemuneration, ParametrageConges, RemunerationReference, Salarie,
};
use crate::serveur::reprise_conges;
use paie_conges::{Exercice, RepriseExercice};
use paie_moteur::{Absence, NatureAbsence, Nombre, TempsTravail};
use paie_types::{Montant, Periode};

fn tenant() -> Tenant {
    Tenant::nouveau(C, UtilisateurId::nouveau(UTILISATEUR_DEMO).unwrap())
}

fn d(a: i32, m: u8, j: u8) -> Date {
    Date::from_calendar_date(a, Month::try_from(m).unwrap(), j).unwrap()
}

fn r(s: &str) -> num_rational::BigRational {
    paie_referentiel::rationnel(s).unwrap()
}

fn m(s: &str) -> Montant {
    s.parse().unwrap()
}

/// Données d'un salarié de la démonstration : dossier, salarié, compte, paramétrage.
fn donnees(
    dossier: &str,
    salarie: &str,
) -> (
    crate::serveur::depot::Dossier,
    Salarie,
    CompteConges,
    ParametrageConges,
) {
    let c = cabinet();
    let (dos, sal) = c
        .dossiers
        .iter()
        .find(|(x, _)| x.code == dossier)
        .unwrap()
        .clone();
    let s = sal.into_iter().find(|x| x.code == salarie).unwrap();
    let compte = c
        .comptes
        .get(&(dossier.to_owned(), salarie.to_owned()))
        .unwrap()
        .clone();
    let p = c.conges.get(dossier).unwrap().clone();
    (dos, s, compte, p)
}

fn preparer(
    periode: Periode,
    s: &Salarie,
    c: &CompteConges,
    p: &ParametrageConges,
) -> Result<Option<Salarie>, String> {
    reprise_conges::preparer(periode, s, Some(c), Some(p), calculateur().referentiel())
}

// ---------- Reprise dans le bulletin ----------

/// Le congé validé de la démonstration devient exactement les variables de congés des bulletins
/// de référence 07 et 08 (dont les montants ont été recalculés à la main) :
/// - cas 07 : 5 jours du 12 au 16/10/2026 sur 25 jours de droit (le jour d'ancienneté repris ne
///   dilue pas le dixième, L. 3141-24 I dernier alinéa), 37 200,00 € de référence, maintien
///   2 600 × 5 / 22 jours ouvrés d'octobre = 590,909… → 590,91 ;
/// - cas 08 : 10 jours du 06 au 20/07/2026 (14/07 chômé), 30 000,00 €, maintien
///   3 000 × 10 / 22 = 1 363,636… → 1 363,64.
#[test]
fn regle_reprise_conges_reproduit_les_bulletins_de_reference_07_et_08() {
    for (dossier, salarie, cas, du, au) in [
        (
            "gamma",
            "g-0009",
            "07-conges-dixieme",
            d(2026, 10, 12),
            d(2026, 10, 16),
        ),
        (
            "epsilon",
            "e-0001",
            "08-conges-maintien",
            d(2026, 7, 6),
            d(2026, 7, 20),
        ),
    ] {
        let (dos, s, c, p) = donnees(dossier, salarie);
        assert!(s.entrees.variables.conges_pris.is_none(), "{cas}");
        let repris = preparer(dos.periode, &s, &c, &p).unwrap().unwrap();
        let (golden, _) = demo::lire_cas(cas).unwrap();
        assert_eq!(
            repris.entrees.variables.conges_pris, golden.variables.conges_pris,
            "{cas}"
        );
        assert_eq!(repris.entrees, golden, "{cas} : entrées entières");
        assert_eq!(repris.conge, Some((du, au)), "{cas}");
    }
}

/// Le bulletin de la démonstration avec le congé repris : mêmes montants que le cas 07 (net à
/// payer 2 043,88 €, indemnité 744,00 €, absence −590,91 €) et la mention des dates du congé.
#[tokio::test]
async fn conges_valide_produit_le_bulletin() {
    let r = routeur_avec(vec![gestionnaire(), employeur("gamma")]);
    calculer_gamma(&r).await;
    let (s, page) = get(&r, "/dossiers/gamma/salaries/g-0009/bulletin").await;
    assert_eq!(s, StatusCode::OK);
    let t = texte(&page);
    for attendu in ["744,00", "590,91", "2 043,88", "12/10/2026", "16/10/2026"] {
        assert!(t.contains(attendu), "{attendu} absent : {t}");
    }
}

/// Parcours complet par l'interface : un congé payé saisi puis validé par l'employeur et le
/// gestionnaire produit le bulletin (contrôle positif du refus d'avant : la même saisie, avec une
/// période de référence incomplète, est refusée à l'étape « congés »).
#[tokio::test]
async fn conges_saisi_valide_puis_paye_par_le_bulletin() {
    for complet in [true, false] {
        let mut c = cabinet();
        let p = c.conges.get("gamma").unwrap().clone();
        let mut compte = conges::compte_vide(&p);
        compte.date_anciennete = Some(d(2020, 2, 3));
        compte
            .journal
            .reprendre_exercice(&RepriseExercice {
                date: d(2025, 6, 1),
                exercice: Exercice(2025),
                droit: r("25"),
                supplementaires: r("0"),
                pris: r("0"),
                motif: "reprise".to_owned(),
                auteur: "g".to_owned(),
            })
            .unwrap();
        compte.remunerations.push(RemunerationReference {
            exercice: Exercice(2025),
            brut: m("37200.00"),
            arrets_non_professionnels: m("0.00"),
            origine: OrigineRemuneration::Reprise {
                jusqu_a: Periode::new(2026, if complet { 5 } else { 4 }).unwrap(),
                le: d(2025, 6, 1),
                par: "g".to_owned(),
                motif: "reprise".to_owned(),
            },
        });
        c.comptes
            .insert(("gamma".to_owned(), "g-0009".to_owned()), compte);
        let r = routeur(
            etat(DepotMemoire::avec(vec![c])),
            auth_habilitations(vec![gestionnaire(), employeur("gamma")]),
            garde_locale(),
        );
        let base = "/dossiers/gamma/salaries/g-0009/conges";
        let (s, _, _) = poster(
            &r,
            &format!("{base}/demandes"),
            &[
                ("type_conge", "conges_payes"),
                ("du", "2026-10-12"),
                ("au", "2026-10-16"),
            ],
            true,
        )
        .await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        for decision in ["valider-employeur", "valider-gestionnaire"] {
            let (s, _, _) = poster(&r, &format!("{base}/demandes/1/{decision}"), &[], true).await;
            assert_eq!(s, StatusCode::SEE_OTHER, "{decision}");
        }
        calculer_gamma(&r).await;
        let (s, page) = get(&r, "/dossiers/gamma/salaries/g-0009/bulletin").await;
        if complet {
            assert_eq!(s, StatusCode::OK);
            assert!(texte(&page).contains("744,00"));
        } else {
            assert_eq!(s, StatusCode::CONFLICT);
            let t = texte(&page);
            assert!(t.contains("calcul refusé à l'étape « congés »"), "{t}");
            assert!(t.contains("mai 2026"), "{t}");
        }
    }
}

/// Échec fermé, un motif par cas non couvert : chaque variante du cas 07 est refusée.
#[test]
fn reprise_conges_cas_non_couverts_refuses() {
    let (dos, s, c, p) = donnees("gamma", "g-0009");
    let refus = |s: &Salarie, c: &CompteConges, p: &ParametrageConges, motif: &str| match preparer(
        dos.periode,
        s,
        c,
        p,
    ) {
        Err(m) => assert!(m.contains(motif), "« {motif} » absent de : {m}"),
        autre => panic!("refus attendu ({motif}), obtenu {autre:?}"),
    };
    let mut x = s.clone();
    x.entrees.contrat.temps_travail = TempsTravail::Heures {
        heures_mensuelles: Nombre(r("104")),
        temps_partiel: true,
        proratiser_plafond: true,
    };
    refus(&x, &c, &p, "temps partiel");
    let mut x = s.clone();
    x.entrees.contrat.temps_travail = TempsTravail::ForfaitJours {
        jours_annuels: Nombre(r("218")),
    };
    refus(&x, &c, &p, "forfait en jours");
    let mut x = s.clone();
    x.entrees.variables.absences.push(Absence {
        nature: NatureAbsence::NonRemuneree,
        unites: Nombre(r("7")),
    });
    refus(&x, &c, &p, "absence");
    let (golden, _) = demo::lire_cas("07-conges-dixieme").unwrap();
    let mut x = s.clone();
    x.entrees.variables.conges_pris = golden.variables.conges_pris;
    refus(&x, &c, &p, "deux sources");
    let mut q = p.clone();
    q.config.unite = paie_conges::UniteJours::Ouvrables;
    refus(&s, &c, &q, "jours ouvrables");
    let mut q = p.clone();
    q.annees_calendrier.remove(&2026);
    refus(&s, &c, &q, "calendrier");
    // Rémunérations : absentes, reprise jusqu'en avril (mai manque), mai clos mais non cumulé,
    // mai compté deux fois, deux reprises.
    let mut k = c.clone();
    k.remunerations.clear();
    refus(&s, &k, &p, "incomplètes");
    let reprise_avril = |k: &mut CompteConges| {
        if let OrigineRemuneration::Reprise { jusqu_a, .. } = &mut k.remunerations[0].origine {
            *jusqu_a = Periode::new(2026, 4).unwrap();
        }
    };
    let mut k = c.clone();
    reprise_avril(&mut k);
    refus(&s, &k, &p, "mai 2026");
    let cloture_mai = |refus: Option<String>| RemunerationReference {
        exercice: Exercice(2025),
        brut: m("3100.00"),
        arrets_non_professionnels: m("0.00"),
        origine: OrigineRemuneration::Cloture {
            mois: Periode::new(2026, 5).unwrap(),
            refus,
        },
    };
    let mut k = c.clone();
    reprise_avril(&mut k);
    k.remunerations.push(cloture_mai(Some("prime".to_owned())));
    refus(&s, &k, &p, "n'a pas été retenue");
    let mut k = c.clone();
    k.remunerations.push(cloture_mai(None));
    refus(&s, &k, &p, "deux fois");
    let mut k = c.clone();
    let doublon = k.remunerations[0].clone();
    k.remunerations.push(doublon);
    refus(&s, &k, &p, "plusieurs reprises");
    // Entrée le 15/09/2025 : juin à août ne comptent pas, septembre doit être couvert. Clôtures
    // d'octobre 2025 à mai 2026 sans septembre : refus nommant septembre ; avec septembre : complet.
    let clotures = |depuis: u8| -> Vec<RemunerationReference> {
        let mut v = Vec::new();
        let mut p = Periode::new(2025, depuis).unwrap();
        while p <= Periode::new(2026, 5).unwrap() {
            v.push(RemunerationReference {
                exercice: Exercice(2025),
                brut: m("2600.00"),
                arrets_non_professionnels: m("0.00"),
                origine: OrigineRemuneration::Cloture {
                    mois: p,
                    refus: None,
                },
            });
            p = p.suivante().unwrap();
        }
        v
    };
    let mut x = s.clone();
    x.entrees.contrat.date_debut = d(2025, 9, 15);
    let mut k = c.clone();
    k.remunerations = clotures(10);
    refus(&x, &k, &p, "septembre 2025");
    k.remunerations = clotures(9);
    let repris = preparer(dos.periode, &x, &k, &p).unwrap().unwrap();
    assert_eq!(
        repris
            .entrees
            .variables
            .conges_pris
            .unwrap()
            .remuneration_reference,
        m("23400.00")
    );
    // Contrôle positif : reprise jusqu'en avril + mai clos et cumulé = complet, et la référence
    // devient 37 200 + 3 100 = 40 300,00 €.
    let mut k = c.clone();
    reprise_avril(&mut k);
    k.remunerations.push(cloture_mai(None));
    let repris = preparer(dos.periode, &s, &k, &p).unwrap().unwrap();
    assert_eq!(
        repris
            .entrees
            .variables
            .conges_pris
            .unwrap()
            .remuneration_reference,
        m("40300.00")
    );
}

/// Échec fermé sur la période de référence : jours pris sur la période en cours (le dixième n'est
/// pas connu), jours pris sur deux périodes dans le même mois (le moteur ne lit qu'un lot),
/// deux demandes dans le mois, congé sans solde et événement familial.
#[test]
fn reprise_conges_periode_de_reference_et_types() {
    let (dos, s, _, p) = donnees("gamma", "g-0009");
    let acte = |role| Acte {
        date: d(2026, 9, 1),
        utilisateur: "u".to_owned(),
        role,
    };
    let conge = |du: Date, au: Date| PeriodeConge {
        debut: du,
        fin: au,
        demi_debut: false,
        demi_fin: false,
    };
    let valider = |c: &CompteConges, t: TypeConge, du: Date, au: Date| {
        let c = conges::soumettre(c, &p, t, conge(du, au), &acte(Role::Gestionnaire)).unwrap();
        let id = c.demandes.last().unwrap().demande.id;
        let c = conges::decider(
            &c,
            &p,
            id,
            &Decision::ValiderEmployeur,
            &acte(Role::Manager),
        )
        .unwrap();
        conges::decider(
            &c,
            &p,
            id,
            &Decision::ValiderGestionnaire,
            &acte(Role::Gestionnaire),
        )
        .unwrap()
    };
    let reprise = |pris: &str| {
        let mut c = conges::compte_vide(&p);
        c.journal
            .reprendre_exercice(&RepriseExercice {
                date: d(2025, 6, 1),
                exercice: Exercice(2025),
                droit: r("25"),
                supplementaires: r("0"),
                pris: r(pris),
                motif: "reprise".to_owned(),
                auteur: "g".to_owned(),
            })
            .unwrap();
        c.remunerations.push(RemunerationReference {
            exercice: Exercice(2025),
            brut: m("37200.00"),
            arrets_non_professionnels: m("0.00"),
            origine: OrigineRemuneration::Reprise {
                jusqu_a: Periode::new(2026, 5).unwrap(),
                le: d(2025, 6, 1),
                par: "g".to_owned(),
                motif: "reprise".to_owned(),
            },
        });
        c
    };
    let refus = |c: &CompteConges, motif: &str| match preparer(dos.periode, &s, c, &p) {
        Err(m) => assert!(m.contains(motif), "« {motif} » absent de : {m}"),
        autre => panic!("refus attendu ({motif}), obtenu {autre:?}"),
    };
    // Période 2025 entièrement prise : les jours d'octobre tombent sur 2026, en cours.
    let mut c = reprise("25");
    c.journal
        .regulariser(d(2026, 6, 1), Exercice(2026), r("10"), "acquis", "g")
        .unwrap();
    let c1 = valider(&c, TypeConge::CongesPayes, d(2026, 10, 12), d(2026, 10, 16));
    refus(&c1, "période de référence en cours");
    // 2 jours restent sur 2025 : 2 sur 2025, 3 sur 2026 dans le même mois.
    let mut c = reprise("23");
    c.journal
        .regulariser(d(2026, 6, 1), Exercice(2026), r("10"), "acquis", "g")
        .unwrap();
    let c2 = valider(&c, TypeConge::CongesPayes, d(2026, 10, 12), d(2026, 10, 16));
    refus(&c2, "deux périodes de référence");
    // Deux demandes de congés payés dans le mois.
    let c3 = valider(
        &reprise("0"),
        TypeConge::CongesPayes,
        d(2026, 10, 5),
        d(2026, 10, 6),
    );
    let c3 = valider(
        &c3,
        TypeConge::CongesPayes,
        d(2026, 10, 12),
        d(2026, 10, 13),
    );
    refus(&c3, "plusieurs demandes");
    // Autres types de congé.
    let c4 = valider(
        &reprise("0"),
        TypeConge::CongeSansSolde,
        d(2026, 10, 12),
        d(2026, 10, 13),
    );
    refus(&c4, "absence non rémunérée");
    let c5 = valider(
        &reprise("0"),
        TypeConge::EvenementFamilial,
        d(2026, 10, 12),
        d(2026, 10, 12),
    );
    refus(&c5, "événement familial");
    // Contrôle positif : une seule demande sur 2025 close et complète.
    let c6 = valider(
        &reprise("0"),
        TypeConge::CongesPayes,
        d(2026, 10, 12),
        d(2026, 10, 13),
    );
    assert!(preparer(dos.periode, &s, &c6, &p).unwrap().is_some());
}

// ---------- Clôture mensuelle ----------

/// Clôture d'Epsilon (juillet 2026) : acquisition de juillet et cumul du brut.
/// - CONGÉ Léa (e-0001) : juin acquis au chargement (1 mois : 2,5 jours ouvrables → 3 par
///   l'entier supérieur de L. 3141-7, × 5/6 = 2,5 jours ouvrés) ; juillet, mois entier avec congés
///   payés (L. 3141-5 1°) : 2 mois = 5 jours ouvrables (entier) × 5/6 = 25/6 ; acquis en juillet
///   25/6 − 5/2 = 5/3 ≈ 1,6667 ; brut du cas 08 cumulé (3 000,00 € : salaire, absence et indemnité
///   de congés payés, L. 3141-24 I 1°) sur 2026-2027.
/// - PLAFOND Marc (e-0002) : compteur incomplet, aucune acquisition ; 18 000,00 € cumulés.
#[tokio::test]
async fn cloture_acquiert_cumule_et_fige() {
    let depot = DepotMemoire::avec(vec![cabinet()]);
    let r = routeur(
        etat(depot),
        auth_habilitations(vec![gestionnaire()]),
        garde_locale(),
    );
    let (avant, _) = get(&r, "/dossiers/epsilon/controle").await;
    assert_eq!(avant, StatusCode::OK);
    let (s, _, _) = poster(&r, "/dossiers/epsilon/cloture", &[], true).await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (_, page) = get(&r, "/dossiers/epsilon/controle").await;
    let t = texte(&page);
    assert!(t.contains("Période close le 20/12/2026"), "{t}");
    assert!(
        t.contains("≈ 1,6667 jour(s) acquis pour juillet 2026"),
        "{t}"
    );
    assert!(
        t.contains("Rémunération de référence 2026–2027 : 3 000,00 € cumulés"),
        "{t}"
    );
    assert!(t.contains("compteur incomplet, aucune acquisition"), "{t}");
    assert!(
        t.contains("Rémunération de référence 2026–2027 : 18 000,00 € cumulés"),
        "{t}"
    );
    assert!(!t.contains("Bulletin différent de celui clos"), "{t}");
    let (_, page) = get(&r, "/dossiers/epsilon/salaries/e-0001/conges").await;
    let t = texte(&page);
    assert!(t.contains("Acquisition de juillet 2026"), "{t}");
    assert!(t.contains("Clôture de juillet 2026"), "{t}");
    // Non rejouable : la seconde clôture est refusée et ne change rien.
    let (s, _, page) = poster(&r, "/dossiers/epsilon/cloture", &[], true).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(texte(&page).contains("déjà close depuis le 20/12/2026"));
    let (_, page) = get(&r, "/dossiers/epsilon/salaries/e-0001/conges").await;
    assert_eq!(
        texte(&page).matches("Acquisition de juillet 2026").count(),
        1
    );
}

/// La période close est figée : un congé qui touche juillet 2026 ne peut plus être saisi
/// (contrôle positif : la même saisie passe avant la clôture).
#[tokio::test]
async fn cloture_fige_les_conges_du_mois() {
    for close in [false, true] {
        let r = routeur_avec(vec![gestionnaire()]);
        if close {
            let (s, _, _) = poster(&r, "/dossiers/epsilon/cloture", &[], true).await;
            assert_eq!(s, StatusCode::SEE_OTHER);
        }
        let (s, _, page) = poster(
            &r,
            "/dossiers/epsilon/salaries/e-0002/conges/demandes",
            &[
                ("type_conge", "evenement_familial"),
                ("du", "2026-07-30"),
                ("au", "2026-07-30"),
            ],
            true,
        )
        .await;
        if close {
            assert_eq!(s, StatusCode::CONFLICT);
            assert!(texte(&page).contains("la paie de juillet 2026 est close"));
        } else {
            assert_eq!(s, StatusCode::SEE_OTHER);
        }
        // Une décision sur un congé du mois clos est refusée pour ce motif (avant la clôture, la
        // machine à états la refuse pour un autre : le congé a commencé).
        let (s, _, page) = poster(
            &r,
            "/dossiers/epsilon/salaries/e-0001/conges/demandes/1/annuler",
            &[],
            true,
        )
        .await;
        assert_eq!(s, StatusCode::CONFLICT);
        assert_eq!(
            texte(&page).contains("la paie de juillet 2026 est close"),
            close
        );
    }
}

/// Une paie incomplète ne se clôt pas : Alpha (calcul de DÉMO Daniel refusé, taux AT/MP absent)
/// et Gamma (saisie en cours). Rien n'est écrit.
#[tokio::test]
async fn cloture_refusee_si_paie_incomplete() {
    let r = routeur_avec(vec![gestionnaire()]);
    let (s, _, page) = poster(&r, "/dossiers/alpha/cloture", &[], true).await;
    assert_eq!(s, StatusCode::CONFLICT);
    let t = texte(&page);
    assert!(t.contains("on ne fige pas une paie incomplète"), "{t}");
    assert!(t.contains("DÉMO Daniel"), "{t}");
    let (s, _, page) = poster(&r, "/dossiers/gamma/cloture", &[], true).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(texte(&page).contains("saisie en cours"));
    let (_, page) = get(&r, "/dossiers/alpha/controle").await;
    assert!(!texte(&page).contains("Période close"));
}

/// Rôles : seuls le gestionnaire et le responsable du cabinet clôturent. L'employeur, le salarié
/// et le manager du dossier reçoivent 403 ; rien n'est écrit. Jeton CSRF exigé.
#[tokio::test]
async fn cloture_roles_et_csrf() {
    for h in [
        employeur("epsilon"),
        Habilitation::Salarie {
            cabinet: C,
            dossier: "epsilon".to_owned(),
            salarie: "e-0001".to_owned(),
        },
        Habilitation::Manager {
            cabinet: C,
            dossier: "epsilon".to_owned(),
            equipe: vec!["e-0001".to_owned()],
        },
    ] {
        let r = routeur_avec(vec![h.clone()]);
        let (s, _, _) = poster(&r, "/dossiers/epsilon/cloture", &[], true).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{h:?}");
    }
    let r = routeur_avec(vec![gestionnaire()]);
    assert_eq!(
        poster(&r, "/dossiers/epsilon/cloture", &[], false).await.0,
        StatusCode::FORBIDDEN
    );
    let (_, page) = get(&r, "/dossiers/epsilon/controle").await;
    assert!(!texte(&page).contains("Période close"));
    let r = routeur_avec(vec![Habilitation::Responsable { cabinet: C }]);
    assert_eq!(
        poster(&r, "/dossiers/epsilon/cloture", &[], true).await.0,
        StatusCode::SEE_OTHER
    );
}

/// Isolation : le gestionnaire d'un autre cabinet ne clôt pas un dossier de la démonstration
/// (404, comme un dossier inexistant).
#[tokio::test]
async fn tenant_cloture_autre_cabinet_introuvable() {
    let autre = routeur_avec(vec![Habilitation::Gestionnaire {
        cabinet: AUTRE_CABINET,
    }]);
    assert_eq!(
        poster(&autre, "/dossiers/epsilon/cloture", &[], true)
            .await
            .0,
        StatusCode::NOT_FOUND
    );
}

/// Contrôle positif : chaque cabinet clôt son propre dossier par la même route (Omega, copie de
/// Delta : heures supplémentaires, brut non cumulé dans la rémunération de référence).
#[tokio::test]
async fn tenant_cloture_controle_positif() {
    let autre = routeur_avec(vec![Habilitation::Gestionnaire {
        cabinet: AUTRE_CABINET,
    }]);
    assert_eq!(
        poster(&autre, "/dossiers/omega/cloture", &[], true).await.0,
        StatusCode::SEE_OTHER
    );
    let (_, page) = get(&autre, "/dossiers/omega/controle").await;
    let t = texte(&page);
    assert!(t.contains("Période close"), "{t}");
    assert!(t.contains("mois non cumulé"), "{t}");
    let demo_ = routeur_avec(vec![gestionnaire()]);
    assert_eq!(
        poster(&demo_, "/dossiers/epsilon/cloture", &[], true)
            .await
            .0,
        StatusCode::SEE_OTHER
    );
}

/// Le dépôt cloisonne `clotures` et `cloturer` : le contexte d'un autre cabinet répond
/// « introuvable » et n'écrit rien ; contrôle positif avec le bon cabinet.
#[tokio::test]
async fn tenant_depot_clotures() {
    let depot = DepotMemoire::avec(vec![cabinet(), autre_cabinet()]);
    let u = || UtilisateurId::nouveau(UTILISATEUR_DEMO).unwrap();
    let autre = Tenant::nouveau(AUTRE_CABINET, u());
    let demo_ = Tenant::nouveau(C, u());
    let cloture = Cloture {
        periode: Periode::new(2026, 7).unwrap(),
        le: d(2026, 12, 20),
        par: "u".to_owned(),
        salaries: Vec::new(),
    };
    assert!(matches!(
        depot.clotures(&autre, "epsilon").await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert!(matches!(
        depot
            .cloturer(&autre, "epsilon", cloture.clone(), Vec::new())
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    let compte = depot
        .compte_conges(&demo_, "epsilon", "e-0001")
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(
        depot
            .cloturer(
                &autre,
                "omega",
                cloture.clone(),
                vec![("e-0001".to_owned(), compte.clone())]
            )
            .await,
        Err(ErreurDepot::Introuvable { .. })
    ));
    assert!(depot.clotures(&autre, "omega").await.unwrap().is_empty());
    // Contrôle positif.
    assert!(depot.clotures(&demo_, "epsilon").await.unwrap().is_empty());
    depot
        .cloturer(
            &demo_,
            "epsilon",
            cloture.clone(),
            vec![("e-0001".to_owned(), compte.clone())],
        )
        .await
        .unwrap();
    assert_eq!(
        depot.clotures(&demo_, "epsilon").await.unwrap(),
        vec![cloture]
    );
    assert_eq!(
        depot
            .compte_conges(&demo_, "epsilon", "e-0001")
            .await
            .unwrap()
            .unwrap()
            .version,
        compte.version + 1
    );
}

/// Atomicité : un compte périmé ou une période déjà close font refuser toute la clôture ; ni la
/// clôture ni aucun compte ne sont écrits.
#[tokio::test]
async fn cloture_atomique_et_unique() {
    let depot = DepotMemoire::avec(vec![cabinet()]);
    let t = tenant();
    let lire = |s: &'static str| {
        let depot = &depot;
        let t = t.clone();
        async move {
            depot
                .compte_conges(&t, "epsilon", s)
                .await
                .unwrap()
                .unwrap()
        }
    };
    let (a, b) = (lire("e-0001").await, lire("e-0002").await);
    let mut perime = b.clone();
    perime.version += 7;
    let cloture = Cloture {
        periode: Periode::new(2026, 7).unwrap(),
        le: d(2026, 12, 20),
        par: "u".to_owned(),
        salaries: Vec::new(),
    };
    let r = depot
        .cloturer(
            &t,
            "epsilon",
            cloture.clone(),
            vec![
                ("e-0001".to_owned(), a.clone()),
                ("e-0002".to_owned(), perime),
            ],
        )
        .await;
    assert!(matches!(r, Err(ErreurDepot::Concurrence { .. })), "{r:?}");
    assert!(depot.clotures(&t, "epsilon").await.unwrap().is_empty());
    assert_eq!(lire("e-0001").await, a);
    depot
        .cloturer(
            &t,
            "epsilon",
            cloture.clone(),
            vec![("e-0001".to_owned(), a.clone())],
        )
        .await
        .unwrap();
    let apres = lire("e-0001").await;
    let r = depot
        .cloturer(
            &t,
            "epsilon",
            cloture,
            vec![("e-0001".to_owned(), apres.clone())],
        )
        .await;
    assert!(matches!(r, Err(ErreurDepot::Concurrence { .. })), "{r:?}");
    assert_eq!(lire("e-0001").await, apres);
    assert_eq!(depot.clotures(&t, "epsilon").await.unwrap().len(), 1);
}

/// Préparation pure : saisie en cours et période déjà close refusées avant tout calcul ; un mois
/// incomplet (entrée dans le mois, cas 03) rend le compteur incomplet ; un élément de salaire
/// hors de la liste fermée (heures supplémentaires, cas 06) n'est pas cumulé.
#[test]
fn cloture_preparation_pure() {
    let c = cabinet();
    let calc = calculateur();
    let acte = ActeCloture {
        le: d(2026, 12, 20),
        par: "u",
        connu_a: maintenant_test(),
    };
    let preparer_dossier = |code: &str, clotures: &[Cloture]| {
        let (dos, sal) = c.dossiers.iter().find(|(x, _)| x.code == code).unwrap();
        let mut dos = dos.clone();
        dos.cycle = crate::serveur::depot::Cycle::Calcule;
        let bilan = calc.bilan(&dos, sal.clone(), &BTreeMap::new());
        let comptes: BTreeMap<String, Option<CompteConges>> = sal
            .iter()
            .map(|s| {
                (
                    s.code.clone(),
                    c.comptes.get(&(code.to_owned(), s.code.clone())).cloned(),
                )
            })
            .collect();
        cloture::preparer(
            &dos,
            &bilan,
            &comptes,
            c.conges.get(code),
            calc.referentiel(),
            clotures,
            acte,
        )
    };
    // Bêta : b-0003 entre le 16/11/2026 (cas 03), b-0005 absent pour maladie (cas 05).
    let p = preparer_dossier("beta", &[]).unwrap();
    for (code, compte) in &p.comptes {
        let motif = compte.acquisition_refusee.as_deref().unwrap_or_default();
        assert!(
            motif.contains("entrée dans le mois") || motif.contains("absence dans le mois"),
            "{code} : {motif}"
        );
    }
    // Delta : heures supplémentaires, brut non cumulé, acquisition faite (mois entier).
    let p = preparer_dossier("delta", &[]).unwrap();
    let (_, compte) = &p.comptes[0];
    assert!(compte.acquisition_refusee.is_none());
    let derniere = compte.remunerations.last().unwrap();
    assert_eq!(derniere.brut, Montant::ZERO);
    assert!(matches!(
        &derniere.origine,
        OrigineRemuneration::Cloture { refus: Some(m), .. } if m.contains("Heures supplémentaires") || m.contains("heures")
    ));
    // Septembre 2026 déjà couvert par une reprise : non cumulé une seconde fois.
    let (_, sal) = c.dossiers.iter().find(|(x, _)| x.code == "delta").unwrap();
    let mut dos = c
        .dossiers
        .iter()
        .find(|(x, _)| x.code == "delta")
        .unwrap()
        .0
        .clone();
    dos.cycle = crate::serveur::depot::Cycle::Calcule;
    let mut compte = c
        .comptes
        .get(&("delta".to_owned(), "d-0004".to_owned()))
        .unwrap()
        .clone();
    compte.remunerations.push(RemunerationReference {
        exercice: Exercice(2026),
        brut: m("6900.00"),
        arrets_non_professionnels: m("0.00"),
        origine: OrigineRemuneration::Reprise {
            jusqu_a: Periode::new(2026, 9).unwrap(),
            le: d(2026, 6, 1),
            par: "g".to_owned(),
            motif: "reprise".to_owned(),
        },
    });
    let bilan = calc.bilan(&dos, sal.clone(), &BTreeMap::new());
    let q = cloture::preparer(
        &dos,
        &bilan,
        &BTreeMap::from([("d-0004".to_owned(), Some(compte))]),
        c.conges.get("delta"),
        calc.referentiel(),
        &[],
        acte,
    )
    .unwrap();
    assert!(matches!(
        &q.comptes[0].1.remunerations.last().unwrap().origine,
        OrigineRemuneration::Cloture { refus: Some(m), .. } if m.contains("déjà couvert par la reprise")
    ));
    let deja = p.cloture.clone();
    assert!(matches!(
        preparer_dossier("delta", &[deja]),
        Err(RefusCloture::DejaClose { .. })
    ));
    // Le bilan d'un dossier calculé ne contient que des issues calculées ici.
    let (dos, sal) = c.dossiers.iter().find(|(x, _)| x.code == "delta").unwrap();
    let bilan = calc.bilan(dos, sal.clone(), &BTreeMap::new());
    assert!(
        bilan
            .issues
            .iter()
            .all(|(_, i)| matches!(**i, Issue::Calcule(_)))
    );
}

/// Mai ouvre la période de prise : la clôture de mai attribue les congés d'ancienneté Syntec à la
/// période qui se termine le 31 mai (entrée le 01/05/2016 : 10 ans révolus au 01/05/2026, 2 jours
/// ouvrés, CCN 5.1, 2.) ; sans date d'ancienneté déclarée, l'acquisition est refusée.
#[test]
fn regle_cloture_de_mai_attribue_l_anciennete() {
    let (_, _, _, p) = donnees("gamma", "g-0009");
    let mai = Periode::new(2026, 5).unwrap();
    let mut compte = conges::compte_vide(&p);
    compte.date_anciennete = Some(d(2016, 5, 1));
    let texte = conges::acquerir_mois_entier(
        &mut compte,
        &p,
        calculateur().referentiel(),
        maintenant_test(),
        mai,
    );
    assert!(
        texte.contains("2 jour(s) de congés d'ancienneté Syntec (10 an(s) au 01/05/2026) pour la période de référence 2025–2026"),
        "{texte}"
    );
    assert_eq!(
        compte.journal.jours_anciennete(Exercice(2025)).unwrap(),
        r("2")
    );
    let mut sans = conges::compte_vide(&p);
    let texte = conges::acquerir_mois_entier(
        &mut sans,
        &p,
        calculateur().referentiel(),
        maintenant_test(),
        mai,
    );
    assert!(
        texte.contains("date d'ancienneté du salarié non déclarée"),
        "{texte}"
    );
    assert!(sans.acquisition_refusee.is_some());
    assert!(sans.journal.mouvements().is_empty());
}
