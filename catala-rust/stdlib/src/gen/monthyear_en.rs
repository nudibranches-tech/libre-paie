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

#[derive(Clone)]
pub struct MonthYear {
    pub year_number: Integer,
    pub month_name: date_en::Month,
}

impl CatalaValue for MonthYear {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "MonthYear",
            fields: vec![
                ("year_number", self.year_number.embed()),
                ("month_name", self.month_name.embed()),
            ],
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_en.catala_en",
    18,
    22,
    18,
    40,
    &["Months of specific years"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_en.catala_en",
    26,
    5,
    26,
    24,
    &["Months of specific years"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_en.catala_en",
    34,
    8,
    34,
    27,
    &["Months of specific years"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_en.catala_en",
    41,
    5,
    41,
    32,
    &["Months of specific years"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_en.catala_en",
    48,
    5,
    48,
    31,
    &["Months of specific years"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_en.catala_en",
    67,
    5,
    67,
    32,
    &["Months of specific years"],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_en.catala_en",
    78,
    5,
    78,
    33,
    &["Months of specific years"],
);

pub fn from_date(d: Date) -> Result<MonthYear> {
    return Ok(MonthYear {
        year_number: date_en::get_year(d.clone())?,
        month_name: date_en::integer_to_month(LOC_POS_0, date_en::get_month(d.clone())?)?,
    });
}

/// Accesseur de [from_date] comme valeur de première classe.
pub fn from_date__valeur() -> Result<Rc<dyn Fn(Date) -> Result<MonthYear>>> {
    Ok(Rc::new(from_date))
}

pub fn first_day_of_month(m: MonthYear) -> Result<Date> {
    return Ok(date_en::of_year_month_day(
        LOC_POS_1,
        m.year_number.clone(),
        date_en::month_to_integer(m.month_name.clone())?,
        rt::integer_of_i64(1i64),
    )?);
}

/// Accesseur de [first_day_of_month] comme valeur de première classe.
pub fn first_day_of_month__valeur() -> Result<Rc<dyn Fn(MonthYear) -> Result<Date>>> {
    Ok(Rc::new(first_day_of_month))
}

pub fn last_day_of_month(m: MonthYear) -> Result<Date> {
    return Ok(date_en::last_day_of_month(date_en::of_year_month_day(
        LOC_POS_2,
        m.year_number.clone(),
        date_en::month_to_integer(m.month_name.clone())?,
        rt::integer_of_i64(1i64),
    )?)?);
}

/// Accesseur de [last_day_of_month] comme valeur de première classe.
pub fn last_day_of_month__valeur() -> Result<Rc<dyn Fn(MonthYear) -> Result<Date>>> {
    Ok(Rc::new(last_day_of_month))
}

pub fn is_before_the_month(m: MonthYear, d: Date) -> Result<bool> {
    return Ok(rt::o_lt(
        LOC_POS_3,
        d.clone(),
        first_day_of_month(m.clone())?,
    )?);
}

/// Accesseur de [is_before_the_month] comme valeur de première classe.
pub fn is_before_the_month__valeur() -> Result<Rc<dyn Fn(MonthYear, Date) -> Result<bool>>> {
    Ok(Rc::new(is_before_the_month))
}

pub fn is_after_the_month(m: MonthYear, d: Date) -> Result<bool> {
    return Ok(rt::o_gt(
        LOC_POS_4,
        d.clone(),
        last_day_of_month(m.clone())?,
    )?);
}

/// Accesseur de [is_after_the_month] comme valeur de première classe.
pub fn is_after_the_month__valeur() -> Result<Rc<dyn Fn(MonthYear, Date) -> Result<bool>>> {
    Ok(Rc::new(is_after_the_month))
}

pub fn is_before_or_during_month(m: MonthYear, d: Date) -> Result<bool> {
    return Ok(rt::o_lte(
        LOC_POS_5,
        d.clone(),
        last_day_of_month(m.clone())?,
    )?);
}

/// Accesseur de [is_before_or_during_month] comme valeur de première classe.
pub fn is_before_or_during_month__valeur() -> Result<Rc<dyn Fn(MonthYear, Date) -> Result<bool>>> {
    Ok(Rc::new(is_before_or_during_month))
}

pub fn is_during_or_after_month(m: MonthYear, d: Date) -> Result<bool> {
    return Ok(rt::o_gte(
        LOC_POS_6,
        d.clone(),
        first_day_of_month(m.clone())?,
    )?);
}

/// Accesseur de [is_during_or_after_month] comme valeur de première classe.
pub fn is_during_or_after_month__valeur() -> Result<Rc<dyn Fn(MonthYear, Date) -> Result<bool>>> {
    Ok(Rc::new(is_during_or_after_month))
}

pub fn is_in_the_month(m: MonthYear, d: Date) -> Result<bool> {
    return Ok((is_before_or_during_month(m.clone(), d.clone())?
        && is_during_or_after_month(m.clone(), d.clone())?));
}

/// Accesseur de [is_in_the_month] comme valeur de première classe.
pub fn is_in_the_month__valeur() -> Result<Rc<dyn Fn(MonthYear, Date) -> Result<bool>>> {
    Ok(Rc::new(is_in_the_month))
}
