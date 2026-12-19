//! Tests de la revue des congés : cas calculés à la main depuis les sources citées (DILA LEGI et
//! KALI, 19/12/2026), et tests qui tuent les mutations Rust survivantes.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use std::collections::{BTreeMap, BTreeSet};

use commun::{config_ouvrables, config_ouvres, d, juin, n, params};
use paie_conges::demande::{
    Contexte, Demande, Etat, Evenement, Role, TypeConge, soumettre, transition,
};
use paie_conges::{
    ConfigConges, EntreeReport, Exercice, Journal, MoisAcquisition, Nature, PeriodeConge,
    PolitiqueSolde, RemunerationsReference, Source, UniteJours, variables_du_mois,
};
use paie_moteur::Nombre;
use paie_types::{Montant, Periode};

fn syntec_ouvres() -> ConfigConges {
    // Le rapport du dossier (1/10) est ignoré : pour Syntec il vient du référentiel (5/6).
    ConfigConges::ouvres(PolitiqueSolde::Signaler, juin(), true, Nombre(n(1, 10)))
}

fn regul(j: &mut Journal, annee: i32, jours: i64) {
    j.regulariser(
        d(annee, 6, 1),
        Exercice(annee),
        n(jours, 1),
        "reprise d'essai",
        "test",
    )
    .unwrap();
}

fn mois_travail(annee: u16, m: u8, anciennete: u32) -> MoisAcquisition {
    MoisAcquisition {
        periode: Periode::new(annee, m).unwrap(),
        travail_effectif: Nombre(n(1, 1)),
        arret_non_professionnel: Nombre(n(0, 1)),
        arret_avec_maintien: Nombre(n(0, 1)),
        annees_anciennete: anciennete,
    }
}

fn periode_conge(
    debut: paie_referentiel::time::Date,
    fin: paie_referentiel::time::Date,
) -> PeriodeConge {
    PeriodeConge {
        debut,
        fin,
        demi_debut: false,
        demi_fin: false,
    }
}

/// CCN Syntec 5.1, 3. (KALIARTI000047513845) : en jours ouvrés, au moins 5 jours pris hors période
/// donnent 2 jours ouvrés, 3 ou 4 jours donnent 1 jour ouvré. Dossier Syntec en jours ouvrés,
/// 20 jours ouvrés de congé principal (25 moins la cinquième semaine) ; prises de novembre 2026
/// (hors de la période du 01/05/2027 au 31/10/2027) : 5 → 2 ; 4 → 1 ; 3 → 1 ; 2 → 0. La règle
/// légale en ouvrables aurait donné 5/3 et 5/6 de jour pour 5 et 3 jours ouvrés.
#[test]
fn regle_fractionnement_syntec_en_jours_ouvres_5_1_3() {
    let config = syntec_ouvres();
    let p = params();
    for (pris, attendu) in [(5, 2), (4, 1), (3, 1), (2, 0)] {
        let mut j = Journal::nouveau(UniteJours::Ouvres);
        regul(&mut j, 2026, 20);
        j.prendre(&config, d(2026, 11, 9), &n(pris, 1), 1).unwrap();
        let id = j
            .fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), false)
            .unwrap();
        assert_eq!(id.is_some(), attendu > 0, "pris {pris}");
        assert_eq!(
            j.jours_fractionnement(Exercice(2026)).unwrap(),
            n(attendu, 1),
            "pris {pris}"
        );
    }
    // Cinquième semaine exclue : 25 jours ouvrés dus, 5 hors période : excédent 5, comptés 0.
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    regul(&mut j, 2026, 25);
    j.prendre(&config, d(2026, 11, 9), &n(5, 1), 1).unwrap();
    assert!(
        j.fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), false)
            .unwrap()
            .is_none()
    );
    // Renonciation écrite : rien.
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    regul(&mut j, 2026, 20);
    j.prendre(&config, d(2026, 11, 9), &n(5, 1), 1).unwrap();
    assert!(
        j.fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), true)
            .unwrap()
            .is_none()
    );
    // Un dossier Syntec en jours ouvrables : 5 jours ouvrés = 6 ouvrables, supplément 2 ouvrés
    // = 2,4 ouvrables.
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    regul(&mut j, 2026, 24);
    let ouvrables = ConfigConges::ouvrables(PolitiqueSolde::Signaler, juin(), true);
    j.prendre(&ouvrables, d(2026, 11, 9), &n(6, 1), 1).unwrap();
    j.fractionner(&ouvrables, &p, Exercice(2026), d(2027, 5, 31), false)
        .unwrap();
    assert_eq!(j.jours_fractionnement(Exercice(2026)).unwrap(), n(12, 5));
}

