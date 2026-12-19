//! Code engendré par le backend Catala → Rust de libre-paie.
//! Ne pas modifier : modifier le source Catala et recompiler.
#![allow(
    unused,
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unreachable_code,
    clippy::needless_return,
    clippy::redundant_clone,
    clippy::clone_on_copy,
    clippy::let_unit_value,
    clippy::unit_arg,
    clippy::type_complexity,
    clippy::too_many_arguments,
    clippy::needless_late_init,
    clippy::collapsible_else_if,
    clippy::collapsible_if,
    clippy::match_single_binding,
    clippy::redundant_field_names,
    clippy::bool_comparison,
    clippy::nonminimal_bool,
    clippy::double_parens,
    clippy::unused_unit,
    clippy::just_underscores_and_digits,
    clippy::redundant_closure,
    clippy::module_name_repetitions,
    clippy::upper_case_acronyms,
    clippy::needless_question_mark,
    clippy::needless_bool,
    clippy::needless_bool_assign,
    clippy::disallowed_names,
    clippy::enum_variant_names
)]

use catala_runtime as rt;
use catala_runtime::{
    Array, CatalaValue, Date, Decimal, Duration, Integer, Money, Result, SourcePosition, Value,
};
use catala_stdlib::date_en;
use catala_stdlib::decimal_en;
use catala_stdlib::duration_en;
use catala_stdlib::integer_en;
use catala_stdlib::list_en;
use catala_stdlib::list_internal;
use catala_stdlib::money_en;
use catala_stdlib::monthyear_en as month_year_en;
use catala_stdlib::period_en;
use catala_stdlib::stdlib_en;
use std::rc::Rc;

pub fn sequence(begin: Integer, end: Integer) -> Result<Array<Integer>> {
    return Ok(list_internal::sequence(begin.clone(), end.clone())?);
}

/// Accesseur de [sequence] comme valeur de première classe.
pub fn sequence__valeur() -> Result<Rc<dyn Fn(Integer, Integer) -> Result<Array<Integer>>>> {
    Ok(Rc::new(sequence))
}

pub fn nth_element<TT: CatalaValue + 'static>(l: Array<TT>, index: Integer) -> Result<Option<TT>> {
    return Ok(list_internal::nth_element(l.clone(), index.clone())?);
}

/// Accesseur de [nth_element] comme valeur de première classe.
pub fn nth_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>, Integer) -> Result<Option<TT>>>> {
    Ok(Rc::new(nth_element))
}

pub fn first_element<TT: CatalaValue + 'static>(l: Array<TT>) -> Result<Option<TT>> {
    return Ok(nth_element(l.clone(), rt::integer_of_i64(1i64))?);
}

/// Accesseur de [first_element] comme valeur de première classe.
pub fn first_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>) -> Result<Option<TT>>>> {
    Ok(Rc::new(first_element))
}

pub fn last_element<TT: CatalaValue + 'static>(l: Array<TT>) -> Result<Option<TT>> {
    return Ok(nth_element(l.clone(), rt::o_length(l.clone())?)?);
}

/// Accesseur de [last_element] comme valeur de première classe.
pub fn last_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>) -> Result<Option<TT>>>> {
    Ok(Rc::new(last_element))
}

pub fn remove_nth_element<TT: CatalaValue + 'static>(
    l: Array<TT>,
    index: Integer,
) -> Result<Array<TT>> {
    return Ok(list_internal::remove_nth_element(l.clone(), index.clone())?);
}

/// Accesseur de [remove_nth_element] comme valeur de première classe.
pub fn remove_nth_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>, Integer) -> Result<Array<TT>>>> {
    Ok(Rc::new(remove_nth_element))
}

pub fn remove_first_element<TT: CatalaValue + 'static>(l: Array<TT>) -> Result<Array<TT>> {
    return Ok(list_internal::remove_nth_element(
        l.clone(),
        rt::integer_of_i64(1i64),
    )?);
}

/// Accesseur de [remove_first_element] comme valeur de première classe.
pub fn remove_first_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>) -> Result<Array<TT>>>> {
    Ok(Rc::new(remove_first_element))
}

pub fn remove_last_element<TT: CatalaValue + 'static>(l: Array<TT>) -> Result<Array<TT>> {
    return Ok(list_internal::remove_nth_element(
        l.clone(),
        rt::o_length(l.clone())?,
    )?);
}

/// Accesseur de [remove_last_element] comme valeur de première classe.
pub fn remove_last_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>) -> Result<Array<TT>>>> {
    Ok(Rc::new(remove_last_element))
}

pub fn reverse<TT: CatalaValue + 'static>(l: Array<TT>) -> Result<Array<TT>> {
    return Ok(list_internal::reverse(l.clone())?);
}

/// Accesseur de [reverse] comme valeur de première classe.
pub fn reverse__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>) -> Result<Array<TT>>>> {
    Ok(Rc::new(reverse))
}
