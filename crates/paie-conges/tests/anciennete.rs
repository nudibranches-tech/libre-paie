//! Congés d'ancienneté Syntec, reprise d'un exercice et maintien de salaire pendant le congé.
//!
//! Sources, lues dans les extraits des données ouvertes de la DILA versionnés au dépôt
//! (`fixtures/sources/regles/`) :
//! - CCN Syntec (IDCC 1486), art. 5.1, 2. « Congés d'ancienneté » (KALIARTI000047513845, base
//!   KALI via `@socialgouv/kali-data` 3.540.0, téléchargée le 18/12/2026) : « En fonction de
//!   l'ancienneté acquise à la date d'ouverture de la période de prise des congés payés
//!   applicable dans l'entreprise, soit le 1er mai à défaut de stipulation différente, il est
//!   accordé : après une période de 5 années d'ancienneté : 1 jour ouvré supplémentaire ; [10 : 2 ;
//!   15 : 3 ; 20 : 4] » ;
//! - C. trav. L. 3141-13 (LEGIARTI000033020772), L. 3141-24 (LEGIARTI000049461568), base LEGI,
//!   mises à jour jusqu'au 18/12/2026, consultée le 20/12/2026.
//!
//! Chaque attendu est calculé à la main dans le commentaire du test, sans le module.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use std::collections::{BTreeMap, BTreeSet};

use commun::{d, juin, n, params};
use paie_conges::{
    ConfigConges, Couverture, CumulMois, ErreurConges, Exercice, Journal, MoisAcquisition, Nature,
    PartReprise, PeriodeConge, PolitiqueSolde, RemunerationsReference, RepriseExercice, Source,
    UniteJours, annees_revolues, jours_decomptes_du_mois, maintien_au_prorata, variables_du_mois,
};
use paie_moteur::Nombre;
use paie_types::{Montant, Periode};

fn syntec_ouvres() -> ConfigConges {
    ConfigConges::ouvres(PolitiqueSolde::Signaler, juin(), true, Nombre(n(5, 6)))
}

fn mois_entier(
    annee: u16,
    m: u8,
    anciennete: Option<paie_referentiel::time::Date>,
) -> MoisAcquisition {
    MoisAcquisition {
        periode: Periode::new(annee, m).unwrap(),
        // Contrat ouvert avant toute période de ces tests.
        debut_contrat: d(2000, 1, 1),
        fin_contrat: None,
        travail_effectif: Nombre(n(1, 1)),
        arret_non_professionnel: Nombre(n(0, 1)),
        arret_avec_maintien: Nombre(n(0, 1)),
        date_anciennete: anciennete,
    }
}

/// Couverture d'une reprise : jusqu'au mois `m` de `annee`, `n` mois de travail effectif.
fn couv(annee: u16, m: u8, n_mois: i64) -> Couverture {
    Couverture {
        jusqu_a: Periode::new(annee, m).unwrap(),
        cumul: CumulMois {
            travail_effectif: Nombre(n(n_mois, 1)),
            arret_non_professionnel: Nombre(n(0, 1)),
            arret_avec_maintien: Nombre(n(0, 1)),
        },
    }
}

fn m(s: &str) -> Montant {
    s.parse().unwrap()
}

/// Années révolues : l'anniversaire est atteint le jour même, pas la veille ; une date antérieure
/// à l'embauche compte 0 ; un 29 février est atteint le 1er mars d'une année non bissextile.
#[test]
fn annees_revolues_aux_anniversaires() {
    assert_eq!(annees_revolues(d(2021, 5, 1), d(2026, 5, 1)), 5);
    assert_eq!(annees_revolues(d(2021, 5, 2), d(2026, 5, 1)), 4);
    assert_eq!(annees_revolues(d(2021, 4, 30), d(2026, 5, 1)), 5);
    assert_eq!(annees_revolues(d(2026, 5, 2), d(2026, 5, 1)), 0);
    assert_eq!(annees_revolues(d(2026, 5, 1), d(2026, 5, 1)), 0);
    assert_eq!(annees_revolues(d(2020, 2, 29), d(2025, 2, 28)), 4);
    assert_eq!(annees_revolues(d(2020, 2, 29), d(2025, 3, 1)), 5);
}

