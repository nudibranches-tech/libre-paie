//! Tests `regle_*` : chaque résultat attendu est calculé à la main, à partir du texte de la source
//! citée, sans appeler le module. Sources : DILA LEGI (`fixtures/sources/regles/legi-articles.txt`,
//! base à jour au 18/12/2026) et KALI Syntec (`kali-syntec-articles.txt`, `@socialgouv/kali-data`
//! 3.540.0), consultées le 19/12/2026. Ni l'une ni l'autre n'est une lecture sur Légifrance.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use std::collections::BTreeSet;

use commun::{config_ouvrables, config_ouvres, d, n, params};
use paie_conges::{
    CumulMois, EntreeReport, Exercice, Journal, MoisAcquisition, Nature, PeriodeConge,
    PolitiqueSolde, RemunerationsReference, Source, UniteJours, decompter, indemnite,
};
use paie_moteur::Nombre;
use paie_types::{Montant, Periode};

fn mois(
    annee: u16,
    m: u8,
    travail: (i64, i64),
    arret: (i64, i64),
    maintien: (i64, i64),
) -> MoisAcquisition {
    MoisAcquisition {
        periode: Periode::new(annee, m).unwrap(),
        // Contrat ouvert avant toute période de ces tests.
        debut_contrat: d(2000, 1, 1),
        fin_contrat: None,
        travail_effectif: Nombre(n(travail.0, travail.1)),
        arret_non_professionnel: Nombre(n(arret.0, arret.1)),
        arret_avec_maintien: Nombre(n(maintien.0, maintien.1)),
        // Embauche au 01/01/2026 : moins de 5 ans à toute date d'ouverture de ces tests.
        date_anciennete: Some(d(2026, 1, 1)),
    }
}

const TRAVAIL: ((i64, i64), (i64, i64), (i64, i64)) = ((1, 1), (0, 1), (0, 1));
const ARRET: ((i64, i64), (i64, i64), (i64, i64)) = ((0, 1), (1, 1), (0, 1));

fn acquerir(
    j: &mut Journal,
    config: &paie_conges::ConfigConges,
    annee: u16,
    m: u8,
    t: ((i64, i64), (i64, i64), (i64, i64)),
) -> num_rational::BigRational {
    let p = params();
    let (_, jours) = j
        .acquerir_mois(config, &p, &mois(annee, m, t.0, t.1, t.2))
        .unwrap();
    jours
}

/// L. 3141-3 (2,5 jours ouvrables par mois de travail effectif), L. 3141-5-1 (2 jours par mois
/// d'arrêt non professionnel, au plus 24), L. 3141-7 (entier immédiatement supérieur, sur le total).
/// Exercice 2026 (01/06/2026 au 31/05/2027) : juin à août travaillés, septembre à novembre en
/// arrêt maladie non professionnel, décembre travaillé.
///
/// Cumul après chaque mois (travail ; arrêt) → total = ⌈2,5 × travail + 2 × arrêt⌉ :
/// juin (1 ; 0) 2,5 → 3 ; juillet (2 ; 0) 5 ; août (3 ; 0) 7,5 → 8 ;
/// septembre (3 ; 1) 9,5 → 10 ; octobre (3 ; 2) 11,5 → 12 ; novembre (3 ; 3) 13,5 → 14 ;
/// décembre (4 ; 3) 16. Acquisitions du mois : 3, 2, 3, 2, 2, 2, 2 ; total 16.
#[test]
fn regle_acquisition_pendant_un_arret_maladie_l3141_5_1() {
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    let plan = [
        (2026, 6, TRAVAIL, 3),
        (2026, 7, TRAVAIL, 2),
        (2026, 8, TRAVAIL, 3),
        (2026, 9, ARRET, 2),
        (2026, 10, ARRET, 2),
        (2026, 11, ARRET, 2),
        (2026, 12, TRAVAIL, 2),
    ];
    for (a, m, t, attendu) in plan {
        assert_eq!(acquerir(&mut j, &config, a, m, t), n(attendu, 1), "{a}-{m}");
    }
    assert_eq!(j.solde_exercice(Exercice(2026)).unwrap(), n(16, 1));
}

