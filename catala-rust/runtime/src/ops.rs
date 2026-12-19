//! Opérateurs Catala, avec les noms de `Shared_ast.Operator.name`.
//!
//! Chaque opérateur renvoie un [`Result`] : le code engendré les appelle tous
//! de la même façon, suivis de `?`. Les opérateurs qui peuvent échouer prennent
//! en premier argument la position de l'expression dans le source.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

use num_traits::Zero;

use crate::dates::{date_error, Date, DateRounding, Duration};
use crate::error::{Error, ErrorKind, Result};
use crate::numbers::{
    decimal_of_integer, decimal_of_money, decimal_round, integer_of_decimal, integer_of_money,
    integer_to_i64, inv_rat, is_zero_rat, money_of_decimal, money_round, mult_mon_rat, Decimal,
    Integer, Money,
};
use crate::position::SourcePosition;
use crate::value::{Array, CatalaValue};

fn duration_overflow(pos: SourcePosition) -> Error {
    Error::new(
        ErrorKind::Overflow,
        vec![pos],
        Some("duration computation overflow".to_owned()),
    )
}

fn div_zero(pos: SourcePosition) -> Error {
    Error::new(ErrorKind::DivisionByZero, vec![pos], None)
}

/// Négation booléenne.
pub fn o_not(b: bool) -> Result<bool> {
    Ok(!b)
}

/// Ou exclusif.
pub fn o_xor(a: bool, b: bool) -> Result<bool> {
    Ok(a != b)
}

/// Longueur d'un tableau.
pub fn o_length<T>(a: Array<T>) -> Result<Integer> {
    Ok(Integer::from(a.len()))
}

/// Décimal vers entier (troncature vers zéro).
pub fn o_toint_rat(d: Decimal) -> Result<Integer> {
    Ok(integer_of_decimal(&d))
}

/// Montant vers entier d'unités (arrondi au plus proche).
pub fn o_toint_mon(m: Money) -> Result<Integer> {
    Ok(integer_of_money(&m))
}

/// Entier vers décimal.
pub fn o_torat_int(i: Integer) -> Result<Decimal> {
    Ok(decimal_of_integer(i))
}

/// Montant vers décimal.
pub fn o_torat_mon(m: Money) -> Result<Decimal> {
    Ok(decimal_of_money(&m))
}

/// Décimal vers montant (arrondi au centime).
pub fn o_tomoney_rat(d: Decimal) -> Result<Money> {
    Ok(money_of_decimal(&d))
}

/// Entier d'unités vers montant.
pub fn o_tomoney_int(i: Integer) -> Result<Money> {
    Ok(Money(i * Integer::from(100)))
}

/// Arrondi d'un montant à l'unité.
pub fn o_round_mon(m: Money) -> Result<Money> {
    Ok(money_round(&m))
}

/// Arrondi d'un décimal à l'entier.
pub fn o_round_rat(d: Decimal) -> Result<Decimal> {
    Ok(decimal_round(&d))
}

/// Opposé d'un entier.
pub fn o_minus_int(i: Integer) -> Result<Integer> {
    Ok(-i)
}

/// Opposé d'un décimal.
pub fn o_minus_rat(d: Decimal) -> Result<Decimal> {
    Ok(-d)
}

/// Opposé d'un montant.
pub fn o_minus_mon(m: Money) -> Result<Money> {
    Ok(Money(-m.0))
}

/// Opposé d'une durée.
pub fn o_minus_dur(pos: SourcePosition, d: Duration) -> Result<Duration> {
    d.checked_negate().ok_or_else(|| duration_overflow(pos))
}

/// Égalité structurelle.
pub fn o_eq<T: CatalaValue>(pos: SourcePosition, a: T, b: T) -> Result<bool> {
    a.catala_eq(&b, pos)
}