/// CCN Syntec 5.1, 2., seuils : ancienneté appréciée au 01/05/2026 (ouverture de la période de
/// prise, `conges-periode-prise-mois-debut` = 5). Embauche le 01/05/2021 : 5 ans révolus le jour
/// même, 1 jour ouvré ; embauche le 02/05/2021 (un jour plus tard) : 4 ans, rien. 10, 15 et 20 ans
/// le jour même : 2, 3, 4 jours ; 9 ans et 364 jours : 1 jour ; 32 ans : 4 jours (dernier palier).
/// Les jours vont à l'exercice qui contient le 01/05/2026, soit l'exercice 2025 (01/06/2025 au
/// 31/05/2026), datés du 01/05/2026, dans un mouvement distinct de l'acquisition de mai.
#[test]
fn regle_anciennete_syntec_paliers_a_la_date_d_ouverture() {
    let p = params();
    for (embauche, attendu) in [
        (d(2021, 5, 1), 1),
        (d(2021, 5, 2), 0),
        (d(2016, 5, 2), 1),
        (d(2016, 5, 1), 2),
        (d(2011, 5, 1), 3),
        (d(2006, 5, 1), 4),
        (d(1994, 1, 10), 4),
    ] {
        let mut j = Journal::nouveau(UniteJours::Ouvres);
        j.acquerir_mois(&syntec_ouvres(), &p, &mois_entier(2026, 5, Some(embauche)))
            .unwrap();
        assert_eq!(
            j.jours_anciennete(Exercice(2025)).unwrap(),
            n(attendu, 1),
            "embauche {embauche}"
        );
        let anciennete: Vec<_> = j
            .mouvements()
            .iter()
            .filter(|x| matches!(x.source, Source::AncienneteSyntec { .. }))
            .collect();
        if attendu == 0 {
            assert!(anciennete.is_empty());
            assert_eq!(j.mouvements().len(), 1);
        } else {
            assert_eq!(anciennete.len(), 1);
            let a = anciennete[0];
            assert_eq!(a.date, d(2026, 5, 1));
            assert_eq!(a.exercice, Exercice(2025));
            assert_eq!(a.nature, Nature::Acquisition);
            let Source::AncienneteSyntec {
                annees,
                appreciee_le,
            } = &a.source
            else {
                panic!("source");
            };
            assert_eq!(*appreciee_le, d(2026, 5, 1));
            assert_eq!(*annees, annees_revolues(embauche, d(2026, 5, 1)));
        }
        // L'acquisition légale de mai n'est pas changée : 30 jours ouvrables × 5/6 sur l'année,
        // un seul mois ici : 3 ouvrables (2,5 arrondi à l'entier supérieur, L. 3141-7) × 5/6.
        assert_eq!(j.acquis_mensuels(Exercice(2025)).unwrap(), n(5, 2));
    }
}