/// L. 3141-5-1 : 12 mois d'arrêt non professionnel : 2 × 12 = 24, plafond de 24 atteint pile ;
/// un mois d'arrêt de plus n'ajoute rien.
#[test]
fn regle_arret_non_professionnel_plafond_de_24_jours_l3141_5_1() {
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    for m in [6, 7, 8, 9, 10, 11, 12] {
        assert_eq!(acquerir(&mut j, &config, 2026, m, ARRET), n(2, 1));
    }
    for m in [1, 2, 3, 4, 5] {
        assert_eq!(
            acquerir(&mut j, &config, 2027, m, ARRET),
            n(2, 1),
            "2027-{m}"
        );
    }
    assert_eq!(j.solde_exercice(Exercice(2026)).unwrap(), n(24, 1));
}

/// L. 3141-3 : 12 × 2,5 = 30 jours ouvrables, plafond de 30 ; année complète.
#[test]
fn regle_acquisition_annee_complete_30_jours_l3141_3() {
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    let mut total = n(0, 1);
    for (a, m) in [
        (2026, 6),
        (2026, 7),
        (2026, 8),
        (2026, 9),
        (2026, 10),
        (2026, 11),
        (2026, 12),
        (2027, 1),
        (2027, 2),
        (2027, 3),
        (2027, 4),
        (2027, 5),
    ] {
        total += acquerir(&mut j, &config, a, m, TRAVAIL);
    }
    assert_eq!(total, n(30, 1));
}

/// CCN Syntec 5.5 : un arrêt non professionnel avec maintien de salaire compte comme du travail
/// effectif (2,5 jours). Huit mois de travail (juin 2026 à janvier 2027, 20 jours), puis février à
/// mai 2027 en arrêt, dont février, mars et avril avec maintien.
/// Avec Syntec : février (travail 9) 22,5 → 23 (+3) ; mars (10) 25 (+2) ; avril (11) 27,5 → 28 (+3) ;
/// mai (11 ; arrêt 1 sans maintien) 27,5 + 2 = 29,5 → 30 (+2) ; total 30.
/// Loi seule : février 20 + 2 = 22 (+2), mars 24, avril 26, mai 28 ; total 28.
#[test]
fn regle_acquisition_syntec_arret_avec_maintien_ccn_5_5() {
    let arret_maintien = ((0, 1), (1, 1), (1, 1));
    for (syntec, attendus, total) in [(true, [3, 2, 3, 2], 30), (false, [2, 2, 2, 2], 28)] {
        let config = config_ouvrables(syntec);
        let mut j = Journal::nouveau(UniteJours::Ouvrables);
        for (a, m) in [
            (2026, 6),
            (2026, 7),
            (2026, 8),
            (2026, 9),
            (2026, 10),
            (2026, 11),
            (2026, 12),
            (2027, 1),
        ] {
            acquerir(&mut j, &config, a, m, TRAVAIL);
        }
        assert_eq!(j.solde_exercice(Exercice(2026)).unwrap(), n(20, 1));
        let suite = [
            (2027, 2, arret_maintien),
            (2027, 3, arret_maintien),
            (2027, 4, arret_maintien),
            (2027, 5, ARRET),
        ];
        for ((a, m, t), attendu) in suite.into_iter().zip(attendus) {
            assert_eq!(
                acquerir(&mut j, &config, a, m, t),
                n(attendu, 1),
                "syntec={syntec} {a}-{m}"
            );
        }
        assert_eq!(j.solde_exercice(Exercice(2026)).unwrap(), n(total, 1));
    }
}

