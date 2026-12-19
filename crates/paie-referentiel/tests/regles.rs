//! Tests `regle_*` sur les valeurs réelles du dépôt.
//!
//! Chaque résultat attendu vient du texte de la source citée (arrêté, décret, BOSS), consultée le
//! 2026-12-18 et reprise dans le champ `source.reference` du référentiel : il n'est pas calculé
//! par le moteur. Les saisies datent du 2026-12-18 à 21 h UTC. Une lecture se fait toujours à un
//! instant exact (ADR-0009, révision 2) : `INSTANT_CALCUL` est le 18/12/2026 à 23 h, heure de Paris
//! (22 h UTC), soit après la saisie.
#![allow(clippy::expect_used, clippy::panic)] // fonctions utilitaires de test hors des `#[test]`

use std::path::Path;

use paie_referentiel::time::macros::{date, datetime};
use paie_referentiel::{
    Cle, Contenu, ErreurResolution, Rationnel, Referentiel, SansSurcharges, Statut, ValeurResolue,
};
use time::{Date, OffsetDateTime};

fn referentiel() -> Referentiel {
    Referentiel::charge(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../referentiel"))
        .expect("le référentiel du dépôt est conforme")
}

fn sans_cle() -> Cle {
    Cle::nouvelle(Vec::<(&str, &str)>::new())
}

fn resout(
    id: &str,
    cle: &Cle,
    d: Date,
    c: OffsetDateTime,
) -> Result<ValeurResolue, ErreurResolution> {
    referentiel().resoudre(id, cle, d, c, &SansSurcharges)
}

fn decimal(v: &ValeurResolue) -> Rationnel {
    match v.contenu() {
        Contenu::Decimal(d) => d.clone(),
        autre => panic!("décimal attendu, reçu {autre:?}"),
    }
}

fn dec(s: &str) -> Rationnel {
    paie_referentiel::rationnel(s).expect("rationnel de test")
}

const INSTANT_CALCUL: OffsetDateTime = datetime!(2026-12-18 22:00:00 UTC);

#[test]
fn regle_instant_de_calcul_exact_rfc3339_et_date_seule_refusee() {
    assert_eq!(
        paie_referentiel::instant_exact("2026-12-18T23:00:00+01:00").expect("instant"),
        INSTANT_CALCUL
    );
    assert!(paie_referentiel::instant_exact("2026-12-18").is_err());
}

#[test]
fn regle_pmss_2027_resolu_au_15_janvier_2027_connu_le_18_decembre_2026() {
    // Arrêté du 18 novembre 2026 (JO du 28/11/2026) : plafond mensuel 2027 de 4 075 euros.
    let v = resout("pmss", &sans_cle(), date!(2027 - 01 - 15), INSTANT_CALCUL).expect("PMSS 2027");
    assert_eq!(decimal(&v), dec("4075"));
    assert_eq!(v.valeur.id, "pmss-0002");
    assert!(
        v.valeur
            .source
            .reference
            .contains("Arrêté du 18 novembre 2026")
    );
    assert!(v.valeur.source.reference.contains("4 075"));
    assert_eq!(v.valeur.source.consulte_le, date!(2026 - 12 - 18));
    assert_eq!(v.statut(), Statut::Validee);
}

#[test]
fn regle_pmss_2026_vaut_4005_en_juin_2026() {
    // BOSS, table des paramètres du 30/11/2026, code PSS_M_METROP : 4 005 euros.
    let v = resout("pmss", &sans_cle(), date!(2026 - 06 - 15), INSTANT_CALCUL).expect("PMSS 2026");
    assert_eq!(decimal(&v), dec("4005"));
    assert_eq!(v.valeur.id, "pmss-0001");
}

#[test]
fn regle_pmss_changement_d_annee_le_31_decembre_et_le_1er_janvier() {
    let ancien = resout("pmss", &sans_cle(), date!(2026 - 12 - 31), INSTANT_CALCUL).expect("2026");
    let nouveau = resout("pmss", &sans_cle(), date!(2027 - 01 - 01), INSTANT_CALCUL).expect("2027");
    assert_eq!(
        (decimal(&ancien), decimal(&nouveau)),
        (dec("4005"), dec("4075"))
    );
}

#[test]
fn regle_pmss_2027_inconnu_avant_sa_saisie_echec_ferme() {
    // Connu le 18/12/2026 à 20 h UTC, avant la saisie de 21 h : le système ne savait pas encore.
    let avant = datetime!(2026-12-18 20:00:00 UTC);
    let e = resout("pmss", &sans_cle(), date!(2027 - 01 - 15), avant).expect_err("valeur inconnue");
    assert!(matches!(e, ErreurResolution::ValeurAbsente { .. }), "{e}");
}

#[test]
fn regle_pmss_2025_absent_echec_ferme() {
    // Le référentiel ne contient aucun plafond 2025 : pas de valeur par défaut, même proche.
    let e = resout("pmss", &sans_cle(), date!(2025 - 12 - 31), INSTANT_CALCUL).expect_err("absent");
    assert!(matches!(e, ErreurResolution::ValeurAbsente { .. }), "{e}");
}

#[test]
fn regle_pass_2027_vaut_douze_fois_le_pmss() {
    // PASS 2027 = 12 x PMSS 4 075 euros = 48 900 euros (même arrêté ; le PASS lui-même est repris
    // d'une source secondaire, ce qui est dit dans la référence de la valeur).
    let pass = resout("pass", &sans_cle(), date!(2027 - 03 - 01), INSTANT_CALCUL).expect("PASS");
    assert_eq!(decimal(&pass), dec("48900"));
    assert!(pass.valeur.source.reference.contains("12 × PMSS 4 075"));
    assert_eq!(pass.statut(), Statut::NonValidee);
}

#[test]
fn regle_plafond_journalier_2027_vaut_224() {
    // Arrêté du 18 novembre 2026 : valeur journalière 224 euros.
    let v = resout(
        "plafond-journalier-ss",
        &sans_cle(),
        date!(2027 - 01 - 15),
        INSTANT_CALCUL,
    )
    .expect("plafond journalier");
    assert_eq!(decimal(&v), dec("224"));
}

#[test]
fn regle_smic_horaire_metropole_aux_changements_de_date() {
    // 12,02 euros jusqu'au 31/05/2026 ; 12,31 euros à compter du 01/06/2026 (arrêté du 22 mai
    // 2026, JO du 24/05/2026) ; 12,51 euros à compter du 01/12/2026 (décret n° 2026-1082 du
    // 25 novembre 2026, JO du 26/11/2026).
    let metropole = Cle::nouvelle([("territoire", "metropole")]);
    let attendu = [
        (date!(2026 - 05 - 31), "12.02"),
        (date!(2026 - 06 - 01), "12.31"),
        (date!(2026 - 11 - 30), "12.31"),
        (date!(2026 - 12 - 01), "12.51"),
        (date!(2027 - 01 - 15), "12.51"),
    ];
    for (d, taux) in attendu {
        let v = resout("smic-horaire", &metropole, d, INSTANT_CALCUL).expect("SMIC");
        assert_eq!(decimal(&v), dec(taux), "SMIC au {d}");
    }
}

#[test]
fn regle_fnal_depend_de_la_categorie_d_effectif() {
    // BOSS, table des paramètres du 30/11/2026 : FNAL 0,10 % (moins de 50) et 0,50 % (50 et plus).
    let moins = Cle::nouvelle([("categorie_effectif", "moins_de_50")]);
    let plus = Cle::nouvelle([("categorie_effectif", "50_et_plus")]);
    let a = resout(
        "fnal-employeur",
        &moins,
        date!(2027 - 02 - 01),
        INSTANT_CALCUL,
    )
    .expect("fnal");
    let b = resout(
        "fnal-employeur",
        &plus,
        date!(2027 - 02 - 01),
        INSTANT_CALCUL,
    )
    .expect("fnal");
    assert_eq!((decimal(&a), decimal(&b)), (dec("0.001"), dec("0.005")));
}

#[test]
fn regle_cle_mal_formee_echec_ferme() {
    let e = resout(
        "fnal-employeur",
        &sans_cle(),
        date!(2027 - 02 - 01),
        INSTANT_CALCUL,
    )
    .expect_err("clé");
    assert!(matches!(e, ErreurResolution::CleInvalide { .. }), "{e}");
    let inconnue = Cle::nouvelle([("categorie_effectif", "entre_deux")]);
    let e = resout(
        "fnal-employeur",
        &inconnue,
        date!(2027 - 02 - 01),
        INSTANT_CALCUL,
    )
    .expect_err("clé");
    assert!(matches!(e, ErreurResolution::ValeurAbsente { .. }), "{e}");
}

#[test]
fn regle_parametre_inconnu_echec_ferme() {
    let e = resout(
        "taux-fantaisiste",
        &sans_cle(),
        date!(2027 - 02 - 01),
        INSTANT_CALCUL,
    )
    .expect_err("inconnu");
    assert!(
        matches!(e, ErreurResolution::ParametreInconnu { .. }),
        "{e}"
    );
}

#[test]
fn regle_taux_at_mp_sans_valeur_en_base_echec_ferme() {
    // URSSAF : « Taux notifié par la Carsat », propre à chaque établissement, sans valeur par
    // défaut légale : sans valeur en base, le calcul échoue.
    let e = resout(
        "at-mp-taux",
        &sans_cle(),
        date!(2027 - 02 - 01),
        INSTANT_CALCUL,
    )
    .expect_err("AT/MP");
    assert!(matches!(e, ErreurResolution::ValeurAbsente { .. }), "{e}");
}

#[test]
fn regle_pas_bareme_contigu_aux_bornes() {
    // BOFiP BOI-BAREME-000037 (grille du 01/05/2026), territoire métropole : taux nul sous 1 635 euros
    // par mois ; la tranche suivante commence à 1 635 (borne basse incluse) à 0,5 %.
    let cle = Cle::nouvelle([("territoire", "metropole")]);
    let v = resout(
        "pas-taux-non-personnalise",
        &cle,
        date!(2026 - 06 - 01),
        INSTANT_CALCUL,
    )
    .expect("PAS");
    let Contenu::Bareme(tranches) = v.contenu() else {
        panic!("barème attendu")
    };
    let tranche = |base: &str| {
        let b = dec(base);
        tranches
            .iter()
            .find(|t| t.borne_inf <= b && t.borne_sup.as_ref().is_none_or(|s| &b < s))
            .map(|t| t.valeur.clone())
    };
    assert_eq!(tranche("1634.99"), Some(dec("0")));
    assert_eq!(tranche("1635"), Some(dec("0.005")));
}
