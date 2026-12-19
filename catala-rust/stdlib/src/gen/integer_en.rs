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
use catala_stdlib::money_en;
use catala_stdlib::monthyear_en as month_year_en;
use catala_stdlib::period_en;
use catala_stdlib::stdlib_en;
use std::rc::Rc;

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/integer_en.catala_en",
    15,
    8,
    15,
    16,
    &["Helper functions", "Integers"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/integer_en.catala_en",
    24,
    8,
    24,
    16,
    &["Helper functions", "Integers"],
);

pub fn min(n1: Integer, n2: Integer) -> Result<Integer> {
    let mut min__1: Integer;
    if rt::o_lte(LOC_POS_0, n1.clone(), n2.clone())? {
        min__1 = n1.clone();
    } else {
        min__1 = n2.clone();
    }
    return Ok(min__1.clone());
}

/// Accesseur de [min] comme valeur de première classe.
pub fn min__valeur() -> Result<Rc<dyn Fn(Integer, Integer) -> Result<Integer>>> {
    Ok(Rc::new(min))
}

pub fn max(n1: Integer, n2: Integer) -> Result<Integer> {
    let mut max__1: Integer;
    if rt::o_gte(LOC_POS_1, n1.clone(), n2.clone())? {
        max__1 = n1.clone();
    } else {
        max__1 = n2.clone();
    }
    return Ok(max__1.clone());
}

/// Accesseur de [max] comme valeur de première classe.
pub fn max__valeur() -> Result<Rc<dyn Fn(Integer, Integer) -> Result<Integer>>> {
    Ok(Rc::new(max))
}

pub fn ceiling(n: Integer, max_value: Integer) -> Result<Integer> {
    return Ok(min(n.clone(), max_value.clone())?);
}

/// Accesseur de [ceiling] comme valeur de première classe.
pub fn ceiling__valeur() -> Result<Rc<dyn Fn(Integer, Integer) -> Result<Integer>>> {
    Ok(Rc::new(ceiling))
}

pub fn floor(n: Integer, min_value: Integer) -> Result<Integer> {
    return Ok(max(n.clone(), min_value.clone())?);
}

/// Accesseur de [floor] comme valeur de première classe.
pub fn floor__valeur() -> Result<Rc<dyn Fn(Integer, Integer) -> Result<Integer>>> {
    Ok(Rc::new(floor))
}

pub fn positive(n: Integer) -> Result<Integer> {
    return Ok(floor(n.clone(), rt::integer_of_i64(0i64))?);
}

/// Accesseur de [positive] comme valeur de première classe.
pub fn positive__valeur() -> Result<Rc<dyn Fn(Integer) -> Result<Integer>>> {
    Ok(Rc::new(positive))
}

pub fn sum(l: Array<Integer>) -> Result<Integer> {
    let mut sum__1: Rc<dyn Fn(Integer, Integer) -> Result<Integer>>;
    let sum__1: Rc<dyn Fn(Integer, Integer) -> Result<Integer>> = {
        Rc::new(move |total: Integer, x: Integer| -> Result<Integer> {
            return Ok(rt::o_add_int_int(total.clone(), x.clone())?);
        })
    };
    return Ok(rt::o_fold(&*sum__1, rt::integer_of_i64(0i64), l.clone())?);
}

/// Accesseur de [sum] comme valeur de première classe.
pub fn sum__valeur() -> Result<Rc<dyn Fn(Array<Integer>) -> Result<Integer>>> {
    Ok(Rc::new(sum))
}