/// Dossier en jours ouvrés (choix du dossier) : 30 jours ouvrables = 25 jours ouvrés (30 × 5/6) ;
/// premier mois 3 ouvrables × 5/6 = 2,5 ouvrés, sans arrondi.
#[test]
fn regle_dossier_en_jours_ouvres_conversion_5_sur_6() {
    let config = config_ouvres();
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    assert_eq!(acquerir(&mut j, &config, 2026, 6, TRAVAIL), n(5, 2));
    for (a, m) in [
        (2026, 7),
        (2026, 8),
        (2026, 9),
        (2026, 10),
        (2026, 11),
        (2026, 12),
        (2027, 1),
        (2027, 2),
        (2027, 3),
        (2027, 4),
        (2027, 5),
    ] {
        acquerir(&mut j, &config, a, m, TRAVAIL);
    }
    assert_eq!(j.solde_exercice(Exercice(2026)).unwrap(), n(25, 1));
}

/// L. 3141-19-1 et L. 3141-19-3 (report de quinze mois à compter de l'information).
/// Exercice 2026, arrêt d'octobre 2026 à mars 2027, reprise le 15/03/2027, information du salarié
/// le 30/03/2027, dans le mois qui suit la reprise (limite 15/04/2027). Fin du report :
/// 30/03/2027 + 15 mois = 30/06/2028. Sans report, l'exercice 2026 expirerait le 31/05/2028
/// (dernier jour de l'exercice suivant) : l'échéance retenue est le 30/06/2028.
/// Une prise le 15/06/2028 est encore possible, pas le 01/07/2028 ; la perte est constatée au
/// 01/07/2028.
#[test]
fn regle_report_maladie_quinze_mois_l3141_19_1() {
    let config = config_ouvrables(false);
    let p = params();
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    j.regulariser(
        d(2026, 6, 1),
        Exercice(2026),
        n(10, 1),
        "reprise de compteur d'essai",
        "test",
    )
    .unwrap();
    let r = j
        .reporter_maladie(
            &config,
            &p,
            Exercice(2026),
            &EntreeReport {
                date_reprise: d(2027, 3, 15),
                date_information: d(2027, 3, 30),
                suspendu_depuis_un_an_a_la_fin_de_la_reference: false,
            },
        )
        .unwrap();
    assert!(r.information_dans_le_delai);
    assert!(!r.report_expire_avant_la_reprise);
    assert_eq!(r.fin_periode_report, d(2028, 6, 30));
    assert_eq!(r.echeance_retenue, d(2028, 6, 30));
    assert_eq!(j.echeance(&config, Exercice(2026)).unwrap(), d(2028, 6, 30));
    assert_eq!(
        j.solde_disponible(&config, d(2028, 6, 15)).unwrap(),
        n(10, 1)
    );
    assert_eq!(j.solde_disponible(&config, d(2028, 7, 1)).unwrap(), n(0, 1));
    let pertes = j.constater_pertes(&config, d(2028, 7, 1)).unwrap();
    assert_eq!(pertes.len(), 1);
    let perte = &j.mouvements()[usize::try_from(pertes[0]).unwrap()];
    assert_eq!(perte.nature, Nature::Perte);
    assert_eq!(perte.date, d(2028, 7, 1));
    assert_eq!(perte.jours.valeur(), &n(-10, 1));
    assert!(
        j.constater_pertes(&config, d(2028, 7, 1))
            .unwrap()
            .is_empty()
    );
}

/// L. 3141-19-2 : jours acquis pendant un arrêt, contrat suspendu depuis plus d'un an à la fin de
/// la période de référence (31/05/2027). Le report court dès la fin de la période de référence :
/// 31/05/2027 + 15 mois = 31/08/2028 ; non expiré à la reprise du 01/09/2027 ; suspendu de la
/// reprise à l'information (20/09/2027) : 19 jours, donc fin le 31/08/2028 + 19 jours = 19/09/2028.
#[test]
fn regle_report_maladie_suspendu_depuis_un_an_l3141_19_2() {
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    j.regulariser(
        d(2026, 6, 1),
        Exercice(2026),
        n(24, 1),
        "reprise de compteur d'essai",
        "test",
    )
    .unwrap();
    let r = j
        .reporter_maladie(
            &config,
            &params(),
            Exercice(2026),
            &EntreeReport {
                date_reprise: d(2027, 9, 1),
                date_information: d(2027, 9, 20),
                suspendu_depuis_un_an_a_la_fin_de_la_reference: true,
            },
        )
        .unwrap();
    assert!(!r.report_expire_avant_la_reprise);
    assert_eq!(r.fin_periode_report, d(2028, 9, 19));
}

