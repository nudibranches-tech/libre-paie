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
use catala_stdlib::period_internal;
use catala_stdlib::stdlib_en;
use std::rc::Rc;

#[derive(Clone)]
pub struct Period {
    pub begin: Date,
    pub end: Date,
}

impl CatalaValue for Period {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "Period",
            fields: vec![("begin", self.begin.embed()), ("end", self.end.embed())],
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    25,
    7,
    25,
    29,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    38,
    17,
    38,
    39,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    39,
    15,
    39,
    37,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    48,
    8,
    48,
    23,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    56,
    5,
    56,
    18,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    56,
    5,
    56,
    28,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    66,
    5,
    66,
    30,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    66,
    14,
    66,
    30,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    112,
    5,
    112,
    30,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    112,
    35,
    112,
    56,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    121,
    5,
    121,
    17,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    121,
    22,
    121,
    32,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    130,
    5,
    130,
    16,
    &["Definitions and operations", "Periods of time"],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "stdlib/period_en.catala_en",
    139,
    5,
    139,
    14,
    &["Definitions and operations", "Periods of time"],
);

pub fn of_month_and_year(pmonth: date_en::Month, pyear: Integer) -> Result<Period> {
    let mut pbegin: Date;
    pbegin = date_en::of_year_month_day(
        LOC_POS_0,
        pyear.clone(),
        date_en::month_to_integer(pmonth.clone())?,
        rt::integer_of_i64(1i64),
    )?;
    return Ok(Period {
        begin: pbegin.clone(),
        end: date_en::last_day_of_month(pbegin.clone())?,
    });
}

/// Accesseur de [of_month_and_year] comme valeur de première classe.
pub fn of_month_and_year__valeur() -> Result<Rc<dyn Fn(date_en::Month, Integer) -> Result<Period>>>
{
    Ok(Rc::new(of_month_and_year))
}

pub fn of_year(pyear: Integer) -> Result<Period> {
    return Ok(Period {
        begin: date_en::of_year_month_day(
            LOC_POS_1,
            pyear.clone(),
            rt::integer_of_i64(1i64),
            rt::integer_of_i64(1i64),
        )?,
        end: date_en::of_year_month_day(
            LOC_POS_2,
            pyear.clone(),
            rt::integer_of_i64(12i64),
            rt::integer_of_i64(31i64),
        )?,
    });
}

/// Accesseur de [of_year] comme valeur de première classe.
pub fn of_year__valeur() -> Result<Rc<dyn Fn(Integer) -> Result<Period>>> {
    Ok(Rc::new(of_year))
}

pub fn valid(p: Period) -> Result<bool> {
    let mut valid__1: bool;
    if rt::o_lt(LOC_POS_3, p.end.clone(), p.begin.clone())? {
        valid__1 = false;
    } else {
        valid__1 = true;
    }
    return Ok(valid__1.clone());
}

/// Accesseur de [valid] comme valeur de première classe.
pub fn valid__valeur() -> Result<Rc<dyn Fn(Period) -> Result<bool>>> {
    Ok(Rc::new(valid))
}

pub fn duration(p: Period) -> Result<Duration> {
    return Ok(rt::o_sub_dat_dat(
        LOC_POS_5,
        rt::o_add_dat_dur(
            rt::DateRounding::AbortOnRound,
            LOC_POS_4,
            p.end.clone(),
            Duration::new(0, 0, 1),
        )?,
        p.begin.clone(),
    )?);
}

/// Accesseur de [duration] comme valeur de première classe.
pub fn duration__valeur() -> Result<Rc<dyn Fn(Period) -> Result<Duration>>> {
    Ok(Rc::new(duration))
}

pub fn are_adjacent(p1: Period, p2: Period) -> Result<bool> {
    return Ok(rt::o_eq(
        LOC_POS_6,
        p1.end.clone(),
        rt::o_sub_dat_dur(
            rt::DateRounding::AbortOnRound,
            LOC_POS_7,
            p2.begin.clone(),
            Duration::new(0, 0, 1),
        )?,
    )?);
}

/// Accesseur de [are_adjacent] comme valeur de première classe.
pub fn are_adjacent__valeur() -> Result<Rc<dyn Fn(Period, Period) -> Result<bool>>> {
    Ok(Rc::new(are_adjacent))
}

pub fn join(p1: Period, p2: Period) -> Result<Period> {
    return Ok(Period {
        begin: date_en::min(p1.begin.clone(), p2.begin.clone())?,
        end: date_en::max(p1.end.clone(), p2.end.clone())?,
    });
}

/// Accesseur de [join] comme valeur de première classe.
pub fn join__valeur() -> Result<Rc<dyn Fn(Period, Period) -> Result<Period>>> {
    Ok(Rc::new(join))
}

pub fn intersection(p1: Period, p2: Period) -> Result<Option<Period>> {
    let mut intersection__1: Period;
    intersection__1 = Period {
        begin: date_en::max(p1.begin.clone(), p2.begin.clone())?,
        end: date_en::min(p1.end.clone(), p2.end.clone())?,
    };
    let mut intersection__2: Option<Period>;
    if valid(intersection__1.clone())? {
        intersection__2 = Some(intersection__1.clone());
    } else {
        intersection__2 = None;
    }
    return Ok(intersection__2.clone());
}

