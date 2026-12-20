//! Versement santé : échec fermé pour le salarié qui peut relever du versement santé au lieu du
//! régime collectif de frais de santé, et pour celui dont le contrat ne dit pas assez pour en
//! juger. Le versement lui-même n'est pas calculé.
//!
//! Sources primaires, lues le 2026-12-20 dans les données ouvertes de la DILA (textes dans
//! `fixtures/sources/regles/`) :
//! - CSS L. 911-7-1 III (LEGIARTI000037950320) : un accord de branche, à défaut un accord
//!   d'entreprise ou une décision unilatérale, peut couvrir ces salariés par le seul versement ;
//! - CSS D. 911-7 (LEGIARTI000031808536) : contrat « inférieure ou égale à trois mois », durée
//!   effective du travail prévue au contrat « inférieure ou égale à 15 heures par semaine » ;
//! - Syntec : accord du 07/10/2015, art. 3.2 (KALIARTI000044040185) et accord du 27/05/2026,
//!   art. 4.2 (BOCC n° 2026/27) : mêmes plafonds, salariés « exclusivement » sous le versement.
//!
//! Les bornes attendues sont calculées à la main à partir de ces textes, jamais à partir du
//! référentiel : un contrat du 01/12/2026 dure trois mois s'il finit au plus tard le 01/03/2027
//! (décompte de date à date, lecture prudente de `regles/legal/versement_sante.catala_fr`) ;
//! quinze heures pile relèvent du versement. Les cas partent des bulletins de référence 02 (ETAM à
//! temps plein, décembre 2026, entré le 01/12/2026), 04 (temps partiel de 24 h par semaine) et 01
//! (cadre au forfait de 218 jours).
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::{calcule, lire_cas, racine, referentiel_golden};
use paie_moteur::{Bulletin, EntreesBulletin, ErreurCalcul, NatureContrat, Nombre, TempsTravail};
use paie_referentiel::time::Date;

const ETAM: &str = "02-etam-35h-au-smic";
const PARTIEL: &str = "04-temps-partiel";
const CADRE: &str = "01-cadre-forfait-jours-au-dessus-du-plafond";

fn n(s: &str) -> Nombre {
    Nombre(paie_referentiel::rationnel(s).unwrap())
}

fn date(s: &str) -> Date {
    paie_moteur::nombre::lire_date(s).unwrap()
}

fn calcul(
    nom: &str,
    modifier: impl FnOnce(&mut EntreesBulletin),
) -> Result<Bulletin, ErreurCalcul> {
    let cas = lire_cas(nom);
    let mut e = cas.entrees.clone();
    modifier(&mut e);
    calcule(&referentiel_golden(), &e, cas.connu_a, &cas.at_mp)
}

fn refus(r: Result<Bulletin, ErreurCalcul>, extraits: &[&str]) {
    match r {
        Err(ErreurCalcul::NonPrisEnCharge { quoi }) => {
            for x in extraits {
                assert!(quoi.contains(x), "« {x} » absent de : {quoi}");
            }
        }
        autre => panic!(
            "refus attendu ({extraits:?}), obtenu {:?}",
            autre.map(|_| ())
        ),
    }
}

/// Ligne de frais de santé du bulletin : (retenue salariale, part patronale).
fn frais_sante(b: &Bulletin) -> (String, String) {
    let l = b
        .lignes
        .iter()
        .find(|l| l.rubrique == "frais_sante")
        .expect("ligne de frais de santé");
    (
        l.retenue_salariale.unwrap().to_string(),
        l.part_patronale.unwrap().to_string(),
    )
}

fn cdd(fin: &str) -> impl FnOnce(&mut EntreesBulletin) {
    let fin = date(fin);
    move |e| {
        e.contrat.nature = Some(NatureContrat::Cdd);
        e.contrat.date_fin = Some(fin);
    }
}