/// L. 3141-19-3 : l'information avant la reprise est refusée par la règle (échec fermé).
#[test]
fn regle_report_information_avant_la_reprise_refusee() {
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    let r = j.reporter_maladie(
        &config,
        &params(),
        Exercice(2026),
        &EntreeReport {
            date_reprise: d(2027, 3, 15),
            date_information: d(2027, 3, 1),
            suspendu_depuis_un_an_a_la_fin_de_la_reference: false,
        },
    );
    assert!(r.is_err());
    assert!(j.mouvements().is_empty());
}

/// Ordre « N-1 puis N » : l'exercice 2025 (échéance 31/05/2027) est consommé avant l'exercice
/// 2026. Soldes : 2025 = 5, 2026 = 10. Une prise de 7 jours le 10/12/2026 : 5 sur 2025, 2 sur
/// 2026 ; restent 0 et 8. Après l'échéance de 2025, un solde de 3 sur 2025 est perdu : prise de 4
/// le 05/06/2027 sur 2026 seulement.
#[test]
fn regle_prise_exercice_precedent_d_abord() {
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    j.regulariser(
        d(2025, 6, 1),
        Exercice(2025),
        n(5, 1),
        "reprise de compteur d'essai",
        "test",
    )
    .unwrap();
    j.regulariser(
        d(2026, 6, 1),
        Exercice(2026),
        n(10, 1),
        "reprise de compteur d'essai",
        "test",
    )
    .unwrap();
    let r = j.prendre(&config, d(2026, 12, 10), &n(7, 1), 1).unwrap();
    assert!(r.manque.is_none());
    assert_eq!(j.solde_exercice(Exercice(2025)).unwrap(), n(0, 1));
    assert_eq!(j.solde_exercice(Exercice(2026)).unwrap(), n(8, 1));

    let mut k = Journal::nouveau(UniteJours::Ouvrables);
    k.regulariser(
        d(2025, 6, 1),
        Exercice(2025),
        n(3, 1),
        "reprise de compteur d'essai",
        "test",
    )
    .unwrap();
    k.regulariser(
        d(2026, 6, 1),
        Exercice(2026),
        n(10, 1),
        "reprise de compteur d'essai",
        "test",
    )
    .unwrap();
    k.prendre(&config, d(2027, 6, 5), &n(4, 1), 2).unwrap();
    assert_eq!(k.solde_exercice(Exercice(2025)).unwrap(), n(3, 1));
    assert_eq!(k.solde_exercice(Exercice(2026)).unwrap(), n(6, 1));
}

/// Solde insuffisant : choix du dossier. Solde 2, demande 5 : « signaler » accepte et signale
/// 3 jours manquants (solde −3 sur l'exercice courant) ; « bloquer » refuse sans modifier le
/// journal.
#[test]
fn regle_solde_insuffisant_signale_ou_bloque_au_choix_du_dossier() {
    let mut config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    j.regulariser(
        d(2026, 6, 1),
        Exercice(2026),
        n(2, 1),
        "reprise de compteur d'essai",
        "test",
    )
    .unwrap();
    let avant = j.clone();
    let r = j.prendre(&config, d(2026, 12, 1), &n(5, 1), 1).unwrap();
    assert_eq!(r.manque, Some(n(3, 1)));
    assert_eq!(j.solde_exercice(Exercice(2026)).unwrap(), n(-3, 1));

    config.politique_solde = PolitiqueSolde::Bloquer;
    let mut k = avant.clone();
    assert!(k.prendre(&config, d(2026, 12, 1), &n(5, 1), 1).is_err());
    assert_eq!(k, avant);
}

