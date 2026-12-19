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
use catala_stdlib::money_fr;
use catala_stdlib::monthyear_fr as month_year_fr;
use catala_stdlib::period_fr;
use catala_stdlib::stdlib_fr;
use std::rc::Rc;

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/integer_fr.catala_fr",
    15,
    8,
    15,
    15,
    &["Fonctions utilitaires", "Entiers"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/integer_fr.catala_fr",
    24,
    8,
    24,
    15,
    &["Fonctions utilitaires", "Entiers"],
);

pub fn min(n1: Integer, n2: Integer) -> Result<Integer> {
    let mut min__1: Integer;
    if rt::o_gt(LOC_POS_0, n1.clone(), n2.clone())? {
        min__1 = n2.clone();
    } else {
        min__1 = n1.clone();
    }
    return Ok(min__1.clone());
}

/// Accesseur de [min] comme valeur de première classe.
pub fn min__valeur() -> Result<Rc<dyn Fn(Integer, Integer) -> Result<Integer>>> {
    Ok(Rc::new(min))
}

pub fn max(n1: Integer, n2: Integer) -> Result<Integer> {
    let mut max__1: Integer;
    if rt::o_gt(LOC_POS_1, n1.clone(), n2.clone())? {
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

pub fn plafond(variable: Integer, valeur_max: Integer) -> Result<Integer> {
    return Ok(min(variable.clone(), valeur_max.clone())?);
}

/// Accesseur de [plafond] comme valeur de première classe.
pub fn plafond__valeur() -> Result<Rc<dyn Fn(Integer, Integer) -> Result<Integer>>> {
    Ok(Rc::new(plafond))
}

pub fn plancher(variable: Integer, valeur_min: Integer) -> Result<Integer> {
    return Ok(max(variable.clone(), valeur_min.clone())?);
}

/// Accesseur de [plancher] comme valeur de première classe.
pub fn plancher__valeur() -> Result<Rc<dyn Fn(Integer, Integer) -> Result<Integer>>> {
    Ok(Rc::new(plancher))
}

pub fn positif(variable: Integer) -> Result<Integer> {
    return Ok(plancher(variable.clone(), rt::integer_of_i64(0i64))?);
}

/// Accesseur de [positif] comme valeur de première classe.
pub fn positif__valeur() -> Result<Rc<dyn Fn(Integer) -> Result<Integer>>> {
    Ok(Rc::new(positif))
}

pub fn somme(l: Array<Integer>) -> Result<Integer> {
    let mut somme__1: Rc<dyn Fn(Integer, Integer) -> Result<Integer>>;
    let somme__1: Rc<dyn Fn(Integer, Integer) -> Result<Integer>> = {
        Rc::new(move |total: Integer, x: Integer| -> Result<Integer> {
            return Ok(rt::o_add_int_int(total.clone(), x.clone())?);
        })
    };
    return Ok(rt::o_fold(&*somme__1, rt::integer_of_i64(0i64), l.clone())?);
}

/// Accesseur de [somme] comme valeur de première classe.
pub fn somme__valeur() -> Result<Rc<dyn Fn(Array<Integer>) -> Result<Integer>>> {
    Ok(Rc::new(somme))
}
