//! Les fonctions externes de la bibliothèque standard ne paniquent pas et ne
//! calculent pas en silence un résultat faux aux limites.
#![allow(clippy::expect_used)]

use catala_runtime::{ErrorKind, Integer, Money, SourcePosition};
use catala_stdlib::{date_internal, decimal_internal, list_internal, money_internal};
use std::rc::Rc;

fn enorme() -> Integer {
    Integer::from(i64::MAX) * Integer::from(1000)
}

#[test]
fn rang_de_liste_enorme() {
    let l = Rc::new(vec![1, 2, 3]);
    let e = list_internal::nth_element(l.clone(), enorme()).expect_err("débordement");
    assert_eq!(e.kind(), &ErrorKind::Overflow);
    assert!(list_internal::remove_nth_element(l.clone(), enorme()).is_err());
    assert_eq!(
        list_internal::nth_element(l.clone(), Integer::from(-5)).expect("ok"),
        None
    );
    assert_eq!(
        list_internal::nth_element(l, Integer::from(i64::MAX)).expect("ok"),
        None
    );
    assert!(list_internal::sequence(Integer::from(0), enorme()).is_err());
}

#[test]
fn exposant_d_arrondi_enorme() {
    let d = catala_runtime::decimal_of_integer(Integer::from(1));
    let e = decimal_internal::round_to_decimal(d.clone(), enorme()).expect_err("x");
    assert_eq!(e.kind(), &ErrorKind::Overflow);
    assert!(decimal_internal::round_to_decimal(d, Integer::from(1_000_000)).is_err());
    let m = Money(Integer::from(12_345));
    assert!(money_internal::round_to_decimal(m.clone(), -enorme()).is_err());
    assert_eq!(
        money_internal::round_to_decimal(m, Integer::from(-2)).expect("ok"),
        Money(Integer::from(10_000))
    );
}

#[test]
fn date_hors_des_entiers_machine() {
    let p = SourcePosition::new("t", 1, 1, 1, 2, &[]);
    let e = date_internal::of_ymd(p, enorme(), Integer::from(1), Integer::from(1)).expect_err("x");
    assert_eq!((e.kind(), e.positions()), (&ErrorKind::Overflow, &[p][..]));
}