/// L. 3141-23 2° b) (DILA LEGI, 19/12/2026) : au moins 3 jours (et au plus 5) pris hors de la
/// période de prise (1er mai au 31 octobre) donnent 1 jour supplémentaire ; au moins 6, deux ; les
/// jours de congé principal au-delà de 24 ne comptent pas. La règle est en Catala
/// (`Fractionnement`), testée aussi par `clerk` ; ici, le branchement au journal. Droit : 24 jours.
/// Exercice 2026 ; prises de novembre 2026 (4 jours) et janvier 2027 (2 jours) : 6 jours hors
/// période → 2 jours. Annulation de la prise de janvier : 4 jours → 1 jour (régularisation −1).
/// Prise de 2 jours seulement : 0. Prise d'août (dans la période) : 0. Renonciation : 0.
#[test]
fn regle_fractionnement_l3141_23() {
    let config = config_ouvrables(false);
    let p = params();
    let monte = |prises: &[(paie_referentiel::time::Date, i64)]| {
        let mut j = Journal::nouveau(UniteJours::Ouvrables);
        j.regulariser(
            d(2026, 6, 1),
            Exercice(2026),
            n(24, 1),
            "reprise de compteur d'essai",
            "test",
        )
        .unwrap();
        for (i, (date, jours)) in prises.iter().enumerate() {
            j.prendre(&config, *date, &n(*jours, 1), u64::try_from(i).unwrap())
                .unwrap();
        }
        j
    };
    let mut j = monte(&[(d(2026, 11, 9), 4), (d(2027, 1, 11), 2)]);
    assert_eq!(
        j.jours_pris_hors_periode(&config, &p, Exercice(2026))
            .unwrap(),
        n(6, 1)
    );
    j.fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), false)
        .unwrap();
    let frac: Vec<_> = j
        .mouvements()
        .iter()
        .filter(|m| matches!(m.source, Source::Fractionnement { .. }))
        .collect();
    assert_eq!(frac.len(), 1);
    assert_eq!(frac[0].jours.valeur(), &n(2, 1));
    assert_eq!(frac[0].nature, Nature::Acquisition);
    assert!(
        j.fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), false)
            .unwrap()
            .is_none()
    );

    j.annuler_prises(d(2027, 1, 12), 1).unwrap();
    assert_eq!(
        j.jours_pris_hors_periode(&config, &p, Exercice(2026))
            .unwrap(),
        n(4, 1)
    );
    j.fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), false)
        .unwrap();
    let dernier = j.mouvements().last().unwrap();
    assert_eq!(dernier.nature, Nature::Regularisation);
    assert_eq!(dernier.jours.valeur(), &n(-1, 1));

    let mut deux = monte(&[(d(2026, 11, 9), 2)]);
    assert!(
        deux.fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), false)
            .unwrap()
            .is_none()
    );
    let mut ete = monte(&[(d(2027, 8, 3), 6)]);
    assert!(
        ete.fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), false)
            .unwrap()
            .is_none()
    );
    let mut renonce = monte(&[(d(2026, 11, 9), 6)]);
    assert!(
        renonce
            .fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), true)
            .unwrap()
            .is_none()
    );
}

