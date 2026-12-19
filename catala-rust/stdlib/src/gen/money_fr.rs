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
use catala_stdlib::money_internal;
use catala_stdlib::monthyear_fr as month_year_fr;
use catala_stdlib::period_fr;
use catala_stdlib::stdlib_fr;
use std::rc::Rc;

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/money_fr.catala_fr",
    17,
    8,
    17,
    15,
    &["Fonctions utilitaires", "Argent"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/money_fr.catala_fr",
    26,
    8,
    26,
    15,
    &["Fonctions utilitaires", "Argent"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "stdlib/money_fr.catala_fr",
    63,
    8,
    63,
    14,
    &["Fonctions utilitaires", "Argent"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "stdlib/money_fr.catala_fr",
    64,
    14,
    64,
    20,
    &["Fonctions utilitaires", "Argent"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "stdlib/money_fr.catala_fr",
    77,
    8,
    77,
    15,
    &["Fonctions utilitaires", "Argent"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "stdlib/money_fr.catala_fr",
    90,
    8,
    90,
    14,
    &["Fonctions utilitaires", "Argent"],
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

pub fn plafond(a: Money, valeur_max: Money) -> Result<Money> {
    return Ok(min(a.clone(), valeur_max.clone())?);
}

/// Accesseur de [plafond] comme valeur de première classe.
pub fn plafond__valeur() -> Result<Rc<dyn Fn(Money, Money) -> Result<Money>>> {
    Ok(Rc::new(plafond))
}

pub fn plancher(a: Money, valeur_min: Money) -> Result<Money> {
    return Ok(max(a.clone(), valeur_min.clone())?);
}

/// Accesseur de [plancher] comme valeur de première classe.
pub fn plancher__valeur() -> Result<Rc<dyn Fn(Money, Money) -> Result<Money>>> {
    Ok(Rc::new(plancher))
}

pub fn positif(a: Money) -> Result<Money> {
    return Ok(plancher(a.clone(), rt::money_of_cents_i64(0i64))?);
}

/// Accesseur de [positif] comme valeur de première classe.
pub fn positif__valeur() -> Result<Rc<dyn Fn(Money) -> Result<Money>>> {
    Ok(Rc::new(positif))
}

pub fn troncature(a: Money) -> Result<Money> {
    let mut troncature__1: Money;
    if rt::o_eq(LOC_POS_2, a.clone(), rt::money_of_cents_i64(0i64))? {
        troncature__1 = rt::money_of_cents_i64(0i64);
    } else {
        if rt::o_gt(LOC_POS_3, a.clone(), rt::money_of_cents_i64(0i64))? {
            troncature__1 =
                rt::o_round_mon(rt::o_sub_mon_mon(a.clone(), rt::money_of_cents_i64(50i64))?)?;
        } else {
            troncature__1 =
                rt::o_round_mon(rt::o_add_mon_mon(a.clone(), rt::money_of_cents_i64(50i64))?)?;
        }
    }
    return Ok(troncature__1.clone());
}

/// Accesseur de [troncature] comme valeur de première classe.
pub fn troncature__valeur() -> Result<Rc<dyn Fn(Money) -> Result<Money>>> {
    Ok(Rc::new(troncature))
}

pub fn arrondi_par_exces(a: Money) -> Result<Money> {
    let mut arrondi_par_exces__1: Money;
    if rt::o_gte(LOC_POS_4, a.clone(), rt::money_of_cents_i64(0i64))? {
        arrondi_par_exces__1 =
            rt::o_round_mon(rt::o_add_mon_mon(a.clone(), rt::money_of_cents_i64(49i64))?)?;
    } else {
        arrondi_par_exces__1 =
            rt::o_round_mon(rt::o_add_mon_mon(a.clone(), rt::money_of_cents_i64(50i64))?)?;
    }
    return Ok(arrondi_par_exces__1.clone());
}

/// Accesseur de [arrondi_par_exces] comme valeur de première classe.
pub fn arrondi_par_exces__valeur() -> Result<Rc<dyn Fn(Money) -> Result<Money>>> {
    Ok(Rc::new(arrondi_par_exces))
}

pub fn arrondi_par_defaut(a: Money) -> Result<Money> {
    let mut arrondi_par_defaut__1: Money;
    if rt::o_gt(LOC_POS_5, a.clone(), rt::money_of_cents_i64(0i64))? {
        arrondi_par_defaut__1 =
            rt::o_round_mon(rt::o_sub_mon_mon(a.clone(), rt::money_of_cents_i64(50i64))?)?;
    } else {
        arrondi_par_defaut__1 =
            rt::o_round_mon(rt::o_sub_mon_mon(a.clone(), rt::money_of_cents_i64(49i64))?)?;
    }
    return Ok(arrondi_par_defaut__1.clone());
}

/// Accesseur de [arrondi_par_defaut] comme valeur de première classe.
pub fn arrondi_par_defaut__valeur() -> Result<Rc<dyn Fn(Money) -> Result<Money>>> {
    Ok(Rc::new(arrondi_par_defaut))
}

pub fn arrondi_a_la_decimale(a: Money, nieme_decimale: Integer) -> Result<Money> {
    return Ok(money_internal::round_to_decimal(
        a.clone(),
        nieme_decimale.clone(),
    )?);
}

/// Accesseur de [arrondi_a_la_decimale] comme valeur de première classe.
pub fn arrondi_a_la_decimale__valeur() -> Result<Rc<dyn Fn(Money, Integer) -> Result<Money>>> {
    Ok(Rc::new(arrondi_a_la_decimale))
}

pub fn somme(l: Array<Money>) -> Result<Money> {
    let mut somme__1: Rc<dyn Fn(Money, Money) -> Result<Money>>;
    let somme__1: Rc<dyn Fn(Money, Money) -> Result<Money>> = {
        Rc::new(move |total: Money, x: Money| -> Result<Money> {
            return Ok(rt::o_add_mon_mon(total.clone(), x.clone())?);
        })
    };
    return Ok(rt::o_fold(
        &*somme__1,
        rt::money_of_cents_i64(0i64),
        l.clone(),
    )?);
}

/// Accesseur de [somme] comme valeur de première classe.
pub fn somme__valeur() -> Result<Rc<dyn Fn(Array<Money>) -> Result<Money>>> {
    Ok(Rc::new(somme))
}

pub fn en_exces(a: Money, reference: Money) -> Result<Money> {
    return Ok(max(
        rt::money_of_cents_i64(0i64),
        rt::o_sub_mon_mon(a.clone(), reference.clone())?,
    )?);
}

/// Accesseur de [en_exces] comme valeur de première classe.
pub fn en_exces__valeur() -> Result<Rc<dyn Fn(Money, Money) -> Result<Money>>> {
    Ok(Rc::new(en_exces))
}

pub fn en_defaut(a: Money, reference: Money) -> Result<Money> {
    return Ok(max(
        rt::money_of_cents_i64(0i64),
        rt::o_sub_mon_mon(reference.clone(), a.clone())?,
    )?);
}

/// Accesseur de [en_defaut] comme valeur de première classe.
pub fn en_defaut__valeur() -> Result<Rc<dyn Fn(Money, Money) -> Result<Money>>> {
    Ok(Rc::new(en_defaut))
}
