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
pub struct MinimumHierarchiqueIn {
    pub minimum_conventionnel_in: Money,
    pub heures_contractuelles_mensuelles_in: Decimal,
    pub horaire_collectif_mensuel_in: Option<Decimal>,
    pub duree_legale_mensuelle_in: Decimal,
    pub remuneration_annuelle_retenue_in: Money,
    pub mois_de_presence_in: Decimal,
    pub remuneration_mensuelle_retenue_in: Money,
    pub treizieme_mois_in: bool,
    pub plancher_mensuel_fraction_in: Decimal,
    pub plancher_mensuel_fraction_avec_treizieme_mois_in: Decimal,
    pub depart_en_cours_d_annee_in: bool,
    pub dernier_mois_de_l_annee_in: bool,
}

impl CatalaValue for MinimumHierarchiqueIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "MinimumHierarchique_in",
            fields: vec![
                (
                    "minimum_conventionnel_in",
                    self.minimum_conventionnel_in.embed(),
                ),
                (
                    "heures_contractuelles_mensuelles_in",
                    self.heures_contractuelles_mensuelles_in.embed(),
                ),
                (
                    "horaire_collectif_mensuel_in",
                    self.horaire_collectif_mensuel_in.embed(),
                ),
                (
                    "duree_legale_mensuelle_in",
                    self.duree_legale_mensuelle_in.embed(),
                ),
                (
                    "remuneration_annuelle_retenue_in",
                    self.remuneration_annuelle_retenue_in.embed(),
                ),
                ("mois_de_presence_in", self.mois_de_presence_in.embed()),
                (
                    "remuneration_mensuelle_retenue_in",
                    self.remuneration_mensuelle_retenue_in.embed(),
                ),
                ("treizieme_mois_in", self.treizieme_mois_in.embed()),
                (
                    "plancher_mensuel_fraction_in",
                    self.plancher_mensuel_fraction_in.embed(),
                ),
                (
                    "plancher_mensuel_fraction_avec_treizieme_mois_in",
                    self.plancher_mensuel_fraction_avec_treizieme_mois_in
                        .embed(),
                ),
                (
                    "depart_en_cours_d_annee_in",
                    self.depart_en_cours_d_annee_in.embed(),
                ),
                (
                    "dernier_mois_de_l_annee_in",
                    self.dernier_mois_de_l_annee_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct MinimumHierarchique {
    pub minimum_annuel_du: Money,
    pub plancher_mensuel: Money,
    pub respect_minimum_annuel: bool,
    pub respect_plancher_mensuel: bool,
    pub complement_a_verser: Money,
}

impl CatalaValue for MinimumHierarchique {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "MinimumHierarchique",
            fields: vec![
                ("minimum_annuel_du", self.minimum_annuel_du.embed()),
                ("plancher_mensuel", self.plancher_mensuel.embed()),
                (
                    "respect_minimum_annuel",
                    self.respect_minimum_annuel.embed(),
                ),
                (
                    "respect_plancher_mensuel",
                    self.respect_plancher_mensuel.embed(),
                ),
                ("complement_a_verser", self.complement_a_verser.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct GarantieMinimaleIn {
    pub smic_horaire_in: Money,
    pub duree_legale_mensuelle_in: Decimal,
    pub minimum_conventionnel_in: Money,
    pub heures_contractuelles_mensuelles_in: Decimal,
    pub horaire_collectif_mensuel_in: Option<Decimal>,
    pub salaire_contractuel_in: Option<Money>,
}

impl CatalaValue for GarantieMinimaleIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "GarantieMinimale_in",
            fields: vec![
                ("smic_horaire_in", self.smic_horaire_in.embed()),
                (
                    "duree_legale_mensuelle_in",
                    self.duree_legale_mensuelle_in.embed(),
                ),
                (
                    "minimum_conventionnel_in",
                    self.minimum_conventionnel_in.embed(),
                ),
                (
                    "heures_contractuelles_mensuelles_in",
                    self.heures_contractuelles_mensuelles_in.embed(),
                ),
                (
                    "horaire_collectif_mensuel_in",
                    self.horaire_collectif_mensuel_in.embed(),
                ),
                (
                    "salaire_contractuel_in",
                    self.salaire_contractuel_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct GarantieMinimale {
    pub garantie: Money,
    pub source: SourceGarantie,
}

impl CatalaValue for GarantieMinimale {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "GarantieMinimale",
            fields: vec![
                ("garantie", self.garantie.embed()),
                ("source", self.source.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub enum SourceGarantie {
    Loi(()),
    Convention(()),
    Contrat(()),
}

impl CatalaValue for SourceGarantie {
    fn embed(&self) -> Value {
        match self {
            SourceGarantie::Loi(x) => Value::Enum {
                name: "SourceGarantie",
                index: 0,
                constructor: "Loi",
                payload: {
                    let _ = x;
                    None
                },
            },
            SourceGarantie::Convention(x) => Value::Enum {
                name: "SourceGarantie",
                index: 1,
                constructor: "Convention",
                payload: {
                    let _ = x;
                    None
                },
            },
            SourceGarantie::Contrat(x) => Value::Enum {
                name: "SourceGarantie",
                index: 2,
                constructor: "Contrat",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    51,
    12,
    51,
    29,
    &["Déclarations", "Syntec : salaire minimum hiérarchique"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    52,
    12,
    52,
    28,
    &["Déclarations", "Syntec : salaire minimum hiérarchique"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    53,
    12,
    53,
    34,
    &["Déclarations", "Syntec : salaire minimum hiérarchique"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    54,
    12,
    54,
    36,
    &["Déclarations", "Syntec : salaire minimum hiérarchique"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    55,
    12,
    55,
    31,
    &["Déclarations", "Syntec : salaire minimum hiérarchique"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    70,
    12,
    70,
    20,
    &["Déclarations", "Syntec : salaire minimum hiérarchique"],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    71,
    12,
    71,
    18,
    &["Déclarations", "Syntec : salaire minimum hiérarchique"],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    146,
    5,
    148,
    39,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    151,
    5,
    152,
    87,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    152,
    23,
    152,
    87,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    152,
    59,
    152,
    86,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    155,
    5,
    155,
    66,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    155,
    42,
    155,
    66,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    158,
    5,
    159,
    54,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    159,
    8,
    159,
    34,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    162,
    5,
    162,
    55,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    165,
    39,
    165,
    64,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    170,
    22,
    170,
    67,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    173,
    5,
    174,
    55,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    174,
    8,
    174,
    34,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    174,
    37,
    174,
    54,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    177,
    5,
    177,
    55,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    180,
    41,
    180,
    59,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    186,
    5,
    188,
    58,
    &[
        "Convention collective, article 7.1",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    223,
    5,
    225,
    39,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    228,
    5,
    231,
    91,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    231,
    30,
    231,
    89,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    234,
    5,
    237,
    96,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    237,
    30,
    237,
    94,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    237,
    66,
    237,
    93,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    240,
    30,
    240,
    42,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_31: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    245,
    18,
    245,
    49,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_32: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    245,
    18,
    245,
    64,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_33: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    245,
    52,
    245,
    64,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_34: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    246,
    22,
    246,
    53,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_35: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    253,
    7,
    253,
    76,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_36: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    253,
    31,
    253,
    43,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_37: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    253,
    45,
    253,
    76,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_38: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    256,
    5,
    258,
    29,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_39: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    258,
    17,
    258,
    29,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_40: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    261,
    28,
    261,
    46,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_41: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    266,
    18,
    266,
    49,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_42: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    266,
    18,
    266,
    64,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_43: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    266,
    52,
    266,
    64,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_44: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    267,
    22,
    267,
    47,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_45: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    274,
    7,
    274,
    76,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_46: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    274,
    31,
    274,
    43,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_47: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    274,
    45,
    274,
    76,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

const LOC_POS_48: SourcePosition = SourcePosition::new(
    "syntec/syntec_minima.catala_fr",
    276,
    22,
    276,
    44,
    &[
        "Code du travail, article L2253-1 (rappel)",
        "Hiérarchie loi, convention, contrat",
        "Syntec : salaire minimum hiérarchique",
    ],
);

pub fn minimum_hierarchique(
    minimum_hierarchique_in: MinimumHierarchiqueIn,
) -> Result<MinimumHierarchique> {
    let mut minimum_conventionnel: Money;
    minimum_conventionnel = minimum_hierarchique_in.minimum_conventionnel_in.clone();
    let mut heures_contractuelles_mensuelles: Decimal;
    heures_contractuelles_mensuelles = minimum_hierarchique_in
        .heures_contractuelles_mensuelles_in
        .clone();
    let mut horaire_collectif_mensuel: Option<Decimal>;
    horaire_collectif_mensuel = minimum_hierarchique_in.horaire_collectif_mensuel_in.clone();
    let mut duree_legale_mensuelle: Decimal;
    duree_legale_mensuelle = minimum_hierarchique_in.duree_legale_mensuelle_in.clone();
    let mut remuneration_annuelle_retenue: Money;
    remuneration_annuelle_retenue = minimum_hierarchique_in
        .remuneration_annuelle_retenue_in
        .clone();
    let mut mois_de_presence: Decimal;
    mois_de_presence = minimum_hierarchique_in.mois_de_presence_in.clone();
    let mut remuneration_mensuelle_retenue: Money;
    remuneration_mensuelle_retenue = minimum_hierarchique_in
        .remuneration_mensuelle_retenue_in
        .clone();
    let mut treizieme_mois: bool;
    treizieme_mois = minimum_hierarchique_in.treizieme_mois_in.clone();
    let mut plancher_mensuel_fraction: Decimal;
    plancher_mensuel_fraction = minimum_hierarchique_in.plancher_mensuel_fraction_in.clone();
    let mut plancher_mensuel_fraction_avec_treizieme_mois: Decimal;
    plancher_mensuel_fraction_avec_treizieme_mois = minimum_hierarchique_in
        .plancher_mensuel_fraction_avec_treizieme_mois_in
        .clone();
    let mut depart_en_cours_d_annee: bool;
    depart_en_cours_d_annee = minimum_hierarchique_in.depart_en_cours_d_annee_in.clone();
    let mut dernier_mois_de_l_annee: bool;
    dernier_mois_de_l_annee = minimum_hierarchique_in.dernier_mois_de_l_annee_in.clone();
    let mut duree_temps_plein_mensuelle: Option<(Decimal, SourcePosition)>;
    let mut duree_temps_plein_mensuelle__1: Decimal;
    match &horaire_collectif_mensuel {
        None => {
            duree_temps_plein_mensuelle__1 = duree_legale_mensuelle.clone();
        }
        Some(horaire) => {
            let horaire = horaire.clone();
            duree_temps_plein_mensuelle__1 =
                decimal_fr::min(horaire.clone(), duree_legale_mensuelle.clone())?;
        }
    }
    duree_temps_plein_mensuelle = Some((duree_temps_plein_mensuelle__1.clone(), LOC_POS_7));
    let mut rapport_temps_de_travail: Option<(Decimal, SourcePosition)>;
    let mut rapport_temps_de_travail__1: Decimal;
    match &duree_temps_plein_mensuelle {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_10],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            rapport_temps_de_travail__1 = arg.0.clone();
        }
    }
    rapport_temps_de_travail = Some((
        decimal_fr::min(
            rt::o_torat_int(rt::integer_of_i64(1i64))?,
            rt::o_div_rat_rat(
                LOC_POS_9,
                heures_contractuelles_mensuelles.clone(),
                rapport_temps_de_travail__1.clone(),
            )?,
        )?,
        LOC_POS_8,
    ));
    let mut minimum_mensuel_applicable: Option<(Decimal, SourcePosition)>;
    let mut minimum_mensuel_applicable__1: Decimal;
    match &rapport_temps_de_travail {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_12],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            minimum_mensuel_applicable__1 = arg.0.clone();
        }
    }
    minimum_mensuel_applicable = Some((
        rt::o_mult_rat_rat(
            rt::o_torat_mon(minimum_conventionnel.clone())?,
            minimum_mensuel_applicable__1.clone(),
        )?,
        LOC_POS_11,
    ));
    let mut fraction_plancher: Option<(Decimal, SourcePosition)>;
    let mut fraction_plancher__1: Option<(Decimal, SourcePosition)>;
    if treizieme_mois.clone() {
        fraction_plancher__1 = Some((
            plancher_mensuel_fraction_avec_treizieme_mois.clone(),
            LOC_POS_17,
        ));
    } else {
        fraction_plancher__1 = None;
    }
    match &fraction_plancher__1 {
        None => {
            fraction_plancher = Some((plancher_mensuel_fraction.clone(), LOC_POS_16));
        }
        Some(x) => {
            let x = x.clone();
            fraction_plancher = Some(x.clone());
        }
    }
    let mut minimum_annuel_du: Money;
    let mut minimum_annuel_du__1: Decimal;
    match &minimum_mensuel_applicable {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_14],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            minimum_annuel_du__1 = arg.0.clone();
        }
    }
    let mut minimum_annuel_du__2: Option<(Money, SourcePosition)> = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            minimum_annuel_du__1.clone(),
            mois_de_presence.clone(),
        )?)?,
        LOC_POS_13,
    ));
    match &minimum_annuel_du__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            minimum_annuel_du = arg.0.clone();
        }
    }
    let mut plancher_mensuel: Money;
    let mut plancher_mensuel__1: Decimal;
    match &minimum_mensuel_applicable {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_19],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            plancher_mensuel__1 = arg.0.clone();
        }
    }
    let mut plancher_mensuel__2: Decimal;
    match &fraction_plancher {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_20],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            plancher_mensuel__2 = arg.0.clone();
        }
    }
    let mut plancher_mensuel__3: Option<(Money, SourcePosition)> = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            plancher_mensuel__1.clone(),
            plancher_mensuel__2.clone(),
        )?)?,
        LOC_POS_18,
    ));
    match &plancher_mensuel__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            plancher_mensuel = arg.0.clone();
        }
    }
    let mut respect_minimum_annuel: bool;
    let mut respect_minimum_annuel__1: Option<(bool, SourcePosition)> = Some((
        rt::o_gte(
            LOC_POS_15,
            remuneration_annuelle_retenue.clone(),
            minimum_annuel_du.clone(),
        )?,
        LOC_POS_15,
    ));
    match &respect_minimum_annuel__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            respect_minimum_annuel = arg.0.clone();
        }
    }
    let mut respect_plancher_mensuel: bool;
    let mut respect_plancher_mensuel__1: Option<(bool, SourcePosition)> = Some((
        rt::o_gte(
            LOC_POS_21,
            remuneration_mensuelle_retenue.clone(),
            plancher_mensuel.clone(),
        )?,
        LOC_POS_21,
    ));
    match &respect_plancher_mensuel__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            respect_plancher_mensuel = arg.0.clone();
        }
    }
    let mut complement_a_verser: Money;
    let mut complement_a_verser__1: Option<(Money, SourcePosition)>;
    let mut complement_a_verser__2: Option<(Money, SourcePosition)>;
    if (depart_en_cours_d_annee.clone() || dernier_mois_de_l_annee.clone()) {
        complement_a_verser__2 = Some((
            money_fr::max(
                arrondis::zero_euro__valeur()?,
                rt::o_sub_mon_mon(
                    minimum_annuel_du.clone(),
                    remuneration_annuelle_retenue.clone(),
                )?,
            )?,
            LOC_POS_23,
        ));
    } else {
        complement_a_verser__2 = None;
    }
    match &complement_a_verser__2 {
        None => {
            complement_a_verser__1 = Some((arrondis::zero_euro__valeur()?, LOC_POS_22));
        }
        Some(x) => {
            let x = x.clone();
            complement_a_verser__1 = Some(x.clone());
        }
    }
    match &complement_a_verser__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            complement_a_verser = arg.0.clone();
        }
    }
    return Ok(MinimumHierarchique {
        minimum_annuel_du: minimum_annuel_du.clone(),
        plancher_mensuel: plancher_mensuel.clone(),
        respect_minimum_annuel: respect_minimum_annuel.clone(),
        respect_plancher_mensuel: respect_plancher_mensuel.clone(),
        complement_a_verser: complement_a_verser.clone(),
    });
}