/// Le dixième n'est pas dilué par les jours d'ancienneté (L. 3141-24 I, dernier alinéa :
/// indemnité « proportionnellement à la durée du congé effectivement dû »). Exercice 2025 :
/// 22,5 jours de droit repris (valeur fictive), plus mai 2026 acquis par le module (3 jours
/// ouvrables × 5/6 = 2,5 jours ouvrés), soit 25 jours de droit ; 1 jour d'ancienneté attribué au
/// 01/05/2026 (embauche 01/02/2020, 6 ans) ; 5 jours pris en octobre 2026 ; référence 37 200,00 €.
/// Dixième = 37 200 × 0,1 × 5 / 25 = 744,00 € (et non 37 200 × 0,1 × 5 / 26 = 715,38 €) ;
/// maintien 590,91 € (2 600 × 5 / 22) : indemnité 744,00 €, jours de droit transmis au moteur 25.
#[test]
fn regle_indemnite_non_diluee_par_l_anciennete() {
    let p = params();
    let config = syntec_ouvres();
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    j.reprendre_exercice(&RepriseExercice {
        date: d(2025, 6, 1),
        exercice: Exercice(2025),
        droit: n(45, 2),
        supplementaires: n(0, 1),
        pris: n(0, 1),
        couverture: couv(2026, 4, 11),
        motif: "reprise d'essai".to_owned(),
        auteur: "test".to_owned(),
    })
    .unwrap();
    j.acquerir_mois(&config, &p, &mois_entier(2026, 5, Some(d(2020, 2, 1))))
        .unwrap();
    assert_eq!(j.jours_anciennete(Exercice(2025)).unwrap(), n(1, 1));
    assert_eq!(j.droit_exercice(Exercice(2025)).unwrap(), n(26, 1));
    let periode = PeriodeConge {
        debut: d(2026, 10, 12),
        fin: d(2026, 10, 16),
        demi_debut: false,
        demi_fin: false,
    };
    j.prendre_periode(&config, 1, &periode, &BTreeSet::new())
        .unwrap();
    let rem = BTreeMap::from([(
        Exercice(2025),
        RemunerationsReference {
            reference: m("37200.00"),
            arrets_non_professionnels: m("0.00"),
            maintien: m("590.91"),
        },
    )]);
    let v = variables_du_mois(&j, &p, Periode::new(2026, 10).unwrap(), &rem).unwrap();
    let cp = v.conges_pris_unique().unwrap().unwrap();
    assert_eq!(cp.jours.valeur(), &n(5, 1));
    assert_eq!(cp.jours_droit.valeur(), &n(25, 1));
    assert_eq!(v.lots[0].indemnite.dixieme, m("744.00"));
    assert_eq!(v.lots[0].indemnite.indemnite, m("744.00"));
}