/// Strictement inférieur.
pub fn o_lt<T: CatalaValue>(pos: SourcePosition, a: T, b: T) -> Result<bool> {
    Ok(a.catala_cmp(&b, pos)? == Ordering::Less)
}

/// Inférieur ou égal.
pub fn o_lte<T: CatalaValue>(pos: SourcePosition, a: T, b: T) -> Result<bool> {
    Ok(a.catala_cmp(&b, pos)? != Ordering::Greater)
}

/// Strictement supérieur.
pub fn o_gt<T: CatalaValue>(pos: SourcePosition, a: T, b: T) -> Result<bool> {
    Ok(a.catala_cmp(&b, pos)? == Ordering::Greater)
}

/// Supérieur ou égal.
pub fn o_gte<T: CatalaValue>(pos: SourcePosition, a: T, b: T) -> Result<bool> {
    Ok(a.catala_cmp(&b, pos)? != Ordering::Less)
}

/// Applique une fonction à chaque élément.
pub fn o_map<A: Clone, B>(f: impl Fn(A) -> Result<B>, a: Array<A>) -> Result<Array<B>> {
    let v = a.iter().cloned().map(f).collect::<Result<Vec<B>>>()?;
    Ok(Rc::new(v))
}

/// Applique une fonction à deux tableaux de même longueur.
pub fn o_map2<A: Clone, B: Clone, C>(
    pos: SourcePosition,
    f: impl Fn(A, B) -> Result<C>,
    a: Array<A>,
    b: Array<B>,
) -> Result<Array<C>> {
    if a.len() != b.len() {
        return Err(Error::new(ErrorKind::NotSameLength, vec![pos], None));
    }
    let v = a
        .iter()
        .cloned()
        .zip(b.iter().cloned())
        .map(|(x, y)| f(x, y))
        .collect::<Result<Vec<C>>>()?;
    Ok(Rc::new(v))
}

/// Réduit un tableau ; `None` s'il est vide.
pub fn o_reduce<A: Clone>(f: impl Fn(A, A) -> Result<A>, a: Array<A>) -> Result<Option<A>> {
    let mut it = a.iter().cloned();
    let Some(mut acc) = it.next() else {
        return Ok(None);
    };
    for x in it {
        acc = f(acc, x)?;
    }
    Ok(Some(acc))
}

/// Concatène deux tableaux.
pub fn o_concat<A: Clone>(a: Array<A>, b: Array<A>) -> Result<Array<A>> {
    let mut v: Vec<A> = a.iter().cloned().collect();
    v.extend(b.iter().cloned());
    Ok(Rc::new(v))
}

/// Garde les éléments qui vérifient le prédicat.
pub fn o_filter<A: Clone>(f: impl Fn(A) -> Result<bool>, a: Array<A>) -> Result<Array<A>> {
    let mut v = Vec::new();
    for x in a.iter() {
        if f(x.clone())? {
            v.push(x.clone());
        }
    }
    Ok(Rc::new(v))
}

/// Premier élément qui vérifie le prédicat.
pub fn o_find<A: Clone>(f: impl Fn(A) -> Result<bool>, a: Array<A>) -> Result<Option<A>> {
    for x in a.iter() {
        if f(x.clone())? {
            return Ok(Some(x.clone()));
        }
    }
    Ok(None)
}

/// Pli à gauche.
pub fn o_fold<A, B: Clone>(f: impl Fn(A, B) -> Result<A>, init: A, a: Array<B>) -> Result<A> {
    let mut acc = init;
    for x in a.iter() {
        acc = f(acc, x.clone())?;
    }
    Ok(acc)
}

