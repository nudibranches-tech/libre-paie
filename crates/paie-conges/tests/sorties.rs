//! Sorties : variables de congés du mois pour `paie-moteur` et absences pour la DSN.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use std::collections::{BTreeMap, BTreeSet};

use commun::{config_ouvres, d, n, params};
use paie_conges::{
    Absence, BlocDsn, Exercice, Journal, MotifAbsence, PeriodeConge, RemunerationsReference,
    UniteJours, absences_dsn, variables_du_mois,
};
use paie_types::{Montant, Periode};

fn m(s: &str) -> Montant {
    s.parse().unwrap()
}

fn remu(maintien: &str) -> RemunerationsReference {
    RemunerationsReference {
        reference: m("30000.00"),
        arrets_non_professionnels: m("0.00"),
        maintien: m(maintien),
    }
}

fn journal_ouvres() -> Journal {
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    j.regulariser(
        d(2026, 6, 1),
        Exercice(2026),
        n(25, 1),
        "reprise de compteur d'essai",
        "test",
    )
    .unwrap();
    j
}

/// L. 3141-24 : 5 jours ouvrés du 15 au 19/02/2027 sur 25 jours de droit, 30 000,00 € de
/// référence : 30 000 / 10 × 5/25 = 600,00 €, maintien 580,00 € : indemnité 600,00 €. Les jours
/// pris sont ceux du mois de février, pas ceux de mars.
#[test]
fn regle_variables_du_mois_jours_pris_et_indemnite() {
    let config = config_ouvres();
    let mut j = journal_ouvres();
    let periode = PeriodeConge {
        debut: d(2027, 2, 15),
        fin: d(2027, 2, 19),
        demi_debut: false,
        demi_fin: false,
    };
    j.prendre_periode(&config, 1, &periode, &BTreeSet::new())
        .unwrap();
    let p = params();
    let rem = BTreeMap::from([(Exercice(2026), remu("580.00"))]);
    let fevrier = variables_du_mois(&j, &p, Periode::new(2027, 2).unwrap(), &rem).unwrap();
    let cp = fevrier.conges_pris_unique().unwrap().unwrap();
    assert_eq!(cp.jours.valeur(), &n(5, 1));
    assert_eq!(cp.jours_droit.valeur(), &n(25, 1));
    assert_eq!(fevrier.lots[0].indemnite.indemnite, m("600.00"));
    assert!(!fevrier.lots[0].indemnite.maintien_plus_favorable);
    let mars = variables_du_mois(&j, &p, Periode::new(2027, 3).unwrap(), &rem).unwrap();
    assert!(mars.lots.is_empty());
    assert!(mars.conges_pris_unique().unwrap().is_none());
}

/// Échec fermé : rémunérations de référence absentes, jours sur deux exercices dans un mois (le
/// moteur n'accepte qu'un `conges_pris`), prise annulée (plus rien à payer).
#[test]
fn variables_du_mois_echec_ferme_et_annulation() {
    let config = config_ouvres();
    let p = params();
    let fevrier = Periode::new(2027, 2).unwrap();
    let periode = PeriodeConge {
        debut: d(2027, 2, 15),
        fin: d(2027, 2, 19),
        demi_debut: false,
        demi_fin: false,
    };
    let mut j = journal_ouvres();
    j.prendre_periode(&config, 1, &periode, &BTreeSet::new())
        .unwrap();
    assert!(variables_du_mois(&j, &p, fevrier, &BTreeMap::new()).is_err());

    let mut deux = Journal::nouveau(UniteJours::Ouvres);
    deux.regulariser(
        d(2025, 6, 1),
        Exercice(2025),
        n(2, 1),
        "reprise d'essai",
        "test",
    )
    .unwrap();
    deux.regulariser(
        d(2026, 6, 1),
        Exercice(2026),
        n(10, 1),
        "reprise d'essai",
        "test",
    )
    .unwrap();
    deux.prendre_periode(&config, 1, &periode, &BTreeSet::new())
        .unwrap();
    let rem = BTreeMap::from([
        (Exercice(2025), remu("580.00")),
        (Exercice(2026), remu("580.00")),
    ]);
    let v = variables_du_mois(&deux, &p, fevrier, &rem).unwrap();
    assert_eq!(v.lots.len(), 2);
    assert!(v.conges_pris_unique().is_err());

    j.annuler_prises(d(2027, 2, 1), 1).unwrap();
    let rem = BTreeMap::from([(Exercice(2026), remu("580.00"))]);
    assert!(
        variables_du_mois(&j, &p, fevrier, &rem)
            .unwrap()
            .lots
            .is_empty()
    );
}

/// Un `conges_pris` produit ici est exactement le type d'entrée du moteur (aller-retour JSON).
#[test]
fn conges_pris_est_le_type_du_moteur() {
    let config = config_ouvres();
    let mut j = journal_ouvres();
    let periode = PeriodeConge {
        debut: d(2027, 2, 15),
        fin: d(2027, 2, 19),
        demi_debut: false,
        demi_fin: false,
    };
    j.prendre_periode(&config, 1, &periode, &BTreeSet::new())
        .unwrap();
    let rem = BTreeMap::from([(Exercice(2026), remu("580.00"))]);
    let v = variables_du_mois(&j, &params(), Periode::new(2027, 2).unwrap(), &rem).unwrap();
    let cp = v.conges_pris_unique().unwrap().unwrap();
    let json = serde_json::to_string(&cp).unwrap();
    assert!(json.contains("\"jours\":\"5\""), "{json}");
    assert!(json.contains("\"jours_droit\":\"25\""), "{json}");
    let relu: paie_moteur::CongesPris = serde_json::from_str(&json).unwrap();
    assert_eq!(relu, cp);
}

