//! Mois incomplets : équivalence de L. 3141-4 pour un mois d'entrée ou de sortie, et acquisition
//! d'un mois déclarée par le gestionnaire après un refus de la clôture.
//!
//! Tests `regle_*` : chaque attendu est calculé à la main, à partir du texte et du calendrier, sans
//! appeler le module. Sources : C. trav. L. 3141-3 (LEGIARTI000033020826), L. 3141-4
//! (LEGIARTI000033020822), L. 3141-7 (LEGIARTI000033020801), base LEGI de la DILA
//! (`fixtures/sources/regles/legi-articles.txt`, à jour au 18/12/2026), lue le 23/12/2026.
//! Les jours de la semaine viennent du calendrier grégorien de 2026 (16/11/2026 : lundi ;
//! 01/03/2026 et 08/03/2026 : dimanches ; 02/12/2026 : mercredi ; 01/11/2026 : dimanche).
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::{config_ouvrables, d, n, params, params_equivalence};
use paie_conges::{
    Declaration, ErreurConges, Exercice, Journal, MoisAcquisition, Source, UniteJours,
    part_mois_contrat,
};
use paie_moteur::Nombre;
use paie_referentiel::time::Date;
use paie_types::Periode;

/// Mois de paie, entrée, sortie, part attendue (numérateur, dénominateur).
type Cas = (Periode, Date, Option<Date>, (i64, i64));

fn p(a: u16, m: u8) -> Periode {
    Periode::new(a, m).unwrap()
}

/// L. 3141-4 : « Sont assimilées à un mois de travail effectif [...] les périodes équivalentes à
/// quatre semaines ou vingt-quatre jours de travail. » Part retenue : la plus grande des deux
/// mesures, au plus un mois.
///
/// | Mois et contrat | Jours de présence | dont lundi–samedi | semaines ÷ 4 | jours ÷ 24 | Attendu |
/// |---|---|---|---|---|---|
/// | 11/2026, entrée lundi 16 | 15 (16 au 30) | 13 | 15/28 | 13/24 | 13/24 |
/// | 03/2026, sortie dimanche 8 | 8 (1er au 8) | 6 | 8/28 = 2/7 | 6/24 | 2/7 |
/// | 12/2026, entrée mercredi 2 | 30 (2 au 31) | 26 | 30/28 | 26/24 | 1 |
/// | 11/2026, entrée lundi 30 | 1 | 1 | 1/28 | 1/24 | 1/24 |
/// | 11/2026, sortie dimanche 1er | 1 | 0 | 1/28 | 0 | 1/28 |
/// | 11/2026, contrat couvrant tout le mois | 30 | 25 | 30/28 | 25/24 | 1 |
#[test]
fn regle_equivalence_mois_entree_sortie_l3141_4() {
    let prm = params_equivalence();
    let cas: [Cas; 6] = [
        (p(2026, 11), d(2026, 11, 16), None, (13, 24)),
        (p(2026, 3), d(2020, 1, 1), Some(d(2026, 3, 8)), (2, 7)),
        (p(2026, 12), d(2026, 12, 2), None, (1, 1)),
        (p(2026, 11), d(2026, 11, 30), None, (1, 24)),
        (p(2026, 11), d(2020, 1, 1), Some(d(2026, 11, 1)), (1, 28)),
        (p(2026, 11), d(2020, 1, 1), None, (1, 1)),
    ];
    for (periode, debut, fin, (a, b)) in cas {
        assert_eq!(
            part_mois_contrat(&prm, periode, debut, fin).unwrap(),
            n(a, b),
            "{periode} du {debut} au {fin:?}"
        );
    }
}

/// Un mois hors du contrat n'a aucune présence à compter : refus (L. 3141-3, « chez le même
/// employeur »), comme une fin de contrat antérieure à son début.
#[test]
fn equivalence_refusee_hors_du_contrat() {
    let prm = params_equivalence();
    assert!(part_mois_contrat(&prm, p(2026, 10), d(2026, 11, 16), None).is_err());
    assert!(part_mois_contrat(&prm, p(2026, 12), d(2026, 1, 1), Some(d(2026, 11, 30))).is_err());
    assert!(part_mois_contrat(&prm, p(2026, 11), d(2026, 11, 16), Some(d(2026, 11, 10))).is_err());
}

fn mois(periode: Periode, debut: Date, travail: (i64, i64)) -> MoisAcquisition {
    MoisAcquisition {
        periode,
        debut_contrat: debut,
        fin_contrat: None,
        travail_effectif: Nombre(n(travail.0, travail.1)),
        arret_non_professionnel: Nombre(n(0, 1)),
        arret_avec_maintien: Nombre(n(0, 1)),
        date_anciennete: Some(d(2026, 11, 16)),
    }
}

/// Entrée le lundi 16/11/2026 (part 13/24, test précédent), décembre et janvier entiers, dossier
/// en jours ouvrables. L. 3141-3 : 2,5 jours par mois ; L. 3141-7 : entier supérieur, sur le
/// total de la période (01/06/2026 au 31/05/2027).
///
/// Cumul après novembre : 13/24 mois → 2,5 × 13/24 = 65/48 ≈ 1,354 → **2** ;
/// après décembre : 37/24 → 185/48 ≈ 3,854 → 4, soit **2** ;
/// après janvier : 61/24 → 305/48 ≈ 6,354 → 7, soit **3**.
#[test]
fn regle_acquisition_d_un_mois_d_entree_proratise_l3141_4() {
    let prm = params();
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    let entree = d(2026, 11, 16);
    let part = part_mois_contrat(&params_equivalence(), p(2026, 11), entree, None).unwrap();
    let (_, nov) = j
        .acquerir_mois(&config, &prm, &mois(p(2026, 11), entree, (13, 24)))
        .unwrap();
    assert_eq!(part, n(13, 24));
    assert_eq!(nov, n(2, 1));
    let (_, dec) = j
        .acquerir_mois(&config, &prm, &mois(p(2026, 12), entree, (1, 1)))
        .unwrap();
    assert_eq!(dec, n(2, 1));
    let (_, jan) = j
        .acquerir_mois(&config, &prm, &mois(p(2027, 1), entree, (1, 1)))
        .unwrap();
    assert_eq!(jan, n(3, 1));
    assert_eq!(j.acquis_mensuels(Exercice(2026)).unwrap(), n(7, 1));
}