/// Échec fermé : date d'ancienneté absente (mois d'ouverture, Syntec), jours dus dans un dossier
/// en jours ouvrables ou avec une autre période de référence. Rien n'est inscrit. Sans jours dus,
/// l'unité et la période ne sont pas un motif de refus. Hors Syntec, rien n'est exigé.
#[test]
fn anciennete_echec_ferme() {
    let p = params();
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    let r = j.acquerir_mois(&syntec_ouvres(), &p, &mois_entier(2026, 5, None));
    assert!(
        matches!(r, Err(ErreurConges::NonPrisEnCharge { .. })),
        "{r:?}"
    );
    assert!(j.mouvements().is_empty());

    let ouvrables = ConfigConges::ouvrables(PolitiqueSolde::Signaler, juin(), true);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    let r = j.acquerir_mois(&ouvrables, &p, &mois_entier(2026, 5, Some(d(2010, 1, 1))));
    assert!(r.unwrap_err().to_string().contains("jours ouvrables"));
    assert!(j.mouvements().is_empty());
    j.acquerir_mois(&ouvrables, &p, &mois_entier(2026, 5, Some(d(2024, 1, 1))))
        .unwrap();

    let mut civile = syntec_ouvres();
    civile.debut_periode_reference = paie_conges::JourMois::new(1, 1).unwrap();
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    let r = j.acquerir_mois(&civile, &p, &mois_entier(2026, 5, Some(d(2010, 1, 1))));
    assert!(r.unwrap_err().to_string().contains("période de référence"));
    assert!(j.mouvements().is_empty());

    let hors_syntec = ConfigConges::ouvrables(PolitiqueSolde::Signaler, juin(), false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    j.acquerir_mois(&hors_syntec, &p, &mois_entier(2026, 5, None))
        .unwrap();
    assert_eq!(j.mouvements().len(), 1);
}

/// Jamais deux fois : un exercice qui a déjà des jours supplémentaires repris (l'ancienneté a pu y
/// être comptée) refuse l'attribution, sans rien inscrire.
#[test]
fn anciennete_pas_de_double_attribution() {
    let p = params();
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    j.reprendre_exercice(&RepriseExercice {
        date: d(2025, 6, 1),
        exercice: Exercice(2025),
        droit: n(20, 1),
        supplementaires: n(1, 1),
        pris: n(0, 1),
        couverture: couv(2026, 4, 11),
        motif: "reprise d'essai".to_owned(),
        auteur: "test".to_owned(),
    })
    .unwrap();
    let avant = j.clone();
    let r = j.acquerir_mois(
        &syntec_ouvres(),
        &p,
        &mois_entier(2026, 5, Some(d(2010, 1, 1))),
    );
    assert!(r.unwrap_err().to_string().contains("deux fois"));
    assert_eq!(j, avant);
}

/// Reprise d'un exercice : 25 jours de droit, 1 jour d'ancienneté, 11 jours déjà pris. Droit
/// 25 + 1 = 26, pris 11, solde 26 − 11 = 15, jours supplémentaires 1. Les jours pris de la reprise
/// ne sont jamais payés par la paie (aucun jour pris en octobre 2025, mois de la date de reprise).
#[test]
fn reprise_d_un_exercice() {
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    let ids = j
        .reprendre_exercice(&RepriseExercice {
            date: d(2025, 10, 1),
            exercice: Exercice(2025),
            droit: n(25, 1),
            supplementaires: n(1, 1),
            pris: n(11, 1),
            couverture: couv(2026, 5, 12),
            motif: "reprise de l'ancien logiciel".to_owned(),
            auteur: "gestionnaire-1".to_owned(),
        })
        .unwrap();
    assert_eq!(ids, vec![0, 1, 2]);
    let e = Exercice(2025);
    assert_eq!(j.droit_exercice(e).unwrap(), n(26, 1));
    assert_eq!(j.pris_exercice(e).unwrap(), n(11, 1));
    assert_eq!(j.solde_exercice(e).unwrap(), n(15, 1));
    assert_eq!(j.jours_supplementaires_conventionnels(e).unwrap(), n(1, 1));
    assert_eq!(j.jours_anciennete(e).unwrap(), n(0, 1));
    assert!(
        j.jours_pris_du_mois(Periode::new(2025, 10).unwrap())
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        j.mouvements()[2].source,
        Source::Reprise {
            part: PartReprise::Pris,
            ..
        }
    ));
    // Rejouable : le journal se reconstitue à l'identique.
    let rejoue = Journal::rejouer(UniteJours::Ouvres, j.mouvements().to_vec()).unwrap();
    assert_eq!(rejoue, j);
}

/// Une reprise sans jours supplémentaires ni jours pris n'inscrit que le droit ; une reprise est
/// refusée sur un exercice qui a déjà un mouvement, avec un droit nul, un nombre négatif ou sans
/// motif. Rien n'est inscrit en cas de refus.
#[test]
fn reprise_refusee() {
    let base = RepriseExercice {
        date: d(2025, 10, 1),
        exercice: Exercice(2025),
        droit: n(25, 1),
        supplementaires: n(0, 1),
        pris: n(0, 1),
        couverture: couv(2026, 5, 12),
        motif: "reprise".to_owned(),
        auteur: "g".to_owned(),
    };
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    assert_eq!(j.reprendre_exercice(&base).unwrap(), vec![0]);
    let avant = j.clone();
    assert!(j.reprendre_exercice(&base).is_err());
    assert_eq!(j, avant);
    for r in [
        RepriseExercice {
            droit: n(0, 1),
            ..base.clone()
        },
        RepriseExercice {
            supplementaires: n(-1, 1),
            ..base.clone()
        },
        RepriseExercice {
            pris: n(-1, 1),
            ..base.clone()
        },
        RepriseExercice {
            motif: " ".to_owned(),
            ..base.clone()
        },
        RepriseExercice {
            auteur: String::new(),
            pris: n(3, 1),
            ..base.clone()
        },
    ] {
        let mut k = Journal::nouveau(UniteJours::Ouvres);
        assert!(k.reprendre_exercice(&r).is_err(), "{r:?}");
        assert!(k.mouvements().is_empty(), "{r:?}");
    }
}

