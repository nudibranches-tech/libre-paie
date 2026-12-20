//! Règles du Code du travail sur la DPAE. Sources (base LEGI de la DILA, consultée le 2026-12-20,
//! `fixtures/sources/dpae/legi-articles.txt`) :
//!
//! - L. 1221-10 (LEGIARTI000006900849, en vigueur depuis le 01/05/2008) : « L'embauche d'un
//!   salarié ne peut intervenir qu'après déclaration nominative accomplie par l'employeur […] ».
//! - R. 1221-4 (LEGIARTI000024214323, en vigueur depuis le 01/08/2011) : « La déclaration
//!   préalable à l'embauche est adressée au plus tôt dans les huit jours précédant la date
//!   prévisible de l'embauche. »
//! - R. 1221-1, 3° et 4° (LEGIARTI000035492419, en vigueur depuis le 01/09/2017) : la déclaration
//!   mentionne la date et l'heure d'embauche, la nature et la durée du contrat, et la durée de la
//!   période d'essai éventuelle des CDI et des CDD dont le terme ou la durée minimale excède six
//!   mois.
//!
//! Attendus calculés à la main, au calendrier, sans le code de la crate : pour une embauche
//! prévue le lundi 11/01/2027, les « huit jours précédant » sont les 03, 04, 05, 06, 07, 08, 09
//! et 10/01/2027 (huit dates). Une déclaration le 03/01 est dans le délai ; le 02/01 (neuvième
//! jour avant) est prématurée ; le 12/01 est postérieure à l'embauche. Le 11/01, elle n'est
//! préalable que si elle précède l'heure prévisible d'embauche (09h00).
#![allow(
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    clippy::panic,
    clippy::expect_used
)]

mod commun;

use std::path::PathBuf;

use commun::*;
use paie_dpae::entree::Heure;
use paie_dpae::{Delai, ErreurGeneration, ParametresDpae, delai, generer, valider};
use paie_referentiel::{Referentiel, Statut};

fn refus(e: &paie_dpae::entree::Embauche, jours: u16) -> Vec<String> {
    match generer(&catalogue(), e, &parametres(jours)) {
        Err(ErreurGeneration::Refusee { anomalies }) => {
            anomalies.into_iter().map(|a| a.controle).collect()
        }
        Err(autre) => panic!("refus inattendu : {autre}"),
        Ok(_) => Vec::new(),
    }
}

fn midi(j: u8, m: u8, a: i32) -> paie_referentiel::time::OffsetDateTime {
    date(j, m, a).with_hms(12, 0, 0).unwrap().assume_utc()
}

fn declaree_le(j: u8, m: u8, a: i32) -> paie_dpae::entree::Embauche {
    let mut e = embauche();
    e.declaration.date_constitution = date(j, m, a);
    e
}

/// R. 1221-4 : au plus tôt huit jours avant la date prévisible d'embauche (bornes incluses).
#[test]
fn regle_dpae_delai_huit_jours_r1221_4() {
    let embauche_le = date(11, 1, 2027);
    assert_eq!(delai(date(3, 1, 2027), embauche_le, 8), Delai::Respecte);
    assert_eq!(delai(date(2, 1, 2027), embauche_le, 8), Delai::Prematuree);
    assert_eq!(delai(date(10, 1, 2027), embauche_le, 8), Delai::Respecte);
    // Bout en bout : le générateur suit le classement.
    assert!(refus(&declaree_le(3, 1, 2027), 8).is_empty());
    assert_eq!(
        refus(&declaree_le(2, 1, 2027), 8),
        vec!["DPAE-DELAI-PREMATUREE"]
    );
    // Changement d'année : embauche le 04/01/2027, huit jours avant = 27/12/2026.
    assert_eq!(
        delai(date(27, 12, 2026), date(4, 1, 2027), 8),
        Delai::Respecte
    );
    assert_eq!(
        delai(date(26, 12, 2026), date(4, 1, 2027), 8),
        Delai::Prematuree
    );
}

/// L. 1221-10 : l'embauche n'intervient qu'après la déclaration ; une déclaration postérieure
/// est tardive et refusée.
#[test]
fn regle_dpae_declaration_prealable_l1221_10() {
    assert_eq!(
        delai(date(12, 1, 2027), date(11, 1, 2027), 8),
        Delai::Tardive
    );
    assert_eq!(
        refus(&declaree_le(12, 1, 2027), 8),
        vec!["DPAE-DELAI-TARDIVE"]
    );
}