fn sort_by_key<A: Clone, K: CatalaValue>(
    pos: SourcePosition,
    f: impl Fn(A) -> Result<K>,
    a: Array<A>,
    desc: bool,
) -> Result<Array<A>> {
    if a.len() <= 1 {
        return Ok(a);
    }
    let keyed = a
        .iter()
        .map(|x| Ok((f(x.clone())?, x.clone())))
        .collect::<Result<Vec<(K, A)>>>()?;
    let failure: RefCell<Option<Error>> = RefCell::new(None);
    let mut keyed = keyed;
    keyed.sort_by(|(k1, _), (k2, _)| match k1.catala_cmp(k2, pos) {
        Ok(o) => {
            if desc {
                o.reverse()
            } else {
                o
            }
        }
        Err(e) => {
            failure.borrow_mut().get_or_insert(e);
            Ordering::Equal
        }
    });
    if let Some(e) = failure.into_inner() {
        return Err(e);
    }
    Ok(Rc::new(keyed.into_iter().map(|(_, x)| x).collect()))
}

/// Tri croissant et stable selon une clé.
pub fn o_sort_asc<A: Clone, K: CatalaValue>(
    pos: SourcePosition,
    f: impl Fn(A) -> Result<K>,
    a: Array<A>,
) -> Result<Array<A>> {
    sort_by_key(pos, f, a, false)
}

/// Tri décroissant et stable selon une clé.
pub fn o_sort_desc<A: Clone, K: CatalaValue>(
    pos: SourcePosition,
    f: impl Fn(A) -> Result<K>,
    a: Array<A>,
) -> Result<Array<A>> {
    sort_by_key(pos, f, a, true)
}

/// Somme d'entiers.
pub fn o_add_int_int(a: Integer, b: Integer) -> Result<Integer> {
    Ok(a + b)
}

/// Somme de décimaux.
pub fn o_add_rat_rat(a: Decimal, b: Decimal) -> Result<Decimal> {
    Ok(a + b)
}

/// Somme de montants.
pub fn o_add_mon_mon(a: Money, b: Money) -> Result<Money> {
    Ok(Money(a.0 + b.0))
}

/// Date plus durée, avec le mode d'arrondi des mois ambigus.
pub fn o_add_dat_dur(
    rounding: DateRounding,
    pos: SourcePosition,
    d: Date,
    p: Duration,
) -> Result<Date> {
    d.add_duration(p, rounding).map_err(|e| {
        date_error(
            e,
            "ambiguous date computation with no rounding mode specified",
            pos,
        )
    })
}

/// Date moins durée.
pub fn o_sub_dat_dur(
    rounding: DateRounding,
    pos: SourcePosition,
    d: Date,
    p: Duration,
) -> Result<Date> {
    let p = p.checked_negate().ok_or_else(|| duration_overflow(pos))?;
    o_add_dat_dur(rounding, pos, d, p)
}

/// Somme de durées.
pub fn o_add_dur_dur(pos: SourcePosition, a: Duration, b: Duration) -> Result<Duration> {
    a.checked_add(b).ok_or_else(|| duration_overflow(pos))
}

/// Différence d'entiers.
pub fn o_sub_int_int(a: Integer, b: Integer) -> Result<Integer> {
    Ok(a - b)
}

/// Différence de décimaux.
pub fn o_sub_rat_rat(a: Decimal, b: Decimal) -> Result<Decimal> {
    Ok(a - b)
}

/// Différence de montants.
pub fn o_sub_mon_mon(a: Money, b: Money) -> Result<Money> {
    Ok(Money(a.0 - b.0))
}

/// Différence de dates, en jours.
pub fn o_sub_dat_dat(pos: SourcePosition, a: Date, b: Date) -> Result<Duration> {
    a.diff(b)
        .map_err(|e| date_error(e, "date difference overflow", pos))
}

/// Différence de durées.
pub fn o_sub_dur_dur(pos: SourcePosition, a: Duration, b: Duration) -> Result<Duration> {
    a.checked_sub(b).ok_or_else(|| duration_overflow(pos))
}

/// Produit d'entiers.
pub fn o_mult_int_int(a: Integer, b: Integer) -> Result<Integer> {
    Ok(a * b)
}