/// L. 3141-24 I, dernier alinéa : 28 800,00 €, 24 jours légaux et 2 de fractionnement, 6 jours
/// pris : 2 880 × 26/24 × 6/26 = 720,00 € (et non 664,62 €). Le moteur reçoit 24 jours de droit.
#[test]
fn regle_dixieme_non_dilue_par_le_fractionnement_l3141_24() {
    let config = config_ouvrables(false);
    let p = params();
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    regul(&mut j, 2026, 24);
    j.prendre(&config, d(2026, 11, 9), &n(6, 1), 1).unwrap();
    j.fractionner(&config, &p, Exercice(2026), d(2027, 5, 31), false)
        .unwrap();
    assert_eq!(j.droit_exercice(Exercice(2026)).unwrap(), n(26, 1));
    let rem = BTreeMap::from([(
        Exercice(2026),
        RemunerationsReference {
            reference: "28800.00".parse::<Montant>().unwrap(),
            arrets_non_professionnels: "0.00".parse().unwrap(),
            maintien: "100.00".parse().unwrap(),
        },
    )]);
    let v = variables_du_mois(&j, &p, Periode::new(2026, 11).unwrap(), &rem).unwrap();
    assert_eq!(
        v.lots[0].indemnite.indemnite,
        "720.00".parse::<Montant>().unwrap()
    );
    assert_eq!(v.lots[0].conges_pris.jours_droit.valeur(), &n(24, 1));
    assert!(!v.emissible());
    assert!(
        v.valeurs_non_validees
            .iter()
            .any(|i| i.starts_with("conges-fractionnement"))
    );
}

/// L. 3141-19-1 : une perte constatée à l'échéance (31/05/2027, perte au 01/06/2027) avant que le
/// salarié reprenne (01/09/2027) et soit informé (10/09/2027) est restituée par le report, qui
/// porte l'échéance au 10/12/2028 (10/09/2027 + 15 mois).
#[test]
fn regle_report_restitue_la_perte_constatee_avant_l3141_19_1() {
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    regul(&mut j, 2025, 10);
    j.constater_pertes(&config, d(2027, 6, 15)).unwrap();
    assert_eq!(
        j.solde_disponible(&config, d(2027, 6, 15)).unwrap(),
        n(0, 1)
    );
    let r = j
        .reporter_maladie(
            &config,
            &params(),
            Exercice(2025),
            &EntreeReport {
                date_reprise: d(2027, 9, 1),
                date_information: d(2027, 9, 10),
                suspendu_depuis_un_an_a_la_fin_de_la_reference: false,
            },
        )
        .unwrap();
    assert_eq!(r.echeance_retenue, d(2028, 12, 10));
    assert_eq!(r.pertes_restituees.len(), 1);
    assert_eq!(
        j.solde_disponible(&config, d(2027, 9, 15)).unwrap(),
        n(10, 1)
    );
    assert_eq!(j.droit_exercice(Exercice(2025)).unwrap(), n(10, 1));
    assert!(matches!(
        j.mouvements().last().unwrap().source,
        Source::RestitutionPerte { .. }
    ));
}

/// Mutation : un report ne raccourcit jamais l'échéance. Exercice 2025 (échéance ordinaire
/// 31/05/2027), information le 01/11/2025 : 01/11/2025 + 15 mois = 01/02/2027 < 31/05/2027 :
/// échéance conservée.
#[test]
fn regle_report_ne_raccourcit_pas_l_echeance() {
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    regul(&mut j, 2025, 10);
    let r = j
        .reporter_maladie(
            &config,
            &params(),
            Exercice(2025),
            &EntreeReport {
                date_reprise: d(2025, 10, 20),
                date_information: d(2025, 11, 1),
                suspendu_depuis_un_an_a_la_fin_de_la_reference: false,
            },
        )
        .unwrap();
    assert_eq!(r.fin_periode_report, d(2027, 2, 1));
    assert_eq!(r.echeance_retenue, d(2027, 5, 31));
    assert!(r.pertes_restituees.is_empty());
}

