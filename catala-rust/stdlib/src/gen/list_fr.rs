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
use catala_stdlib::date_fr;
use catala_stdlib::decimal_fr;
use catala_stdlib::duration_fr;
use catala_stdlib::integer_fr;
use catala_stdlib::list_fr;
use catala_stdlib::list_internal;
use catala_stdlib::money_fr;
use catala_stdlib::monthyear_fr as month_year_fr;
use catala_stdlib::period_fr;
use catala_stdlib::stdlib_fr;
use std::rc::Rc;

pub fn sequence(debut: Integer, fin: Integer) -> Result<Array<Integer>> {
    return Ok(list_internal::sequence(debut.clone(), fin.clone())?);
}

/// Accesseur de [sequence] comme valeur de première classe.
pub fn sequence__valeur() -> Result<Rc<dyn Fn(Integer, Integer) -> Result<Array<Integer>>>> {
    Ok(Rc::new(sequence))
}

pub fn nieme_element<TT: CatalaValue + 'static>(
    l: Array<TT>,
    index: Integer,
) -> Result<Option<TT>> {
    return Ok(list_internal::nth_element(l.clone(), index.clone())?);
}

/// Accesseur de [nieme_element] comme valeur de première classe.
pub fn nieme_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>, Integer) -> Result<Option<TT>>>> {
    Ok(Rc::new(nieme_element))
}

pub fn premier_element<TT: CatalaValue + 'static>(l: Array<TT>) -> Result<Option<TT>> {
    return Ok(nieme_element(l.clone(), rt::integer_of_i64(1i64))?);
}

/// Accesseur de [premier_element] comme valeur de première classe.
pub fn premier_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>) -> Result<Option<TT>>>> {
    Ok(Rc::new(premier_element))
}

pub fn dernier_element<TT: CatalaValue + 'static>(l: Array<TT>) -> Result<Option<TT>> {
    return Ok(nieme_element(l.clone(), rt::o_length(l.clone())?)?);
}

/// Accesseur de [dernier_element] comme valeur de première classe.
pub fn dernier_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>) -> Result<Option<TT>>>> {
    Ok(Rc::new(dernier_element))
}

pub fn retire_nieme_element<TT: CatalaValue + 'static>(
    l: Array<TT>,
    index: Integer,
) -> Result<Array<TT>> {
    return Ok(list_internal::remove_nth_element(l.clone(), index.clone())?);
}

/// Accesseur de [retire_nieme_element] comme valeur de première classe.
pub fn retire_nieme_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>, Integer) -> Result<Array<TT>>>> {
    Ok(Rc::new(retire_nieme_element))
}

pub fn retire_premier_element<TT: CatalaValue + 'static>(l: Array<TT>) -> Result<Array<TT>> {
    return Ok(list_internal::remove_nth_element(
        l.clone(),
        rt::integer_of_i64(1i64),
    )?);
}

/// Accesseur de [retire_premier_element] comme valeur de première classe.
pub fn retire_premier_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>) -> Result<Array<TT>>>> {
    Ok(Rc::new(retire_premier_element))
}

pub fn retire_dernier_element<TT: CatalaValue + 'static>(l: Array<TT>) -> Result<Array<TT>> {
    return Ok(list_internal::remove_nth_element(
        l.clone(),
        rt::o_length(l.clone())?,
    )?);
}

/// Accesseur de [retire_dernier_element] comme valeur de première classe.
pub fn retire_dernier_element__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>) -> Result<Array<TT>>>> {
    Ok(Rc::new(retire_dernier_element))
}

pub fn inverse<TT: CatalaValue + 'static>(l: Array<TT>) -> Result<Array<TT>> {
    return Ok(list_internal::reverse(l.clone())?);
}

/// Accesseur de [inverse] comme valeur de première classe.
pub fn inverse__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<TT>) -> Result<Array<TT>>>> {
    Ok(Rc::new(inverse))
}