/// L. 3141-24 I : indemnité = un dixième de la rémunération de référence, au prorata des jours
/// pris ; II : jamais moins que le maintien de salaire.
/// 30 000,00 € ; 5 jours sur 25 de droit : 30 000 / 10 = 3 000 ; × 5/25 = 600,00 €.
/// Maintien 580,00 € : 600,00 € (dixième). Maintien 640,00 € : 640,00 €.
/// Avec 2 000,00 € de rémunération d'arrêts non professionnels pris à 80 % (L. 3141-24 I 4°) :
/// (30 000 + 1 600) / 10 = 3 160 ; × 5/25 = 632,00 €.
#[test]
fn regle_indemnite_dixieme_ou_maintien_l3141_24() {
    let p = params();
    let m = |s: &str| s.parse::<Montant>().unwrap();
    let cinq = n(5, 1);
    let droit = n(25, 1);
    let r = |reference: &str, arrets: &str, maintien: &str| RemunerationsReference {
        reference: m(reference),
        arrets_non_professionnels: m(arrets),
        maintien: m(maintien),
    };
    let a = indemnite(
        &p.indemnite(),
        &cinq,
        &droit,
        &n(0, 1),
        &r("30000.00", "0.00", "580.00"),
    )
    .unwrap();
    assert_eq!(
        (a.dixieme, a.indemnite, a.maintien_plus_favorable),
        (m("600.00"), m("600.00"), false)
    );
    let b = indemnite(
        &p.indemnite(),
        &cinq,
        &droit,
        &n(0, 1),
        &r("30000.00", "0.00", "640.00"),
    )
    .unwrap();
    assert_eq!(
        (b.dixieme, b.indemnite, b.maintien_plus_favorable),
        (m("600.00"), m("640.00"), true)
    );
    let c = indemnite(
        &p.indemnite(),
        &cinq,
        &droit,
        &n(0, 1),
        &r("30000.00", "2000.00", "580.00"),
    )
    .unwrap();
    assert_eq!(c.indemnite, m("632.00"));
}

/// Décompte (jours ouvrables ou ouvrés, choix du dossier). Lundi 15/02/2027 au vendredi
/// 19/02/2027 : 5 dans les deux unités. Jusqu'au dimanche 21 : 6 ouvrables (lundi à samedi), 5
/// ouvrés. Un jour férié chômé (mercredi 17) en moins : 4. Première journée après-midi seulement :
/// 4,5. Chevauchement de deux mois, jeudi 25/02 au mardi 02/03/2027 en ouvrés : 2 en février,
/// 2 en mars.
#[test]
fn regle_decompte_ouvrables_et_ouvres() {
    let ouvrables = config_ouvrables(false);
    let ouvres = config_ouvres();
    let aucun = BTreeSet::new();
    let p = |debut, fin, dd, df| PeriodeConge {
        debut,
        fin,
        demi_debut: dd,
        demi_fin: df,
    };
    let semaine = p(d(2027, 2, 15), d(2027, 2, 19), false, false);
    assert_eq!(decompter(&ouvrables, &semaine, &aucun).unwrap(), n(5, 1));
    assert_eq!(decompter(&ouvres, &semaine, &aucun).unwrap(), n(5, 1));
    let jusqu_au_dimanche = p(d(2027, 2, 15), d(2027, 2, 21), false, false);
    assert_eq!(
        decompter(&ouvrables, &jusqu_au_dimanche, &aucun).unwrap(),
        n(6, 1)
    );
    assert_eq!(
        decompter(&ouvres, &jusqu_au_dimanche, &aucun).unwrap(),
        n(5, 1)
    );
    let ferie: BTreeSet<_> = [d(2027, 2, 17)].into();
    assert_eq!(decompter(&ouvres, &semaine, &ferie).unwrap(), n(4, 1));
    let demi = p(d(2027, 2, 15), d(2027, 2, 19), true, false);
    assert_eq!(decompter(&ouvres, &demi, &aucun).unwrap(), n(9, 2));
    let deux_mois = p(d(2027, 2, 25), d(2027, 3, 2), false, false);
    let par_mois = paie_conges::decompter_par_mois(&ouvres, &deux_mois, &aucun).unwrap();
    assert_eq!(
        par_mois,
        vec![(d(2027, 2, 25), n(2, 1)), (d(2027, 3, 1), n(2, 1))]
    );
}

#[test]
fn le_journal_refuse_un_mouvement_incoherent_et_rejoue_a_l_identique() {
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    j.regulariser(
        d(2026, 6, 1),
        Exercice(2026),
        n(3, 1),
        "reprise de compteur d'essai",
        "test",
    )
    .unwrap();
    assert!(
        j.regulariser(d(2026, 6, 1), Exercice(2026), n(0, 1), "motif", "test")
            .is_err()
    );
    assert!(
        j.regulariser(d(2026, 6, 1), Exercice(2026), n(1, 1), " ", "test")
            .is_err()
    );
    let copie = Journal::rejouer(UniteJours::Ouvrables, j.mouvements().to_vec()).unwrap();
    assert_eq!(copie, j);
    let mut tronque = j.mouvements().to_vec();
    tronque[0].id = 7;
    assert!(Journal::rejouer(UniteJours::Ouvrables, tronque).is_err());
    let cumul = CumulMois::nul();
    assert_eq!(cumul.travail_effectif, Nombre::zero());
}