/// L. 3141-13 et L. 3141-23 : la période de prise s'apprécie par exercice. Exercice 2025 (du
/// 01/06/2025 au 31/05/2026), période de prise du 01/05/2026 au 31/10/2026 : 18 jours pris le
/// 03/08/2026 (dans la période) et 6 jours le 10/05/2027 (hors période, reliquat) : 6 jours hors
/// période, 24 dus : 2 jours supplémentaires.
#[test]
fn regle_reliquat_pris_en_mai_suivant_ouvre_le_fractionnement() {
    let config = config_ouvrables(false);
    let p = params();
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    regul(&mut j, 2025, 24);
    j.prendre(&config, d(2026, 8, 3), &n(18, 1), 1).unwrap();
    assert!(
        j.fractionner(&config, &p, Exercice(2025), d(2026, 12, 1), false)
            .unwrap()
            .is_none()
    );
    j.prendre(&config, d(2027, 5, 10), &n(6, 1), 2).unwrap();
    assert_eq!(
        j.jours_pris_hors_periode(&config, &p, Exercice(2025))
            .unwrap(),
        n(6, 1)
    );
    j.fractionner(&config, &p, Exercice(2025), d(2027, 5, 31), false)
        .unwrap();
    assert_eq!(j.jours_fractionnement(Exercice(2025)).unwrap(), n(2, 1));
}

/// Équivalence ouvrés / ouvrables : plancher = jours décomptés par semaine ÷ 6 = 5/6 pour une
/// semaine de 5 jours. 5/6 accepté ; 1 accepté ; 4/6 (20 jours par an) refusé ; 1/10 refusé ;
/// plus de 1 refusé.
#[test]
fn regle_equivalence_ouvres_ouvrables_plancher() {
    let p = params();
    for (num, den, ok) in [
        (5, 6, true),
        (1, 1, true),
        (4, 6, false),
        (1, 10, false),
        (6, 5, false),
    ] {
        let config =
            ConfigConges::ouvres(PolitiqueSolde::Signaler, juin(), false, Nombre(n(num, den)));
        let mut j = Journal::nouveau(UniteJours::Ouvres);
        let r = j.acquerir_mois(&config, &p, &mois_travail(2026, 6, 0));
        assert_eq!(r.is_ok(), ok, "{num}/{den}");
    }
    // Syntec : le rapport vient du référentiel, 5/6 : 3 jours ouvrables du premier mois = 2,5.
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    let (_, jours) = j
        .acquerir_mois(&syntec_ouvres(), &p, &mois_travail(2026, 6, 0))
        .unwrap();
    assert_eq!(jours, n(5, 2));
}

/// CCN Syntec 5.1, 2. : 5, 10, 15 et 20 ans d'ancienneté donnent 1 à 4 jours ouvrés
/// supplémentaires, que ce module n'attribue pas : refus explicite. 4 ans : rien de dû. Hors
/// Syntec : sans effet.
#[test]
fn regle_anciennete_syntec_refusee_quand_due() {
    let p = params();
    for (annees, refus) in [(4, false), (5, true), (12, true), (20, true), (30, true)] {
        let mut j = Journal::nouveau(UniteJours::Ouvrables);
        let config = ConfigConges::ouvrables(PolitiqueSolde::Signaler, juin(), true);
        let r = j.acquerir_mois(&config, &p, &mois_travail(2026, 6, annees));
        assert_eq!(r.is_err(), refus, "{annees} ans");
        if refus {
            assert!(r.unwrap_err().to_string().contains("ancienneté"));
            assert!(j.mouvements().is_empty());
        }
    }
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    j.acquerir_mois(&config_ouvrables(false), &p, &mois_travail(2026, 6, 30))
        .unwrap();
}

