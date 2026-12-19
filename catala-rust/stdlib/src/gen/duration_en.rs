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
    "stdlib/duration_en.catala_en",
    17,
    8,
    17,
    17,
    &["Helper functions", "Durations"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/duration_en.catala_en",
    26,
    62,
    26,
    71,
    &["Helper functions", "Durations"],
);

pub fn positive(d: Duration) -> Result<Duration> {
    let mut positive__1: Duration;
    if rt::o_gt(LOC_POS_0, d.clone(), Duration::new(0, 0, 0))? {
        positive__1 = d.clone();
    } else {
        positive__1 = Duration::new(0, 0, 0);
    }
    return Ok(positive__1.clone());
}

/// Accesseur de [positive] comme valeur de première classe.
pub fn positive__valeur() -> Result<Rc<dyn Fn(Duration) -> Result<Duration>>> {
    Ok(Rc::new(positive))
}

pub fn sum(l: Array<Duration>) -> Result<Duration> {
    let mut sum__1: Rc<dyn Fn(Duration, Duration) -> Result<Duration>>;
    let sum__1: Rc<dyn Fn(Duration, Duration) -> Result<Duration>> = {
        Rc::new(move |total: Duration, x: Duration| -> Result<Duration> {
            return Ok(rt::o_add_dur_dur(LOC_POS_1, total.clone(), x.clone())?);
        })
    };
    return Ok(rt::o_fold(&*sum__1, Duration::new(0, 0, 0), l.clone())?);
}

/// Accesseur de [sum] comme valeur de première classe.
pub fn sum__valeur() -> Result<Rc<dyn Fn(Array<Duration>) -> Result<Duration>>> {
    Ok(Rc::new(sum))
}
