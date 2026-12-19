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
use catala_stdlib::decimal_internal;
use catala_stdlib::duration_en;
use catala_stdlib::integer_en;
use catala_stdlib::list_en;
use catala_stdlib::money_en;
use catala_stdlib::monthyear_en as month_year_en;
use catala_stdlib::period_en;
use catala_stdlib::stdlib_en;
use std::rc::Rc;

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/decimal_en.catala_en",
    17,
    8,
    17,
    15,
    &["Helper functions", "Decimals"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/decimal_en.catala_en",
    26,
    8,
    26,
    15,
    &["Helper functions", "Decimals"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "stdlib/decimal_en.catala_en",
    62,
    8,
    62,
    15,
    &["Helper functions", "Decimals"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "stdlib/decimal_en.catala_en",
    64,
    13,
    64,
    20,
    &["Helper functions", "Decimals"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "stdlib/decimal_en.catala_en",
    77,
    8,
    77,
    16,
    &["Helper functions", "Decimals"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "stdlib/decimal_en.catala_en",
    78,
    10,
    78,
    27,
    &["Helper functions", "Decimals"],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "stdlib/decimal_en.catala_en",
    92,
    8,
    92,
    15,
    &["Helper functions", "Decimals"],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "stdlib/decimal_en.catala_en",
    94,
    13,
    94,
    30,
    &["Helper functions", "Decimals"],
);

pub fn min(d1: Decimal, d2: Decimal) -> Result<Decimal> {
    let mut min__1: Decimal;
    if rt::o_gt(LOC_POS_0, d1.clone(), d2.clone())? {
        min__1 = d2.clone();
    } else {
        min__1 = d1.clone();
    }
    return Ok(min__1.clone());
}

/// Accesseur de [min] comme valeur de première classe.
pub fn min__valeur() -> Result<Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(min))
}

pub fn max(d1: Decimal, d2: Decimal) -> Result<Decimal> {
    let mut max__1: Decimal;
    if rt::o_gt(LOC_POS_1, d1.clone(), d2.clone())? {
        max__1 = d1.clone();
    } else {
        max__1 = d2.clone();
    }
    return Ok(max__1.clone());
}

/// Accesseur de [max] comme valeur de première classe.
pub fn max__valeur() -> Result<Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(max))
}

pub fn ceiling(d: Decimal, max_value: Decimal) -> Result<Decimal> {
    return Ok(min(d.clone(), max_value.clone())?);
}

/// Accesseur de [ceiling] comme valeur de première classe.
pub fn ceiling__valeur() -> Result<Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(ceiling))
}

pub fn floor(d: Decimal, min_value: Decimal) -> Result<Decimal> {
    return Ok(max(d.clone(), min_value.clone())?);
}

/// Accesseur de [floor] comme valeur de première classe.
pub fn floor__valeur() -> Result<Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(floor))
}

pub fn positive(d: Decimal) -> Result<Decimal> {
    return Ok(floor(d.clone(), rt::decimal_of_str("0", "1")?)?);
}

/// Accesseur de [positive] comme valeur de première classe.
pub fn positive__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(positive))
}

pub fn truncate(d: Decimal) -> Result<Decimal> {
    let mut truncate__1: Decimal;
    if rt::o_eq(LOC_POS_2, d.clone(), rt::decimal_of_str("0", "1")?)? {
        truncate__1 = rt::decimal_of_str("0", "1")?;
    } else {
        if rt::o_gt(LOC_POS_3, d.clone(), rt::decimal_of_str("0", "1")?)? {
            truncate__1 =
                rt::o_round_rat(rt::o_sub_rat_rat(d.clone(), rt::decimal_of_str("1", "2")?)?)?;
        } else {
            truncate__1 =
                rt::o_round_rat(rt::o_add_rat_rat(d.clone(), rt::decimal_of_str("1", "2")?)?)?;
        }
    }
    return Ok(truncate__1.clone());
}

/// Accesseur de [truncate] comme valeur de première classe.
pub fn truncate__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(truncate))
}

pub fn round_by_excess(d: Decimal) -> Result<Decimal> {
    let mut round_by_excess__1: Decimal;
    if rt::o_gte(LOC_POS_4, d.clone(), rt::decimal_of_str("0", "1")?)? {
        if rt::o_eq(LOC_POS_5, truncate(d.clone())?, d.clone())? {
            round_by_excess__1 = d.clone();
        } else {
            round_by_excess__1 =
                truncate(rt::o_add_rat_rat(d.clone(), rt::decimal_of_str("1", "1")?)?)?;
        }
    } else {
        round_by_excess__1 =
            rt::o_round_rat(rt::o_add_rat_rat(d.clone(), rt::decimal_of_str("1", "2")?)?)?;
    }
    return Ok(round_by_excess__1.clone());
}

/// Accesseur de [round_by_excess] comme valeur de première classe.
pub fn round_by_excess__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(round_by_excess))
}

pub fn round_by_default(d: Decimal) -> Result<Decimal> {
    let mut round_by_default__1: Decimal;
    if rt::o_gt(LOC_POS_6, d.clone(), rt::decimal_of_str("0", "1")?)? {
        round_by_default__1 = truncate(d.clone())?;
    } else {
        if rt::o_eq(LOC_POS_7, truncate(d.clone())?, d.clone())? {
            round_by_default__1 = d.clone();
        } else {
            round_by_default__1 =
                truncate(rt::o_sub_rat_rat(d.clone(), rt::decimal_of_str("1", "1")?)?)?;
        }
    }
    return Ok(round_by_default__1.clone());
}

/// Accesseur de [round_by_default] comme valeur de première classe.
pub fn round_by_default__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(round_by_default))
}

pub fn round_to_decimal(d: Decimal, nth_decimal: Integer) -> Result<Decimal> {
    return Ok(decimal_internal::round_to_decimal(
        d.clone(),
        nth_decimal.clone(),
    )?);
}

/// Accesseur de [round_to_decimal] comme valeur de première classe.
pub fn round_to_decimal__valeur() -> Result<Rc<dyn Fn(Decimal, Integer) -> Result<Decimal>>> {
    Ok(Rc::new(round_to_decimal))
}

pub fn sum(l: Array<Decimal>) -> Result<Decimal> {
    let mut sum__1: Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>>;
    let sum__1: Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>> = {
        Rc::new(move |total: Decimal, x: Decimal| -> Result<Decimal> {
            return Ok(rt::o_add_rat_rat(total.clone(), x.clone())?);
        })
    };
    return Ok(rt::o_fold(
        &*sum__1,
        rt::decimal_of_str("0", "1")?,
        l.clone(),
    )?);
}

/// Accesseur de [sum] comme valeur de première classe.
pub fn sum__valeur() -> Result<Rc<dyn Fn(Array<Decimal>) -> Result<Decimal>>> {
    Ok(Rc::new(sum))
}