/// `prendre` en mode « bloquer » : lot 2025 à −3, lot 2026 à +4 : solde net 1. Une prise de 4 est
/// refusée sans rien inscrire ; une prise de 1 passe.
#[test]
fn regle_prendre_bloquer_tient_compte_des_lots_negatifs() {
    let mut config = config_ouvrables(false);
    config.politique_solde = PolitiqueSolde::Bloquer;
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    regul(&mut j, 2025, -3);
    regul(&mut j, 2026, 4);
    let avant = j.clone();
    assert!(j.prendre(&config, d(2026, 12, 1), &n(4, 1), 1).is_err());
    assert_eq!(j, avant);
    let r = j.prendre(&config, d(2026, 12, 1), &n(1, 1), 2).unwrap();
    assert!(r.manque.is_none());
    // En mode « signaler », la prise de 4 passe et le manque net (3) est signalé.
    config.politique_solde = PolitiqueSolde::Signaler;
    let mut k = avant;
    assert_eq!(
        k.prendre(&config, d(2026, 12, 1), &n(4, 1), 1)
            .unwrap()
            .manque,
        Some(n(3, 1))
    );
}

// --- Mutations survivantes du Rust -------------------------------------------------------------

/// Le jour de l'échéance, le lot est encore valable et aucune perte n'est constatée ; le lendemain,
/// la perte l'est, datée du lendemain.
#[test]
fn echeance_incluse_dans_la_validite() {
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    regul(&mut j, 2025, 5);
    assert_eq!(
        j.solde_disponible(&config, d(2027, 5, 31)).unwrap(),
        n(5, 1)
    );
    assert_eq!(j.solde_disponible(&config, d(2027, 6, 1)).unwrap(), n(0, 1));
    assert!(
        j.constater_pertes(&config, d(2027, 5, 31))
            .unwrap()
            .is_empty()
    );
    assert_eq!(j.constater_pertes(&config, d(2027, 6, 1)).unwrap().len(), 1);
    let mut k = Journal::nouveau(UniteJours::Ouvrables);
    regul(&mut k, 2025, 5);
    assert!(
        k.prendre(&config, d(2027, 5, 31), &n(5, 1), 1)
            .unwrap()
            .manque
            .is_none()
    );
}

fn ctx<'a>(
    jour: paie_referentiel::time::Date,
    politique: PolitiqueSolde,
    solde: i64,
    autres: &'a [Demande],
) -> Contexte<'a> {
    Contexte {
        date_du_jour: jour,
        politique_solde: politique,
        solde_disponible: n(solde, 1),
        autres_demandes: autres,
    }
}

fn demande_en_attente_gestionnaire(
    debut: paie_referentiel::time::Date,
    fin: paie_referentiel::time::Date,
) -> Demande {
    let c = ctx(d(2027, 1, 1), PolitiqueSolde::Signaler, 100, &[]);
    let mut dem = soumettre(
        1,
        TypeConge::CongesPayes,
        periode_conge(debut, fin),
        n(3, 1),
        &c,
    )
    .unwrap()
    .demande;
    dem.etat = Etat::EnAttenteGestionnaire;
    dem
}

/// La validation du gestionnaire revérifie le chevauchement et le solde (« bloquer »).
#[test]
fn validation_du_gestionnaire_reverifie_chevauchement_et_solde() {
    let dem = demande_en_attente_gestionnaire(d(2027, 3, 1), d(2027, 3, 3));
    let mut autre = dem.clone();
    autre.id = 2;
    autre.periode = periode_conge(d(2027, 3, 3), d(2027, 3, 5));
    autre.etat = Etat::Validee;
    let autres = [autre];
    let c = ctx(d(2027, 1, 1), PolitiqueSolde::Signaler, 100, &autres);
    assert!(
        transition(
            &dem,
            Role::Gestionnaire,
            &Evenement::ValiderGestionnaire,
            &c
        )
        .is_err()
    );
    let c = ctx(d(2027, 1, 1), PolitiqueSolde::Bloquer, 2, &[]);
    assert!(
        transition(
            &dem,
            Role::Gestionnaire,
            &Evenement::ValiderGestionnaire,
            &c
        )
        .is_err()
    );
    let c = ctx(d(2027, 1, 1), PolitiqueSolde::Bloquer, 3, &[]);
    assert!(
        transition(
            &dem,
            Role::Gestionnaire,
            &Evenement::ValiderGestionnaire,
            &c
        )
        .is_ok()
    );
}

