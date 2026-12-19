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
pub struct PlafondPeriodeIn {
    pub pmss_in: Money,
    pub premier_jour_du_mois_in: Date,
    pub dernier_jour_du_mois_in: Date,
    pub date_debut_contrat_in: Date,
    pub date_fin_contrat_in: Option<Date>,
    pub temps_partiel_in: bool,
    pub option_proratisation_temps_partiel_in: bool,
    pub duree_contractuelle_mensuelle_in: Decimal,
    pub heures_complementaires_in: Decimal,
    pub horaire_collectif_mensuel_in: Option<Decimal>,
    pub duree_legale_mensuelle_in: Decimal,
    pub jours_absence_non_remuneree_in: Decimal,
}

impl CatalaValue for PlafondPeriodeIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PlafondPeriode_in",
            fields: vec![
                ("pmss_in", self.pmss_in.embed()),
                (
                    "premier_jour_du_mois_in",
                    self.premier_jour_du_mois_in.embed(),
                ),
                (
                    "dernier_jour_du_mois_in",
                    self.dernier_jour_du_mois_in.embed(),
                ),
                ("date_debut_contrat_in", self.date_debut_contrat_in.embed()),
                ("date_fin_contrat_in", self.date_fin_contrat_in.embed()),
                ("temps_partiel_in", self.temps_partiel_in.embed()),
                (
                    "option_proratisation_temps_partiel_in",
                    self.option_proratisation_temps_partiel_in.embed(),
                ),
                (
                    "duree_contractuelle_mensuelle_in",
                    self.duree_contractuelle_mensuelle_in.embed(),
                ),
                (
                    "heures_complementaires_in",
                    self.heures_complementaires_in.embed(),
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
                    "jours_absence_non_remuneree_in",
                    self.jours_absence_non_remuneree_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct PlafondPeriode {
    pub rapport_presence: Decimal,
    pub plafond: Money,
}

impl CatalaValue for PlafondPeriode {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PlafondPeriode",
            fields: vec![
                ("rapport_presence", self.rapport_presence.embed()),
                ("plafond", self.plafond.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct AssietteCumuleeIn {
    pub cumul_remuneration_anterieure_in: Money,
    pub remuneration_periode_in: Money,
    pub cumul_plafond_anterieur_in: Money,
    pub plafond_periode_in: Money,
    pub borne_basse_en_plafonds_in: Decimal,
    pub borne_haute_en_plafonds_in: Decimal,
    pub cumul_assiette_anterieure_in: Money,
}

impl CatalaValue for AssietteCumuleeIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "AssietteCumulee_in",
            fields: vec![
                (
                    "cumul_remuneration_anterieure_in",
                    self.cumul_remuneration_anterieure_in.embed(),
                ),
                (
                    "remuneration_periode_in",
                    self.remuneration_periode_in.embed(),
                ),
                (
                    "cumul_plafond_anterieur_in",
                    self.cumul_plafond_anterieur_in.embed(),
                ),
                ("plafond_periode_in", self.plafond_periode_in.embed()),
                (
                    "borne_basse_en_plafonds_in",
                    self.borne_basse_en_plafonds_in.embed(),
                ),
                (
                    "borne_haute_en_plafonds_in",
                    self.borne_haute_en_plafonds_in.embed(),
                ),
                (
                    "cumul_assiette_anterieure_in",
                    self.cumul_assiette_anterieure_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct AssietteCumulee {
    pub assiette_cumulee: Money,
    pub assiette_periode: Money,
}

impl CatalaValue for AssietteCumulee {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "AssietteCumulee",
            fields: vec![
                ("assiette_cumulee", self.assiette_cumulee.embed()),
                ("assiette_periode", self.assiette_periode.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct AssietteCsgCrdsIn {
    pub revenus_activite_in: Money,
    pub elements_sans_reduction_in: Money,
    pub revenus_dans_la_limite_in: Money,
    pub csg_abattement_in: Decimal,
}

impl CatalaValue for AssietteCsgCrdsIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "AssietteCsgCrds_in",
            fields: vec![
                ("revenus_activite_in", self.revenus_activite_in.embed()),
                (
                    "elements_sans_reduction_in",
                    self.elements_sans_reduction_in.embed(),
                ),
                (
                    "revenus_dans_la_limite_in",
                    self.revenus_dans_la_limite_in.embed(),
                ),
                ("csg_abattement_in", self.csg_abattement_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct AssietteCsgCrds {
    pub reduction_frais_professionnels: Money,
    pub assiette: Money,
}

impl CatalaValue for AssietteCsgCrds {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "AssietteCsgCrds",
            fields: vec![
                (
                    "reduction_frais_professionnels",
                    self.reduction_frais_professionnels.embed(),
                ),
                ("assiette", self.assiette.embed()),
            ],
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    55,
    12,
    55,
    28,
    &[
        "Déclarations",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    58,
    12,
    58,
    19,
    &[
        "Déclarations",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    73,
    12,
    73,
    28,
    &[
        "Déclarations",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    74,
    12,
    74,
    28,
    &[
        "Déclarations",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    85,
    12,
    85,
    42,
    &[
        "Déclarations",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    86,
    12,
    86,
    20,
    &[
        "Déclarations",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    114,
    5,
    114,
    61,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    114,
    5,
    114,
    76,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    114,
    6,
    114,
    51,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    117,
    5,
    117,
    57,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    120,
    5,
    122,
    37,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    125,
    5,
    126,
    64,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    125,
    8,
    125,
    18,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    125,
    8,
    125,
    33,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    125,
    21,
    125,
    33,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    126,
    11,
    126,
    49,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    126,
    12,
    126,
    39,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    126,
    13,
    126,
    23,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    126,
    26,
    126,
    38,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    128,
    38,
    128,
    52,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    128,
    38,
    128,
    68,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    128,
    55,
    128,
    68,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    130,
    3,
    130,
    55,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    130,
    13,
    130,
    55,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    131,
    3,
    131,
    57,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    131,
    13,
    131,
    57,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    182,
    5,
    184,
    39,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    187,
    43,
    187,
    55,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    193,
    5,
    196,
    39,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    195,
    7,
    196,
    39,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    196,
    11,
    196,
    38,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_31: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    199,
    5,
    199,
    67,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_32: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    199,
    6,
    199,
    20,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_33: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    199,
    54,
    199,
    67,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_34: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    201,
    3,
    201,
    56,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_35: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    201,
    13,
    201,
    56,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_36: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    202,
    3,
    202,
    58,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_37: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    202,
    13,
    202,
    58,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_38: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    202,
    44,
    202,
    58,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_39: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    205,
    5,
    206,
    69,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_40: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    206,
    28,
    206,
    44,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_41: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    206,
    47,
    206,
    68,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_42: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    232,
    5,
    232,
    70,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_43: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    235,
    5,
    235,
    59,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_44: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    238,
    5,
    242,
    23,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_45: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    238,
    29,
    238,
    42,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_46: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    239,
    29,
    239,
    42,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_47: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    241,
    66,
    241,
    84,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_48: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    245,
    5,
    245,
    49,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_49: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    247,
    3,
    247,
    52,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_50: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    247,
    13,
    247,
    52,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_51: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    248,
    3,
    248,
    63,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_52: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    248,
    13,
    248,
    63,
    &[
        "Article R242-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_53: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    278,
    5,
    279,
    61,
    &[
        "Article L136-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

const LOC_POS_54: SourcePosition = SourcePosition::new(
    "legal/assiettes.catala_fr",
    282,
    5,
    282,
    80,
    &[
        "Article L136-2",
        "Code de la sécurité sociale",
        "Assiettes des cotisations : plafond de la sécurité sociale et tranches",
    ],
);

pub fn plafond_periode(plafond_periode_in: PlafondPeriodeIn) -> Result<PlafondPeriode> {
    plafond_periode__trace(plafond_periode_in, &rt::PuitsMuet)
}

/// Variante de [plafond_periode] qui envoie ses traces (debug_print) au puits donné.
pub fn plafond_periode__trace(
    plafond_periode_in: PlafondPeriodeIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<PlafondPeriode> {
    let mut pmss: Money;
    pmss = plafond_periode_in.pmss_in.clone();
    let mut premier_jour_du_mois: Date;
    premier_jour_du_mois = plafond_periode_in.premier_jour_du_mois_in.clone();
    let mut dernier_jour_du_mois: Date;
    dernier_jour_du_mois = plafond_periode_in.dernier_jour_du_mois_in.clone();
    let mut date_debut_contrat: Date;
    date_debut_contrat = plafond_periode_in.date_debut_contrat_in.clone();
    let mut date_fin_contrat: Option<Date>;
    date_fin_contrat = plafond_periode_in.date_fin_contrat_in.clone();
    let mut temps_partiel: bool;
    temps_partiel = plafond_periode_in.temps_partiel_in.clone();
    let mut option_proratisation_temps_partiel: bool;
    option_proratisation_temps_partiel = plafond_periode_in
        .option_proratisation_temps_partiel_in
        .clone();
    let mut duree_contractuelle_mensuelle: Decimal;
    duree_contractuelle_mensuelle = plafond_periode_in.duree_contractuelle_mensuelle_in.clone();
    let mut heures_complementaires: Decimal;
    heures_complementaires = plafond_periode_in.heures_complementaires_in.clone();
    let mut horaire_collectif_mensuel: Option<Decimal>;
    horaire_collectif_mensuel = plafond_periode_in.horaire_collectif_mensuel_in.clone();
    let mut duree_legale_mensuelle: Decimal;
    duree_legale_mensuelle = plafond_periode_in.duree_legale_mensuelle_in.clone();
    let mut jours_absence_non_remuneree: Decimal;
    jours_absence_non_remuneree = plafond_periode_in.jours_absence_non_remuneree_in.clone();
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
    duree_temps_plein_mensuelle = Some((duree_temps_plein_mensuelle__1.clone(), LOC_POS_26));
    let mut jours_du_mois: Option<(Decimal, SourcePosition)>;
    jours_du_mois = Some((
        rt::o_add_rat_rat(
            rt::o_div_dur_dur(
                LOC_POS_6,
                rt::o_sub_dat_dat(
                    LOC_POS_8,
                    dernier_jour_du_mois.clone(),
                    premier_jour_du_mois.clone(),
                )?,
                Duration::new(0, 0, 1),
            )?,
            rt::o_torat_int(rt::integer_of_i64(1i64))?,
        )?,
        LOC_POS_7,
    ));
    let mut debut_emploi: Option<(Date, SourcePosition)>;
    debut_emploi = Some((
        date_fr::max(premier_jour_du_mois.clone(), date_debut_contrat.clone())?,
        LOC_POS_9,
    ));
    let mut fin_emploi: Option<(Date, SourcePosition)>;
    let mut fin_emploi__1: Date;
    match &date_fin_contrat {
        None => {
            fin_emploi__1 = dernier_jour_du_mois.clone();
        }
        Some(fin) => {
            let fin = fin.clone();
            fin_emploi__1 = date_fr::min(dernier_jour_du_mois.clone(), fin.clone())?;
        }
    }
    fin_emploi = Some((fin_emploi__1.clone(), LOC_POS_10));
    let mut jours_d_emploi: Option<(Decimal, SourcePosition)>;
    let mut jours_d_emploi__1: Decimal;
    let mut jours_d_emploi__2: Date;
    match &fin_emploi {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_12],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_d_emploi__2 = arg.0.clone();
        }
    }
    let mut jours_d_emploi__3: Date;
    match &debut_emploi {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_14],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_d_emploi__3 = arg.0.clone();
        }
    }
    if rt::o_lt(
        LOC_POS_13,
        jours_d_emploi__2.clone(),
        jours_d_emploi__3.clone(),
    )? {
        jours_d_emploi__1 = rt::o_torat_int(rt::integer_of_i64(0i64))?;
    } else {
        let mut jours_d_emploi__4: Date;
        match &fin_emploi {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_17],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_d_emploi__4 = arg.0.clone();
            }
        }
        let mut jours_d_emploi__5: Date;
        match &debut_emploi {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_18],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_d_emploi__5 = arg.0.clone();
            }
        }
        jours_d_emploi__1 = rt::o_add_rat_rat(
            rt::o_div_dur_dur(
                LOC_POS_15,
                rt::o_sub_dat_dat(
                    LOC_POS_16,
                    jours_d_emploi__4.clone(),
                    jours_d_emploi__5.clone(),
                )?,
                Duration::new(0, 0, 1),
            )?,
            rt::o_torat_int(rt::integer_of_i64(1i64))?,
        )?;
    }
    jours_d_emploi = Some((jours_d_emploi__1.clone(), LOC_POS_11));
    let mut rapport_presence: Decimal;
    let mut rapport_presence__1: Decimal;
    match &jours_d_emploi {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_19],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            rapport_presence__1 = arg.0.clone();
        }
    }
    let mut rapport_presence__2: Decimal;
    match &jours_du_mois {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_21],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            rapport_presence__2 = arg.0.clone();
        }
    }
    let mut rapport_presence__3: Option<(Decimal, SourcePosition)> = Some((
        rt::o_div_rat_rat(
            LOC_POS_20,
            rapport_presence__1.clone(),
            rapport_presence__2.clone(),
        )?,
        LOC_POS_20,
    ));
    match &rapport_presence__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            rapport_presence = arg.0.clone();
        }
    }
    let mut rapport_remunere: Option<(Decimal, SourcePosition)>;
    let mut rapport_remunere__1: Decimal;
    match &jours_d_emploi {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_32],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            rapport_remunere__1 = arg.0.clone();
        }
    }
    let mut rapport_remunere__2: Decimal;
    match &jours_du_mois {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_33],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            rapport_remunere__2 = arg.0.clone();
        }
    }
    rapport_remunere = Some((
        rt::o_div_rat_rat(
            LOC_POS_31,
            rt::o_sub_rat_rat(
                rapport_remunere__1.clone(),
                jours_absence_non_remuneree.clone(),
            )?,
            rapport_remunere__2.clone(),
        )?,
        LOC_POS_31,
    ));
    let mut rapport_temps_partiel: Option<(Decimal, SourcePosition)>;
    let mut rapport_temps_partiel__1: Option<(Decimal, SourcePosition)>;
    if (temps_partiel.clone() && option_proratisation_temps_partiel.clone()) {
        let mut rapport_temps_partiel__2: Decimal;
        match &duree_temps_plein_mensuelle {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_30],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                rapport_temps_partiel__2 = arg.0.clone();
            }
        }
        rapport_temps_partiel__1 = Some((
            decimal_fr::min(
                rt::o_torat_int(rt::integer_of_i64(1i64))?,
                rt::o_div_rat_rat(
                    LOC_POS_29,
                    rt::o_add_rat_rat(
                        duree_contractuelle_mensuelle.clone(),
                        heures_complementaires.clone(),
                    )?,
                    rapport_temps_partiel__2.clone(),
                )?,
            )?,
            LOC_POS_28,
        ));
    } else {
        rapport_temps_partiel__1 = None;
    }
    match &rapport_temps_partiel__1 {
        None => {
            rapport_temps_partiel = Some((rt::o_torat_int(rt::integer_of_i64(1i64))?, LOC_POS_27));
        }
        Some(x) => {
            let x = x.clone();
            rapport_temps_partiel = Some(x.clone());
        }
    }
    let mut plafond: Money;
    let mut plafond__1: Decimal;
    match &rapport_remunere {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_40],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            plafond__1 = arg.0.clone();
        }
    }
    let mut plafond__2: Decimal;
    match &rapport_temps_partiel {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_41],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            plafond__2 = arg.0.clone();
        }
    }
    let mut plafond__3: Option<(Money, SourcePosition)> = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            rt::o_mult_rat_rat(rt::o_torat_mon(pmss.clone())?, plafond__1.clone())?,
            plafond__2.clone(),
        )?)?,
        LOC_POS_39,
    ));
    match &plafond__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            plafond = arg.0.clone();
        }
    }
    if (!rt::o_lte(
        LOC_POS_23,
        date_debut_contrat.clone(),
        dernier_jour_du_mois.clone(),
    )?) {
        let _ = rt::debug_print(__puits, "date_debut_contrat", &date_debut_contrat.clone());
        let _ = rt::debug_print(
            __puits,
            "dernier_jour_du_mois",
            &dernier_jour_du_mois.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_22],
            None,
        ));
    }
    if (!rt::o_lte(
        LOC_POS_25,
        premier_jour_du_mois.clone(),
        dernier_jour_du_mois.clone(),
    )?) {
        let _ = rt::debug_print(
            __puits,
            "dernier_jour_du_mois",
            &dernier_jour_du_mois.clone(),
        );
        let _ = rt::debug_print(
            __puits,
            "premier_jour_du_mois",
            &premier_jour_du_mois.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_24],
            None,
        ));
    }
    if (!rt::o_gte(
        LOC_POS_35,
        jours_absence_non_remuneree.clone(),
        rt::o_torat_int(rt::integer_of_i64(0i64))?,
    )?) {
        let _ = rt::debug_print(
            __puits,
            "jours_absence_non_remuneree",
            &jours_absence_non_remuneree.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_34],
            None,
        ));
    }
    let mut plafond_periode__1: Decimal;
    match &jours_d_emploi {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_38],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            plafond_periode__1 = arg.0.clone();
        }
    }
    if (!rt::o_lte(
        LOC_POS_37,
        jours_absence_non_remuneree.clone(),
        plafond_periode__1.clone(),
    )?) {
        let _ = rt::debug_print(__puits, "jours_d_emploi", &jours_d_emploi.clone());
        let _ = rt::debug_print(
            __puits,
            "jours_absence_non_remuneree",
            &jours_absence_non_remuneree.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_36],
            None,
        ));
    }
    return Ok(PlafondPeriode {
        rapport_presence: rapport_presence.clone(),
        plafond: plafond.clone(),
    });
}

