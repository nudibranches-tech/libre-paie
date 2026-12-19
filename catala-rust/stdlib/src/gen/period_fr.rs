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
use catala_stdlib::period_internal;
use catala_stdlib::stdlib_fr;
use std::rc::Rc;

#[derive(Clone)]
pub struct Periode {
    pub debut: Date,
    pub fin: Date,
}

impl CatalaValue for Periode {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "Période",
            fields: vec![("début", self.debut.embed()), ("fin", self.fin.embed())],
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    25,
    7,
    25,
    34,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    38,
    17,
    38,
    44,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    39,
    15,
    39,
    42,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    48,
    8,
    48,
    23,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    56,
    5,
    56,
    19,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    56,
    5,
    56,
    29,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    66,
    5,
    66,
    31,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    66,
    14,
    66,
    31,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    112,
    5,
    112,
    33,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    112,
    37,
    112,
    61,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    121,
    5,
    121,
    17,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    121,
    21,
    121,
    31,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    130,
    5,
    130,
    16,
    &["Définitions et opérations", "Périodes de time"],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "stdlib/period_fr.catala_fr",
    139,
    5,
    139,
    14,
    &["Définitions et opérations", "Périodes de time"],
);

pub fn depuis_mois_et_annee(pmois: date_fr::Mois, pannee: Integer) -> Result<Periode> {
    let mut pbegin: Date;
    pbegin = date_fr::depuis_annee_mois_jour(
        LOC_POS_0,
        pannee.clone(),
        date_fr::mois_vers_entier(pmois.clone())?,
        rt::integer_of_i64(1i64),
    )?;
    return Ok(Periode {
        debut: pbegin.clone(),
        fin: date_fr::dernier_jour_du_mois(pbegin.clone())?,
    });
}

/// Accesseur de [depuis_mois_et_annee] comme valeur de première classe.
pub fn depuis_mois_et_annee__valeur(
) -> Result<Rc<dyn Fn(date_fr::Mois, Integer) -> Result<Periode>>> {
    Ok(Rc::new(depuis_mois_et_annee))
}

pub fn depuis_annee(pannee: Integer) -> Result<Periode> {
    return Ok(Periode {
        debut: date_fr::depuis_annee_mois_jour(
            LOC_POS_1,
            pannee.clone(),
            rt::integer_of_i64(1i64),
            rt::integer_of_i64(1i64),
        )?,
        fin: date_fr::depuis_annee_mois_jour(
            LOC_POS_2,
            pannee.clone(),
            rt::integer_of_i64(12i64),
            rt::integer_of_i64(31i64),
        )?,
    });
}

/// Accesseur de [depuis_annee] comme valeur de première classe.
pub fn depuis_annee__valeur() -> Result<Rc<dyn Fn(Integer) -> Result<Periode>>> {
    Ok(Rc::new(depuis_annee))
}

pub fn valide(p: Periode) -> Result<bool> {
    let mut valide__1: bool;
    if rt::o_lt(LOC_POS_3, p.fin.clone(), p.debut.clone())? {
        valide__1 = false;
    } else {
        valide__1 = true;
    }
    return Ok(valide__1.clone());
}

/// Accesseur de [valide] comme valeur de première classe.
pub fn valide__valeur() -> Result<Rc<dyn Fn(Periode) -> Result<bool>>> {
    Ok(Rc::new(valide))
}

pub fn duree(p: Periode) -> Result<Duration> {
    return Ok(rt::o_sub_dat_dat(
        LOC_POS_5,
        rt::o_add_dat_dur(
            rt::DateRounding::AbortOnRound,
            LOC_POS_4,
            p.fin.clone(),
            Duration::new(0, 0, 1),
        )?,
        p.debut.clone(),
    )?);
}

/// Accesseur de [duree] comme valeur de première classe.
pub fn duree__valeur() -> Result<Rc<dyn Fn(Periode) -> Result<Duration>>> {
    Ok(Rc::new(duree))
}

