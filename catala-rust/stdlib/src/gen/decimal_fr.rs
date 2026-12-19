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
use catala_stdlib::decimal_internal;
use catala_stdlib::duration_fr;
use catala_stdlib::integer_fr;
use catala_stdlib::list_fr;
use catala_stdlib::money_fr;
use catala_stdlib::monthyear_fr as month_year_fr;
use catala_stdlib::period_fr;
use catala_stdlib::stdlib_fr;
use std::rc::Rc;

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/decimal_fr.catala_fr",
    17,
    8,
    17,
    15,
    &["Fonctions utilitaires", "Décimaux"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/decimal_fr.catala_fr",
    26,
    8,
    26,
    15,
    &["Fonctions utilitaires", "Décimaux"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "stdlib/decimal_fr.catala_fr",
    63,
    8,
    63,
    15,
    &["Fonctions utilitaires", "Décimaux"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "stdlib/decimal_fr.catala_fr",
    65,
    14,
    65,
    21,
    &["Fonctions utilitaires", "Décimaux"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "stdlib/decimal_fr.catala_fr",
    78,
    8,
    78,
    16,
    &["Fonctions utilitaires", "Décimaux"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "stdlib/decimal_fr.catala_fr",
    79,
    10,
    79,
    29,
    &["Fonctions utilitaires", "Décimaux"],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "stdlib/decimal_fr.catala_fr",
    94,
    8,
    94,
    15,
    &["Fonctions utilitaires", "Décimaux"],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "stdlib/decimal_fr.catala_fr",
    96,
    14,
    96,
    33,
    &["Fonctions utilitaires", "Décimaux"],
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

pub fn plafond(d: Decimal, valeur_max: Decimal) -> Result<Decimal> {
    return Ok(min(d.clone(), valeur_max.clone())?);
}

/// Accesseur de [plafond] comme valeur de première classe.
pub fn plafond__valeur() -> Result<Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(plafond))
}

pub fn plancher(d: Decimal, valeur_min: Decimal) -> Result<Decimal> {
    return Ok(max(d.clone(), valeur_min.clone())?);
}

/// Accesseur de [plancher] comme valeur de première classe.
pub fn plancher__valeur() -> Result<Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(plancher))
}

pub fn positif(d: Decimal) -> Result<Decimal> {
    return Ok(plancher(d.clone(), rt::decimal_of_str("0", "1")?)?);
}

/// Accesseur de [positif] comme valeur de première classe.
pub fn positif__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(positif))
}

pub fn troncature(d: Decimal) -> Result<Decimal> {
    let mut troncature__1: Decimal;
    if rt::o_eq(LOC_POS_2, d.clone(), rt::decimal_of_str("0", "1")?)? {
        troncature__1 = rt::decimal_of_str("0", "1")?;
    } else {
        if rt::o_gt(LOC_POS_3, d.clone(), rt::decimal_of_str("0", "1")?)? {
            troncature__1 =
                rt::o_round_rat(rt::o_sub_rat_rat(d.clone(), rt::decimal_of_str("1", "2")?)?)?;
        } else {
            troncature__1 =
                rt::o_round_rat(rt::o_add_rat_rat(d.clone(), rt::decimal_of_str("1", "2")?)?)?;
        }
    }
    return Ok(troncature__1.clone());
}

/// Accesseur de [troncature] comme valeur de première classe.
pub fn troncature__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(troncature))
}

pub fn arrondi_par_exces(d: Decimal) -> Result<Decimal> {
    let mut arrondi_par_exces__1: Decimal;
    if rt::o_gte(LOC_POS_4, d.clone(), rt::decimal_of_str("0", "1")?)? {
        if rt::o_eq(LOC_POS_5, troncature(d.clone())?, d.clone())? {
            arrondi_par_exces__1 = d.clone();
        } else {
            arrondi_par_exces__1 =
                troncature(rt::o_add_rat_rat(d.clone(), rt::decimal_of_str("1", "1")?)?)?;
        }
    } else {
        arrondi_par_exces__1 =
            rt::o_round_rat(rt::o_add_rat_rat(d.clone(), rt::decimal_of_str("1", "2")?)?)?;
    }
    return Ok(arrondi_par_exces__1.clone());
}

/// Accesseur de [arrondi_par_exces] comme valeur de première classe.
pub fn arrondi_par_exces__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(arrondi_par_exces))
}

pub fn arrondi_par_defaut(d: Decimal) -> Result<Decimal> {
    let mut arrondi_par_defaut__1: Decimal;
    if rt::o_gt(LOC_POS_6, d.clone(), rt::decimal_of_str("0", "1")?)? {
        arrondi_par_defaut__1 = troncature(d.clone())?;
    } else {
        if rt::o_eq(LOC_POS_7, troncature(d.clone())?, d.clone())? {
            arrondi_par_defaut__1 = d.clone();
        } else {
            arrondi_par_defaut__1 =
                troncature(rt::o_sub_rat_rat(d.clone(), rt::decimal_of_str("1", "1")?)?)?;
        }
    }
    return Ok(arrondi_par_defaut__1.clone());
}

/// Accesseur de [arrondi_par_defaut] comme valeur de première classe.
pub fn arrondi_par_defaut__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(arrondi_par_defaut))
}

pub fn arrondi_a_la_decimale(d: Decimal, nieme_decimale: Integer) -> Result<Decimal> {
    return Ok(decimal_internal::round_to_decimal(
        d.clone(),
        nieme_decimale.clone(),
    )?);
}

/// Accesseur de [arrondi_a_la_decimale] comme valeur de première classe.
pub fn arrondi_a_la_decimale__valeur() -> Result<Rc<dyn Fn(Decimal, Integer) -> Result<Decimal>>> {
    Ok(Rc::new(arrondi_a_la_decimale))
}

pub fn somme(l: Array<Decimal>) -> Result<Decimal> {
    let mut somme__1: Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>>;
    let somme__1: Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>> = {
        Rc::new(move |total: Decimal, x: Decimal| -> Result<Decimal> {
            return Ok(rt::o_add_rat_rat(total.clone(), x.clone())?);
        })
    };
    return Ok(rt::o_fold(
        &*somme__1,
        rt::decimal_of_str("0", "1")?,
        l.clone(),
    )?);
}

/// Accesseur de [somme] comme valeur de première classe.
pub fn somme__valeur() -> Result<Rc<dyn Fn(Array<Decimal>) -> Result<Decimal>>> {
    Ok(Rc::new(somme))
}