/// Maintien pendant le congé (L. 3141-24 II), méthode des unités réelles : bulletins de référence
/// 07 (2 600 × 5 / 22 = 590,909… → 590,91) et 08 (3 000 × 10 / 22 = 1 363,636… → 1 363,64) ;
/// demi-centime : 100,01 × 1 / 2 = 50,005 → 50,01 (s'éloigne de zéro) ; aucun jour : 0,00.
#[test]
fn regle_maintien_au_prorata_des_jours_du_mois() {
    assert_eq!(
        maintien_au_prorata(m("2600.00"), &n(5, 1), &n(22, 1)).unwrap(),
        m("590.91")
    );
    assert_eq!(
        maintien_au_prorata(m("3000.00"), &n(10, 1), &n(22, 1)).unwrap(),
        m("1363.64")
    );
    assert_eq!(
        maintien_au_prorata(m("100.01"), &n(1, 1), &n(2, 1)).unwrap(),
        m("50.01")
    );
    assert_eq!(
        maintien_au_prorata(m("2600.00"), &n(0, 1), &n(22, 1)).unwrap(),
        m("0.00")
    );
    // Tout le mois en congé : le salaire de base entier.
    assert_eq!(
        maintien_au_prorata(m("2600.00"), &n(22, 1), &n(22, 1)).unwrap(),
        m("2600.00")
    );
    assert!(maintien_au_prorata(m("2600.00"), &n(1, 1), &n(0, 1)).is_err());
    assert!(maintien_au_prorata(m("2600.00"), &n(23, 1), &n(22, 1)).is_err());
    assert!(maintien_au_prorata(m("2600.00"), &n(-1, 1), &n(22, 1)).is_err());
}

/// Jours décomptés d'un mois, en jours ouvrés du lundi au vendredi : octobre 2026, 22 (aucun
/// férié) ; juillet 2026, 23 jours du lundi au vendredi moins le 14 juillet chômé, 22.
#[test]
fn jours_decomptes_d_un_mois() {
    let config = syntec_ouvres();
    assert_eq!(
        jours_decomptes_du_mois(&config, Periode::new(2026, 10).unwrap(), &BTreeSet::new())
            .unwrap(),
        n(22, 1)
    );
    assert_eq!(
        jours_decomptes_du_mois(
            &config,
            Periode::new(2026, 7).unwrap(),
            &BTreeSet::from([d(2026, 7, 14)])
        )
        .unwrap(),
        n(22, 1)
    );
}

fn reprise_couvrant(droit: num_rational::BigRational, couverture: Couverture) -> RepriseExercice {
    RepriseExercice {
        date: d(2025, 6, 1),
        exercice: Exercice(2025),
        droit,
        supplementaires: n(0, 1),
        pris: n(0, 1),
        couverture,
        motif: "reprise".to_owned(),
        auteur: "g".to_owned(),
    }
}