pub fn sont_adjacentes(p1: Periode, p2: Periode) -> Result<bool> {
    return Ok(rt::o_eq(
        LOC_POS_6,
        p1.fin.clone(),
        rt::o_sub_dat_dur(
            rt::DateRounding::AbortOnRound,
            LOC_POS_7,
            p2.debut.clone(),
            Duration::new(0, 0, 1),
        )?,
    )?);
}

/// Accesseur de [sont_adjacentes] comme valeur de première classe.
pub fn sont_adjacentes__valeur() -> Result<Rc<dyn Fn(Periode, Periode) -> Result<bool>>> {
    Ok(Rc::new(sont_adjacentes))
}

pub fn union__1(p1: Periode, p2: Periode) -> Result<Periode> {
    return Ok(Periode {
        debut: date_fr::min(p1.debut.clone(), p2.debut.clone())?,
        fin: date_fr::max(p1.fin.clone(), p2.fin.clone())?,
    });
}

/// Accesseur de [union__1] comme valeur de première classe.
pub fn union__1__valeur() -> Result<Rc<dyn Fn(Periode, Periode) -> Result<Periode>>> {
    Ok(Rc::new(union__1))
}

pub fn intersection(p1: Periode, p2: Periode) -> Result<Option<Periode>> {
    let mut intersection__1: Periode;
    intersection__1 = Periode {
        debut: date_fr::max(p1.debut.clone(), p2.debut.clone())?,
        fin: date_fr::min(p1.fin.clone(), p2.fin.clone())?,
    };
    let mut intersection__2: Option<Periode>;
    if valide(intersection__1.clone())? {
        intersection__2 = Some(intersection__1.clone());
    } else {
        intersection__2 = None;
    }
    return Ok(intersection__2.clone());
}

/// Accesseur de [intersection] comme valeur de première classe.
pub fn intersection__valeur() -> Result<Rc<dyn Fn(Periode, Periode) -> Result<Option<Periode>>>> {
    Ok(Rc::new(intersection))
}

pub fn chevauche(p1: Periode, p2: Periode) -> Result<bool> {
    let mut chevauche__1: bool;
    let mut chevauche__2: Option<Periode> = intersection(p1.clone(), p2.clone())?;
    match &chevauche__2 {
        None => {
            chevauche__1 = false;
        }
        Some(_) => {
            chevauche__1 = true;
        }
    }
    return Ok(chevauche__1.clone());
}

/// Accesseur de [chevauche] comme valeur de première classe.
pub fn chevauche__valeur() -> Result<Rc<dyn Fn(Periode, Periode) -> Result<bool>>> {
    Ok(Rc::new(chevauche))
}

pub fn englobe(longue: Periode, courte: Periode) -> Result<bool> {
    return Ok(
        (rt::o_lte(LOC_POS_8, longue.debut.clone(), courte.debut.clone())?
            && rt::o_lte(LOC_POS_9, courte.fin.clone(), longue.fin.clone())?),
    );
}

/// Accesseur de [englobe] comme valeur de première classe.
pub fn englobe__valeur() -> Result<Rc<dyn Fn(Periode, Periode) -> Result<bool>>> {
    Ok(Rc::new(englobe))
}

pub fn est_contenue(p: Periode, d: Date) -> Result<bool> {
    return Ok((rt::o_lte(LOC_POS_10, p.debut.clone(), d.clone())?
        && rt::o_lte(LOC_POS_11, d.clone(), p.fin.clone())?));
}

/// Accesseur de [est_contenue] comme valeur de première classe.
pub fn est_contenue__valeur() -> Result<Rc<dyn Fn(Periode, Date) -> Result<bool>>> {
    Ok(Rc::new(est_contenue))
}

pub fn est_avant(p: Periode, d: Date) -> Result<bool> {
    return Ok(rt::o_lt(LOC_POS_12, d.clone(), p.debut.clone())?);
}

/// Accesseur de [est_avant] comme valeur de première classe.
pub fn est_avant__valeur() -> Result<Rc<dyn Fn(Periode, Date) -> Result<bool>>> {
    Ok(Rc::new(est_avant))
}

pub fn est_apres(p: Periode, d: Date) -> Result<bool> {
    return Ok(rt::o_gt(LOC_POS_13, d.clone(), p.fin.clone())?);
}