/// Accesseur de [minimum_hierarchique] comme valeur de première classe.
pub fn minimum_hierarchique__valeur()
-> Result<Rc<dyn Fn(MinimumHierarchiqueIn) -> Result<MinimumHierarchique>>> {
    Ok(Rc::new(minimum_hierarchique))
}

pub fn garantie_minimale(garantie_minimale_in: GarantieMinimaleIn) -> Result<GarantieMinimale> {
    let mut smic_horaire: Money;
    smic_horaire = garantie_minimale_in.smic_horaire_in.clone();
    let mut duree_legale_mensuelle: Decimal;
    duree_legale_mensuelle = garantie_minimale_in.duree_legale_mensuelle_in.clone();
    let mut minimum_conventionnel: Money;
    minimum_conventionnel = garantie_minimale_in.minimum_conventionnel_in.clone();
    let mut heures_contractuelles_mensuelles: Decimal;
    heures_contractuelles_mensuelles = garantie_minimale_in
        .heures_contractuelles_mensuelles_in
        .clone();
    let mut horaire_collectif_mensuel: Option<Decimal>;
    horaire_collectif_mensuel = garantie_minimale_in.horaire_collectif_mensuel_in.clone();
    let mut salaire_contractuel: Option<Money>;
    salaire_contractuel = garantie_minimale_in.salaire_contractuel_in.clone();
    let mut duree_temps_plein_mensuelle: Option<(Decimal, SourcePosition)>;
    let mut duree_temps_plein_mensuelle__1: Decimal;
    match &horaire_collectif_mensuel {
        None => {
            duree_temps_plein_mensuelle__1 = duree_legale_mensuelle.clone();
        }
        Some(horaire) => {
            let horaire = horaire.clone();
            duree_temps_plein_mensuelle__1 =
                decimal_fr::min(horaire.clone(), duree_legale_mensuelle.clone())?;
        }
    }
    duree_temps_plein_mensuelle = Some((duree_temps_plein_mensuelle__1.clone(), LOC_POS_24));
    let mut smic_mensuel: Option<(Money, SourcePosition)>;
    smic_mensuel = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            rt::o_mult_rat_rat(
                rt::o_torat_mon(smic_horaire.clone())?,
                duree_legale_mensuelle.clone(),
            )?,
            decimal_fr::min(
                rt::o_torat_int(rt::integer_of_i64(1i64))?,
                rt::o_div_rat_rat(
                    LOC_POS_26,
                    heures_contractuelles_mensuelles.clone(),
                    duree_legale_mensuelle.clone(),
                )?,
            )?,
        )?)?,
        LOC_POS_25,
    ));
    let mut minimum_conventionnel_proratise: Option<(Money, SourcePosition)>;
    let mut minimum_conventionnel_proratise__1: Decimal;
    match &duree_temps_plein_mensuelle {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_29],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            minimum_conventionnel_proratise__1 = arg.0.clone();
        }
    }
    minimum_conventionnel_proratise = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            rt::o_torat_mon(minimum_conventionnel.clone())?,
            decimal_fr::min(
                rt::o_torat_int(rt::integer_of_i64(1i64))?,
                rt::o_div_rat_rat(
                    LOC_POS_28,
                    heures_contractuelles_mensuelles.clone(),
                    minimum_conventionnel_proratise__1.clone(),
                )?,
            )?,
        )?)?,
        LOC_POS_27,
    ));
    let mut garantie: Money;
    let mut garantie__1: Option<(Money, SourcePosition)>;
    let mut garantie__2: Option<(Money, SourcePosition)>;
    let mut garantie__3: Option<(Money, SourcePosition)>;
    let mut garantie__4: bool;
    match &salaire_contractuel {
        None => {
            garantie__4 = false;
        }
        Some(salaire) => {
            let salaire = salaire.clone();
            let mut garantie__5: Money;
            match &smic_mensuel {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_36],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    garantie__5 = arg.0.clone();
                }
            }
            let mut garantie__6: Money;
            match &minimum_conventionnel_proratise {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_37],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    garantie__6 = arg.0.clone();
                }
            }
            garantie__4 = rt::o_gt(
                LOC_POS_35,
                salaire.clone(),
                money_fr::max(garantie__5.clone(), garantie__6.clone())?,
            )?;
        }
    }
    if garantie__4.clone() {
        let mut garantie__5: Money;
        match &salaire_contractuel {
            None => match &smic_mensuel {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_39],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    garantie__5 = arg.0.clone();
                }
            },
            Some(salaire) => {
                let salaire = salaire.clone();
                garantie__5 = salaire.clone();
            }
        }
        garantie__3 = Some((garantie__5.clone(), LOC_POS_38));
    } else {
        garantie__3 = None;
    }
    match &garantie__3 {
        None => {
            let mut garantie__5: Money;
            match &minimum_conventionnel_proratise {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_31],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    garantie__5 = arg.0.clone();
                }
            }
            let mut garantie__6: Money;
            match &smic_mensuel {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_33],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    garantie__6 = arg.0.clone();
                }
            }
            if rt::o_gt(LOC_POS_32, garantie__5.clone(), garantie__6.clone())? {
                let mut garantie__7: Money;
                match &minimum_conventionnel_proratise {
                    None => {
                        return Err(rt::Error::new(
                            rt::ErrorKind::NoValue,
                            vec![LOC_POS_34],
                            None,
                        ));
                    }
                    Some(arg) => {
                        let arg = arg.clone();
                        garantie__7 = arg.0.clone();
                    }
                }
                garantie__2 = Some((garantie__7.clone(), LOC_POS_34));
            } else {
                garantie__2 = None;
            }
        }
        Some(x) => {
            let x = x.clone();
            garantie__2 = Some(x.clone());
        }
    }
    match &garantie__2 {
        None => {
            let mut garantie__5: Money;
            match &smic_mensuel {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_30],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    garantie__5 = arg.0.clone();
                }
            }
            garantie__1 = Some((garantie__5.clone(), LOC_POS_30));
        }
        Some(x) => {
            let x = x.clone();
            garantie__1 = Some(x.clone());
        }
    }
    match &garantie__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_5],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            garantie = arg.0.clone();
        }
    }
    let mut source: SourceGarantie;
    let mut source__1: Option<(SourceGarantie, SourcePosition)>;
    let mut source__2: Option<(SourceGarantie, SourcePosition)>;
    let mut source__3: Option<(SourceGarantie, SourcePosition)>;
    let mut source__4: bool;
    match &salaire_contractuel {
        None => {
            source__4 = false;
        }
        Some(salaire) => {
            let salaire = salaire.clone();
            let mut source__5: Money;
            match &smic_mensuel {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_46],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    source__5 = arg.0.clone();
                }
            }
            let mut source__6: Money;
            match &minimum_conventionnel_proratise {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_47],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    source__6 = arg.0.clone();
                }
            }
            source__4 = rt::o_gt(
                LOC_POS_45,
                salaire.clone(),
                money_fr::max(source__5.clone(), source__6.clone())?,
            )?;
        }
    }
    if source__4.clone() {
        source__3 = Some((SourceGarantie::Contrat(()), LOC_POS_48));
    } else {
        source__3 = None;
    }
    match &source__3 {
        None => {
            let mut source__5: Money;
            match &minimum_conventionnel_proratise {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_41],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    source__5 = arg.0.clone();
                }
            }
            let mut source__6: Money;
            match &smic_mensuel {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_43],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    source__6 = arg.0.clone();
                }
            }
            if rt::o_gt(LOC_POS_42, source__5.clone(), source__6.clone())? {
                source__2 = Some((SourceGarantie::Convention(()), LOC_POS_44));
            } else {
                source__2 = None;
            }
        }
        Some(x) => {
            let x = x.clone();
            source__2 = Some(x.clone());
        }
    }
    match &source__2 {
        None => {
            source__1 = Some((SourceGarantie::Loi(()), LOC_POS_40));
        }
        Some(x) => {
            let x = x.clone();
            source__1 = Some(x.clone());
        }
    }
    match &source__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_6],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            source = arg.0.clone();
        }
    }
    return Ok(GarantieMinimale {
        garantie: garantie.clone(),
        source: source.clone(),
    });
}

/// Accesseur de [garantie_minimale] comme valeur de première classe.
pub fn garantie_minimale__valeur()
-> Result<Rc<dyn Fn(GarantieMinimaleIn) -> Result<GarantieMinimale>>> {
    Ok(Rc::new(garantie_minimale))
}