/// Le journal passe à la règle Catala les jours dus : 30 jours dus (excédent 6) et 6 jours pris hors
/// période : 0 jour supplémentaire (lecture non validée, voir `regles/README.md`). Un dossier avec
/// une stipulation conventionnelle de fractionnement, ou en jours ouvrés sans rapport, est refusé.
#[test]
fn fractionnement_jours_au_dela_de_24_et_refus() {
    let config = config_ouvrables(false);
    let p = params();
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    j.regulariser(
        d(2026, 6, 1),
        Exercice(2026),
        n(30, 1),
        "reprise d'essai",
        "test",
    )
    .unwrap();
    j.prendre(&config, d(2026, 11, 9), &n(6, 1), 1).unwrap();
    assert!(
        j.fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), false)
            .unwrap()
            .is_none()
    );

    let mut stipule = config_ouvrables(false);
    stipule.stipulation_fractionnement = true;
    assert!(
        j.fractionner(&stipule, &p, Exercice(2026), d(2027, 5, 31), false)
            .is_err()
    );

    let mut sans_rapport = config_ouvres();
    sans_rapport.ratio_ouvres = None;
    let mut o = Journal::nouveau(UniteJours::Ouvres);
    assert!(
        o.fractionner(&sans_rapport, &p, Exercice(2026), d(2027, 5, 31), false)
            .is_err()
    );
}

/// L. 3141-3 (LEGIARTI000033020826) : « deux jours et demi ouvrables par mois de travail effectif
/// chez le même employeur ». Un mois entièrement antérieur à l'entrée ou postérieur à la sortie
/// n'est pas un mois de travail chez cet employeur : rien ne s'y acquiert, et le refus n'inscrit
/// rien. Entrée le 01/12/2026, sortie le 15/02/2027 :
/// - novembre 2026 (avant l'entrée) et mars 2027 (après la sortie) : refusés, journal inchangé ;
/// - contrôle positif : décembre 2026, mois entier, 2,5 jours → total ⌈2,5⌉ = 3 (L. 3141-7) ;
///   janvier 2027, mois entier, cumul 5 → +2 ; février 2027, mois de sortie couvert en partie,
///   accepté avec la part déclarée par l'appelant (1/2 : cumul 2,5 × 2,5 = 6,25 → 7, soit +2).
#[test]
fn regle_aucune_acquisition_hors_du_contrat_l3141_3() {
    let config = config_ouvrables(false);
    let p = params();
    let contrat = |a: u16, m: u8, t: (i64, i64)| MoisAcquisition {
        periode: Periode::new(a, m).unwrap(),
        debut_contrat: d(2026, 12, 1),
        fin_contrat: Some(d(2027, 2, 15)),
        travail_effectif: Nombre(n(t.0, t.1)),
        arret_non_professionnel: Nombre(n(0, 1)),
        arret_avec_maintien: Nombre(n(0, 1)),
        date_anciennete: Some(d(2026, 12, 1)),
    };
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    for (a, m) in [(2026, 11), (2026, 6), (2027, 3)] {
        let r = j.acquerir_mois(&config, &p, &contrat(a, m, (1, 1)));
        let e = r.expect_err("mois hors du contrat accepté");
        assert!(
            e.to_string().contains("hors du contrat de travail"),
            "{a}-{m} : {e}"
        );
        assert!(j.mouvements().is_empty(), "{a}-{m} : refus qui inscrit");
    }
    // Même une part nulle n'est pas acceptée hors du contrat.
    assert!(
        j.acquerir_mois(&config, &p, &contrat(2026, 11, (0, 1)))
            .is_err()
    );
    let attendus = [
        ((2026, 12), (1, 1), 3),
        ((2027, 1), (1, 1), 2),
        ((2027, 2), (1, 2), 2),
    ];
    for ((a, m), part, jours) in attendus {
        let (_, acquis) = j.acquerir_mois(&config, &p, &contrat(a, m, part)).unwrap();
        assert_eq!(acquis, n(jours, 1), "{a}-{m}");
    }
    assert_eq!(j.solde_exercice(Exercice(2026)).unwrap(), n(7, 1));
    // Le mois de la sortie reste refusé le mois suivant.
    assert!(
        j.acquerir_mois(&config, &p, &contrat(2027, 3, (0, 1)))
            .is_err()
    );
    // Contrat sans fin connue : aucun mois postérieur à l'entrée n'est hors du contrat.
    let ouvert = MoisAcquisition {
        fin_contrat: None,
        ..contrat(2027, 3, (1, 1))
    };
    let mut j2 = Journal::nouveau(UniteJours::Ouvrables);
    assert_eq!(j2.acquerir_mois(&config, &p, &ouvert).unwrap().1, n(3, 1));
    // Bornes : le dernier jour du mois avant l'entrée et le premier jour après la sortie.
    assert!(
        paie_conges::mois_hors_contrat(Periode::new(2026, 11).unwrap(), d(2026, 12, 1), None)
            .unwrap()
    );
    assert!(
        !paie_conges::mois_hors_contrat(Periode::new(2026, 12).unwrap(), d(2026, 12, 31), None)
            .unwrap()
    );
    assert!(
        !paie_conges::mois_hors_contrat(
            Periode::new(2027, 2).unwrap(),
            d(2026, 12, 1),
            Some(d(2027, 2, 1))
        )
        .unwrap()
    );
    assert!(
        paie_conges::mois_hors_contrat(
            Periode::new(2027, 2).unwrap(),
            d(2026, 12, 1),
            Some(d(2027, 1, 31))
        )
        .unwrap()
    );
    // Contrat incohérent (fin avant le début, dans le même mois) : refusé.
    let incoherent = MoisAcquisition {
        debut_contrat: d(2026, 12, 20),
        fin_contrat: Some(d(2026, 12, 10)),
        ..contrat(2026, 12, (1, 2))
    };
    assert!(j2.acquerir_mois(&config, &p, &incoherent).is_err());
}