/// Une demande validée ne s'annule plus le jour de son début, mais s'annule la veille.
#[test]
fn annulation_refusee_le_jour_du_debut() {
    let mut dem = demande_en_attente_gestionnaire(d(2027, 3, 1), d(2027, 3, 3));
    dem.etat = Etat::Validee;
    let le_jour = ctx(d(2027, 3, 1), PolitiqueSolde::Signaler, 100, &[]);
    assert!(transition(&dem, Role::Salarie, &Evenement::Annuler, &le_jour).is_err());
    let la_veille = ctx(d(2027, 2, 28), PolitiqueSolde::Signaler, 100, &[]);
    assert!(transition(&dem, Role::Salarie, &Evenement::Annuler, &la_veille).is_ok());
}

/// Demi-journées : matin puis après-midi du même jour ne se chevauchent pas ; une demi-journée
/// qui rencontre une journée entière, ou deux « matin seulement », si.
#[test]
fn demi_journees_complementaires() {
    let c0 = ctx(d(2027, 1, 1), PolitiqueSolde::Signaler, 100, &[]);
    let matin = PeriodeConge {
        debut: d(2027, 3, 8),
        fin: d(2027, 3, 10),
        demi_debut: false,
        demi_fin: true,
    };
    let mut autre = soumettre(2, TypeConge::CongesPayes, matin, n(2, 1), &c0)
        .unwrap()
        .demande;
    autre.etat = Etat::EnAttenteManager;
    let autres = [autre];
    let c = ctx(d(2027, 1, 1), PolitiqueSolde::Signaler, 100, &autres);
    let apres_midi = PeriodeConge {
        debut: d(2027, 3, 10),
        fin: d(2027, 3, 12),
        demi_debut: true,
        demi_fin: false,
    };
    assert!(soumettre(3, TypeConge::CongesPayes, apres_midi, n(2, 1), &c).is_ok());
    let entier = PeriodeConge {
        demi_debut: false,
        ..apres_midi
    };
    assert!(soumettre(3, TypeConge::CongesPayes, entier, n(2, 1), &c).is_err());
    let meme_matin = PeriodeConge {
        debut: d(2027, 3, 10),
        fin: d(2027, 3, 10),
        demi_debut: false,
        demi_fin: true,
    };
    assert!(soumettre(3, TypeConge::CongesPayes, meme_matin, n(1, 1), &c).is_err());
}

/// Une annulation se compte dans le mois de la prise qu'elle annule, pas dans celui de
/// l'annulation.
#[test]
fn annulation_comptee_au_mois_de_la_prise() {
    let config = config_ouvres();
    let p = params();
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    regul(&mut j, 2026, 25);
    j.prendre_periode(
        &config,
        1,
        &periode_conge(d(2027, 2, 15), d(2027, 2, 19)),
        &BTreeSet::new(),
    )
    .unwrap();
    j.annuler_prises(d(2027, 3, 2), 1).unwrap();
    assert!(
        j.jours_pris_du_mois(Periode::new(2027, 2).unwrap())
            .unwrap()
            .is_empty()
    );
    assert!(
        j.jours_pris_du_mois(Periode::new(2027, 3).unwrap())
            .unwrap()
            .is_empty()
    );
    let _ = p;
}

/// Un mois ne peut pas compter plus d'un mois de travail et d'arrêt.
#[test]
fn mois_de_plus_d_un_mois_refuse() {
    let p = params();
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    let mut m = mois_travail(2026, 6, 0);
    m.travail_effectif = Nombre(n(3, 5));
    m.arret_non_professionnel = Nombre(n(3, 5));
    assert!(j.acquerir_mois(&config_ouvrables(false), &p, &m).is_err());
    m.arret_non_professionnel = Nombre(n(2, 5));
    assert!(j.acquerir_mois(&config_ouvrables(false), &p, &m).is_ok());
    let _ = Nature::Acquisition;
}