/// Accesseur de [intersection] comme valeur de première classe.
pub fn intersection__valeur() -> Result<Rc<dyn Fn(Period, Period) -> Result<Option<Period>>>> {
    Ok(Rc::new(intersection))
}

pub fn overlaps(p1: Period, p2: Period) -> Result<bool> {
    let mut overlaps__1: bool;
    let mut overlaps__2: Option<Period> = intersection(p1.clone(), p2.clone())?;
    match &overlaps__2 {
        None => {
            overlaps__1 = false;
        }
        Some(_) => {
            overlaps__1 = true;
        }
    }
    return Ok(overlaps__1.clone());
}

/// Accesseur de [overlaps] comme valeur de première classe.
pub fn overlaps__valeur() -> Result<Rc<dyn Fn(Period, Period) -> Result<bool>>> {
    Ok(Rc::new(overlaps))
}

pub fn covers(long: Period, short: Period) -> Result<bool> {
    return Ok(
        (rt::o_lte(LOC_POS_8, long.begin.clone(), short.begin.clone())?
            && rt::o_lte(LOC_POS_9, short.end.clone(), long.end.clone())?),
    );
}

/// Accesseur de [covers] comme valeur de première classe.
pub fn covers__valeur() -> Result<Rc<dyn Fn(Period, Period) -> Result<bool>>> {
    Ok(Rc::new(covers))
}

pub fn is_contained(p: Period, d: Date) -> Result<bool> {
    return Ok((rt::o_lte(LOC_POS_10, p.begin.clone(), d.clone())?
        && rt::o_lte(LOC_POS_11, d.clone(), p.end.clone())?));
}

/// Accesseur de [is_contained] comme valeur de première classe.
pub fn is_contained__valeur() -> Result<Rc<dyn Fn(Period, Date) -> Result<bool>>> {
    Ok(Rc::new(is_contained))
}

pub fn is_before(p: Period, d: Date) -> Result<bool> {
    return Ok(rt::o_lt(LOC_POS_12, d.clone(), p.begin.clone())?);
}

/// Accesseur de [is_before] comme valeur de première classe.
pub fn is_before__valeur() -> Result<Rc<dyn Fn(Period, Date) -> Result<bool>>> {
    Ok(Rc::new(is_before))
}

pub fn is_after(p: Period, d: Date) -> Result<bool> {
    return Ok(rt::o_gt(LOC_POS_13, d.clone(), p.end.clone())?);
}

/// Accesseur de [is_after] comme valeur de première classe.
pub fn is_after__valeur() -> Result<Rc<dyn Fn(Period, Date) -> Result<bool>>> {
    Ok(Rc::new(is_after))
}

pub fn find_period(l: Array<Period>, d: Date) -> Result<Option<Period>> {
    let mut find_period__1: Rc<dyn Fn(Option<Period>, Period) -> Result<Option<Period>>>;
    let find_period__1: Rc<dyn Fn(Option<Period>, Period) -> Result<Option<Period>>> = {
        let d = d.clone();
        Rc::new(
            move |found: Option<Period>, p: Period| -> Result<Option<Period>> {
                match &found {
                    None => {
                        if is_contained(p.clone(), d.clone())? {
                            return Ok(Some(p.clone()));
                        } else {
                            return Ok(None);
                        }
                    }
                    Some(_) => {
                        return Ok(found.clone());
                    }
                }
            },
        )
    };
    return Ok(rt::o_fold(&*find_period__1, None, l.clone())?);
}

/// Accesseur de [find_period] comme valeur de première classe.
pub fn find_period__valeur() -> Result<Rc<dyn Fn(Array<Period>, Date) -> Result<Option<Period>>>> {
    Ok(Rc::new(find_period))
}

pub fn to_tuple(p: Period) -> Result<(Date, Date)> {
    return Ok((p.begin.clone(), p.end.clone()));
}

/// Accesseur de [to_tuple] comme valeur de première classe.
pub fn to_tuple__valeur() -> Result<Rc<dyn Fn(Period) -> Result<(Date, Date)>>> {
    Ok(Rc::new(to_tuple))
}

pub fn to_tuple_associated_list<TT: CatalaValue + 'static>(
    l: Array<(Period, TT)>,
) -> Result<Array<((Date, Date), TT)>> {
    let mut to_tuple_associated_list__1: Rc<dyn Fn((Period, TT)) -> Result<((Date, Date), TT)>>;
    let to_tuple_associated_list__1: Rc<dyn Fn((Period, TT)) -> Result<((Date, Date), TT)>> = {
        Rc::new(move |p: (Period, TT)| -> Result<((Date, Date), TT)> {
            return Ok((to_tuple(p.0.clone())?, p.1.clone()));
        })
    };
    return Ok(rt::o_map(&*to_tuple_associated_list__1, l.clone())?);
}

/// Accesseur de [to_tuple_associated_list] comme valeur de première classe.
pub fn to_tuple_associated_list__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<(Period, TT)>) -> Result<Array<((Date, Date), TT)>>>> {
    Ok(Rc::new(to_tuple_associated_list))
}