/// Accesseur de [est_apres] comme valeur de première classe.
pub fn est_apres__valeur() -> Result<Rc<dyn Fn(Periode, Date) -> Result<bool>>> {
    Ok(Rc::new(est_apres))
}

pub fn trouve_periode(l: Array<Periode>, d: Date) -> Result<Option<Periode>> {
    let mut trouve_periode__1: Rc<dyn Fn(Option<Periode>, Periode) -> Result<Option<Periode>>>;
    let trouve_periode__1: Rc<dyn Fn(Option<Periode>, Periode) -> Result<Option<Periode>>> = {
        let d = d.clone();
        Rc::new(
            move |found: Option<Periode>, p: Periode| -> Result<Option<Periode>> {
                match &found {
                    None => {
                        if est_contenue(p.clone(), d.clone())? {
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
    return Ok(rt::o_fold(&*trouve_periode__1, None, l.clone())?);
}

/// Accesseur de [trouve_periode] comme valeur de première classe.
pub fn trouve_periode__valeur(
) -> Result<Rc<dyn Fn(Array<Periode>, Date) -> Result<Option<Periode>>>> {
    Ok(Rc::new(trouve_periode))
}

pub fn vers_tuple(p: Periode) -> Result<(Date, Date)> {
    return Ok((p.debut.clone(), p.fin.clone()));
}

/// Accesseur de [vers_tuple] comme valeur de première classe.
pub fn vers_tuple__valeur() -> Result<Rc<dyn Fn(Periode) -> Result<(Date, Date)>>> {
    Ok(Rc::new(vers_tuple))
}

pub fn vers_tuple_liste_associee<TT: CatalaValue + 'static>(
    l: Array<(Periode, TT)>,
) -> Result<Array<((Date, Date), TT)>> {
    let mut vers_tuple_liste_associee__1: Rc<dyn Fn((Periode, TT)) -> Result<((Date, Date), TT)>>;
    let vers_tuple_liste_associee__1: Rc<dyn Fn((Periode, TT)) -> Result<((Date, Date), TT)>> = {
        Rc::new(move |p: (Periode, TT)| -> Result<((Date, Date), TT)> {
            return Ok((vers_tuple(p.0.clone())?, p.1.clone()));
        })
    };
    return Ok(rt::o_map(&*vers_tuple_liste_associee__1, l.clone())?);
}

/// Accesseur de [vers_tuple_liste_associee] comme valeur de première classe.
pub fn vers_tuple_liste_associee__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<(Periode, TT)>) -> Result<Array<((Date, Date), TT)>>>> {
    Ok(Rc::new(vers_tuple_liste_associee))
}

pub fn vers_tuple_liste(l: Array<Periode>) -> Result<Array<(Date, Date)>> {
    let mut vers_tuple_liste__1: Rc<dyn Fn(Periode) -> Result<(Date, Date)>>;
    let vers_tuple_liste__1: Rc<dyn Fn(Periode) -> Result<(Date, Date)>> = {
        Rc::new(move |p: Periode| -> Result<(Date, Date)> {
            return Ok(vers_tuple(p.clone())?);
        })
    };
    return Ok(rt::o_map(&*vers_tuple_liste__1, l.clone())?);
}

/// Accesseur de [vers_tuple_liste] comme valeur de première classe.
pub fn vers_tuple_liste__valeur(
) -> Result<Rc<dyn Fn(Array<Periode>) -> Result<Array<(Date, Date)>>>> {
    Ok(Rc::new(vers_tuple_liste))
}

pub fn depuis_tuple(debut: Date, fin: Date) -> Result<Periode> {
    return Ok(Periode {
        debut: debut.clone(),
        fin: fin.clone(),
    });
}

/// Accesseur de [depuis_tuple] comme valeur de première classe.
pub fn depuis_tuple__valeur() -> Result<Rc<dyn Fn(Date, Date) -> Result<Periode>>> {
    Ok(Rc::new(depuis_tuple))
}

pub fn depuis_tuple_liste_associee<TT: CatalaValue + 'static>(
    l: Array<((Date, Date), TT)>,
) -> Result<Array<(Periode, TT)>> {
    let mut depuis_tuple_liste_associee__1: Rc<
        dyn Fn(((Date, Date), TT)) -> Result<(Periode, TT)>,
    >;
    let depuis_tuple_liste_associee__1: Rc<dyn Fn(((Date, Date), TT)) -> Result<(Periode, TT)>> = {
        Rc::new(move |tpl: ((Date, Date), TT)| -> Result<(Periode, TT)> {
            let mut args: (Date, Date);
            args = tpl.0.clone();
            return Ok((depuis_tuple(args.0.clone(), args.1.clone())?, tpl.1.clone()));
        })
    };
    return Ok(rt::o_map(&*depuis_tuple_liste_associee__1, l.clone())?);
}

/// Accesseur de [depuis_tuple_liste_associee] comme valeur de première classe.
pub fn depuis_tuple_liste_associee__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<((Date, Date), TT)>) -> Result<Array<(Periode, TT)>>>> {
    Ok(Rc::new(depuis_tuple_liste_associee))
}

pub fn tri_par_date<TT: CatalaValue + 'static>(
    l: Array<(Periode, TT)>,
) -> Result<Array<(Periode, TT)>> {
    let mut tuple_associated_list: Array<((Date, Date), TT)>;
    tuple_associated_list = vers_tuple_liste_associee(l.clone())?;
    let mut sorted_tuple_associated_list: Array<((Date, Date), TT)>;
    sorted_tuple_associated_list = period_internal::sort_(tuple_associated_list.clone())?;
    return Ok(depuis_tuple_liste_associee(
        sorted_tuple_associated_list.clone(),
    )?);
}

/// Accesseur de [tri_par_date] comme valeur de première classe.
pub fn tri_par_date__valeur<TT: CatalaValue + 'static>(
) -> Result<Rc<dyn Fn(Array<(Periode, TT)>) -> Result<Array<(Periode, TT)>>>> {
    Ok(Rc::new(tri_par_date))
}

