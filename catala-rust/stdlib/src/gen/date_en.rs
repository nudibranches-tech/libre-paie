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
use catala_stdlib::date_internal;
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
pub enum Month {
    January(()),
    February(()),
    March(()),
    April(()),
    May(()),
    June(()),
    July(()),
    August(()),
    September(()),
    October(()),
    November(()),
    December(()),
}

impl CatalaValue for Month {
    fn embed(&self) -> Value {
        match self {
            Month::January(x) => Value::Enum {
                name: "Month",
                index: 0,
                constructor: "January",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::February(x) => Value::Enum {
                name: "Month",
                index: 1,
                constructor: "February",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::March(x) => Value::Enum {
                name: "Month",
                index: 2,
                constructor: "March",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::April(x) => Value::Enum {
                name: "Month",
                index: 3,
                constructor: "April",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::May(x) => Value::Enum {
                name: "Month",
                index: 4,
                constructor: "May",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::June(x) => Value::Enum {
                name: "Month",
                index: 5,
                constructor: "June",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::July(x) => Value::Enum {
                name: "Month",
                index: 6,
                constructor: "July",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::August(x) => Value::Enum {
                name: "Month",
                index: 7,
                constructor: "August",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::September(x) => Value::Enum {
                name: "Month",
                index: 8,
                constructor: "September",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::October(x) => Value::Enum {
                name: "Month",
                index: 9,
                constructor: "October",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::November(x) => Value::Enum {
                name: "Month",
                index: 10,
                constructor: "November",
                payload: {
                    let _ = x;
                    None
                },
            },
            Month::December(x) => Value::Enum {
                name: "Month",
                index: 11,
                constructor: "December",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

#[derive(Clone)]
pub enum DayOfWeek {
    Monday(()),
    Tuesday(()),
    Wednesday(()),
    Thursday(()),
    Friday(()),
    Saturday(()),
    Sunday(()),
}

impl CatalaValue for DayOfWeek {
    fn embed(&self) -> Value {
        match self {
            DayOfWeek::Monday(x) => Value::Enum {
                name: "Day_of_week",
                index: 0,
                constructor: "Monday",
                payload: {
                    let _ = x;
                    None
                },
            },
            DayOfWeek::Tuesday(x) => Value::Enum {
                name: "Day_of_week",
                index: 1,
                constructor: "Tuesday",
                payload: {
                    let _ = x;
                    None
                },
            },
            DayOfWeek::Wednesday(x) => Value::Enum {
                name: "Day_of_week",
                index: 2,
                constructor: "Wednesday",
                payload: {
                    let _ = x;
                    None
                },
            },
            DayOfWeek::Thursday(x) => Value::Enum {
                name: "Day_of_week",
                index: 3,
                constructor: "Thursday",
                payload: {
                    let _ = x;
                    None
                },
            },
            DayOfWeek::Friday(x) => Value::Enum {
                name: "Day_of_week",
                index: 4,
                constructor: "Friday",
                payload: {
                    let _ = x;
                    None
                },
            },
            DayOfWeek::Saturday(x) => Value::Enum {
                name: "Day_of_week",
                index: 5,
                constructor: "Saturday",
                payload: {
                    let _ = x;
                    None
                },
            },
            DayOfWeek::Sunday(x) => Value::Enum {
                name: "Day_of_week",
                index: 6,
                constructor: "Sunday",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    18,
    8,
    18,
    16,
    &["Helper functions", "Dates"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    27,
    8,
    27,
    16,
    &["Helper functions", "Dates"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    64,
    28,
    64,
    31,
    &["Helper functions", "Dates"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    76,
    26,
    76,
    29,
    &["Helper functions", "Dates"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    134,
    5,
    134,
    22,
    &["Getting to the past or future", "Dates"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    151,
    5,
    151,
    22,
    &["Getting to the past or future", "Dates"],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    160,
    5,
    160,
    22,
    &["Getting to the past or future", "Dates"],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    208,
    8,
    208,
    13,
    &["Named months", "Dates"],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    209,
    13,
    209,
    18,
    &["Named months", "Dates"],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    210,
    13,
    210,
    18,
    &["Named months", "Dates"],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    211,
    13,
    211,
    18,
    &["Named months", "Dates"],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    212,
    13,
    212,
    18,
    &["Named months", "Dates"],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    213,
    13,
    213,
    18,
    &["Named months", "Dates"],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    214,
    13,
    214,
    18,
    &["Named months", "Dates"],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    215,
    13,
    215,
    18,
    &["Named months", "Dates"],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    216,
    13,
    216,
    18,
    &["Named months", "Dates"],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    217,
    13,
    217,
    19,
    &["Named months", "Dates"],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    218,
    13,
    218,
    19,
    &["Named months", "Dates"],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    219,
    13,
    219,
    19,
    &["Named months", "Dates"],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    220,
    60,
    220,
    70,
    &["Named months", "Dates"],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    240,
    5,
    240,
    53,
    &["Date comparisons", "Dates"],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    255,
    5,
    255,
    51,
    &["Date comparisons", "Dates"],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    326,
    8,
    326,
    24,
    &[
        "Find the Day of the week for a given date (Tomohiko Sakamoto Algorithm)",
        "Dates",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    333,
    16,
    333,
    26,
    &[
        "Find the Day of the week for a given date (Tomohiko Sakamoto Algorithm)",
        "Dates",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    337,
    19,
    337,
    36,
    &[
        "Find the Day of the week for a given date (Tomohiko Sakamoto Algorithm)",
        "Dates",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    338,
    19,
    338,
    38,
    &[
        "Find the Day of the week for a given date (Tomohiko Sakamoto Algorithm)",
        "Dates",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    339,
    19,
    339,
    38,
    &[
        "Find the Day of the week for a given date (Tomohiko Sakamoto Algorithm)",
        "Dates",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    342,
    22,
    350,
    6,
    &[
        "Find the Day of the week for a given date (Tomohiko Sakamoto Algorithm)",
        "Dates",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    344,
    21,
    344,
    38,
    &[
        "Find the Day of the week for a given date (Tomohiko Sakamoto Algorithm)",
        "Dates",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    345,
    21,
    345,
    40,
    &[
        "Find the Day of the week for a given date (Tomohiko Sakamoto Algorithm)",
        "Dates",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    346,
    21,
    346,
    40,
    &[
        "Find the Day of the week for a given date (Tomohiko Sakamoto Algorithm)",
        "Dates",
    ],
);

const LOC_POS_31: SourcePosition = SourcePosition::new(
    "stdlib/date_en.catala_en",
    354,
    14,
    354,
    24,
    &[
        "Find the Day of the week for a given date (Tomohiko Sakamoto Algorithm)",
        "Dates",
    ],
);

pub fn min(d1: Date, d2: Date) -> Result<Date> {
    let mut min__1: Date;
    if rt::o_lte(LOC_POS_0, d1.clone(), d2.clone())? {
        min__1 = d1.clone();
    } else {
        min__1 = d2.clone();
    }
    return Ok(min__1.clone());
}

/// Accesseur de [min] comme valeur de première classe.
pub fn min__valeur() -> Result<Rc<dyn Fn(Date, Date) -> Result<Date>>> {
    Ok(Rc::new(min))
}

pub fn max(d1: Date, d2: Date) -> Result<Date> {
    let mut max__1: Date;
    if rt::o_gte(LOC_POS_1, d1.clone(), d2.clone())? {
        max__1 = d1.clone();
    } else {
        max__1 = d2.clone();
    }
    return Ok(max__1.clone());
}

/// Accesseur de [max] comme valeur de première classe.
pub fn max__valeur() -> Result<Rc<dyn Fn(Date, Date) -> Result<Date>>> {
    Ok(Rc::new(max))
}

pub fn add_round_down(t: Date, dt: Duration) -> Result<Date> {
    return Ok(date_internal::add_rounded_down(t.clone(), dt.clone())?);
}

/// Accesseur de [add_round_down] comme valeur de première classe.
pub fn add_round_down__valeur() -> Result<Rc<dyn Fn(Date, Duration) -> Result<Date>>> {
    Ok(Rc::new(add_round_down))
}

pub fn add_round_up(t: Date, dt: Duration) -> Result<Date> {
    return Ok(date_internal::add_rounded_up(t.clone(), dt.clone())?);
}

/// Accesseur de [add_round_up] comme valeur de première classe.
pub fn add_round_up__valeur() -> Result<Rc<dyn Fn(Date, Duration) -> Result<Date>>> {
    Ok(Rc::new(add_round_up))
}

pub fn sub_round_down(t: Date, dt: Duration) -> Result<Date> {
    return Ok(date_internal::add_rounded_down(
        t.clone(),
        rt::o_minus_dur(LOC_POS_2, dt.clone())?,
    )?);
}

/// Accesseur de [sub_round_down] comme valeur de première classe.
pub fn sub_round_down__valeur() -> Result<Rc<dyn Fn(Date, Duration) -> Result<Date>>> {
    Ok(Rc::new(sub_round_down))
}

pub fn sub_round_up(t: Date, dt: Duration) -> Result<Date> {
    return Ok(date_internal::add_rounded_up(
        t.clone(),
        rt::o_minus_dur(LOC_POS_3, dt.clone())?,
    )?);
}

/// Accesseur de [sub_round_up] comme valeur de première classe.
pub fn sub_round_up__valeur() -> Result<Rc<dyn Fn(Date, Duration) -> Result<Date>>> {
    Ok(Rc::new(sub_round_up))
}

pub fn of_year_month_day(
    pos: SourcePosition,
    dyear: Integer,
    dmonth: Integer,
    dday: Integer,
) -> Result<Date> {
    return Ok(date_internal::of_ymd(
        pos.clone(),
        dyear.clone(),
        dmonth.clone(),
        dday.clone(),
    )?);
}

/// Accesseur de [of_year_month_day] comme valeur de première classe.
pub fn of_year_month_day__valeur(
) -> Result<Rc<dyn Fn(SourcePosition, Integer, Integer, Integer) -> Result<Date>>> {
    Ok(Rc::new(of_year_month_day))
}

pub fn to_year_month_day(d: Date) -> Result<(Integer, Integer, Integer)> {
    return Ok(date_internal::to_ymd(d.clone())?);
}

/// Accesseur de [to_year_month_day] comme valeur de première classe.
pub fn to_year_month_day__valeur() -> Result<Rc<dyn Fn(Date) -> Result<(Integer, Integer, Integer)>>>
{
    Ok(Rc::new(to_year_month_day))
}

pub fn get_year(d: Date) -> Result<Integer> {
    return Ok((to_year_month_day(d.clone())?).0);
}

/// Accesseur de [get_year] comme valeur de première classe.
pub fn get_year__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Integer>>> {
    Ok(Rc::new(get_year))
}

pub fn get_month(d: Date) -> Result<Integer> {
    return Ok((to_year_month_day(d.clone())?).1);
}

/// Accesseur de [get_month] comme valeur de première classe.
pub fn get_month__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Integer>>> {
    Ok(Rc::new(get_month))
}

pub fn get_day(d: Date) -> Result<Integer> {
    return Ok((to_year_month_day(d.clone())?).2);
}

/// Accesseur de [get_day] comme valeur de première classe.
pub fn get_day__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Integer>>> {
    Ok(Rc::new(get_day))
}

pub fn first_day_of_month(d: Date) -> Result<Date> {
    let mut ymd: (Integer, Integer, Integer);
    ymd = to_year_month_day(d.clone())?;
    return Ok(of_year_month_day(
        LOC_POS_4,
        ymd.0.clone(),
        ymd.1.clone(),
        rt::integer_of_i64(1i64),
    )?);
}

/// Accesseur de [first_day_of_month] comme valeur de première classe.
pub fn first_day_of_month__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Date>>> {
    Ok(Rc::new(first_day_of_month))
}

pub fn last_day_of_month(d: Date) -> Result<Date> {
    return Ok(date_internal::last_day_of_month(d.clone())?);
}

/// Accesseur de [last_day_of_month] comme valeur de première classe.
pub fn last_day_of_month__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Date>>> {
    Ok(Rc::new(last_day_of_month))
}

pub fn first_day_of_year(d: Date) -> Result<Date> {
    let mut ymd: (Integer, Integer, Integer);
    ymd = to_year_month_day(d.clone())?;
    return Ok(of_year_month_day(
        LOC_POS_5,
        ymd.0.clone(),
        rt::integer_of_i64(1i64),
        rt::integer_of_i64(1i64),
    )?);
}

/// Accesseur de [first_day_of_year] comme valeur de première classe.
pub fn first_day_of_year__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Date>>> {
    Ok(Rc::new(first_day_of_year))
}

pub fn last_day_of_year(d: Date) -> Result<Date> {
    let mut ymd: (Integer, Integer, Integer);
    ymd = to_year_month_day(d.clone())?;
    return Ok(of_year_month_day(
        LOC_POS_6,
        ymd.0.clone(),
        rt::integer_of_i64(12i64),
        rt::integer_of_i64(31i64),
    )?);
}

/// Accesseur de [last_day_of_year] comme valeur de première classe.
pub fn last_day_of_year__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Date>>> {
    Ok(Rc::new(last_day_of_year))
}

pub fn month_to_integer(m: Month) -> Result<Integer> {
    let mut month_to_integer__1: Integer;
    match &m {
        Month::January(_) => {
            month_to_integer__1 = rt::integer_of_i64(1i64);
        }
        Month::February(_) => {
            month_to_integer__1 = rt::integer_of_i64(2i64);
        }
        Month::March(_) => {
            month_to_integer__1 = rt::integer_of_i64(3i64);
        }
        Month::April(_) => {
            month_to_integer__1 = rt::integer_of_i64(4i64);
        }
        Month::May(_) => {
            month_to_integer__1 = rt::integer_of_i64(5i64);
        }
        Month::June(_) => {
            month_to_integer__1 = rt::integer_of_i64(6i64);
        }
        Month::July(_) => {
            month_to_integer__1 = rt::integer_of_i64(7i64);
        }
        Month::August(_) => {
            month_to_integer__1 = rt::integer_of_i64(8i64);
        }
        Month::September(_) => {
            month_to_integer__1 = rt::integer_of_i64(9i64);
        }
        Month::October(_) => {
            month_to_integer__1 = rt::integer_of_i64(10i64);
        }
        Month::November(_) => {
            month_to_integer__1 = rt::integer_of_i64(11i64);
        }
        Month::December(_) => {
            month_to_integer__1 = rt::integer_of_i64(12i64);
        }
    }
    return Ok(month_to_integer__1.clone());
}

/// Accesseur de [month_to_integer] comme valeur de première classe.
pub fn month_to_integer__valeur() -> Result<Rc<dyn Fn(Month) -> Result<Integer>>> {
    Ok(Rc::new(month_to_integer))
}

pub fn integer_to_month(pos: SourcePosition, i: Integer) -> Result<Month> {
    let mut integer_to_month__1: Month;
    if rt::o_eq(LOC_POS_7, i.clone(), rt::integer_of_i64(1i64))? {
        integer_to_month__1 = Month::January(());
    } else {
        if rt::o_eq(LOC_POS_8, i.clone(), rt::integer_of_i64(2i64))? {
            integer_to_month__1 = Month::February(());
        } else {
            if rt::o_eq(LOC_POS_9, i.clone(), rt::integer_of_i64(3i64))? {
                integer_to_month__1 = Month::March(());
            } else {
                if rt::o_eq(LOC_POS_10, i.clone(), rt::integer_of_i64(4i64))? {
                    integer_to_month__1 = Month::April(());
                } else {
                    if rt::o_eq(LOC_POS_11, i.clone(), rt::integer_of_i64(5i64))? {
                        integer_to_month__1 = Month::May(());
                    } else {
                        if rt::o_eq(LOC_POS_12, i.clone(), rt::integer_of_i64(6i64))? {
                            integer_to_month__1 = Month::June(());
                        } else {
                            if rt::o_eq(LOC_POS_13, i.clone(), rt::integer_of_i64(7i64))? {
                                integer_to_month__1 = Month::July(());
                            } else {
                                if rt::o_eq(LOC_POS_14, i.clone(), rt::integer_of_i64(8i64))? {
                                    integer_to_month__1 = Month::August(());
                                } else {
                                    if rt::o_eq(LOC_POS_15, i.clone(), rt::integer_of_i64(9i64))? {
                                        integer_to_month__1 = Month::September(());
                                    } else {
                                        if rt::o_eq(
                                            LOC_POS_16,
                                            i.clone(),
                                            rt::integer_of_i64(10i64),
                                        )? {
                                            integer_to_month__1 = Month::October(());
                                        } else {
                                            if rt::o_eq(
                                                LOC_POS_17,
                                                i.clone(),
                                                rt::integer_of_i64(11i64),
                                            )? {
                                                integer_to_month__1 = Month::November(());
                                            } else {
                                                if rt::o_eq(
                                                    LOC_POS_18,
                                                    i.clone(),
                                                    rt::integer_of_i64(12i64),
                                                )? {
                                                    integer_to_month__1 = Month::December(());
                                                } else {
                                                    let mut error: Date;
                                                    error = date_internal::of_ymd(
                                                        pos.clone(),
                                                        rt::integer_of_i64(-1i64),
                                                        rt::integer_of_i64(-1i64),
                                                        rt::integer_of_i64(-1i64),
                                                    )?;
                                                    return Err(rt::Error::new(
                                                        rt::ErrorKind::Impossible,
                                                        vec![LOC_POS_19],
                                                        None,
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return Ok(integer_to_month__1.clone());
}

/// Accesseur de [integer_to_month] comme valeur de première classe.
pub fn integer_to_month__valeur() -> Result<Rc<dyn Fn(SourcePosition, Integer) -> Result<Month>>> {
    Ok(Rc::new(integer_to_month))
}

pub fn is_old_enough_rounding_down(birth_date: Date, age: Duration, at_date: Date) -> Result<bool> {
    return Ok(rt::o_gte(
        LOC_POS_20,
        at_date.clone(),
        date_internal::add_rounded_down(birth_date.clone(), age.clone())?,
    )?);
}

/// Accesseur de [is_old_enough_rounding_down] comme valeur de première classe.
pub fn is_old_enough_rounding_down__valeur(
) -> Result<Rc<dyn Fn(Date, Duration, Date) -> Result<bool>>> {
    Ok(Rc::new(is_old_enough_rounding_down))
}

pub fn is_old_enough_rounding_up(birth_date: Date, age: Duration, at_date: Date) -> Result<bool> {
    return Ok(rt::o_gte(
        LOC_POS_21,
        at_date.clone(),
        date_internal::add_rounded_up(birth_date.clone(), age.clone())?,
    )?);
}

/// Accesseur de [is_old_enough_rounding_up] comme valeur de première classe.
pub fn is_old_enough_rounding_up__valeur(
) -> Result<Rc<dyn Fn(Date, Duration, Date) -> Result<bool>>> {
    Ok(Rc::new(is_old_enough_rounding_up))
}

pub fn is_young_enough_rounding_down(
    birth_date: Date,
    age: Duration,
    at_date: Date,
) -> Result<bool> {
    return Ok((!is_old_enough_rounding_down(birth_date.clone(), age.clone(), at_date.clone())?));
}

/// Accesseur de [is_young_enough_rounding_down] comme valeur de première classe.
pub fn is_young_enough_rounding_down__valeur(
) -> Result<Rc<dyn Fn(Date, Duration, Date) -> Result<bool>>> {
    Ok(Rc::new(is_young_enough_rounding_down))
}

pub fn is_young_enough_rounding_up(birth_date: Date, age: Duration, at_date: Date) -> Result<bool> {
    return Ok((!is_old_enough_rounding_up(birth_date.clone(), age.clone(), at_date.clone())?));
}

/// Accesseur de [is_young_enough_rounding_up] comme valeur de première classe.
pub fn is_young_enough_rounding_up__valeur(
) -> Result<Rc<dyn Fn(Date, Duration, Date) -> Result<bool>>> {
    Ok(Rc::new(is_young_enough_rounding_up))
}

pub fn day_of_week(given_date: Date) -> Result<DayOfWeek> {
    let mut weekdays: Array<DayOfWeek>;
    weekdays = rt::array::<DayOfWeek>(vec![
        DayOfWeek::Sunday(()),
        DayOfWeek::Monday(()),
        DayOfWeek::Tuesday(()),
        DayOfWeek::Wednesday(()),
        DayOfWeek::Thursday(()),
        DayOfWeek::Friday(()),
        DayOfWeek::Saturday(()),
    ]);
    let mut sakamoto_list: Array<Integer>;
    sakamoto_list = rt::array::<Integer>(vec![
        rt::integer_of_i64(0i64),
        rt::integer_of_i64(3i64),
        rt::integer_of_i64(2i64),
        rt::integer_of_i64(5i64),
        rt::integer_of_i64(0i64),
        rt::integer_of_i64(3i64),
        rt::integer_of_i64(5i64),
        rt::integer_of_i64(1i64),
        rt::integer_of_i64(4i64),
        rt::integer_of_i64(6i64),
        rt::integer_of_i64(2i64),
        rt::integer_of_i64(4i64),
    ]);
    let mut month_number: Integer;
    month_number = get_month(given_date.clone())?;
    let mut year_number: Integer;
    if rt::o_lt(LOC_POS_22, month_number.clone(), rt::integer_of_i64(3i64))? {
        year_number = rt::o_sub_int_int(get_year(given_date.clone())?, rt::integer_of_i64(1i64))?;
    } else {
        year_number = get_year(given_date.clone())?;
    }
    let mut n_number: Integer;
    let mut n_number__1: Option<Integer> =
        list_en::nth_element(sakamoto_list.clone(), month_number.clone())?;
    match &n_number__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::Impossible,
                vec![LOC_POS_23],
                None,
            ));
        }
        Some(n) => {
            let n = n.clone();
            n_number = n.clone();
        }
    }
    let mut day_number: Integer;
    day_number = rt::o_sub_int_int(
        rt::o_add_int_int(
            rt::o_add_int_int(
                rt::o_add_int_int(
                    rt::o_sub_int_int(
                        rt::o_add_int_int(
                            year_number.clone(),
                            rt::o_toint_rat(rt::o_div_int_int(
                                LOC_POS_24,
                                year_number.clone(),
                                rt::integer_of_i64(4i64),
                            )?)?,
                        )?,
                        rt::o_toint_rat(rt::o_div_int_int(
                            LOC_POS_25,
                            year_number.clone(),
                            rt::integer_of_i64(100i64),
                        )?)?,
                    )?,
                    rt::o_toint_rat(rt::o_div_int_int(
                        LOC_POS_26,
                        year_number.clone(),
                        rt::integer_of_i64(400i64),
                    )?)?,
                )?,
                n_number.clone(),
            )?,
            get_day(given_date.clone())?,
        )?,
        rt::o_mult_int_int(
            rt::integer_of_i64(7i64),
            rt::o_toint_rat(rt::o_div_int_int(
                LOC_POS_27,
                rt::o_add_int_int(
                    rt::o_add_int_int(
                        rt::o_add_int_int(
                            rt::o_sub_int_int(
                                rt::o_add_int_int(
                                    year_number.clone(),
                                    rt::o_toint_rat(rt::o_div_int_int(
                                        LOC_POS_28,
                                        year_number.clone(),
                                        rt::integer_of_i64(4i64),
                                    )?)?,
                                )?,
                                rt::o_toint_rat(rt::o_div_int_int(
                                    LOC_POS_29,
                                    year_number.clone(),
                                    rt::integer_of_i64(100i64),
                                )?)?,
                            )?,
                            rt::o_toint_rat(rt::o_div_int_int(
                                LOC_POS_30,
                                year_number.clone(),
                                rt::integer_of_i64(400i64),
                            )?)?,
                        )?,
                        n_number.clone(),
                    )?,
                    get_day(given_date.clone())?,
                )?,
                rt::integer_of_i64(7i64),
            )?)?,
        )?,
    )?;
    let mut day_of_week__1: DayOfWeek;
    let mut day_of_week__2: Option<DayOfWeek> = list_en::nth_element(
        weekdays.clone(),
        rt::o_add_int_int(day_number.clone(), rt::integer_of_i64(1i64))?,
    )?;
    match &day_of_week__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::Impossible,
                vec![LOC_POS_31],
                None,
            ));
        }
        Some(d) => {
            let d = d.clone();
            day_of_week__1 = d.clone();
        }
    }
    return Ok(day_of_week__1.clone());
}

/// Accesseur de [day_of_week] comme valeur de première classe.
pub fn day_of_week__valeur() -> Result<Rc<dyn Fn(Date) -> Result<DayOfWeek>>> {
    Ok(Rc::new(day_of_week))
}