pub fn to_tuple_list(l: Array<Period>) -> Result<Array<(Date, Date)>> {
    let mut to_tuple_list__1: Rc<dyn Fn(Period) -> Result<(Date, Date)>>;
    let to_tuple_list__1: Rc<dyn Fn(Period) -> Result<(Date, Date)>> = {
        Rc::new(move |p: Period| -> Result<(Date, Date)> {
            return Ok(to_tuple(p.clone())?);
        })
    };
    return Ok(rt::o_map(&*to_tuple_list__1, l.clone())?);
}

/// Accesseur de [to_tuple_list] comme valeur de première classe.
pub fn to_tuple_list__valeur() -> Result<Rc<dyn Fn(Array<Period>) -> Result<Array<(Date, Date)>>>> {
    Ok(Rc::new(to_tuple_list))
}

pub fn of_tuple(begin: Date, end: Date) -> Result<Period> {
    return Ok(Period {
        begin: begin.clone(),
        end: end.clone(),
    });
}

/// Accesseur de [of_tuple] comme valeur de première classe.
pub fn of_tuple__valeur() -> Result<Rc<dyn Fn(Date, Date) -> Result<Period>>> {
    Ok(Rc::new(of_tuple))
}

pub fn of_tuple_associated_list<TT: CatalaValue + 'static>(
    l: Array<((Date, Date), TT)>,
) -> Result<Array<(Period, TT)>> {
    let mut of_tuple_associated_list__1: Rc<dyn Fn(((Date, Date), TT)) -> Result<(Period, TT)>>;
    let of_tuple_associated_list__1: Rc<dyn Fn(((Date, Date), TT)) -> Result<(Period, TT)>> = {
        Rc::new(move |tpl: ((Date, Date), TT)| -> Result<(Period, TT)> {
            let mut args: (Date, Date);
            args = tpl.0.clone();
            return Ok((of_tuple(args.0.clone(), args.1.clone())?, tpl.1.clone()));
        })
    };
    return Ok(rt::o_map(&*of_tuple_associated_list__1, l.clone())?);
}

/// Accesseur de [of_tuple_associated_list] comme valeur de première classe.
pub fn of_tuple_associated_list__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<((Date, Date), TT)>) -> Result<Array<(Period, TT)>>>> {
    Ok(Rc::new(of_tuple_associated_list))
}

pub fn sort_by_date<TT: CatalaValue + 'static>(
    l: Array<(Period, TT)>,
) -> Result<Array<(Period, TT)>> {
    let mut tuple_associated_list: Array<((Date, Date), TT)>;
    tuple_associated_list = to_tuple_associated_list(l.clone())?;
    let mut sorted_tuple_associated_list: Array<((Date, Date), TT)>;
    sorted_tuple_associated_list = period_internal::sort_(tuple_associated_list.clone())?;
    return Ok(of_tuple_associated_list(
        sorted_tuple_associated_list.clone(),
    )?);
}

/// Accesseur de [sort_by_date] comme valeur de première classe.
pub fn sort_by_date__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<(Period, TT)>) -> Result<Array<(Period, TT)>>>> {
    Ok(Rc::new(sort_by_date))
}

pub fn of_tuple_list(l: Array<(Date, Date)>) -> Result<Array<Period>> {
    let mut of_tuple_list__1: Rc<dyn Fn((Date, Date)) -> Result<Period>>;
    let of_tuple_list__1: Rc<dyn Fn((Date, Date)) -> Result<Period>> = {
        Rc::new(move |tpl: (Date, Date)| -> Result<Period> {
            return Ok(of_tuple(tpl.0.clone(), tpl.1.clone())?);
        })
    };
    return Ok(rt::o_map(&*of_tuple_list__1, l.clone())?);
}

/// Accesseur de [of_tuple_list] comme valeur de première classe.
pub fn of_tuple_list__valeur() -> Result<Rc<dyn Fn(Array<(Date, Date)>) -> Result<Array<Period>>>> {
    Ok(Rc::new(of_tuple_list))
}

pub fn split_by_month(p: Period) -> Result<Array<Period>> {
    return Ok(of_tuple_list(period_internal::split_by_month(to_tuple(
        p.clone(),
    )?)?)?);
}

/// Accesseur de [split_by_month] comme valeur de première classe.
pub fn split_by_month__valeur() -> Result<Rc<dyn Fn(Period) -> Result<Array<Period>>>> {
    Ok(Rc::new(split_by_month))
}

pub fn split_by_year(starting_month: date_en::Month, p: Period) -> Result<Array<Period>> {
    return Ok(of_tuple_list(period_internal::split_by_year(
        date_en::month_to_integer(starting_month.clone())?,
        to_tuple(p.clone())?,
    )?)?);
}

/// Accesseur de [split_by_year] comme valeur de première classe.
pub fn split_by_year__valeur() -> Result<Rc<dyn Fn(date_en::Month, Period) -> Result<Array<Period>>>>
{
    Ok(Rc::new(split_by_year))
}