/// Accesseur de [plafond_periode] comme valeur de première classe.
pub fn plafond_periode__valeur() -> Result<Rc<dyn Fn(PlafondPeriodeIn) -> Result<PlafondPeriode>>> {
    Ok(Rc::new(plafond_periode))
}

pub fn assiette_cumulee(assiette_cumulee_in: AssietteCumuleeIn) -> Result<AssietteCumulee> {
    assiette_cumulee__trace(assiette_cumulee_in, &rt::PuitsMuet)
}

/// Variante de [assiette_cumulee] qui envoie ses traces (debug_print) au puits donné.
pub fn assiette_cumulee__trace(
    assiette_cumulee_in: AssietteCumuleeIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<AssietteCumulee> {
    let mut cumul_remuneration_anterieure: Money;
    cumul_remuneration_anterieure = assiette_cumulee_in.cumul_remuneration_anterieure_in.clone();
    let mut remuneration_periode: Money;
    remuneration_periode = assiette_cumulee_in.remuneration_periode_in.clone();
    let mut cumul_plafond_anterieur: Money;
    cumul_plafond_anterieur = assiette_cumulee_in.cumul_plafond_anterieur_in.clone();
    let mut plafond_periode__1: Money;
    plafond_periode__1 = assiette_cumulee_in.plafond_periode_in.clone();
    let mut borne_basse_en_plafonds: Decimal;
    borne_basse_en_plafonds = assiette_cumulee_in.borne_basse_en_plafonds_in.clone();
    let mut borne_haute_en_plafonds: Decimal;
    borne_haute_en_plafonds = assiette_cumulee_in.borne_haute_en_plafonds_in.clone();
    let mut cumul_assiette_anterieure: Money;
    cumul_assiette_anterieure = assiette_cumulee_in.cumul_assiette_anterieure_in.clone();
    let mut cumul_remuneration: Option<(Decimal, SourcePosition)>;
    cumul_remuneration = Some((
        rt::o_torat_mon(rt::o_add_mon_mon(
            cumul_remuneration_anterieure.clone(),
            remuneration_periode.clone(),
        )?)?,
        LOC_POS_42,
    ));
    let mut cumul_plafond: Option<(Decimal, SourcePosition)>;
    cumul_plafond = Some((
        rt::o_torat_mon(rt::o_add_mon_mon(
            cumul_plafond_anterieur.clone(),
            plafond_periode__1.clone(),
        )?)?,
        LOC_POS_43,
    ));
    let mut assiette_cumulee__1: Money;
    let mut borne_basse: Decimal;
    let mut borne_basse__1: Decimal;
    match &cumul_plafond {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_45],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            borne_basse__1 = arg.0.clone();
        }
    }
    borne_basse = rt::o_mult_rat_rat(borne_basse__1.clone(), borne_basse_en_plafonds.clone())?;
    let mut borne_haute: Decimal;
    let mut borne_haute__1: Decimal;
    match &cumul_plafond {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_46],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            borne_haute__1 = arg.0.clone();
        }
    }
    borne_haute = rt::o_mult_rat_rat(borne_haute__1.clone(), borne_haute_en_plafonds.clone())?;
    let mut assiette_cumulee__2: Decimal;
    match &cumul_remuneration {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_47],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette_cumulee__2 = arg.0.clone();
        }
    }
    let mut assiette_cumulee__3: Option<(Money, SourcePosition)> = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_sub_rat_rat(
            decimal_fr::min(
                borne_haute.clone(),
                decimal_fr::max(borne_basse.clone(), assiette_cumulee__2.clone())?,
            )?,
            borne_basse.clone(),
        )?)?,
        LOC_POS_44,
    ));
    match &assiette_cumulee__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette_cumulee__1 = arg.0.clone();
        }
    }
    let mut assiette_periode: Money;
    let mut assiette_periode__1: Option<(Money, SourcePosition)> = Some((
        rt::o_sub_mon_mon(
            assiette_cumulee__1.clone(),
            cumul_assiette_anterieure.clone(),
        )?,
        LOC_POS_48,
    ));
    match &assiette_periode__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette_periode = arg.0.clone();
        }
    }
    if (!rt::o_gte(
        LOC_POS_50,
        borne_basse_en_plafonds.clone(),
        rt::o_torat_int(rt::integer_of_i64(0i64))?,
    )?) {
        let _ = rt::debug_print(
            __puits,
            "borne_basse_en_plafonds",
            &borne_basse_en_plafonds.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_49],
            None,
        ));
    }
    if (!rt::o_gte(
        LOC_POS_52,
        borne_haute_en_plafonds.clone(),
        borne_basse_en_plafonds.clone(),
    )?) {
        let _ = rt::debug_print(
            __puits,
            "borne_haute_en_plafonds",
            &borne_haute_en_plafonds.clone(),
        );
        let _ = rt::debug_print(
            __puits,
            "borne_basse_en_plafonds",
            &borne_basse_en_plafonds.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_51],
            None,
        ));
    }
    return Ok(AssietteCumulee {
        assiette_cumulee: assiette_cumulee__1.clone(),
        assiette_periode: assiette_periode.clone(),
    });
}

