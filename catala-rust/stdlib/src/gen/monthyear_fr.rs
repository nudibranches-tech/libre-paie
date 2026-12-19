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
use catala_stdlib::stdlib_fr;
use std::rc::Rc;

#[derive(Clone)]
pub struct MoisAnnee {
    pub nom_mois: date_fr::Mois,
    pub annee: Integer,
}

impl CatalaValue for MoisAnnee {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "MoisAnnée",
            fields: vec![
                ("nom_mois", self.nom_mois.embed()),
                ("année", self.annee.embed()),
            ],
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_fr.catala_fr",
    18,
    20,
    18,
    38,
    &["Mois d'années spécifiques"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_fr.catala_fr",
    26,
    5,
    26,
    29,
    &["Mois d'années spécifiques"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_fr.catala_fr",
    34,
    8,
    34,
    32,
    &["Mois d'années spécifiques"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_fr.catala_fr",
    41,
    5,
    41,
    34,
    &["Mois d'années spécifiques"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_fr.catala_fr",
    48,
    5,
    48,
    34,
    &["Mois d'années spécifiques"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_fr.catala_fr",
    67,
    5,
    67,
    35,
    &["Mois d'années spécifiques"],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "stdlib/monthyear_fr.catala_fr",
    78,
    5,
    78,
    35,
    &["Mois d'années spécifiques"],
);

pub fn depuis_date(d: Date) -> Result<MoisAnnee> {
    return Ok(MoisAnnee {
        nom_mois: date_fr::entier_vers_mois(LOC_POS_0, date_fr::acces_mois(d.clone())?)?,
        annee: date_fr::acces_annee(d.clone())?,
    });
}

/// Accesseur de [depuis_date] comme valeur de première classe.
pub fn depuis_date__valeur() -> Result<Rc<dyn Fn(Date) -> Result<MoisAnnee>>> {
    Ok(Rc::new(depuis_date))
}

pub fn premier_jour_du_mois(m: MoisAnnee) -> Result<Date> {
    return Ok(date_fr::depuis_annee_mois_jour(
        LOC_POS_1,
        m.annee.clone(),
        date_fr::mois_vers_entier(m.nom_mois.clone())?,
        rt::integer_of_i64(1i64),
    )?);
}

/// Accesseur de [premier_jour_du_mois] comme valeur de première classe.
pub fn premier_jour_du_mois__valeur() -> Result<Rc<dyn Fn(MoisAnnee) -> Result<Date>>> {
    Ok(Rc::new(premier_jour_du_mois))
}

pub fn dernier_jour_du_mois(m: MoisAnnee) -> Result<Date> {
    return Ok(date_fr::dernier_jour_du_mois(
        date_fr::depuis_annee_mois_jour(
            LOC_POS_2,
            m.annee.clone(),
            date_fr::mois_vers_entier(m.nom_mois.clone())?,
            rt::integer_of_i64(1i64),
        )?,
    )?);
}

/// Accesseur de [dernier_jour_du_mois] comme valeur de première classe.
pub fn dernier_jour_du_mois__valeur() -> Result<Rc<dyn Fn(MoisAnnee) -> Result<Date>>> {
    Ok(Rc::new(dernier_jour_du_mois))
}

pub fn est_avant_le_mois(m: MoisAnnee, d: Date) -> Result<bool> {
    return Ok(rt::o_lt(
        LOC_POS_3,
        d.clone(),
        premier_jour_du_mois(m.clone())?,
    )?);
}

/// Accesseur de [est_avant_le_mois] comme valeur de première classe.
pub fn est_avant_le_mois__valeur() -> Result<Rc<dyn Fn(MoisAnnee, Date) -> Result<bool>>> {
    Ok(Rc::new(est_avant_le_mois))
}

pub fn est_apres_le_mois(m: MoisAnnee, d: Date) -> Result<bool> {
    return Ok(rt::o_gt(
        LOC_POS_4,
        d.clone(),
        dernier_jour_du_mois(m.clone())?,
    )?);
}

/// Accesseur de [est_apres_le_mois] comme valeur de première classe.
pub fn est_apres_le_mois__valeur() -> Result<Rc<dyn Fn(MoisAnnee, Date) -> Result<bool>>> {
    Ok(Rc::new(est_apres_le_mois))
}

pub fn est_avant_ou_pendant_le_mois(m: MoisAnnee, d: Date) -> Result<bool> {
    return Ok(rt::o_lte(
        LOC_POS_5,
        d.clone(),
        dernier_jour_du_mois(m.clone())?,
    )?);
}

/// Accesseur de [est_avant_ou_pendant_le_mois] comme valeur de première classe.
pub fn est_avant_ou_pendant_le_mois__valeur() -> Result<Rc<dyn Fn(MoisAnnee, Date) -> Result<bool>>>
{
    Ok(Rc::new(est_avant_ou_pendant_le_mois))
}

pub fn est_pendant_ou_apres_le_mois(m: MoisAnnee, d: Date) -> Result<bool> {
    return Ok(rt::o_gte(
        LOC_POS_6,
        d.clone(),
        premier_jour_du_mois(m.clone())?,
    )?);
}

/// Accesseur de [est_pendant_ou_apres_le_mois] comme valeur de première classe.
pub fn est_pendant_ou_apres_le_mois__valeur() -> Result<Rc<dyn Fn(MoisAnnee, Date) -> Result<bool>>>
{
    Ok(Rc::new(est_pendant_ou_apres_le_mois))
}

pub fn est_dans_le_mois(m: MoisAnnee, d: Date) -> Result<bool> {
    return Ok((est_avant_ou_pendant_le_mois(m.clone(), d.clone())?
        && est_pendant_ou_apres_le_mois(m.clone(), d.clone())?));
}

/// Accesseur de [est_dans_le_mois] comme valeur de première classe.
pub fn est_dans_le_mois__valeur() -> Result<Rc<dyn Fn(MoisAnnee, Date) -> Result<bool>>> {
    Ok(Rc::new(est_dans_le_mois))
}