/// L. 1221-10 et R. 1221-1, 3° : le jour même, la déclaration doit précéder l'heure prévisible
/// d'embauche (09h00) ; 08h59 passe, 09h00 et après sont refusés.
#[test]
fn regle_dpae_meme_jour_avant_l_heure_l1221_10() {
    assert_eq!(
        delai(date(11, 1, 2027), date(11, 1, 2027), 8),
        Delai::MemeJour
    );
    let mut e = declaree_le(11, 1, 2027);
    e.declaration.heure_constitution = Heure {
        heure: 8,
        minute: 59,
    };
    let d = generer(&catalogue(), &e, &parametres(8)).unwrap();
    // Le fichier seul ne dit pas l'heure : le validateur le signale sans bloquer.
    let leves = d.rapport().controles_leves();
    assert!(leves.contains("DPAE-DELAI-MEME-JOUR"), "{leves:?}");
    assert!(d.rapport().sans_anomalie_bloquante());
    e.declaration.heure_constitution = Heure {
        heure: 9,
        minute: 0,
    };
    assert_eq!(refus(&e, 8), vec!["DPAE-DELAI-HEURE"]);
    e.declaration.heure_constitution = Heure {
        heure: 14,
        minute: 0,
    };
    assert_eq!(refus(&e, 8), vec!["DPAE-DELAI-HEURE"]);
    // La veille, l'heure ne compte pas.
    let mut e = declaree_le(10, 1, 2027);
    e.declaration.heure_constitution = Heure {
        heure: 23,
        minute: 0,
    };
    assert!(refus(&e, 8).is_empty());
}

/// Échec fermé : sans le paramètre du référentiel, le validateur refuse.
#[test]
fn regle_dpae_delai_sans_parametre_refuse() {
    let d = generer(&catalogue(), &embauche(), &parametres(8)).unwrap();
    let r = valider(&catalogue(), d.octets(), None);
    assert!(r.controles_leves().contains("DPAE-DELAI-PARAMETRE"));
    assert!(!r.sans_anomalie_bloquante());
}

/// R. 1221-4 lu dans le référentiel daté, à la date prévisible d'embauche : 8 jours, valeur
/// `non_validee` ; avant son entrée en vigueur (01/08/2011), aucune valeur : refus.
#[test]
fn regle_dpae_delai_lu_dans_le_referentiel_r1221_4() {
    let racine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../referentiel");
    let referentiel = Referentiel::charge(&racine).unwrap();
    let connu_a = midi(20, 12, 2026);
    let p = ParametresDpae::depuis_referentiel(&referentiel, date(11, 1, 2027), connu_a).unwrap();
    assert_eq!(p.delai_anticipation_max_jours, 8);
    assert_eq!(p.statut, Statut::NonValidee);
    assert!(ParametresDpae::depuis_referentiel(&referentiel, date(31, 7, 2011), connu_a).is_err());
    // Connu avant sa saisie dans le référentiel : refus aussi (bitemporel).
    assert!(
        ParametresDpae::depuis_referentiel(&referentiel, date(11, 1, 2027), midi(19, 12, 2026))
            .is_err()
    );
}

/// R. 1221-1, 4° : période d'essai déclarée pour un CDI, et pour un CDD dont la durée « excède six
/// mois ». Le décompte (date de fin comprise ou non) est **ambigu** : question ouverte « DPAE :
/// décompte des six mois du R. 1221-1, 4° et du contrôle S21.G00.40.082/CCH-12 (date de fin comprise
/// ou non, écart avec DSN-Val) ». Lecture d'attente retenue, en échec fermé : date de fin comprise,
/// un CDD du 11/01/2027 au 10/07/2027 dure exactement six mois (11/01 → 10/07 inclus) et n'excède
/// pas ; au 11/07/2027, il dure six mois et un jour et excède. Cette lecture refuse tout ce que
/// DSN-Val 2027.1.0.6 refuse sur les séries relevées (il ne lève le contrôle qu'à partir du 14/07).
/// Ce test fixe la borne d'attente, pas une règle prouvée.
#[test]
fn regle_dpae_periode_essai_r1221_1() {
    let mut e = embauche();
    e.contrat.periode_essai_jours = None;
    assert_eq!(refus(&e, 8), vec!["S21.G00.40.082/CCH-11"]);
    e.contrat.nature = paie_dpae::entree::NatureContrat::CddPrive {
        fin_previsionnelle: date(10, 7, 2027),
    };
    assert!(refus(&e, 8).is_empty());
    e.contrat.nature = paie_dpae::entree::NatureContrat::CddPrive {
        fin_previsionnelle: date(11, 7, 2027),
    };
    assert_eq!(refus(&e, 8), vec!["S21.G00.40.082/CCH-12"]);
}
