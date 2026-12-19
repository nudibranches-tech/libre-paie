//! Appel direct, depuis Rust, du code engendré à partir de `paie.catala_fr`.
//!
//! Les résultats attendus sont calculés à la main :
//! - cadre, 5 000 € brut, novembre 2026 : assiette plafonnée = PSS 2026 =
//!   4 005 € ; part salariale = 4 005 × 6,90 % + 5 000 × 0,40 %
//!   = 276,345 € (arrondi au centime le plus proche, la moitié s'éloignant de
//!   zéro : 276,35 €) + 20,00 € = 296,35 € ;
//! - apprenti, 1 200 € brut : l'exception l'emporte, 0 € ;
//! - janvier 2027 : le PSS 2027 n'est pas encodé, le calcul doit échouer avec
//!   `NoValue`, et non renvoyer une valeur périmée. L'erreur pointe la lecture
//!   de `pss_mensuel` (ligne 48, colonnes 15 à 26), exactement comme
//!   l'interpréteur Catala (`paie.catala_fr:48.15-26`).

use catala_exemple_paie::paie::{cotisation_vieillesse, CotisationVieillesseIn};
use catala_runtime::{money_of_cents_i64, Date, ErrorKind, SourcePosition};

fn date(y: i64, m: i64, d: i64) -> Date {
    Date::literal(y, m, d, SourcePosition::UNKNOWN).expect("date valide")
}

#[test]
fn cadre_au_dessus_du_plafond_2026() {
    let r = cotisation_vieillesse(CotisationVieillesseIn {
        date_paie_in: date(2026, 11, 30),
        brut_in: money_of_cents_i64(500_000),
        apprenti_in: false,
    })
    .expect("calcul");
    assert_eq!(r.assiette_plafonnee, money_of_cents_i64(400_500));
    assert_eq!(r.part_salariale, money_of_cents_i64(29_635));
}

#[test]
fn apprenti_exonere() {
    let r = cotisation_vieillesse(CotisationVieillesseIn {
        date_paie_in: date(2025, 3, 31),
        brut_in: money_of_cents_i64(120_000),
        apprenti_in: true,
    })
    .expect("calcul");
    assert_eq!(r.part_salariale, money_of_cents_i64(0));
}

#[test]
fn plafond_2027_absent_echec_ferme() {
    let e = cotisation_vieillesse(CotisationVieillesseIn {
        date_paie_in: date(2027, 1, 31),
        brut_in: money_of_cents_i64(300_000),
        apprenti_in: false,
    })
    .err()
    .expect("le calcul doit échouer");
    assert_eq!(e.kind(), &ErrorKind::NoValue);
    let pos = e.positions().first().expect("position");
    assert_eq!(pos.filename, "paie.catala_fr");
    assert_eq!((pos.start_line, pos.start_column), (48, 15));
    assert_eq!((pos.end_line, pos.end_column), (48, 26));
    assert!(e.to_string().contains("no applicable rule"));
}