fn arret(
    id: u64,
    debut: (i32, u8, u8),
    fin: Option<(i32, u8, u8)>,
    travaille: Option<(i32, u8, u8)>,
) -> Absence {
    Absence {
        id,
        motif: MotifAbsence::Maladie,
        debut: d(debut.0, debut.1, debut.2),
        fin: fin.map(|f| d(f.0, f.1, f.2)),
        dernier_jour_travaille: travaille.map(|t| d(t.0, t.1, t.2)),
    }
}

/// Bloc 60 (arrêts) et bloc 65 (autres suspensions) ; les congés payés n'y figurent pas ; une
/// absence figure dans tous les mois qu'elle recouvre ; une absence en cours n'a pas de fin.
#[test]
fn absences_dsn_blocs_60_et_65() {
    let absences = [
        arret(1, (2027, 1, 20), Some((2027, 2, 10)), Some((2027, 1, 19))),
        Absence {
            id: 2,
            motif: MotifAbsence::CongeSansSolde,
            debut: d(2027, 2, 15),
            fin: None,
            dernier_jour_travaille: None,
        },
        Absence {
            id: 3,
            motif: MotifAbsence::CongesPayes,
            debut: d(2027, 2, 15),
            fin: Some(d(2027, 2, 19)),
            dernier_jour_travaille: None,
        },
    ];
    let jan = absences_dsn(&absences, Periode::new(2027, 1).unwrap()).unwrap();
    assert_eq!(jan.len(), 1);
    assert_eq!((jan[0].bloc, jan[0].absence), (BlocDsn::Arret60, 1));
    let fev = absences_dsn(&absences, Periode::new(2027, 2).unwrap()).unwrap();
    assert_eq!(
        fev.iter().map(|a| (a.bloc, a.absence)).collect::<Vec<_>>(),
        vec![(BlocDsn::Arret60, 1), (BlocDsn::Suspension65, 2)]
    );
    let mars = absences_dsn(&absences, Periode::new(2027, 3).unwrap()).unwrap();
    assert_eq!(
        mars.iter().map(|a| (a.bloc, a.absence)).collect::<Vec<_>>(),
        vec![(BlocDsn::Suspension65, 2)]
    );
    assert_eq!(mars[0].fin, None);
    let dec = absences_dsn(&absences, Periode::new(2026, 12).unwrap()).unwrap();
    assert!(dec.is_empty());
}

/// Échec fermé : arrêt sans dernier jour travaillé, ou qui ne précède pas le début ; fin avant le
/// début.
#[test]
fn absences_dsn_refuse_les_donnees_incompletes() {
    let fevrier = Periode::new(2027, 2).unwrap();
    for a in [
        arret(1, (2027, 2, 1), Some((2027, 2, 3)), None),
        arret(2, (2027, 2, 1), Some((2027, 2, 3)), Some((2027, 2, 1))),
        arret(3, (2027, 2, 5), Some((2027, 2, 3)), Some((2027, 2, 1))),
    ] {
        assert!(absences_dsn(&[a], fevrier).is_err());
    }
}

/// `pris_exercice` : jours pris sur l'exercice, annulations déduites, sans compter la reprise de
/// compteur. 25 jours repris, 5 jours pris du 15 au 19/02/2027 puis 2 jours du 22 au 23/02/2027,
/// la seconde prise annulée : 5 jours pris, solde 20 (attendus comptés à la main sur le
/// calendrier : lundis 15 et 22 février 2027).
#[test]
fn journal_pris_exercice_annulations_deduites() {
    let config = config_ouvres();
    let mut j = journal_ouvres();
    let p1 = PeriodeConge {
        debut: d(2027, 2, 15),
        fin: d(2027, 2, 19),
        demi_debut: false,
        demi_fin: false,
    };
    let p2 = PeriodeConge {
        debut: d(2027, 2, 22),
        fin: d(2027, 2, 23),
        demi_debut: false,
        demi_fin: false,
    };
    j.prendre_periode(&config, 1, &p1, &BTreeSet::new())
        .unwrap();
    j.prendre_periode(&config, 2, &p2, &BTreeSet::new())
        .unwrap();
    assert_eq!(j.pris_exercice(Exercice(2026)).unwrap(), n(7, 1));
    j.annuler_prises(d(2027, 2, 1), 2).unwrap();
    assert_eq!(j.pris_exercice(Exercice(2026)).unwrap(), n(5, 1));
    assert_eq!(j.droit_exercice(Exercice(2026)).unwrap(), n(25, 1));
    assert_eq!(j.solde_exercice(Exercice(2026)).unwrap(), n(20, 1));
    assert_eq!(j.pris_exercice(Exercice(2027)).unwrap(), n(0, 1));
}