pub fn depuis_tuple_liste(l: Array<(Date, Date)>) -> Result<Array<Periode>> {
    let mut depuis_tuple_liste__1: Rc<dyn Fn((Date, Date)) -> Result<Periode>>;
    let depuis_tuple_liste__1: Rc<dyn Fn((Date, Date)) -> Result<Periode>> = {
        Rc::new(move |tpl: (Date, Date)| -> Result<Periode> {
            return Ok(depuis_tuple(tpl.0.clone(), tpl.1.clone())?);
        })
    };
    return Ok(rt::o_map(&*depuis_tuple_liste__1, l.clone())?);
}

/// Accesseur de [depuis_tuple_liste] comme valeur de première classe.
pub fn depuis_tuple_liste__valeur(
) -> Result<Rc<dyn Fn(Array<(Date, Date)>) -> Result<Array<Periode>>>> {
    Ok(Rc::new(depuis_tuple_liste))
}

pub fn divise_par_mois(p: Periode) -> Result<Array<Periode>> {
    return Ok(depuis_tuple_liste(period_internal::split_by_month(
        vers_tuple(p.clone())?,
    )?)?);
}

/// Accesseur de [divise_par_mois] comme valeur de première classe.
pub fn divise_par_mois__valeur() -> Result<Rc<dyn Fn(Periode) -> Result<Array<Periode>>>> {
    Ok(Rc::new(divise_par_mois))
}

pub fn divise_par_annee(mois_de_depart: date_fr::Mois, p: Periode) -> Result<Array<Periode>> {
    return Ok(depuis_tuple_liste(period_internal::split_by_year(
        date_fr::mois_vers_entier(mois_de_depart.clone())?,
        vers_tuple(p.clone())?,
    )?)?);
}

/// Accesseur de [divise_par_annee] comme valeur de première classe.
pub fn divise_par_annee__valeur(
) -> Result<Rc<dyn Fn(date_fr::Mois, Periode) -> Result<Array<Periode>>>> {
    Ok(Rc::new(divise_par_annee))
}
