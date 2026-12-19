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

pub fn arrondi_centime_plus_proche(montant: Decimal) -> Result<Money> {
    return Ok(rt::o_tomoney_rat(decimal_fr::arrondi_a_la_decimale(
        montant.clone(),
        rt::integer_of_i64(2i64),
    )?)?);
}

/// Accesseur de [arrondi_centime_plus_proche] comme valeur de première classe.
pub fn arrondi_centime_plus_proche__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Money>>> {
    Ok(Rc::new(arrondi_centime_plus_proche))
}

pub fn montant_au_taux(assiette: Money, taux: Decimal) -> Result<Money> {
    return Ok(arrondi_centime_plus_proche(rt::o_mult_rat_rat(
        rt::o_torat_mon(assiette.clone())?,
        taux.clone(),
    )?)?);
}

/// Accesseur de [montant_au_taux] comme valeur de première classe.
pub fn montant_au_taux__valeur() -> Result<Rc<dyn Fn(Money, Decimal) -> Result<Money>>> {
    Ok(Rc::new(montant_au_taux))
}

pub fn zero_euro() -> Result<Money> {
    Ok(rt::o_tomoney_int(rt::integer_of_i64(0i64))?)
}

/// Accesseur uniforme de [zero_euro].
pub fn zero_euro__valeur() -> Result<Money> {
    zero_euro()
}

pub fn arrondi_dix_millieme_plus_proche(coefficient: Decimal) -> Result<Decimal> {
    return Ok(decimal_fr::arrondi_a_la_decimale(
        coefficient.clone(),
        rt::integer_of_i64(4i64),
    )?);
}

/// Accesseur de [arrondi_dix_millieme_plus_proche] comme valeur de première classe.
pub fn arrondi_dix_millieme_plus_proche__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>>
{
    Ok(Rc::new(arrondi_dix_millieme_plus_proche))
}

pub fn entier_immediatement_superieur(jours: Decimal) -> Result<Decimal> {
    return Ok(decimal_fr::arrondi_par_exces(jours.clone())?);
}

/// Accesseur de [entier_immediatement_superieur] comme valeur de première classe.
pub fn entier_immediatement_superieur__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(entier_immediatement_superieur))
}
