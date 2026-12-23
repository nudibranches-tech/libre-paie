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

fn couv(annee: u16, mois: u8, n_mois: &str) -> paie_conges::Couverture {
    paie_conges::Couverture {
        jusqu_a: Periode::new(annee, mois).unwrap(),
        cumul: paie_conges::CumulMois {
            travail_effectif: Nombre(r(n_mois)),
            arret_non_professionnel: Nombre::zero(),
            arret_avec_maintien: Nombre::zero(),
        },
    }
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
/// payer 1 994,72 €, indemnité 744,00 €, absence −590,91 €) et la mention des dates du congé.
#[tokio::test]
async fn conges_valide_produit_le_bulletin() {
    let r = routeur_avec(vec![gestionnaire(), employeur("gamma")]);
    calculer_gamma(&r).await;
    let (s, page) = get(&r, "/dossiers/gamma/salaries/g-0009/bulletin").await;
    assert_eq!(s, StatusCode::OK);
    let t = texte(&page);
    for attendu in ["744,00", "590,91", "1 994,72", "12/10/2026", "16/10/2026"] {
        assert!(t.contains(attendu), "{attendu} absent : {t}");
    }
}

/// Parcours complet par l'interface : date d'ancienneté et reprise saisies par le gestionnaire,
/// congé payé saisi puis validé par l'employeur et le gestionnaire : le bulletin est produit (contrôle positif du refus d'avant : la même saisie, avec une
/// période de référence incomplète, est refusée à l'étape « congés »).
#[tokio::test]
async fn conges_saisi_valide_puis_paye_par_le_bulletin() {
    for complet in [true, false] {
        let mut c = cabinet();
        let p = c.conges.get("gamma").unwrap().clone();
        c.comptes.insert(
            ("gamma".to_owned(), "g-0009".to_owned()),
            conges::compte_vide(&p),
        );
        let r = routeur(
            etat(DepotMemoire::avec(vec![c])),
            auth_habilitations(vec![gestionnaire(), employeur("gamma")]),
            garde_locale(),
        );
        let base = "/dossiers/gamma/salaries/g-0009/conges";
        // Saisies du gestionnaire à l'écran 09 : date d'ancienneté et reprise de 2025-2026.
        let (s, _, _) = poster(
            &r,
            &format!("{base}/anciennete"),
            &[("date_anciennete", "2020-02-03")],
            true,
        )
        .await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        let (jusqu_a, droit, mois) = if complet {
            ("2026-05", "25", "12")
        } else {
            ("2026-04", "22,92", "11")
        };
        let (s, _, _) = poster(
            &r,
            &format!("{base}/reprise"),
            &[
                ("exercice", "2025"),
                ("droit", droit),
                ("supplementaires", "0"),
                ("pris", "0"),
                ("mois_acquis", mois),
                ("jusqu_a", jusqu_a),
                ("remuneration", "37 200,00"),
                ("arrets_non_professionnels", "0,00"),
                ("motif", "reprise de l'ancien logiciel"),
            ],
            true,
        )
        .await;
        assert_eq!(s, StatusCode::SEE_OTHER);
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
                couverture: couv(2026, 5, "12"),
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
/// - PLAFOND Marc (e-0002) : mai 2026 refusé (date d'ancienneté non déclarée) rend incomplète la
///   seule période 2025-2026 ; juin et juillet, de la période 2026-2027, s'acquièrent comme pour
///   Léa (5/3 en juillet) ; 18 000,00 € cumulés.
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
    assert_eq!(
        t.matches("≈ 1,6667 jour(s) acquis pour juillet 2026")
            .count(),
        2,
        "{t}"
    );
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
                Cloture {
                    periode: Periode::new(2026, 9).unwrap(),
                    ..cloture.clone()
                },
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
    // Une période qui n'est pas celle du dossier (Delta, septembre 2026) est refusée.
    let r = depot
        .cloturer(
            &t,
            "delta",
            Cloture {
                periode: Periode::new(2026, 8).unwrap(),
                le: d(2026, 12, 20),
                par: "u".to_owned(),
                salaries: Vec::new(),
            },
            Vec::new(),
        )
        .await;
    assert!(
        matches!(&r, Err(ErreurDepot::Concurrence { quoi }) if quoi.contains("période en cours")),
        "{r:?}"
    );
    assert!(depot.clotures(&t, "delta").await.unwrap().is_empty());
}

/// Préparation pure : saisie en cours et période déjà close refusées avant tout calcul ; un mois
/// d'entrée sans absence (cas 03, entrée le lundi 16/11/2026) s'acquiert pour sa part de présence
/// (L. 3141-4 : 15 jours dont 13 du lundi au samedi, max(15/28, 13/24) = 13/24 de mois ;
/// 2,5 × 13/24 ≈ 1,354 → 2 jours ouvrables, L. 3141-7, × 5/6 = 5/3 ≈ 1,6667 jours ouvrés) ; un
/// mois avec une absence maladie (cas 05) rend incomplète la seule période 2026-2027 ; un élément
/// de salaire hors de la liste fermée (heures supplémentaires, cas 06) n'est pas cumulé.
/// Instant de connaissance : le 23/12/2026, date de saisie des paramètres de l'équivalence.
#[test]
fn cloture_preparation_pure() {
    let c = cabinet();
    let calc = calculateur();
    let acte = ActeCloture {
        le: d(2026, 12, 23),
        par: "u",
        connu_a: paie_referentiel::instant_exact("2026-12-23T10:00:00Z").unwrap(),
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
    let compte = |code: &str| &p.comptes.iter().find(|(c, _)| c == code).unwrap().1;
    let b3 = compte("b-0003");
    assert!(!b3.incomplet());
    assert_eq!(
        b3.journal.acquis_mensuels(Exercice(2026)).unwrap(),
        r("5/3")
    );
    let b5 = compte("b-0005");
    let refus: Vec<_> = b5.refus_ouverts().collect();
    assert_eq!(refus.len(), 1);
    assert!(refus[0].motif.contains("absence dans le mois"), "{refus:?}");
    assert_eq!(refus[0].exercice, Exercice(2026));
    assert_eq!(refus[0].parts, None);
    assert!(b5.refus_ouvert(Exercice(2025)).is_none());
    // Delta : heures supplémentaires, brut non cumulé, acquisition faite (mois entier).
    let p = preparer_dossier("delta", &[]).unwrap();
    let (_, compte) = &p.comptes[0];
    assert!(!compte.incomplet());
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
            jusqu_a: Periode::new(2027, 5).unwrap(),
            le: d(2026, 6, 1),
            par: "g".to_owned(),
            motif: "reprise".to_owned(),
        },
    });
    let lignes_avant = compte.remunerations.len();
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
    // Aucune ligne inscrite : la période reste indemnisable (pas d'« exercice empoisonné »).
    let apres = &q.comptes[0].1;
    assert_eq!(apres.remunerations.len(), lignes_avant);
    assert!(
        q.cloture.salaries[0]
            .compte_rendu
            .iter()
            .any(|l| l.contains("déjà couvert par la reprise"))
    );
    assert_eq!(
        reprise_conges::remunerations_reference(
            apres,
            c.conges.get("delta").unwrap(),
            Exercice(2026),
            d(2022, 1, 3)
        ),
        Ok((m("6900.00"), m("0.00")))
    );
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

/// L. 3141-3 (« par mois de travail effectif chez le même employeur ») : l'acquisition d'un mois
/// par le serveur passe le contrat du salarié à `paie-conges`. MODÈLE Bruno, entré le 01/12/2026 :
/// novembre 2026 est refusé et rien n'est inscrit (compteur incomplet, échec fermé) ; contrôle
/// positif : décembre 2026, mois entier, s'acquiert (2,5 jours ouvrables → 3, × 5/6 = 2,5 jours
/// ouvrés).
#[test]
fn regle_acquisition_du_serveur_bornee_par_le_contrat() {
    let (_, s, _, p) = donnees("alpha", "a-0012");
    assert_eq!(s.entrees.contrat.date_debut, d(2026, 12, 1));
    let mut avant = conges::compte_vide(&p);
    let texte = conges::acquerir_mois_entier(
        &mut avant,
        &p,
        calculateur().referentiel(),
        maintenant_test(),
        Periode::new(2026, 11).unwrap(),
        &s.entrees.contrat,
    );
    assert!(texte.contains("hors du contrat de travail"), "{texte}");
    assert!(avant.journal.mouvements().is_empty());
    assert!(avant.incomplet());
    let mut entier = conges::compte_vide(&p);
    let texte = conges::acquerir_mois_entier(
        &mut entier,
        &p,
        calculateur().referentiel(),
        maintenant_test(),
        Periode::new(2026, 12).unwrap(),
        &s.entrees.contrat,
    );
    assert!(!entier.incomplet(), "{texte}");
    assert_eq!(
        entier.journal.solde_exercice(Exercice(2026)).unwrap(),
        r("5/2")
    );
}

/// L. 3141-3 et L. 3141-4 : l'acquisition d'un mois par le serveur tient compte de la sortie.
/// MODÈLE g-0009, contrat qui se termine le 15/09/2026 : septembre n'est pas couvert en entier
/// (refus, équivalence de L. 3141-4 non formalisée), octobre est hors du contrat (refus de
/// `paie-conges`), rien n'est inscrit. Contrôle positif : août, mois entier, s'acquiert
/// (2,5 jours ouvrables, × 5/6, arrondis à l'entier supérieur de L. 3141-7 : 3 → 2,5 jours ouvrés).
#[test]
fn regle_acquisition_du_serveur_bornee_par_la_sortie() {
    let (_, s, _, p) = donnees("gamma", "g-0009");
    let mut contrat = s.entrees.contrat.clone();
    contrat.date_fin = Some(d(2026, 9, 15));
    for (mois, attendu) in [
        (
            9,
            "pas couvert en entier par le contrat (sortie le 15/09/2026)",
        ),
        (10, "hors du contrat de travail"),
    ] {
        let mut compte = conges::compte_vide(&p);
        let texte = conges::acquerir_mois_entier(
            &mut compte,
            &p,
            calculateur().referentiel(),
            maintenant_test(),
            Periode::new(2026, mois).unwrap(),
            &contrat,
        );
        assert!(texte.contains(attendu), "{texte}");
        assert!(compte.journal.mouvements().is_empty());
        assert!(compte.incomplet());
    }
    let mut aout = conges::compte_vide(&p);
    let texte = conges::acquerir_mois_entier(
        &mut aout,
        &p,
        calculateur().referentiel(),
        maintenant_test(),
        Periode::new(2026, 8).unwrap(),
        &contrat,
    );
    assert!(!aout.incomplet(), "{texte}");
    assert!(!aout.journal.mouvements().is_empty());
    // Sortie le dernier jour du mois : le mois est couvert en entier, il s'acquiert.
    let mut dernier_jour = contrat.clone();
    dernier_jour.date_fin = Some(d(2026, 8, 31));
    let mut fin_aout = conges::compte_vide(&p);
    let texte = conges::acquerir_mois_entier(
        &mut fin_aout,
        &p,
        calculateur().referentiel(),
        maintenant_test(),
        Periode::new(2026, 8).unwrap(),
        &dernier_jour,
    );
    assert!(!fin_aout.incomplet(), "{texte}");
    assert!(!fin_aout.journal.mouvements().is_empty());
}

/// L. 3141-4 : un mois d'entrée commencé le 16 n'est pas crédité en entier hors clôture
/// (2,5 jours ouvrables pour un mois partiel). MODÈLE a-0012, entrée ramenée au 16/12/2026 :
/// décembre est refusé, rien n'est inscrit. Contrôle positif : entrée le 01/12/2026, décembre
/// s'acquiert (2,5 jours ouvrés).
#[test]
fn regle_mois_d_entree_partiel_refuse_hors_cloture() {
    let (_, s, _, p) = donnees("alpha", "a-0012");
    let mut partiel = s.entrees.contrat.clone();
    partiel.date_debut = d(2026, 12, 16);
    let mut compte = conges::compte_vide(&p);
    let texte = conges::acquerir_mois_entier(
        &mut compte,
        &p,
        calculateur().referentiel(),
        maintenant_test(),
        Periode::new(2026, 12).unwrap(),
        &partiel,
    );
    assert!(
        texte.contains("pas couvert en entier par le contrat (entrée le 16/12/2026)"),
        "{texte}"
    );
    assert!(compte.journal.mouvements().is_empty());
    assert!(compte.incomplet());
    let mut entier = conges::compte_vide(&p);
    conges::acquerir_mois_entier(
        &mut entier,
        &p,
        calculateur().referentiel(),
        maintenant_test(),
        Periode::new(2026, 12).unwrap(),
        &s.entrees.contrat,
    );
    assert_eq!(
        entier.journal.solde_exercice(Exercice(2026)).unwrap(),
        r("5/2")
    );
}

/// Mai ouvre la période de prise : la clôture de mai attribue les congés d'ancienneté Syntec à la
/// période qui se termine le 31 mai (entrée le 01/05/2016 : 10 ans révolus au 01/05/2026, 2 jours
/// ouvrés, CCN 5.1, 2.) ; sans date d'ancienneté déclarée, l'acquisition est refusée.
#[test]
fn regle_cloture_de_mai_attribue_l_anciennete() {
    let (_, s, _, p) = donnees("gamma", "g-0009");
    let mai = Periode::new(2026, 5).unwrap();
    let mut compte = conges::compte_vide(&p);
    compte.date_anciennete = Some(d(2016, 5, 1));
    let texte = conges::acquerir_mois_entier(
        &mut compte,
        &p,
        calculateur().referentiel(),
        maintenant_test(),
        mai,
        &s.entrees.contrat,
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
        &s.entrees.contrat,
    );
    assert!(
        texte.contains("date d'ancienneté du salarié non déclarée"),
        "{texte}"
    );
    assert!(sans.incomplet());
    assert!(sans.journal.mouvements().is_empty());
}

/// Bloquant de la revue juridique, scénario exact : période 2025-2026 reprise jusqu'en avril
/// (11 mois × 2,5 jours ouvrables × 5/6 = 275/12 ≈ 22,92 jours ouvrés de droit, 34 100,00 €), congé
/// du 12 au 16/10/2026 validé le 15/04/2026, puis mai 2026 : sans date d'ancienneté, l'acquisition
/// est refusée (compteur incomplet) alors que le brut de mai (3 100,00 €) complète la référence
/// (37 200,00 €). Le bulletin d'octobre est **refusé** (sinon dixième sur 22,92 jours :
/// 37 200 × 0,1 × 5 ÷ 22,92 = 811,52 € au lieu d'un dénominateur complet).
/// Contrôle positif : même scénario avec la date d'ancienneté du 03/02/2020 (6 ans au 01/05/2026).
/// Attendu recalculé depuis le texte (seconde revue), et non depuis le module : 12 mois de travail
/// effectif sur la période (11 repris + mai), 12 × 2,5 = 30 jours ouvrables (L. 3141-3, entier et
/// au plafond), × 5/6 = 25 jours ouvrés de droit ; le jour d'ancienneté est hors dénominateur.
/// Dixième = 37 200 × 0,1 × 5 / 25 = 744,00 €, supérieur au maintien (2 600 × 5 / 22 = 590,91 €).
#[test]
fn regle_compteur_incomplet_refuse_la_reprise_du_conge() {
    for date_declaree in [None, Some(d(2020, 2, 3))] {
        let (dos, s, _, p) = donnees("gamma", "g-0009");
        let mut c = conges::compte_vide(&p);
        c.date_anciennete = date_declaree;
        c.journal
            .reprendre_exercice(&RepriseExercice {
                date: d(2025, 6, 1),
                exercice: Exercice(2025),
                droit: r("275/12"),
                supplementaires: r("0"),
                pris: r("0"),
                couverture: couv(2026, 4, "11"),
                motif: "reprise".to_owned(),
                auteur: "g".to_owned(),
            })
            .unwrap();
        c.remunerations.push(RemunerationReference {
            exercice: Exercice(2025),
            brut: m("34100.00"),
            arrets_non_professionnels: m("0.00"),
            origine: OrigineRemuneration::Reprise {
                jusqu_a: Periode::new(2026, 4).unwrap(),
                le: d(2025, 6, 1),
                par: "g".to_owned(),
                motif: "reprise".to_owned(),
            },
        });
        let acte = |role| Acte {
            date: d(2026, 4, 15),
            utilisateur: "u".to_owned(),
            role,
        };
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
        let c =
            conges::decider(&c, &p, 1, &Decision::ValiderEmployeur, &acte(Role::Manager)).unwrap();
        let mut c = conges::decider(
            &c,
            &p,
            1,
            &Decision::ValiderGestionnaire,
            &acte(Role::Gestionnaire),
        )
        .unwrap();
        conges::acquerir_mois_entier(
            &mut c,
            &p,
            calculateur().referentiel(),
            maintenant_test(),
            Periode::new(2026, 5).unwrap(),
            &s.entrees.contrat,
        );
        c.remunerations.push(RemunerationReference {
            exercice: Exercice(2025),
            brut: m("3100.00"),
            arrets_non_professionnels: m("0.00"),
            origine: OrigineRemuneration::Cloture {
                mois: Periode::new(2026, 5).unwrap(),
                refus: None,
            },
        });
        let resultat = preparer(dos.periode, &s, &c, &p);
        match date_declaree {
            None => {
                assert!(c.incomplet());
                let motif = resultat.unwrap_err();
                assert!(
                    motif.contains("compteur de la période de référence du congé est incomplet"),
                    "{motif}"
                );
            }
            Some(_) => {
                assert!(!c.incomplet());
                let cp = resultat
                    .unwrap()
                    .unwrap()
                    .entrees
                    .variables
                    .conges_pris
                    .unwrap();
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
        }
    }
}

/// Saisies du compte à l'écran 09 : date d'ancienneté (refusée après une attribution), reprise
/// d'une période (refusée hors de la période, avant l'entrée du salarié, ou sur une période qui a
/// déjà des rémunérations).
#[tokio::test]
async fn compte_saisies_anciennete_et_reprise() {
    let r = routeur_avec(vec![gestionnaire()]);
    let base = "/dossiers/alpha/salaries/a-0012/conges";
    let (s, _, _) = poster(
        &r,
        &format!("{base}/anciennete"),
        &[("date_anciennete", "2021-05-01")],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let reprise = |jusqu_a: &'static str| {
        [
            ("exercice", "2024"),
            ("droit", "25"),
            ("supplementaires", "0"),
            ("pris", "25"),
            ("mois_acquis", "12"),
            ("jusqu_a", jusqu_a),
            ("remuneration", "30000,00"),
            ("arrets_non_professionnels", "0"),
            ("motif", "reprise"),
        ]
    };
    let (s, _, page) = poster(&r, &format!("{base}/reprise"), &reprise("2026-07"), true).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(texte(&page).contains("n'est pas dans la période de référence"));
    // MODÈLE Bruno est entré le 01/12/2026 : une période de 2024-2025 précède son entrée
    // (C. trav. L. 3141-3), refusée, rien n'est inscrit.
    let (s, _, page) = poster(&r, &format!("{base}/reprise"), &reprise("2025-05"), true).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(
        texte(&page).contains("précède l'entrée du salarié le 01/12/2026"),
        "{}",
        texte(&page)
    );
    assert!(!texte(&page).contains("Reprise jusqu'en mai 2025"));
    // Contrôle positif : SORTANT Inès, entrée le 04/04/2022, période 2024-2025 vide.
    let ines = "/dossiers/alpha/salaries/a-0031/conges";
    let (s, _, _) = poster(&r, &format!("{ines}/reprise"), &reprise("2025-05"), true).await;
    assert_eq!(s, StatusCode::SEE_OTHER);
    let (s, _, page) = poster(&r, &format!("{ines}/reprise"), &reprise("2025-05"), true).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(
        texte(&page).contains("déjà des rémunérations"),
        "{}",
        texte(&page)
    );
    // Refus de la seconde revue : dernier mois repris égal ou postérieur à la paie en cours
    // (décembre 2026) ; montant négatif ; droit au-delà de celui du cumul (11 mois : 27,5 jours
    // ouvrables arrondis à 28, × 5/6 = 23,33 jours ouvrés < 25) ; mois de travail négatifs.
    let saisie = |jusqu_a: &'static str,
                  exercice: &'static str,
                  droit: &'static str,
                  mois: &'static str,
                  remuneration: &'static str| {
        [
            ("exercice", exercice),
            ("droit", droit),
            ("supplementaires", "0"),
            ("pris", "0"),
            ("mois_acquis", mois),
            ("jusqu_a", jusqu_a),
            ("remuneration", remuneration),
            ("arrets_non_professionnels", "0"),
            ("motif", "reprise"),
        ]
    };
    for (champs, motif) in [
        (
            saisie("2026-12", "2026", "10", "7", "20000"),
            "doit précéder la paie en cours",
        ),
        (
            saisie("2027-01", "2026", "10", "7", "20000"),
            "doit précéder la paie en cours",
        ),
        (
            saisie("2026-11", "2026", "10", "6", "-1,00"),
            "positives ou nulles",
        ),
        (
            saisie("2025-04", "2024", "25", "11", "34100"),
            "dépassent le droit",
        ),
        (
            saisie("2025-04", "2024", "20", "-1", "34100"),
            "compris entre 0",
        ),
        // Revue 3 : 20 jours pour 11 mois, sous le droit de 11 mois avant arrondi
        // (11 × 2,5 = 27,5 jours ouvrables × 5/6 = 22,9167 jours ouvrés).
        (
            saisie("2025-04", "2024", "20", "11", "34100"),
            "sont inférieurs au droit de 11 mois",
        ),
        // Ancien logiciel à 2,08 jours ouvrés par mois (11 × 2,08 = 22,88) ou qui tronque (22,91) :
        // refusé, et le message donne le minimum (22,9167) que l'aide dit d'arrondir à 22,92.
        (
            saisie("2025-04", "2024", "22,88", "11", "34100"),
            "(au moins ≈ 22,9167 : L. 3141-3",
        ),
        (
            saisie("2025-04", "2024", "22,91", "11", "34100"),
            "(au moins ≈ 22,9167 : L. 3141-3",
        ),
        // Revue 3 : arrêts repris négatifs.
        (
            [
                ("exercice", "2024"),
                ("droit", "22,92"),
                ("supplementaires", "0"),
                ("pris", "0"),
                ("mois_acquis", "11"),
                ("jusqu_a", "2025-04"),
                ("remuneration", "34100"),
                ("arrets_non_professionnels", "-1"),
                ("motif", "reprise"),
            ],
            "positives ou nulles",
        ),
        (
            saisie("2025-04", "2024", "20", "12", "34100"),
            "compris entre 0",
        ),
    ] {
        let (s, _, page) = poster(
            &r,
            "/dossiers/alpha/salaries/a-0007/conges/reprise",
            &champs,
            true,
        )
        .await;
        assert_eq!(s, StatusCode::CONFLICT, "{motif}");
        assert!(texte(&page).contains(motif), "{motif} : {}", texte(&page));
    }
    // Novembre 2026 précède la paie de décembre, mais aussi l'entrée de MODÈLE Bruno (01/12/2026) :
    // refusé (L. 3141-3).
    let (s, _, page) = poster(
        &r,
        "/dossiers/alpha/salaries/a-0012/conges/reprise",
        &saisie("2026-11", "2026", "12,5", "6", "13800"),
        true,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(texte(&page).contains("précède l'entrée du salarié"));
    let (_, page) = get(&r, ines).await;
    assert!(texte(&page).contains("Reprise jusqu'en mai 2025"));
    let (_, page) = get(&r, base).await;
    let t = texte(&page);
    assert!(t.contains("01/05/2021"), "{t}");
    assert!(!t.contains("Reprise jusqu'en"), "{t}");
    assert!(t.contains("article 3.7"), "{t}");
    // Aide de la reprise : la valeur d'un ancien logiciel à 2,08 jours par mois ou qui tronque est
    // refusée, et l'aide dit quoi saisir.
    assert!(t.contains("22,88 (11 × 2,08) ou 22,91"), "{t}");
    assert!(
        t.contains("arrondi au centième supérieur, par exemple 22,92"),
        "{t}"
    );
    // Illisible : 400.
    let (s, _, _) = poster(
        &r,
        &format!("{base}/anciennete"),
        &[("date_anciennete", "demain")],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    // Après une attribution d'ancienneté (EXEMPLE Alice), la date ne change plus.
    let (s, _, page) = poster(
        &r,
        "/dossiers/alpha/salaries/a-0007/conges/anciennete",
        &[("date_anciennete", "2010-01-01")],
        true,
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert!(texte(&page).contains("déjà été attribués"));
}

/// Rôles et CSRF des saisies du compte : employeur, salarié, manager : 403 ; sans jeton : 403 ;
/// le formulaire n'est montré qu'au gestionnaire.
#[tokio::test]
async fn compte_saisies_roles_et_csrf() {
    let uri = "/dossiers/epsilon/salaries/e-0001/conges/anciennete";
    let champs = [("date_anciennete", "2019-09-02")];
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
        assert_eq!(
            poster(&r, uri, &champs, true).await.0,
            StatusCode::FORBIDDEN,
            "{h:?}"
        );
        assert_eq!(
            poster(
                &r,
                "/dossiers/epsilon/salaries/e-0001/conges/reprise",
                &[
                    ("exercice", "2024"),
                    ("droit", "25"),
                    ("supplementaires", "0"),
                    ("pris", "25"),
                    ("mois_acquis", "12"),
                    ("jusqu_a", "2025-05"),
                    ("remuneration", "30000"),
                    ("arrets_non_professionnels", "0"),
                    ("motif", "reprise"),
                ],
                true,
            )
            .await
            .0,
            StatusCode::FORBIDDEN,
            "{h:?}"
        );
    }
    let employeur_ = routeur_avec(vec![employeur("epsilon")]);
    let (_, page) = get(&employeur_, "/dossiers/epsilon/salaries/e-0001/conges").await;
    assert!(!texte(&page).contains("Enregistrer la date d'ancienneté"));
    let r = routeur_avec(vec![gestionnaire()]);
    assert_eq!(
        poster(&r, uri, &champs, false).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        poster(&r, uri, &champs, true).await.0,
        StatusCode::SEE_OTHER
    );
}

/// Isolation : le gestionnaire d'un autre cabinet reçoit 404 ; contrôle positif sur son dossier.
#[tokio::test]
async fn tenant_compte_saisies() {
    let autre = routeur_avec(vec![Habilitation::Gestionnaire {
        cabinet: AUTRE_CABINET,
    }]);
    let champs = [("date_anciennete", "2022-01-03")];
    assert_eq!(
        poster(
            &autre,
            "/dossiers/epsilon/salaries/e-0001/conges/anciennete",
            &champs,
            true
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        poster(
            &autre,
            "/dossiers/omega/salaries/d-0004/conges/anciennete",
            &champs,
            true
        )
        .await
        .0,
        StatusCode::SEE_OTHER
    );
}

/// Isolation propre à la route de reprise : 404 pour un autre cabinet, sans rien écrire ;
/// contrôle positif sur son propre dossier (Omega, paie de septembre 2026).
#[tokio::test]
async fn tenant_compte_reprise() {
    let autre = routeur_avec(vec![Habilitation::Gestionnaire {
        cabinet: AUTRE_CABINET,
    }]);
    let champs = [
        ("exercice", "2024"),
        ("droit", "25"),
        ("supplementaires", "0"),
        ("pris", "25"),
        ("mois_acquis", "12"),
        ("jusqu_a", "2025-05"),
        ("remuneration", "30000"),
        ("arrets_non_professionnels", "0"),
        ("motif", "reprise"),
    ];
    assert_eq!(
        poster(
            &autre,
            "/dossiers/epsilon/salaries/e-0001/conges/reprise",
            &champs,
            true
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        poster(
            &autre,
            "/dossiers/omega/salaries/d-0004/conges/reprise",
            &champs,
            true
        )
        .await
        .0,
        StatusCode::SEE_OTHER
    );
}