/// Produit de décimaux.
pub fn o_mult_rat_rat(a: Decimal, b: Decimal) -> Result<Decimal> {
    Ok(a * b)
}

/// Montant fois décimal, arrondi au centime le plus proche.
pub fn o_mult_mon_rat(m: Money, r: Decimal) -> Result<Money> {
    Ok(mult_mon_rat(&m, &r))
}

/// Montant fois entier.
pub fn o_mult_mon_int(m: Money, i: Integer) -> Result<Money> {
    Ok(mult_mon_rat(&m, &decimal_of_integer(i)))
}

/// Durée fois entier.
pub fn o_mult_dur_int(pos: SourcePosition, d: Duration, i: Integer) -> Result<Duration> {
    let m = integer_to_i64(&i, pos)?;
    d.checked_mul(m).ok_or_else(|| duration_overflow(pos))
}

/// Quotient de deux entiers, en décimal.
pub fn o_div_int_int(pos: SourcePosition, a: Integer, b: Integer) -> Result<Decimal> {
    if b.is_zero() {
        return Err(div_zero(pos));
    }
    Ok(Decimal::new(a, b))
}

/// Quotient de deux décimaux.
pub fn o_div_rat_rat(pos: SourcePosition, a: Decimal, b: Decimal) -> Result<Decimal> {
    if is_zero_rat(&b) {
        return Err(div_zero(pos));
    }
    Ok(a / b)
}

/// Quotient de deux montants, en décimal.
pub fn o_div_mon_mon(pos: SourcePosition, a: Money, b: Money) -> Result<Decimal> {
    if b.0.is_zero() {
        return Err(div_zero(pos));
    }
    Ok(Decimal::new(a.0, b.0))
}

/// Montant divisé par un décimal, arrondi au centime le plus proche.
pub fn o_div_mon_rat(pos: SourcePosition, m: Money, r: Decimal) -> Result<Money> {
    if is_zero_rat(&r) {
        return Err(div_zero(pos));
    }
    Ok(mult_mon_rat(&m, &inv_rat(&r)))
}

/// Montant divisé par un entier, arrondi au centime le plus proche.
pub fn o_div_mon_int(pos: SourcePosition, m: Money, i: Integer) -> Result<Money> {
    o_div_mon_rat(pos, m, decimal_of_integer(i))
}

/// Quotient de deux durées exprimées en jours.
pub fn o_div_dur_dur(pos: SourcePosition, a: Duration, b: Duration) -> Result<Decimal> {
    let msg = "dividing durations that are not in days";
    let x = a.to_days().map_err(|e| date_error(e, msg, pos))?;
    let y = b.to_days().map_err(|e| date_error(e, msg, pos))?;
    o_div_int_int(pos, Integer::from(x), Integer::from(y))
}

/// Accès au `n`-ième élément d'un tableau dont la longueur est connue.
pub fn o_array_nth<A: Clone>(a: Array<A>, n: usize) -> Result<A> {
    a.get(n)
        .cloned()
        .ok_or_else(|| Error::new(ErrorKind::Impossible, vec![SourcePosition::UNKNOWN], None))
}

/// Logique par défaut : au plus une exception applicable, sinon conflit.
///
/// Chaque élément est `Some((valeur, position de la règle))` si la règle
/// s'applique. Aucun élément applicable donne `None` ; plusieurs donnent une
/// erreur `Conflict` qui cite toutes les règles en cause.
pub fn handle_exceptions<T: Clone>(
    exceptions: Array<Option<(T, SourcePosition)>>,
) -> Result<Option<(T, SourcePosition)>> {
    let present: Vec<&(T, SourcePosition)> = exceptions.iter().flatten().collect();
    match present.as_slice() {
        [] => Ok(None),
        [x] => Ok(Some((*x).clone())),
        many => Err(Error::new(
            ErrorKind::Conflict,
            many.iter().map(|(_, p)| *p).collect(),
            None,
        )),
    }
}