/// L. 3141-3 et L. 3141-7 sur **toute** la période, reprise comprise (seconde revue juridique).
/// Attendus calculés depuis le texte : 12 mois de travail effectif × 2,5 = 30 jours ouvrables
/// (entier, au plafond de 30), × 5/6 (CCN Syntec 5.1, 1.) = 25 jours ouvrés.
/// - Reprise de 11 mois (juin 2025 à avril 2026) à 275/12 jours ouvrés (27,5 ouvrables non
///   arrondis), puis mai acquis : droit 25 (et non 275/12 + 5/2 = 305/12).
/// - Nombre impair de mois après la reprise : 9 mois repris (22,5 ouvrables, 75/4 ouvrés), puis
///   mars, avril, mai : après mars 10 mois = 25 ouvrables → 125/6 ouvrés ; après avril 11 mois =
///   27,5 → 28 ouvrables → 70/3 ; après mai 30 → 25. Total 25 (l'ancien calcul donnait 305/12).
/// - Plafond : 11 mois repris à 25 jours (droit déjà au plafond) : mai n'ajoute rien (25, pas 27,5).
#[test]
fn regle_reprise_dans_le_cumul_arrondi_et_plafond_sur_la_periode() {
    let p = params();
    let config = syntec_ouvres();
    let e = Exercice(2025);
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    j.reprendre_exercice(&reprise_couvrant(n(275, 12), couv(2026, 4, 11)))
        .unwrap();
    let (_, mai) = j
        .acquerir_mois(&config, &p, &mois_entier(2026, 5, Some(d(2024, 1, 1))))
        .unwrap();
    assert_eq!(mai, n(25, 12));
    assert_eq!(j.droit_exercice(e).unwrap(), n(25, 1));

    let mut j = Journal::nouveau(UniteJours::Ouvres);
    j.reprendre_exercice(&reprise_couvrant(n(75, 4), couv(2026, 2, 9)))
        .unwrap();
    for (mois, apres) in [(3, n(125, 6)), (4, n(70, 3)), (5, n(25, 1))] {
        j.acquerir_mois(&config, &p, &mois_entier(2026, mois, Some(d(2024, 1, 1))))
            .unwrap();
        assert_eq!(j.droit_exercice(e).unwrap(), apres, "mois {mois}");
    }

    let mut j = Journal::nouveau(UniteJours::Ouvres);
    j.reprendre_exercice(&reprise_couvrant(n(25, 1), couv(2026, 4, 11)))
        .unwrap();
    let (_, mai) = j
        .acquerir_mois(&config, &p, &mois_entier(2026, 5, Some(d(2024, 1, 1))))
        .unwrap();
    assert_eq!(mai, n(0, 1));
    assert_eq!(j.droit_exercice(e).unwrap(), n(25, 1));
}

/// Un droit repris au-delà de celui du cumul est refusé à la première acquisition ; un mois
/// couvert par la reprise ne s'acquiert pas une seconde fois ; un cumul négatif est refusé.
#[test]
fn reprise_couverture_refus() {
    let p = params();
    let config = syntec_ouvres();
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    j.reprendre_exercice(&reprise_couvrant(n(26, 1), couv(2026, 4, 11)))
        .unwrap();
    let avant = j.clone();
    let r = j.acquerir_mois(&config, &p, &mois_entier(2026, 5, Some(d(2024, 1, 1))));
    assert!(
        matches!(r, Err(ErreurConges::NonPrisEnCharge { .. })),
        "{r:?}"
    );
    assert_eq!(j, avant);

    let mut j = Journal::nouveau(UniteJours::Ouvres);
    j.reprendre_exercice(&reprise_couvrant(n(25, 1), couv(2026, 5, 12)))
        .unwrap();
    for mois in [4, 5] {
        let r = j.acquerir_mois(&config, &p, &mois_entier(2026, mois, Some(d(2024, 1, 1))));
        assert!(
            r.unwrap_err()
                .to_string()
                .contains("couvert par la reprise")
        );
    }
    j.acquerir_mois(&config, &p, &mois_entier(2026, 6, Some(d(2024, 1, 1))))
        .unwrap();

    let mut negatif = couv(2026, 4, 11);
    negatif.cumul.travail_effectif = Nombre(n(-1, 1));
    let mut k = Journal::nouveau(UniteJours::Ouvres);
    assert!(
        k.reprendre_exercice(&reprise_couvrant(n(25, 1), negatif))
            .is_err()
    );
    assert!(k.mouvements().is_empty());
    // Maintien conventionnel sans arrêt non professionnel : incohérent, refusé.
    let mut incoherent = couv(2026, 4, 10);
    incoherent.cumul.arret_avec_maintien = Nombre(n(1, 1));
    assert!(
        k.reprendre_exercice(&reprise_couvrant(n(20, 1), incoherent))
            .is_err()
    );
    assert!(k.mouvements().is_empty());
}
