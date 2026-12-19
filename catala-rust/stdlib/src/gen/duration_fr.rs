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
    "stdlib/duration_fr.catala_fr",
    17,
    8,
    17,
    18,
    &["Fonctions utilitaires", "Durées"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/duration_fr.catala_fr",
    27,
    64,
    27,
    73,
    &["Fonctions utilitaires", "Durées"],
);

pub fn positif(d: Duration) -> Result<Duration> {
    let mut positif__1: Duration;
    if rt::o_gt(LOC_POS_0, d.clone(), Duration::new(0, 0, 0))? {
        positif__1 = d.clone();
    } else {
        positif__1 = Duration::new(0, 0, 0);
    }
    return Ok(positif__1.clone());
}

/// Accesseur de [positif] comme valeur de première classe.
pub fn positif__valeur() -> Result<Rc<dyn Fn(Duration) -> Result<Duration>>> {
    Ok(Rc::new(positif))
}

pub fn somme(l: Array<Duration>) -> Result<Duration> {
    let mut somme__1: Rc<dyn Fn(Duration, Duration) -> Result<Duration>>;
    let somme__1: Rc<dyn Fn(Duration, Duration) -> Result<Duration>> = {
        Rc::new(move |total: Duration, x: Duration| -> Result<Duration> {
            return Ok(rt::o_add_dur_dur(LOC_POS_1, total.clone(), x.clone())?);
        })
    };
    return Ok(rt::o_fold(&*somme__1, Duration::new(0, 0, 0), l.clone())?);
}

/// Accesseur de [somme] comme valeur de première classe.
pub fn somme__valeur() -> Result<Rc<dyn Fn(Array<Duration>) -> Result<Duration>>> {
    Ok(Rc::new(somme))
}
