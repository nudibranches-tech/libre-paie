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

use crate::arrondis;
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
pub struct EligibiliteModalitesIn {
    pub categorie_in: Categorie,
    pub position_in: Position,
    pub mandataire_social_in: bool,
    pub accord_entreprise_modalite_2_in: bool,
    pub remuneration_annuelle_in: Money,
    pub minimum_conventionnel_in: Money,
    pub pass_in: Money,
    pub modalite_2_seuil_pass_in: Decimal,
    pub modalite_2_seuil_minimum_pourcentage_in: Decimal,
    pub modalite_3_seuil_pass_multiple_in: Decimal,
    pub modalite_3_seuil_position_3_1_et_plus_in: Decimal,
    pub modalite_3_seuil_position_2_3_in: Decimal,
    pub jours_forfait_entreprise_in: Decimal,
    pub modalite_3_jours_annuels_in: Decimal,
}

impl CatalaValue for EligibiliteModalitesIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "EligibiliteModalites_in",
            fields: vec![
                ("categorie_in", self.categorie_in.embed()),
                ("position_in", self.position_in.embed()),
                ("mandataire_social_in", self.mandataire_social_in.embed()),
                (
                    "accord_entreprise_modalite_2_in",
                    self.accord_entreprise_modalite_2_in.embed(),
                ),
                (
                    "remuneration_annuelle_in",
                    self.remuneration_annuelle_in.embed(),
                ),
                (
                    "minimum_conventionnel_in",
                    self.minimum_conventionnel_in.embed(),
                ),
                ("pass_in", self.pass_in.embed()),
                (
                    "modalite_2_seuil_pass_in",
                    self.modalite_2_seuil_pass_in.embed(),
                ),
                (
                    "modalite_2_seuil_minimum_pourcentage_in",
                    self.modalite_2_seuil_minimum_pourcentage_in.embed(),
                ),
                (
                    "modalite_3_seuil_pass_multiple_in",
                    self.modalite_3_seuil_pass_multiple_in.embed(),
                ),
                (
                    "modalite_3_seuil_position_3_1_et_plus_in",
                    self.modalite_3_seuil_position_3_1_et_plus_in.embed(),
                ),
                (
                    "modalite_3_seuil_position_2_3_in",
                    self.modalite_3_seuil_position_2_3_in.embed(),
                ),
                (
                    "jours_forfait_entreprise_in",
                    self.jours_forfait_entreprise_in.embed(),
                ),
                (
                    "modalite_3_jours_annuels_in",
                    self.modalite_3_jours_annuels_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct EligibiliteModalites {
    pub seuil_modalite_2: Money,
    pub champ_modalite_2: bool,
    pub eligible_modalite_2: bool,
    pub seuil_modalite_3: Money,
    pub champ_modalite_3: bool,
    pub eligible_modalite_3: bool,
}

impl CatalaValue for EligibiliteModalites {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "EligibiliteModalites",
            fields: vec![
                ("seuil_modalite_2", self.seuil_modalite_2.embed()),
                ("champ_modalite_2", self.champ_modalite_2.embed()),
                ("eligible_modalite_2", self.eligible_modalite_2.embed()),
                ("seuil_modalite_3", self.seuil_modalite_3.embed()),
                ("champ_modalite_3", self.champ_modalite_3.embed()),
                ("eligible_modalite_3", self.eligible_modalite_3.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub enum Categorie {
    Etam(()),
    IngenieurCadre(()),
}

impl CatalaValue for Categorie {
    fn embed(&self) -> Value {
        match self {
            Categorie::Etam(x) => Value::Enum {
                name: "Categorie",
                index: 0,
                constructor: "Etam",
                payload: {
                    let _ = x;
                    None
                },
            },
            Categorie::IngenieurCadre(x) => Value::Enum {
                name: "Categorie",
                index: 1,
                constructor: "IngenieurCadre",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

#[derive(Clone)]
pub enum Position {
    P11(()),
    P12(()),
    P21(()),
    P22(()),
    P23(()),
    P31(()),
    P32(()),
    P33(()),
}

impl CatalaValue for Position {
    fn embed(&self) -> Value {
        match self {
            Position::P11(x) => Value::Enum {
                name: "Position",
                index: 0,
                constructor: "P1_1",
                payload: {
                    let _ = x;
                    None
                },
            },
            Position::P12(x) => Value::Enum {
                name: "Position",
                index: 1,
                constructor: "P1_2",
                payload: {
                    let _ = x;
                    None
                },
            },
            Position::P21(x) => Value::Enum {
                name: "Position",
                index: 2,
                constructor: "P2_1",
                payload: {
                    let _ = x;
                    None
                },
            },
            Position::P22(x) => Value::Enum {
                name: "Position",
                index: 3,
                constructor: "P2_2",
                payload: {
                    let _ = x;
                    None
                },
            },
            Position::P23(x) => Value::Enum {
                name: "Position",
                index: 4,
                constructor: "P2_3",
                payload: {
                    let _ = x;
                    None
                },
            },
            Position::P31(x) => Value::Enum {
                name: "Position",
                index: 5,
                constructor: "P3_1",
                payload: {
                    let _ = x;
                    None
                },
            },
            Position::P32(x) => Value::Enum {
                name: "Position",
                index: 6,
                constructor: "P3_2",
                payload: {
                    let _ = x;
                    None
                },
            },
            Position::P33(x) => Value::Enum {
                name: "Position",
                index: 7,
                constructor: "P3_3",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    78,
    12,
    78,
    28,
    &[
        "Déclarations",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    79,
    12,
    79,
    28,
    &[
        "Déclarations",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    80,
    12,
    80,
    31,
    &[
        "Déclarations",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    81,
    12,
    81,
    28,
    &[
        "Déclarations",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    82,
    12,
    82,
    28,
    &[
        "Déclarations",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    83,
    12,
    83,
    31,
    &[
        "Déclarations",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    113,
    5,
    113,
    57,
    &[
        "Accord du 22 juin 1999, chapitre II, article 3",
        "Modalité 2 : réalisation de missions",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    117,
    5,
    118,
    62,
    &[
        "Accord du 22 juin 1999, chapitre II, article 3",
        "Modalité 2 : réalisation de missions",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    118,
    8,
    118,
    22,
    &[
        "Accord du 22 juin 1999, chapitre II, article 3",
        "Modalité 2 : réalisation de missions",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    122,
    18,
    122,
    54,
    &[
        "Accord du 22 juin 1999, chapitre II, article 3",
        "Modalité 2 : réalisation de missions",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    124,
    5,
    127,
    64,
    &[
        "Accord du 22 juin 1999, chapitre II, article 3",
        "Modalité 2 : réalisation de missions",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    126,
    10,
    126,
    24,
    &[
        "Accord du 22 juin 1999, chapitre II, article 3",
        "Modalité 2 : réalisation de missions",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    130,
    5,
    130,
    41,
    &[
        "Accord du 22 juin 1999, chapitre II, article 3",
        "Modalité 2 : réalisation de missions",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    130,
    5,
    130,
    73,
    &[
        "Accord du 22 juin 1999, chapitre II, article 3",
        "Modalité 2 : réalisation de missions",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    133,
    5,
    133,
    66,
    &[
        "Accord du 22 juin 1999, chapitre II, article 3",
        "Modalité 2 : réalisation de missions",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    133,
    25,
    133,
    66,
    &[
        "Accord du 22 juin 1999, chapitre II, article 3",
        "Modalité 2 : réalisation de missions",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    174,
    44,
    174,
    81,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    179,
    5,
    179,
    41,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    179,
    45,
    179,
    69,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    180,
    22,
    180,
    51,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    183,
    5,
    183,
    89,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    183,
    36,
    183,
    89,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    186,
    5,
    187,
    72,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    187,
    8,
    187,
    22,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    187,
    25,
    187,
    47,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    187,
    50,
    187,
    71,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    190,
    5,
    194,
    25,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    190,
    6,
    190,
    42,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    191,
    10,
    191,
    69,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    192,
    8,
    193,
    60,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    197,
    5,
    197,
    66,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

const LOC_POS_31: SourcePosition = SourcePosition::new(
    "syntec/syntec_modalites.catala_fr",
    197,
    25,
    197,
    66,
    &[
        "Accord du 22 juin 1999, chapitre II, article 4.4",
        "Modalité 3 : réalisation de missions avec autonomie complète (forfait jours)",
        "Syntec : éligibilité aux modalités 2 et 3 du temps de travail",
    ],
);

pub fn rang_position(position: Position) -> Result<Integer> {
    let mut rang_position__1: Integer;
    match &position {
        Position::P11(_) => {
            rang_position__1 = rt::integer_of_i64(1i64);
        }
        Position::P12(_) => {
            rang_position__1 = rt::integer_of_i64(2i64);
        }
        Position::P21(_) => {
            rang_position__1 = rt::integer_of_i64(3i64);
        }
        Position::P22(_) => {
            rang_position__1 = rt::integer_of_i64(4i64);
        }
        Position::P23(_) => {
            rang_position__1 = rt::integer_of_i64(5i64);
        }
        Position::P31(_) => {
            rang_position__1 = rt::integer_of_i64(6i64);
        }
        Position::P32(_) => {
            rang_position__1 = rt::integer_of_i64(7i64);
        }
        Position::P33(_) => {
            rang_position__1 = rt::integer_of_i64(8i64);
        }
    }
    return Ok(rang_position__1.clone());
}

/// Accesseur de [rang_position] comme valeur de première classe.
pub fn rang_position__valeur() -> Result<Rc<dyn Fn(Position) -> Result<Integer>>> {
    Ok(Rc::new(rang_position))
}

pub fn eligibilite_modalites(
    eligibilite_modalites_in: EligibiliteModalitesIn,
) -> Result<EligibiliteModalites> {
    let mut categorie: Categorie;
    categorie = eligibilite_modalites_in.categorie_in.clone();
    let mut position: Position;
    position = eligibilite_modalites_in.position_in.clone();
    let mut mandataire_social: bool;
    mandataire_social = eligibilite_modalites_in.mandataire_social_in.clone();
    let mut accord_entreprise_modalite_2: bool;
    accord_entreprise_modalite_2 = eligibilite_modalites_in
        .accord_entreprise_modalite_2_in
        .clone();
    let mut remuneration_annuelle: Money;
    remuneration_annuelle = eligibilite_modalites_in.remuneration_annuelle_in.clone();
    let mut minimum_conventionnel: Money;
    minimum_conventionnel = eligibilite_modalites_in.minimum_conventionnel_in.clone();
    let mut pass: Money;
    pass = eligibilite_modalites_in.pass_in.clone();
    let mut modalite_2_seuil_pass: Decimal;
    modalite_2_seuil_pass = eligibilite_modalites_in.modalite_2_seuil_pass_in.clone();
    let mut modalite_2_seuil_minimum_pourcentage: Decimal;
    modalite_2_seuil_minimum_pourcentage = eligibilite_modalites_in
        .modalite_2_seuil_minimum_pourcentage_in
        .clone();
    let mut modalite_3_seuil_pass_multiple: Decimal;
    modalite_3_seuil_pass_multiple = eligibilite_modalites_in
        .modalite_3_seuil_pass_multiple_in
        .clone();
    let mut modalite_3_seuil_position_3_1_et_plus: Decimal;
    modalite_3_seuil_position_3_1_et_plus = eligibilite_modalites_in
        .modalite_3_seuil_position_3_1_et_plus_in
        .clone();
    let mut modalite_3_seuil_position_2_3: Decimal;
    modalite_3_seuil_position_2_3 = eligibilite_modalites_in
        .modalite_3_seuil_position_2_3_in
        .clone();
    let mut jours_forfait_entreprise: Decimal;
    jours_forfait_entreprise = eligibilite_modalites_in.jours_forfait_entreprise_in.clone();
    let mut modalite_3_jours_annuels: Decimal;
    modalite_3_jours_annuels = eligibilite_modalites_in.modalite_3_jours_annuels_in.clone();
    let mut rapport_forfait_jours: Option<(Decimal, SourcePosition)>;
    rapport_forfait_jours = Some((
        decimal_fr::min(
            rt::o_torat_int(rt::integer_of_i64(1i64))?,
            rt::o_div_rat_rat(
                LOC_POS_21,
                jours_forfait_entreprise.clone(),
                modalite_3_jours_annuels.clone(),
            )?,
        )?,
        LOC_POS_20,
    ));
    let mut minimum_annuel: Option<(Decimal, SourcePosition)>;
    minimum_annuel = Some((
        rt::o_mult_rat_rat(
            rt::o_torat_mon(minimum_conventionnel.clone())?,
            rt::o_torat_int(rt::integer_of_i64(12i64))?,
        )?,
        LOC_POS_6,
    ));
    let mut coefficient_modalite_3: Option<(Decimal, SourcePosition)>;
    let mut coefficient_modalite_3__1: Option<(Decimal, SourcePosition)>;
    if (rt::o_eq(LOC_POS_17, categorie.clone(), Categorie::IngenieurCadre(()))?
        && rt::o_eq(LOC_POS_18, position.clone(), Position::P23(()))?)
    {
        coefficient_modalite_3__1 = Some((modalite_3_seuil_position_2_3.clone(), LOC_POS_19));
    } else {
        coefficient_modalite_3__1 = None;
    }
    match &coefficient_modalite_3__1 {
        None => {
            coefficient_modalite_3 =
                Some((modalite_3_seuil_position_3_1_et_plus.clone(), LOC_POS_16));
        }
        Some(x) => {
            let x = x.clone();
            coefficient_modalite_3 = Some(x.clone());
        }
    }
    let mut seuil_modalite_2: Money;
    let mut seuil_modalite_2__1: Option<(Money, SourcePosition)>;
    let mut seuil_modalite_2__2: Option<(Money, SourcePosition)>;
    if rt::o_eq(LOC_POS_9, categorie.clone(), Categorie::IngenieurCadre(()))? {
        let mut seuil_modalite_2__3: Decimal;
        match &minimum_annuel {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_11],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                seuil_modalite_2__3 = arg.0.clone();
            }
        }
        seuil_modalite_2__2 = Some((
            money_fr::max(
                arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
                    seuil_modalite_2__3.clone(),
                    modalite_2_seuil_minimum_pourcentage.clone(),
                )?)?,
                arrondis::montant_au_taux(pass.clone(), modalite_2_seuil_pass.clone())?,
            )?,
            LOC_POS_10,
        ));
    } else {
        seuil_modalite_2__2 = None;
    }
    match &seuil_modalite_2__2 {
        None => {
            let mut seuil_modalite_2__3: Decimal;
            match &minimum_annuel {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_8],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    seuil_modalite_2__3 = arg.0.clone();
                }
            }
            seuil_modalite_2__1 = Some((
                arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
                    seuil_modalite_2__3.clone(),
                    modalite_2_seuil_minimum_pourcentage.clone(),
                )?)?,
                LOC_POS_7,
            ));
        }
        Some(x) => {
            let x = x.clone();
            seuil_modalite_2__1 = Some(x.clone());
        }
    }
    match &seuil_modalite_2__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            seuil_modalite_2 = arg.0.clone();
        }
    }
    let mut champ_modalite_2: bool;
    let mut champ_modalite_2__1: Option<(bool, SourcePosition)> = Some((
        (rt::o_eq(LOC_POS_12, categorie.clone(), Categorie::IngenieurCadre(()))?
            || accord_entreprise_modalite_2.clone()),
        LOC_POS_13,
    ));
    match &champ_modalite_2__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            champ_modalite_2 = arg.0.clone();
        }
    }
    let mut eligible_modalite_2: bool;
    let mut eligible_modalite_2__1: Option<(bool, SourcePosition)> = Some((
        (champ_modalite_2.clone()
            && rt::o_gte(
                LOC_POS_15,
                remuneration_annuelle.clone(),
                seuil_modalite_2.clone(),
            )?),
        LOC_POS_14,
    ));
    match &eligible_modalite_2__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            eligible_modalite_2 = arg.0.clone();
        }
    }
    let mut seuil_modalite_3: Money;
    let mut seuil_modalite_3__1: Decimal;
    match &minimum_annuel {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_23],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            seuil_modalite_3__1 = arg.0.clone();
        }
    }
    let mut seuil_modalite_3__2: Decimal;
    match &coefficient_modalite_3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_24],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            seuil_modalite_3__2 = arg.0.clone();
        }
    }
    let mut seuil_modalite_3__3: Decimal;
    match &rapport_forfait_jours {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_25],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            seuil_modalite_3__3 = arg.0.clone();
        }
    }
    let mut seuil_modalite_3__4: Option<(Money, SourcePosition)> = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            rt::o_mult_rat_rat(seuil_modalite_3__1.clone(), seuil_modalite_3__2.clone())?,
            seuil_modalite_3__3.clone(),
        )?)?,
        LOC_POS_22,
    ));
    match &seuil_modalite_3__4 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            seuil_modalite_3 = arg.0.clone();
        }
    }
    let mut champ_modalite_3: bool;
    let mut champ_modalite_3__1: Option<(bool, SourcePosition)> = Some((
        ((rt::o_eq(LOC_POS_27, categorie.clone(), Categorie::IngenieurCadre(()))?
            && rt::o_gte(
                LOC_POS_28,
                rang_position(position.clone())?,
                rang_position(Position::P23(()))?,
            )?)
            || (rt::o_gt(
                LOC_POS_29,
                rt::o_torat_mon(remuneration_annuelle.clone())?,
                rt::o_mult_rat_rat(
                    rt::o_torat_mon(pass.clone())?,
                    modalite_3_seuil_pass_multiple.clone(),
                )?,
            )? || mandataire_social.clone())),
        LOC_POS_26,
    ));
    match &champ_modalite_3__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            champ_modalite_3 = arg.0.clone();
        }
    }
    let mut eligible_modalite_3: bool;
    let mut eligible_modalite_3__1: Option<(bool, SourcePosition)> = Some((
        (champ_modalite_3.clone()
            && rt::o_gte(
                LOC_POS_31,
                remuneration_annuelle.clone(),
                seuil_modalite_3.clone(),
            )?),
        LOC_POS_30,
    ));
    match &eligible_modalite_3__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_5],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            eligible_modalite_3 = arg.0.clone();
        }
    }
    return Ok(EligibiliteModalites {
        seuil_modalite_2: seuil_modalite_2.clone(),
        champ_modalite_2: champ_modalite_2.clone(),
        eligible_modalite_2: eligible_modalite_2.clone(),
        seuil_modalite_3: seuil_modalite_3.clone(),
        champ_modalite_3: champ_modalite_3.clone(),
        eligible_modalite_3: eligible_modalite_3.clone(),
    });
}

/// Accesseur de [eligibilite_modalites] comme valeur de première classe.
pub fn eligibilite_modalites__valeur()
-> Result<Rc<dyn Fn(EligibiliteModalitesIn) -> Result<EligibiliteModalites>>> {
    Ok(Rc::new(eligibilite_modalites))
}