/// Borne basse d'un droit repris (droit avant l'arrondi de L. 3141-7) au-delà de douze mois :
/// L. 3141-3 plafonne le congé à trente jours ouvrables. 13 mois × 2,5 = 32,5 jours ouvrables,
/// plafonnés à 30 ; en jours ouvrés (dossier 5/6) : 30 × 5/6 = 25. Sans le plafond, on aurait
/// 32,5 ouvrables, soit 27,0833 jours ouvrés. Contrôle : 12 mois donnent exactement le plafond
/// (30 ouvrables, 25 ouvrés), 11 mois 27,5 ouvrables, soit 22,9167 jours ouvrés (275/12).
#[test]
fn regle_borne_basse_du_droit_repris_plafonnee_l3141_3() {
    let p = params();
    let cumul = |mois: i64| CumulMois {
        travail_effectif: Nombre(n(mois, 1)),
        arret_non_professionnel: Nombre(n(0, 1)),
        arret_avec_maintien: Nombre(n(0, 1)),
    };
    let ouvrables = config_ouvrables(false);
    let ouvres = config_ouvres();
    let borne = |c: &paie_conges::ConfigConges, mois| {
        paie_conges::droit_du_cumul_avant_arrondi(c, &p, &cumul(mois)).unwrap()
    };
    assert_eq!(borne(&ouvrables, 13), n(30, 1));
    assert_eq!(borne(&ouvres, 13), n(25, 1));
    assert_eq!(borne(&ouvrables, 12), n(30, 1));
    assert_eq!(borne(&ouvres, 12), n(25, 1));
    assert_eq!(borne(&ouvrables, 11), n(55, 2));
    assert_eq!(borne(&ouvres, 11), n(275, 12));
}
