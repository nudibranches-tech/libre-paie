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
use catala_stdlib::date_internal;
use catala_stdlib::decimal_fr;
use catala_stdlib::duration_fr;
use catala_stdlib::integer_fr;
use catala_stdlib::list_fr;
use catala_stdlib::money_fr;
use catala_stdlib::monthyear_fr as month_year_fr;
use catala_stdlib::period_fr;
use catala_stdlib::stdlib_fr;
use std::rc::Rc;

#[derive(Clone)]
pub enum Mois {
    Janvier(()),
    Fevrier(()),
    Mars(()),
    Avril(()),
    Mai(()),
    Juin(()),
    Juillet(()),
    Aout(()),
    Septembre(()),
    Octobre(()),
    Novembre(()),
    Decembre(()),
}

impl CatalaValue for Mois {
    fn embed(&self) -> Value {
        match self {
            Mois::Janvier(x) => Value::Enum {
                name: "Mois",
                index: 0,
                constructor: "Janvier",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Fevrier(x) => Value::Enum {
                name: "Mois",
                index: 1,
                constructor: "Février",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Mars(x) => Value::Enum {
                name: "Mois",
                index: 2,
                constructor: "Mars",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Avril(x) => Value::Enum {
                name: "Mois",
                index: 3,
                constructor: "Avril",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Mai(x) => Value::Enum {
                name: "Mois",
                index: 4,
                constructor: "Mai",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Juin(x) => Value::Enum {
                name: "Mois",
                index: 5,
                constructor: "Juin",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Juillet(x) => Value::Enum {
                name: "Mois",
                index: 6,
                constructor: "Juillet",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Aout(x) => Value::Enum {
                name: "Mois",
                index: 7,
                constructor: "Août",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Septembre(x) => Value::Enum {
                name: "Mois",
                index: 8,
                constructor: "Septembre",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Octobre(x) => Value::Enum {
                name: "Mois",
                index: 9,
                constructor: "Octobre",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Novembre(x) => Value::Enum {
                name: "Mois",
                index: 10,
                constructor: "Novembre",
                payload: {
                    let _ = x;
                    None
                },
            },
            Mois::Decembre(x) => Value::Enum {
                name: "Mois",
                index: 11,
                constructor: "Décembre",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

#[derive(Clone)]
pub enum JourDeLaSemaine {
    Lundi(()),
    Mardi(()),
    Mercredi(()),
    Jeudi(()),
    Vendredi(()),
    Samedi(()),
    Dimanche(()),
}

impl CatalaValue for JourDeLaSemaine {
    fn embed(&self) -> Value {
        match self {
            JourDeLaSemaine::Lundi(x) => Value::Enum {
                name: "Jour_de_la_semaine",
                index: 0,
                constructor: "Lundi",
                payload: {
                    let _ = x;
                    None
                },
            },
            JourDeLaSemaine::Mardi(x) => Value::Enum {
                name: "Jour_de_la_semaine",
                index: 1,
                constructor: "Mardi",
                payload: {
                    let _ = x;
                    None
                },
            },
            JourDeLaSemaine::Mercredi(x) => Value::Enum {
                name: "Jour_de_la_semaine",
                index: 2,
                constructor: "Mercredi",
                payload: {
                    let _ = x;
                    None
                },
            },
            JourDeLaSemaine::Jeudi(x) => Value::Enum {
                name: "Jour_de_la_semaine",
                index: 3,
                constructor: "Jeudi",
                payload: {
                    let _ = x;
                    None
                },
            },
            JourDeLaSemaine::Vendredi(x) => Value::Enum {
                name: "Jour_de_la_semaine",
                index: 4,
                constructor: "Vendredi",
                payload: {
                    let _ = x;
                    None
                },
            },
            JourDeLaSemaine::Samedi(x) => Value::Enum {
                name: "Jour_de_la_semaine",
                index: 5,
                constructor: "Samedi",
                payload: {
                    let _ = x;
                    None
                },
            },
            JourDeLaSemaine::Dimanche(x) => Value::Enum {
                name: "Jour_de_la_semaine",
                index: 6,
                constructor: "Dimanche",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    18,
    8,
    18,
    16,
    &["Fonctions utilitaires", "Dates"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    27,
    8,
    27,
    16,
    &["Fonctions utilitaires", "Dates"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    69,
    28,
    69,
    31,
    &["Fonctions utilitaires", "Dates"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    83,
    26,
    83,
    29,
    &["Fonctions utilitaires", "Dates"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    142,
    5,
    142,
    27,
    &["Aller vers le passé ou le futur", "Dates"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    159,
    5,
    159,
    27,
    &["Aller vers le passé ou le futur", "Dates"],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    168,
    5,
    168,
    27,
    &["Aller vers le passé ou le futur", "Dates"],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    216,
    8,
    216,
    13,
    &["Mois nommés", "Dates"],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    217,
    14,
    217,
    19,
    &["Mois nommés", "Dates"],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    218,
    14,
    218,
    19,
    &["Mois nommés", "Dates"],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    219,
    14,
    219,
    19,
    &["Mois nommés", "Dates"],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    220,
    14,
    220,
    19,
    &["Mois nommés", "Dates"],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    221,
    14,
    221,
    19,
    &["Mois nommés", "Dates"],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    222,
    14,
    222,
    19,
    &["Mois nommés", "Dates"],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    223,
    14,
    223,
    19,
    &["Mois nommés", "Dates"],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    224,
    14,
    224,
    19,
    &["Mois nommés", "Dates"],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    225,
    14,
    225,
    20,
    &["Mois nommés", "Dates"],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    226,
    14,
    226,
    20,
    &["Mois nommés", "Dates"],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    227,
    14,
    227,
    20,
    &["Mois nommés", "Dates"],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    228,
    65,
    228,
    75,
    &["Mois nommés", "Dates"],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    248,
    5,
    248,
    59,
    &["Comparaisons de dates", "Dates"],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    264,
    5,
    264,
    57,
    &["Comparaisons de dates", "Dates"],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    328,
    8,
    328,
    24,
    &[
        "Détermination du jour de la semaine d'une date donnée (algorithme de Sakamoto)",
        "Dates",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    335,
    16,
    335,
    26,
    &[
        "Détermination du jour de la semaine d'une date donnée (algorithme de Sakamoto)",
        "Dates",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    339,
    18,
    339,
    35,
    &[
        "Détermination du jour de la semaine d'une date donnée (algorithme de Sakamoto)",
        "Dates",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    340,
    18,
    340,
    37,
    &[
        "Détermination du jour de la semaine d'une date donnée (algorithme de Sakamoto)",
        "Dates",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    341,
    18,
    341,
    37,
    &[
        "Détermination du jour de la semaine d'une date donnée (algorithme de Sakamoto)",
        "Dates",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    344,
    21,
    352,
    6,
    &[
        "Détermination du jour de la semaine d'une date donnée (algorithme de Sakamoto)",
        "Dates",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    346,
    20,
    346,
    37,
    &[
        "Détermination du jour de la semaine d'une date donnée (algorithme de Sakamoto)",
        "Dates",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    347,
    20,
    347,
    39,
    &[
        "Détermination du jour de la semaine d'une date donnée (algorithme de Sakamoto)",
        "Dates",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    348,
    20,
    348,
    39,
    &[
        "Détermination du jour de la semaine d'une date donnée (algorithme de Sakamoto)",
        "Dates",
    ],
);

const LOC_POS_31: SourcePosition = SourcePosition::new(
    "stdlib/date_fr.catala_fr",
    356,
    14,
    356,
    24,
    &[
        "Détermination du jour de la semaine d'une date donnée (algorithme de Sakamoto)",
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

pub fn ajout_arrondi_inferieur(t: Date, dt: Duration) -> Result<Date> {
    return Ok(date_internal::add_rounded_down(t.clone(), dt.clone())?);
}

/// Accesseur de [ajout_arrondi_inferieur] comme valeur de première classe.
pub fn ajout_arrondi_inferieur__valeur() -> Result<Rc<dyn Fn(Date, Duration) -> Result<Date>>> {
    Ok(Rc::new(ajout_arrondi_inferieur))
}

pub fn ajout_arrondi_superieur(t: Date, dt: Duration) -> Result<Date> {
    return Ok(date_internal::add_rounded_up(t.clone(), dt.clone())?);
}

/// Accesseur de [ajout_arrondi_superieur] comme valeur de première classe.
pub fn ajout_arrondi_superieur__valeur() -> Result<Rc<dyn Fn(Date, Duration) -> Result<Date>>> {
    Ok(Rc::new(ajout_arrondi_superieur))
}

pub fn soustraction_arrondi_inferieur(t: Date, dt: Duration) -> Result<Date> {
    return Ok(date_internal::add_rounded_down(
        t.clone(),
        rt::o_minus_dur(LOC_POS_2, dt.clone())?,
    )?);
}

/// Accesseur de [soustraction_arrondi_inferieur] comme valeur de première classe.
pub fn soustraction_arrondi_inferieur__valeur() -> Result<Rc<dyn Fn(Date, Duration) -> Result<Date>>>
{
    Ok(Rc::new(soustraction_arrondi_inferieur))
}

pub fn soustraction_arrondi_superieur(t: Date, dt: Duration) -> Result<Date> {
    return Ok(date_internal::add_rounded_up(
        t.clone(),
        rt::o_minus_dur(LOC_POS_3, dt.clone())?,
    )?);
}

/// Accesseur de [soustraction_arrondi_superieur] comme valeur de première classe.
pub fn soustraction_arrondi_superieur__valeur() -> Result<Rc<dyn Fn(Date, Duration) -> Result<Date>>>
{
    Ok(Rc::new(soustraction_arrondi_superieur))
}

pub fn depuis_annee_mois_jour(
    pos: SourcePosition,
    dannee: Integer,
    dmois: Integer,
    djour: Integer,
) -> Result<Date> {
    return Ok(date_internal::of_ymd(
        pos.clone(),
        dannee.clone(),
        dmois.clone(),
        djour.clone(),
    )?);
}

/// Accesseur de [depuis_annee_mois_jour] comme valeur de première classe.
pub fn depuis_annee_mois_jour__valeur(
) -> Result<Rc<dyn Fn(SourcePosition, Integer, Integer, Integer) -> Result<Date>>> {
    Ok(Rc::new(depuis_annee_mois_jour))
}

pub fn vers_annee_mois_jour(d: Date) -> Result<(Integer, Integer, Integer)> {
    return Ok(date_internal::to_ymd(d.clone())?);
}

/// Accesseur de [vers_annee_mois_jour] comme valeur de première classe.
pub fn vers_annee_mois_jour__valeur(
) -> Result<Rc<dyn Fn(Date) -> Result<(Integer, Integer, Integer)>>> {
    Ok(Rc::new(vers_annee_mois_jour))
}

pub fn acces_annee(d: Date) -> Result<Integer> {
    return Ok((vers_annee_mois_jour(d.clone())?).0);
}

/// Accesseur de [acces_annee] comme valeur de première classe.
pub fn acces_annee__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Integer>>> {
    Ok(Rc::new(acces_annee))
}

pub fn acces_mois(d: Date) -> Result<Integer> {
    return Ok((vers_annee_mois_jour(d.clone())?).1);
}

/// Accesseur de [acces_mois] comme valeur de première classe.
pub fn acces_mois__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Integer>>> {
    Ok(Rc::new(acces_mois))
}

pub fn acces_jour(d: Date) -> Result<Integer> {
    return Ok((vers_annee_mois_jour(d.clone())?).2);
}

/// Accesseur de [acces_jour] comme valeur de première classe.
pub fn acces_jour__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Integer>>> {
    Ok(Rc::new(acces_jour))
}

pub fn premier_jour_du_mois(d: Date) -> Result<Date> {
    let mut ymd: (Integer, Integer, Integer);
    ymd = vers_annee_mois_jour(d.clone())?;
    return Ok(depuis_annee_mois_jour(
        LOC_POS_4,
        ymd.0.clone(),
        ymd.1.clone(),
        rt::integer_of_i64(1i64),
    )?);
}

/// Accesseur de [premier_jour_du_mois] comme valeur de première classe.
pub fn premier_jour_du_mois__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Date>>> {
    Ok(Rc::new(premier_jour_du_mois))
}

pub fn dernier_jour_du_mois(d: Date) -> Result<Date> {
    return Ok(date_internal::last_day_of_month(d.clone())?);
}

/// Accesseur de [dernier_jour_du_mois] comme valeur de première classe.
pub fn dernier_jour_du_mois__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Date>>> {
    Ok(Rc::new(dernier_jour_du_mois))
}

pub fn premier_jour_de_l_annee(d: Date) -> Result<Date> {
    let mut ymd: (Integer, Integer, Integer);
    ymd = vers_annee_mois_jour(d.clone())?;
    return Ok(depuis_annee_mois_jour(
        LOC_POS_5,
        ymd.0.clone(),
        rt::integer_of_i64(1i64),
        rt::integer_of_i64(1i64),
    )?);
}

/// Accesseur de [premier_jour_de_l_annee] comme valeur de première classe.
pub fn premier_jour_de_l_annee__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Date>>> {
    Ok(Rc::new(premier_jour_de_l_annee))
}

pub fn dernier_jour_de_l_annee(d: Date) -> Result<Date> {
    let mut ymd: (Integer, Integer, Integer);
    ymd = vers_annee_mois_jour(d.clone())?;
    return Ok(depuis_annee_mois_jour(
        LOC_POS_6,
        ymd.0.clone(),
        rt::integer_of_i64(12i64),
        rt::integer_of_i64(31i64),
    )?);
}

/// Accesseur de [dernier_jour_de_l_annee] comme valeur de première classe.
pub fn dernier_jour_de_l_annee__valeur() -> Result<Rc<dyn Fn(Date) -> Result<Date>>> {
    Ok(Rc::new(dernier_jour_de_l_annee))
}

pub fn mois_vers_entier(m: Mois) -> Result<Integer> {
    let mut mois_vers_entier__1: Integer;
    match &m {
        Mois::Janvier(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(1i64);
        }
        Mois::Fevrier(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(2i64);
        }
        Mois::Mars(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(3i64);
        }
        Mois::Avril(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(4i64);
        }
        Mois::Mai(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(5i64);
        }
        Mois::Juin(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(6i64);
        }
        Mois::Juillet(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(7i64);
        }
        Mois::Aout(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(8i64);
        }
        Mois::Septembre(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(9i64);
        }
        Mois::Octobre(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(10i64);
        }
        Mois::Novembre(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(11i64);
        }
        Mois::Decembre(_) => {
            mois_vers_entier__1 = rt::integer_of_i64(12i64);
        }
    }
    return Ok(mois_vers_entier__1.clone());
}

/// Accesseur de [mois_vers_entier] comme valeur de première classe.
pub fn mois_vers_entier__valeur() -> Result<Rc<dyn Fn(Mois) -> Result<Integer>>> {
    Ok(Rc::new(mois_vers_entier))
}

pub fn entier_vers_mois(pos: SourcePosition, i: Integer) -> Result<Mois> {
    let mut entier_vers_mois__1: Mois;
    if rt::o_eq(LOC_POS_7, i.clone(), rt::integer_of_i64(1i64))? {
        entier_vers_mois__1 = Mois::Janvier(());
    } else {
        if rt::o_eq(LOC_POS_8, i.clone(), rt::integer_of_i64(2i64))? {
            entier_vers_mois__1 = Mois::Fevrier(());
        } else {
            if rt::o_eq(LOC_POS_9, i.clone(), rt::integer_of_i64(3i64))? {
                entier_vers_mois__1 = Mois::Mars(());
            } else {
                if rt::o_eq(LOC_POS_10, i.clone(), rt::integer_of_i64(4i64))? {
                    entier_vers_mois__1 = Mois::Avril(());
                } else {
                    if rt::o_eq(LOC_POS_11, i.clone(), rt::integer_of_i64(5i64))? {
                        entier_vers_mois__1 = Mois::Mai(());
                    } else {
                        if rt::o_eq(LOC_POS_12, i.clone(), rt::integer_of_i64(6i64))? {
                            entier_vers_mois__1 = Mois::Juin(());
                        } else {
                            if rt::o_eq(LOC_POS_13, i.clone(), rt::integer_of_i64(7i64))? {
                                entier_vers_mois__1 = Mois::Juillet(());
                            } else {
                                if rt::o_eq(LOC_POS_14, i.clone(), rt::integer_of_i64(8i64))? {
                                    entier_vers_mois__1 = Mois::Aout(());
                                } else {
                                    if rt::o_eq(LOC_POS_15, i.clone(), rt::integer_of_i64(9i64))? {
                                        entier_vers_mois__1 = Mois::Septembre(());
                                    } else {
                                        if rt::o_eq(
                                            LOC_POS_16,
                                            i.clone(),
                                            rt::integer_of_i64(10i64),
                                        )? {
                                            entier_vers_mois__1 = Mois::Octobre(());
                                        } else {
                                            if rt::o_eq(
                                                LOC_POS_17,
                                                i.clone(),
                                                rt::integer_of_i64(11i64),
                                            )? {
                                                entier_vers_mois__1 = Mois::Novembre(());
                                            } else {
                                                if rt::o_eq(
                                                    LOC_POS_18,
                                                    i.clone(),
                                                    rt::integer_of_i64(12i64),
                                                )? {
                                                    entier_vers_mois__1 = Mois::Decembre(());
                                                } else {
                                                    let mut erreur: Date;
                                                    erreur = date_internal::of_ymd(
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
    return Ok(entier_vers_mois__1.clone());
}

/// Accesseur de [entier_vers_mois] comme valeur de première classe.
pub fn entier_vers_mois__valeur() -> Result<Rc<dyn Fn(SourcePosition, Integer) -> Result<Mois>>> {
    Ok(Rc::new(entier_vers_mois))
}

pub fn est_assez_age_arrondi_inferieur(
    date_de_naissance: Date,
    age: Duration,
    a_date: Date,
) -> Result<bool> {
    return Ok(rt::o_gte(
        LOC_POS_20,
        a_date.clone(),
        date_internal::add_rounded_down(date_de_naissance.clone(), age.clone())?,
    )?);
}

/// Accesseur de [est_assez_age_arrondi_inferieur] comme valeur de première classe.
pub fn est_assez_age_arrondi_inferieur__valeur(
) -> Result<Rc<dyn Fn(Date, Duration, Date) -> Result<bool>>> {
    Ok(Rc::new(est_assez_age_arrondi_inferieur))
}

pub fn est_assez_age_arrondi_superieur(
    date_de_naissance: Date,
    age: Duration,
    a_date: Date,
) -> Result<bool> {
    return Ok(rt::o_gte(
        LOC_POS_21,
        a_date.clone(),
        date_internal::add_rounded_up(date_de_naissance.clone(), age.clone())?,
    )?);
}

/// Accesseur de [est_assez_age_arrondi_superieur] comme valeur de première classe.
pub fn est_assez_age_arrondi_superieur__valeur(
) -> Result<Rc<dyn Fn(Date, Duration, Date) -> Result<bool>>> {
    Ok(Rc::new(est_assez_age_arrondi_superieur))
}

pub fn est_assez_jeune_arrondi_inferieur(
    date_de_naissance: Date,
    age: Duration,
    a_date: Date,
) -> Result<bool> {
    return Ok((!est_assez_age_arrondi_inferieur(
        date_de_naissance.clone(),
        age.clone(),
        a_date.clone(),
    )?));
}

/// Accesseur de [est_assez_jeune_arrondi_inferieur] comme valeur de première classe.
pub fn est_assez_jeune_arrondi_inferieur__valeur(
) -> Result<Rc<dyn Fn(Date, Duration, Date) -> Result<bool>>> {
    Ok(Rc::new(est_assez_jeune_arrondi_inferieur))
}

pub fn est_assez_jeune_arrondi_superieur(
    date_de_naissance: Date,
    age: Duration,
    a_date: Date,
) -> Result<bool> {
    return Ok((!est_assez_age_arrondi_superieur(
        date_de_naissance.clone(),
        age.clone(),
        a_date.clone(),
    )?));
}

/// Accesseur de [est_assez_jeune_arrondi_superieur] comme valeur de première classe.
pub fn est_assez_jeune_arrondi_superieur__valeur(
) -> Result<Rc<dyn Fn(Date, Duration, Date) -> Result<bool>>> {
    Ok(Rc::new(est_assez_jeune_arrondi_superieur))
}

pub fn jour_de_la_semaine(date_donnee: Date) -> Result<JourDeLaSemaine> {
    let mut weekdays: Array<JourDeLaSemaine>;
    weekdays = rt::array::<JourDeLaSemaine>(vec![
        JourDeLaSemaine::Dimanche(()),
        JourDeLaSemaine::Lundi(()),
        JourDeLaSemaine::Mardi(()),
        JourDeLaSemaine::Mercredi(()),
        JourDeLaSemaine::Jeudi(()),
        JourDeLaSemaine::Vendredi(()),
        JourDeLaSemaine::Samedi(()),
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
    month_number = acces_mois(date_donnee.clone())?;
    let mut year_number: Integer;
    if rt::o_lt(LOC_POS_22, month_number.clone(), rt::integer_of_i64(3i64))? {
        year_number =
            rt::o_sub_int_int(acces_annee(date_donnee.clone())?, rt::integer_of_i64(1i64))?;
    } else {
        year_number = acces_annee(date_donnee.clone())?;
    }
    let mut n_number: Integer;
    let mut n_number__1: Option<Integer> =
        list_fr::nieme_element(sakamoto_list.clone(), month_number.clone())?;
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
            acces_jour(date_donnee.clone())?,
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
                    acces_jour(date_donnee.clone())?,
                )?,
                rt::integer_of_i64(7i64),
            )?)?,
        )?,
    )?;
    let mut jour_de_la_semaine__1: JourDeLaSemaine;
    let mut jour_de_la_semaine__2: Option<JourDeLaSemaine> = list_fr::nieme_element(
        weekdays.clone(),
        rt::o_add_int_int(day_number.clone(), rt::integer_of_i64(1i64))?,
    )?;
    match &jour_de_la_semaine__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::Impossible,
                vec![LOC_POS_31],
                None,
            ));
        }
        Some(d) => {
            let d = d.clone();
            jour_de_la_semaine__1 = d.clone();
        }
    }
    return Ok(jour_de_la_semaine__1.clone());
}

/// Accesseur de [jour_de_la_semaine] comme valeur de première classe.
pub fn jour_de_la_semaine__valeur() -> Result<Rc<dyn Fn(Date) -> Result<JourDeLaSemaine>>> {
    Ok(Rc::new(jour_de_la_semaine))
}