/// Accesseur de [assiette_cumulee] comme valeur de première classe.
pub fn assiette_cumulee__valeur() -> Result<Rc<dyn Fn(AssietteCumuleeIn) -> Result<AssietteCumulee>>>
{
    Ok(Rc::new(assiette_cumulee))
}

pub fn assiette_csg_crds(assiette_csg_crds_in: AssietteCsgCrdsIn) -> Result<AssietteCsgCrds> {
    let mut revenus_activite: Money;
    revenus_activite = assiette_csg_crds_in.revenus_activite_in.clone();
    let mut elements_sans_reduction: Money;
    elements_sans_reduction = assiette_csg_crds_in.elements_sans_reduction_in.clone();
    let mut revenus_dans_la_limite: Money;
    revenus_dans_la_limite = assiette_csg_crds_in.revenus_dans_la_limite_in.clone();
    let mut csg_abattement: Decimal;
    csg_abattement = assiette_csg_crds_in.csg_abattement_in.clone();
    let mut reduction_frais_professionnels: Money;
    let mut reduction_frais_professionnels__1: Option<(Money, SourcePosition)> = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            rt::o_torat_mon(revenus_dans_la_limite.clone())?,
            csg_abattement.clone(),
        )?)?,
        LOC_POS_53,
    ));
    match &reduction_frais_professionnels__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            reduction_frais_professionnels = arg.0.clone();
        }
    }
    let mut assiette: Money;
    let mut assiette__1: Option<(Money, SourcePosition)> = Some((
        rt::o_add_mon_mon(
            rt::o_sub_mon_mon(
                revenus_activite.clone(),
                reduction_frais_professionnels.clone(),
            )?,
            elements_sans_reduction.clone(),
        )?,
        LOC_POS_54,
    ));
    match &assiette__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_5],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette = arg.0.clone();
        }
    }
    return Ok(AssietteCsgCrds {
        reduction_frais_professionnels: reduction_frais_professionnels.clone(),
        assiette: assiette.clone(),
    });
}

/// Accesseur de [assiette_csg_crds] comme valeur de première classe.
pub fn assiette_csg_crds__valeur()
-> Result<Rc<dyn Fn(AssietteCsgCrdsIn) -> Result<AssietteCsgCrds>>> {
    Ok(Rc::new(assiette_csg_crds))
}
