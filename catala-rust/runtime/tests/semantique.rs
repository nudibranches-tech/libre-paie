//! Sémantique numérique du runtime, comparée aux valeurs du runtime OCaml de
//! référence de Catala 1.3.2.

#![allow(clippy::expect_used)]

use catala_runtime::*;
use std::rc::Rc;

fn dec(n: &str, d: &str) -> Decimal {
    decimal_of_str(n, d).expect("décimal")
}

const P: SourcePosition = SourcePosition::new("t.catala_fr", 1, 1, 1, 2, &[]);

#[test]
fn arrondi_moitie_eloignee_de_zero() {
    assert_eq!(round(&dec("1", "2")), Integer::from(1));
    assert_eq!(round(&dec("-1", "2")), Integer::from(-1));
    assert_eq!(round(&dec("3", "2")), Integer::from(2));
    assert_eq!(round(&dec("-5", "2")), Integer::from(-3));
    assert_eq!(round(&dec("49", "100")), Integer::from(0));
}

#[test]
fn montants() {
    let m = money_of_cents_i64(400_500);
    assert_eq!(
        o_mult_mon_rat(m, dec("69", "1000")).expect("x"),
        money_of_cents_i64(27_635)
    );
    assert_eq!(
        o_mult_mon_rat(money_of_cents_i64(-1), dec("1", "2")).expect("x"),
        money_of_cents_i64(-1)
    );
    assert_eq!(
        o_div_mon_int(P, money_of_cents_i64(100), Integer::from(3)).expect("x"),
        money_of_cents_i64(33)
    );
    assert_eq!(
        o_div_mon_mon(P, money_of_cents_i64(100), money_of_cents_i64(300)).expect("x"),
        dec("1", "3")
    );
    assert_eq!(
        o_round_mon(money_of_cents_i64(150)).expect("x"),
        money_of_cents_i64(200)
    );
    assert_eq!(
        o_round_mon(money_of_cents_i64(-150)).expect("x"),
        money_of_cents_i64(-200)
    );
    assert_eq!(
        o_toint_mon(money_of_cents_i64(250)).expect("x"),
        Integer::from(3)
    );
    assert_eq!(
        o_tomoney_rat(dec("1", "3")).expect("x"),
        money_of_cents_i64(33)
    );
    assert_eq!(o_toint_rat(dec("-7", "2")).expect("x"), Integer::from(-3));
}

#[test]
fn division_par_zero() {
    let e = o_div_int_int(P, Integer::from(1), Integer::from(0)).expect_err("erreur");
    assert_eq!(e.kind(), &ErrorKind::DivisionByZero);
    assert_eq!(e.positions(), &[P]);
    assert!(o_div_mon_rat(P, money_of_cents_i64(1), dec("0", "1")).is_err());
}

#[test]
fn affichage_des_valeurs() {
    assert_eq!(decimal_to_string(6, &dec("1", "3")), "0.333333…");
    assert_eq!(decimal_to_string(6, &dec("-5", "2")), "-2.5");
    set_lang(Lang::Fr);
    assert_eq!(format_value(&dec("1234567", "1000").embed()), "1 234,567");
    assert_eq!(
        format_value(&money_of_cents_i64(-123_456).embed()),
        "-1 234,56 €"
    );
    set_lang(Lang::En);
    assert_eq!(
        format_value(&money_of_cents_i64(123_456).embed()),
        "$1,234.56"
    );
}

#[test]
fn durees() {
    let mois = Duration::new(0, 1, 0);
    let jours = Duration::new(0, 0, 30);
    let e = o_lt(P, mois, jours).expect_err("comparaison ambiguë");
    assert!(matches!(e.kind(), ErrorKind::DateError(_)));
    assert!(o_eq(P, Duration::new(1, 0, 0), Duration::new(0, 12, 0)).expect("x"));
    let d = Date::literal(2024, 1, 31, P).expect("date");
    assert!(o_add_dat_dur(DateRounding::AbortOnRound, P, d, mois).is_err());
    assert_eq!(
        o_add_dat_dur(DateRounding::RoundDown, P, d, mois).expect("x"),
        Date::literal(2024, 2, 29, P).expect("date")
    );
}

#[test]
fn logique_par_defaut() {
    let p2 = SourcePosition::new("t.catala_fr", 2, 1, 2, 2, &[]);
    let aucune: Array<Option<(Integer, SourcePosition)>> = Rc::new(vec![None, None]);
    assert_eq!(handle_exceptions(aucune).expect("x"), None);
    let une = Rc::new(vec![None, Some((Integer::from(1), P))]);
    assert_eq!(
        handle_exceptions(une).expect("x"),
        Some((Integer::from(1), P))
    );
    let deux = Rc::new(vec![
        Some((Integer::from(1), P)),
        Some((Integer::from(2), p2)),
    ]);
    let e = handle_exceptions(deux).expect_err("conflit");
    assert_eq!(e.kind(), &ErrorKind::Conflict);
    assert_eq!(e.positions(), &[P, p2]);
}

#[test]
fn comparaison_de_fonctions_interdite() {
    let f: Rc<dyn Fn(Integer) -> Result<Integer>> = Rc::new(Ok);
    let e = o_eq(P, f.clone(), f).expect_err("incomparable");
    assert_eq!(e.kind(), &ErrorKind::UncomparableValues);
}

#[test]
fn debordements_en_erreur_avec_position() {
    let max = Duration::new(0, 0, i64::MAX);
    let un = Duration::new(0, 0, 1);
    for r in [
        o_add_dur_dur(P, max, un),
        o_sub_dur_dur(P, Duration::new(0, 0, i64::MIN), un),
        o_minus_dur(P, Duration::new(i64::MIN, 0, 0)),
        o_mult_dur_int(P, max, Integer::from(2)),
        o_mult_dur_int(P, un, Integer::from(i64::MAX) * Integer::from(4)),
    ] {
        let e = r.expect_err("débordement");
        assert_eq!(e.kind(), &ErrorKind::Overflow);
        assert_eq!(e.positions(), &[P]);
    }
    let loin = Date::from_ymd(i64::MAX, 12, 31).expect("date");
    let tot = Date::from_ymd(i64::MIN, 1, 1).expect("date");
    let e = o_sub_dat_dat(P, loin, tot).expect_err("débordement");
    assert_eq!((e.kind(), e.positions()), (&ErrorKind::Overflow, &[P][..]));
    let e = o_add_dat_dur(DateRounding::RoundUp, P, loin, un).expect_err("débordement");
    assert_eq!((e.kind(), e.positions()), (&ErrorKind::Overflow, &[P][..]));
    let e = o_sub_dat_dur(DateRounding::RoundUp, P, tot, Duration::new(i64::MIN, 0, 0))
        .expect_err("débordement");
    assert_eq!((e.kind(), e.positions()), (&ErrorKind::Overflow, &[P][..]));
}
