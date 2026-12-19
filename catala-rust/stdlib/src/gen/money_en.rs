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
use catala_stdlib::money_internal;
use catala_stdlib::monthyear_en as month_year_en;
use catala_stdlib::period_en;
use catala_stdlib::stdlib_en;
use std::rc::Rc;

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/money_en.catala_en",
    17,
    8,
    17,
    15,
    &["Helper functions", "Money"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/money_en.catala_en",
    26,
    8,
    26,
    15,
    &["Helper functions", "Money"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "stdlib/money_en.catala_en",
    62,
    8,
    62,
    14,
    &["Helper functions", "Money"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "stdlib/money_en.catala_en",
    63,
    13,
    63,
    19,
    &["Helper functions", "Money"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "stdlib/money_en.catala_en",
    76,
    8,
    76,
    15,
    &["Helper functions", "Money"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "stdlib/money_en.catala_en",
    89,
    8,
    89,
    14,
    &["Helper functions", "Money"],
);

pub fn min(m1: Money, m2: Money) -> Result<Money> {
    let mut min__1: Money;
    if rt::o_gt(LOC_POS_0, m1.clone(), m2.clone())? {
        min__1 = m2.clone();
    } else {
        min__1 = m1.clone();
    }
    return Ok(min__1.clone());
}

/// Accesseur de [min] comme valeur de première classe.
pub fn min__valeur() -> Result<Rc<dyn Fn(Money, Money) -> Result<Money>>> {
    Ok(Rc::new(min))
}

pub fn max(m1: Money, m2: Money) -> Result<Money> {
    let mut max__1: Money;
    if rt::o_gt(LOC_POS_1, m1.clone(), m2.clone())? {
        max__1 = m1.clone();
    } else {
        max__1 = m2.clone();
    }
    return Ok(max__1.clone());
}

/// Accesseur de [max] comme valeur de première classe.
pub fn max__valeur() -> Result<Rc<dyn Fn(Money, Money) -> Result<Money>>> {
    Ok(Rc::new(max))
}

pub fn ceiling(m: Money, max_value: Money) -> Result<Money> {
    return Ok(min(m.clone(), max_value.clone())?);
}

/// Accesseur de [ceiling] comme valeur de première classe.
pub fn ceiling__valeur() -> Result<Rc<dyn Fn(Money, Money) -> Result<Money>>> {
    Ok(Rc::new(ceiling))
}

pub fn floor(m: Money, min_value: Money) -> Result<Money> {
    return Ok(max(m.clone(), min_value.clone())?);
}

/// Accesseur de [floor] comme valeur de première classe.
pub fn floor__valeur() -> Result<Rc<dyn Fn(Money, Money) -> Result<Money>>> {
    Ok(Rc::new(floor))
}

pub fn positive(m: Money) -> Result<Money> {
    return Ok(floor(m.clone(), rt::money_of_cents_i64(0i64))?);
}

/// Accesseur de [positive] comme valeur de première classe.
pub fn positive__valeur() -> Result<Rc<dyn Fn(Money) -> Result<Money>>> {
    Ok(Rc::new(positive))
}

pub fn truncate(m: Money) -> Result<Money> {
    let mut truncate__1: Money;
    if rt::o_eq(LOC_POS_2, m.clone(), rt::money_of_cents_i64(0i64))? {
        truncate__1 = rt::money_of_cents_i64(0i64);
    } else {
        if rt::o_gt(LOC_POS_3, m.clone(), rt::money_of_cents_i64(0i64))? {
            truncate__1 =
                rt::o_round_mon(rt::o_sub_mon_mon(m.clone(), rt::money_of_cents_i64(50i64))?)?;
        } else {
            truncate__1 =
                rt::o_round_mon(rt::o_add_mon_mon(m.clone(), rt::money_of_cents_i64(50i64))?)?;
        }
    }
    return Ok(truncate__1.clone());
}

/// Accesseur de [truncate] comme valeur de première classe.
pub fn truncate__valeur() -> Result<Rc<dyn Fn(Money) -> Result<Money>>> {
    Ok(Rc::new(truncate))
}

pub fn round_by_excess(m: Money) -> Result<Money> {
    let mut round_by_excess__1: Money;
    if rt::o_gte(LOC_POS_4, m.clone(), rt::money_of_cents_i64(0i64))? {
        round_by_excess__1 =
            rt::o_round_mon(rt::o_add_mon_mon(m.clone(), rt::money_of_cents_i64(49i64))?)?;
    } else {
        round_by_excess__1 =
            rt::o_round_mon(rt::o_add_mon_mon(m.clone(), rt::money_of_cents_i64(50i64))?)?;
    }
    return Ok(round_by_excess__1.clone());
}

/// Accesseur de [round_by_excess] comme valeur de première classe.
pub fn round_by_excess__valeur() -> Result<Rc<dyn Fn(Money) -> Result<Money>>> {
    Ok(Rc::new(round_by_excess))
}

pub fn round_by_default(m: Money) -> Result<Money> {
    let mut round_by_default__1: Money;
    if rt::o_gt(LOC_POS_5, m.clone(), rt::money_of_cents_i64(0i64))? {
        round_by_default__1 =
            rt::o_round_mon(rt::o_sub_mon_mon(m.clone(), rt::money_of_cents_i64(50i64))?)?;
    } else {
        round_by_default__1 =
            rt::o_round_mon(rt::o_sub_mon_mon(m.clone(), rt::money_of_cents_i64(49i64))?)?;
    }
    return Ok(round_by_default__1.clone());
}

/// Accesseur de [round_by_default] comme valeur de première classe.
pub fn round_by_default__valeur() -> Result<Rc<dyn Fn(Money) -> Result<Money>>> {
    Ok(Rc::new(round_by_default))
}

pub fn round_to_decimal(m: Money, nth_decimal: Integer) -> Result<Money> {
    return Ok(money_internal::round_to_decimal(
        m.clone(),
        nth_decimal.clone(),
    )?);
}

/// Accesseur de [round_to_decimal] comme valeur de première classe.
pub fn round_to_decimal__valeur() -> Result<Rc<dyn Fn(Money, Integer) -> Result<Money>>> {
    Ok(Rc::new(round_to_decimal))
}

pub fn sum(l: Array<Money>) -> Result<Money> {
    let mut sum__1: Rc<dyn Fn(Money, Money) -> Result<Money>>;
    let sum__1: Rc<dyn Fn(Money, Money) -> Result<Money>> = {
        Rc::new(move |total: Money, x: Money| -> Result<Money> {
            return Ok(rt::o_add_mon_mon(total.clone(), x.clone())?);
        })
    };
    return Ok(rt::o_fold(
        &*sum__1,
        rt::money_of_cents_i64(0i64),
        l.clone(),
    )?);
}

/// Accesseur de [sum] comme valeur de première classe.
pub fn sum__valeur() -> Result<Rc<dyn Fn(Array<Money>) -> Result<Money>>> {
    Ok(Rc::new(sum))
}

pub fn in_excess(m: Money, reference: Money) -> Result<Money> {
    return Ok(max(
        rt::money_of_cents_i64(0i64),
        rt::o_sub_mon_mon(m.clone(), reference.clone())?,
    )?);
}

/// Accesseur de [in_excess] comme valeur de première classe.
pub fn in_excess__valeur() -> Result<Rc<dyn Fn(Money, Money) -> Result<Money>>> {
    Ok(Rc::new(in_excess))
}

pub fn in_default(m: Money, reference: Money) -> Result<Money> {
    return Ok(max(
        rt::money_of_cents_i64(0i64),
        rt::o_sub_mon_mon(reference.clone(), m.clone())?,
    )?);
}

/// Accesseur de [in_default] comme valeur de première classe.
pub fn in_default__valeur() -> Result<Rc<dyn Fn(Money, Money) -> Result<Money>>> {
    Ok(Rc::new(in_default))
}