/// Le référentiel porte les plafonds du texte : D. 911-7 capturé dit « trois mois » et « 15
/// heures », les fichiers du référentiel 3 et 15.
#[test]
fn regle_versement_sante_plafonds_du_referentiel_lus_dans_d_911_7() {
    let r = racine();
    let legi =
        std::fs::read_to_string(r.join("fixtures/sources/regles/legi-articles.txt")).unwrap();
    let d9117 = legi
        .split("#### ")
        .find(|s| s.starts_with("D911-7 | LEGIARTI000031808536"))
        .expect("D. 911-7 capturé");
    assert!(d9117.contains("est inférieure ou égale à trois mois"));
    assert!(d9117.contains("est inférieure ou égale à 15 heures par semaine"));
    let valeur = |f: &str| {
        let t = std::fs::read_to_string(r.join("referentiel/prevoyance-sante").join(f)).unwrap();
        let v: toml::Table = toml::from_str(&t).unwrap();
        v["valeur"].as_array().unwrap()[0]["valeur"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(valeur("versement-sante-contrat-mois-max.toml"), "3");
    assert_eq!(
        valeur("versement-sante-heures-hebdomadaires-max.toml"),
        "15"
    );
}

/// D. 911-7 : CDD de deux mois (01/12/2026 au 31/01/2027) : refusé, motif citant les textes.
#[test]
fn regle_versement_sante_cdd_de_deux_mois_refuse() {
    refus(
        calcul(ETAM, cdd("2027-01-31")),
        &[
            "versement santé",
            "contrat à durée déterminée de 3 mois au plus",
            "L. 911-7-1 III",
            "D. 911-7",
            "accords du 07/10/2015 et du 27/05/2026",
        ],
    );
}

/// D. 911-7, « inférieure ou égale » : trois mois pile, premier jour compté (01/12/2026 au
/// 28/02/2027) et de date à date (au 01/03/2027), sont refusés ; un jour de plus (02/03/2027)
/// sort du cas.
#[test]
fn regle_versement_sante_cdd_trois_mois_pile_refuse_un_jour_de_plus_accepte() {
    refus(calcul(ETAM, cdd("2027-02-28")), &["3 mois au plus"]);
    refus(calcul(ETAM, cdd("2027-03-01")), &["3 mois au plus"]);
    let b = calcul(ETAM, cdd("2027-03-02")).unwrap();
    assert_eq!(frais_sante(&b), ("32,20".to_owned(), "48,30".to_owned()));
}

/// Contrôle positif : CDD de quatre mois à temps plein (01/12/2026 au 31/03/2027) et CDI à temps
/// plein (bulletin de référence 02) : régime collectif, forfait du contrat du dossier (32,20 € et
/// 48,30 €, `tests/golden/contrats-psc.toml`).
#[test]
fn regle_versement_sante_cdd_de_quatre_mois_et_cdi_dans_le_regime_collectif() {
    let b = calcul(ETAM, cdd("2027-03-31")).unwrap();
    assert_eq!(frais_sante(&b), ("32,20".to_owned(), "48,30".to_owned()));
    let b = calcul(ETAM, |_| {}).unwrap();
    assert_eq!(frais_sante(&b), ("32,20".to_owned(), "48,30".to_owned()));
}

/// Un CDI n'a pas de durée : même terminé dans le mois après moins de trois mois, il reste dans
/// le régime collectif (01/12/2026 au 31/12/2026).
#[test]
fn regle_versement_sante_cdi_court_dans_le_regime_collectif() {
    let b = calcul(ETAM, |e| {
        e.contrat.date_fin = Some(date("2026-12-31"));
    })
    .unwrap();
    assert_eq!(frais_sante(&b), ("32,20".to_owned(), "48,30".to_owned()));
}

/// D. 911-7, « inférieure ou égale à 15 heures par semaine » : 15 h pile au contrat est refusé,
/// 15,01 h et 24 h (bulletin de référence 04) restent dans le régime collectif.
#[test]
fn regle_versement_sante_quinze_heures_pile_refuse() {
    refus(
        calcul(PARTIEL, |e| e.contrat.heures_hebdomadaires = Some(n("15"))),
        &["15 heures par semaine au plus", "D. 911-7"],
    );
    let b = calcul(PARTIEL, |e| {
        e.contrat.heures_hebdomadaires = Some(n("15.01"))
    })
    .unwrap();
    assert_eq!(frais_sante(&b), ("32,20".to_owned(), "48,30".to_owned()));
    let b = calcul(PARTIEL, |_| {}).unwrap();
    assert_eq!(frais_sante(&b), ("32,20".to_owned(), "48,30".to_owned()));
}

/// Échec fermé sur les données : nature du contrat absente, CDD sans terme précis, temps partiel
/// sans durée hebdomadaire.
#[test]
fn regle_versement_sante_donnees_manquantes_refusees() {
    refus(
        calcul(ETAM, |e| e.contrat.nature = None),
        &["nature du contrat", "saisir la nature du contrat"],
    );
    refus(
        calcul(ETAM, |e| {
            e.contrat.nature = Some(NatureContrat::Cdd);
            e.contrat.date_fin = None;
        }),
        &["terme du contrat à durée déterminée inconnu"],
    );
    refus(
        calcul(PARTIEL, |e| e.contrat.heures_hebdomadaires = None),
        &[
            "temps partiel sans durée hebdomadaire",
            "saisir la durée hebdomadaire",
        ],
    );
}

/// Un temps plein en heures sans durée hebdomadaire saisie reste dans le régime collectif ; une
/// durée hebdomadaire saisie est contrôlée même pour un temps plein.
#[test]
fn regle_versement_sante_temps_plein() {
    assert!(
        lire_cas(ETAM)
            .entrees
            .contrat
            .heures_hebdomadaires
            .is_none()
    );
    assert!(calcul(ETAM, |_| {}).is_ok());
    refus(
        calcul(ETAM, |e| e.contrat.heures_hebdomadaires = Some(n("15"))),
        &["15 heures par semaine au plus"],
    );
}

/// Forfait en jours : le forfait de référence (218 jours, D. 241-7 IV) reste dans le régime
/// collectif ; un forfait réduit (217 jours) est refusé, faute de règle de comparaison au seuil
/// horaire ; une durée hebdomadaire en heures est refusée à l'entrée pour un forfait.
#[test]
fn regle_versement_sante_forfait_jours() {
    assert!(calcul(CADRE, |_| {}).is_ok());
    refus(
        calcul(CADRE, |e| {
            e.contrat.temps_travail = TempsTravail::ForfaitJours {
                jours_annuels: n("217"),
            };
        }),
        &["forfait annuel en jours réduit", "moins de 218 jours"],
    );
    match calcul(CADRE, |e| e.contrat.heures_hebdomadaires = Some(n("35"))) {
        Err(ErreurCalcul::EntreeInvalide { champ, .. }) => {
            assert_eq!(champ, "contrat.heures_hebdomadaires");
        }
        autre => panic!("entrée invalide attendue, obtenu {:?}", autre.map(|_| ())),
    }
}

/// Lecture prudente : hors Syntec, un accord d'entreprise ou une décision unilatérale peut aussi
/// placer ces salariés sous le versement (L. 911-7-1 III) ; le moteur, qui ne les connaît pas,
/// refuse aussi.
#[test]
fn regle_versement_sante_hors_syntec_refuse_aussi() {
    refus(
        calcul(ETAM, |e| {
            e.dossier.idcc = None;
            cdd("2027-01-31")(e);
        }),
        &["3 mois au plus"],
    );
    assert!(calcul(ETAM, |e| e.dossier.idcc = None).is_ok());
}