/// Un mois refusé par la clôture (décembre : absence) puis déclaré par le gestionnaire après
/// janvier : l'acquisition s'ajoute au cumul de l'exercice et porte sa déclaration.
///
/// Contrat ouvert avant la période, jours ouvrables. Novembre entier : 2,5 → **3** ; janvier
/// entier (décembre refusé) : 5 → **2** ; décembre déclaré à trois quarts de mois : cumul 2,75
/// mois → 6,875 → 7, soit **2**. Total 7 = ⌈2,5 × 2,75⌉.
#[test]
fn regle_acquisition_declaree_d_un_mois_refuse_l3141_7() {
    let prm = params();
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    let debut = d(2020, 1, 1);
    let (_, nov) = j
        .acquerir_mois(&config, &prm, &mois(p(2026, 11), debut, (1, 1)))
        .unwrap();
    assert_eq!(nov, n(3, 1));
    let (_, jan) = j
        .acquerir_mois(&config, &prm, &mois(p(2027, 1), debut, (1, 1)))
        .unwrap();
    assert_eq!(jan, n(2, 1));
    let declaration = Declaration {
        motif: "absence du 14 au 18/12 : trois semaines de travail sur quatre".to_owned(),
        auteur: "gestionnaire-1".to_owned(),
    };
    let (id, dec) = j
        .acquerir_mois_declare(
            &config,
            &prm,
            &mois(p(2026, 12), debut, (3, 4)),
            declaration.clone(),
        )
        .unwrap();
    assert_eq!(dec, n(2, 1));
    assert_eq!(j.acquis_mensuels(Exercice(2026)).unwrap(), n(7, 1));
    let m = j.mouvements().iter().find(|m| m.id == id).unwrap();
    assert!(matches!(
        &m.source,
        Source::Acquisition { mois, declaration: Some(x), .. }
            if *mois == p(2026, 12) && *x == declaration
    ));
    // Le journal rejoué à l'identique garde la déclaration.
    let rejoue = Journal::rejouer(UniteJours::Ouvrables, j.mouvements().to_vec()).unwrap();
    assert_eq!(rejoue, j);
    // Un mois ne s'acquiert qu'une fois, déclaré ou non.
    assert!(
        j.acquerir_mois_declare(
            &config,
            &prm,
            &mois(p(2026, 12), debut, (1, 1)),
            declaration
        )
        .is_err()
    );
}

/// Une déclaration sans motif ou sans auteur est refusée, et le journal n'est pas modifié.
#[test]
fn declaration_sans_motif_ni_auteur_refusee() {
    let prm = params();
    let config = config_ouvrables(false);
    let mut j = Journal::nouveau(UniteJours::Ouvrables);
    for (motif, auteur) in [(" ", "g-1"), ("motif", "")] {
        let r = j.acquerir_mois_declare(
            &config,
            &prm,
            &mois(p(2026, 12), d(2020, 1, 1), (1, 1)),
            Declaration {
                motif: motif.to_owned(),
                auteur: auteur.to_owned(),
            },
        );
        assert!(
            matches!(r, Err(ErreurConges::EntreeInvalide { .. })),
            "{r:?}"
        );
        assert!(j.mouvements().is_empty());
    }
}

/// Congés d'ancienneté Syntec (CCN 5.1, 2., KALIARTI000047513845) : mai refusé faute de date
/// d'ancienneté, puis déclaré une fois la date connue (ancienneté au 01/05/2016, 10 ans révolus au
/// 01/05/2026 : **2** jours ouvrés). Mai entier dans un exercice où rien d'autre n'est acquis,
/// dossier en jours ouvrés (5/6) : 2,5 jours ouvrables → 3 (entier supérieur) × 5/6 = **2,5** jours
/// ouvrés.
#[test]
fn regle_relance_de_mai_apres_la_date_d_anciennete_ccn_5_1() {
    let prm = params();
    let config = paie_conges::ConfigConges::ouvres(
        paie_conges::PolitiqueSolde::Signaler,
        commun::juin(),
        true,
        Nombre(n(5, 6)),
    );
    let mut j = Journal::nouveau(UniteJours::Ouvres);
    let mut mai = mois(p(2026, 5), d(2015, 1, 1), (1, 1));
    mai.date_anciennete = None;
    assert!(matches!(
        j.acquerir_mois(&config, &prm, &mai),
        Err(ErreurConges::NonPrisEnCharge { .. })
    ));
    assert!(j.mouvements().is_empty());
    mai.date_anciennete = Some(d(2016, 5, 1));
    let (_, jours) = j
        .acquerir_mois_declare(
            &config,
            &prm,
            &mai,
            Declaration {
                motif: "date d'ancienneté déclarée".to_owned(),
                auteur: "gestionnaire-1".to_owned(),
            },
        )
        .unwrap();
    assert_eq!(jours, n(5, 2));
    assert_eq!(j.jours_anciennete(Exercice(2025)).unwrap(), n(2, 1));
}
