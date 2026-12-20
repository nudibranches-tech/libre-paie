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
use crate::assiettes;
use crate::cotisations;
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
pub struct TauxPrevoyance {
    pub salarial_tranche_1: Decimal,
    pub patronal_tranche_1: Decimal,
    pub salarial_tranche_2: Decimal,
    pub patronal_tranche_2: Decimal,
}

impl CatalaValue for TauxPrevoyance {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "TauxPrevoyance",
            fields: vec![
                ("salarial_tranche_1", self.salarial_tranche_1.embed()),
                ("patronal_tranche_1", self.patronal_tranche_1.embed()),
                ("salarial_tranche_2", self.salarial_tranche_2.embed()),
                ("patronal_tranche_2", self.patronal_tranche_2.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct LimitesProtectionSociale {
    pub sante_part_employeur_minimale: Decimal,
    pub prevoyance_cadre_taux_employeur_minimal: Decimal,
    pub exclusion_fraction_plafond: Decimal,
    pub exclusion_fraction_remuneration: Decimal,
    pub exclusion_plafond_fraction: Decimal,
    pub deduction_fraction_plafond: Decimal,
    pub deduction_fraction_remuneration: Decimal,
    pub deduction_plafond_fraction: Decimal,
    pub deduction_plafond_multiple: Decimal,
}

impl CatalaValue for LimitesProtectionSociale {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "LimitesProtectionSociale",
            fields: vec![
                (
                    "sante_part_employeur_minimale",
                    self.sante_part_employeur_minimale.embed(),
                ),
                (
                    "prevoyance_cadre_taux_employeur_minimal",
                    self.prevoyance_cadre_taux_employeur_minimal.embed(),
                ),
                (
                    "exclusion_fraction_plafond",
                    self.exclusion_fraction_plafond.embed(),
                ),
                (
                    "exclusion_fraction_remuneration",
                    self.exclusion_fraction_remuneration.embed(),
                ),
                (
                    "exclusion_plafond_fraction",
                    self.exclusion_plafond_fraction.embed(),
                ),
                (
                    "deduction_fraction_plafond",
                    self.deduction_fraction_plafond.embed(),
                ),
                (
                    "deduction_fraction_remuneration",
                    self.deduction_fraction_remuneration.embed(),
                ),
                (
                    "deduction_plafond_fraction",
                    self.deduction_plafond_fraction.embed(),
                ),
                (
                    "deduction_plafond_multiple",
                    self.deduction_plafond_multiple.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct ProtectionSocialeComplementaireIn {
    pub categorie_in: CategoriePrevoyance,
    pub convention_syntec_applicable_in: bool,
    pub assujetti_forfait_social_in: bool,
    pub remuneration_brute_in: Money,
    pub plafond_periode_in: Money,
    pub assiette_tranche_1_in: Money,
    pub assiette_tranche_2_in: Money,
    pub taux_prevoyance_in: TauxPrevoyance,
    pub sante_cotisation_salariale_in: Money,
    pub sante_cotisation_patronale_in: Money,
    pub prevoyance_part_salariale_maximale_in: Option<Decimal>,
    pub forfait_social_taux_in: Decimal,
    pub limites_in: LimitesProtectionSociale,
}

impl CatalaValue for ProtectionSocialeComplementaireIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ProtectionSocialeComplementaire_in",
            fields: vec![
                ("categorie_in", self.categorie_in.embed()),
                (
                    "convention_syntec_applicable_in",
                    self.convention_syntec_applicable_in.embed(),
                ),
                (
                    "assujetti_forfait_social_in",
                    self.assujetti_forfait_social_in.embed(),
                ),
                ("remuneration_brute_in", self.remuneration_brute_in.embed()),
                ("plafond_periode_in", self.plafond_periode_in.embed()),
                ("assiette_tranche_1_in", self.assiette_tranche_1_in.embed()),
                ("assiette_tranche_2_in", self.assiette_tranche_2_in.embed()),
                ("taux_prevoyance_in", self.taux_prevoyance_in.embed()),
                (
                    "sante_cotisation_salariale_in",
                    self.sante_cotisation_salariale_in.embed(),
                ),
                (
                    "sante_cotisation_patronale_in",
                    self.sante_cotisation_patronale_in.embed(),
                ),
                (
                    "prevoyance_part_salariale_maximale_in",
                    self.prevoyance_part_salariale_maximale_in.embed(),
                ),
                (
                    "forfait_social_taux_in",
                    self.forfait_social_taux_in.embed(),
                ),
                ("limites_in", self.limites_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct ProtectionSocialeComplementaire {
    pub prevoyance_tranche_1: cotisations::LigneCotisation,
    pub prevoyance_tranche_2: cotisations::LigneCotisation,
    pub forfait_social: cotisations::LigneCotisation,
    pub total_salarial: Money,
    pub total_patronal: Money,
    pub part_patronale_frais_de_sante: Money,
    pub sante_couverture_presente: bool,
    pub sante_part_employeur_respectee: bool,
    pub prevoyance_regime_branche_present: bool,
    pub prevoyance_part_salariale_respectee: bool,
    pub prevoyance_cadre_minimum_respecte: bool,
    pub dans_limite_exclusion_assiette: bool,
    pub dans_limite_deduction_impot: bool,
}

impl CatalaValue for ProtectionSocialeComplementaire {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ProtectionSocialeComplementaire",
            fields: vec![
                ("prevoyance_tranche_1", self.prevoyance_tranche_1.embed()),
                ("prevoyance_tranche_2", self.prevoyance_tranche_2.embed()),
                ("forfait_social", self.forfait_social.embed()),
                ("total_salarial", self.total_salarial.embed()),
                ("total_patronal", self.total_patronal.embed()),
                (
                    "part_patronale_frais_de_sante",
                    self.part_patronale_frais_de_sante.embed(),
                ),
                (
                    "sante_couverture_presente",
                    self.sante_couverture_presente.embed(),
                ),
                (
                    "sante_part_employeur_respectee",
                    self.sante_part_employeur_respectee.embed(),
                ),
                (
                    "prevoyance_regime_branche_present",
                    self.prevoyance_regime_branche_present.embed(),
                ),
                (
                    "prevoyance_part_salariale_respectee",
                    self.prevoyance_part_salariale_respectee.embed(),
                ),
                (
                    "prevoyance_cadre_minimum_respecte",
                    self.prevoyance_cadre_minimum_respecte.embed(),
                ),
                (
                    "dans_limite_exclusion_assiette",
                    self.dans_limite_exclusion_assiette.embed(),
                ),
                (
                    "dans_limite_deduction_impot",
                    self.dans_limite_deduction_impot.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub enum CategoriePrevoyance {
    Cadre(()),
    NonCadre(()),
}

impl CatalaValue for CategoriePrevoyance {
    fn embed(&self) -> Value {
        match self {
            CategoriePrevoyance::Cadre(x) => Value::Enum {
                name: "CategoriePrevoyance",
                index: 0,
                constructor: "Cadre",
                payload: {
                    let _ = x;
                    None
                },
            },
            CategoriePrevoyance::NonCadre(x) => Value::Enum {
                name: "CategoriePrevoyance",
                index: 1,
                constructor: "NonCadre",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    103,
    12,
    103,
    32,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    104,
    12,
    104,
    32,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    105,
    12,
    105,
    26,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    106,
    12,
    106,
    26,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    107,
    12,
    107,
    26,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    108,
    12,
    108,
    41,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    110,
    12,
    110,
    37,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    111,
    12,
    111,
    42,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    112,
    12,
    112,
    45,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    113,
    12,
    113,
    47,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    114,
    12,
    114,
    45,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    115,
    12,
    115,
    42,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    116,
    12,
    116,
    39,
    &[
        "Déclarations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    155,
    5,
    157,
    61,
    &[
        "Accord Syntec du 27 mars 1997 relatif à la prévoyance, annexe, article 2",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    160,
    5,
    162,
    61,
    &[
        "Accord Syntec du 27 mars 1997 relatif à la prévoyance, annexe, article 2",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    165,
    5,
    165,
    82,
    &[
        "Accord Syntec du 27 mars 1997 relatif à la prévoyance, annexe, article 2",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    168,
    5,
    168,
    82,
    &[
        "Accord Syntec du 27 mars 1997 relatif à la prévoyance, annexe, article 2",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    184,
    5,
    188,
    15,
    &[
        "Accord Syntec du 27 mars 1997, article 1er",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    186,
    7,
    187,
    23,
    &[
        "Accord Syntec du 27 mars 1997, article 1er",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    191,
    5,
    199,
    15,
    &[
        "Accord Syntec du 27 mars 1997, article 1er",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    195,
    9,
    197,
    29,
    &[
        "Accord Syntec du 27 mars 1997, article 1er",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    195,
    20,
    195,
    45,
    &[
        "Accord Syntec du 27 mars 1997, article 1er",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    196,
    27,
    196,
    52,
    &[
        "Accord Syntec du 27 mars 1997, article 1er",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    196,
    55,
    196,
    80,
    &[
        "Accord Syntec du 27 mars 1997, article 1er",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    226,
    5,
    230,
    23,
    &[
        "Accord national interprofessionnel du 17 novembre 2017, articles 2.1 et 2.2",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    228,
    7,
    229,
    59,
    &[
        "Accord national interprofessionnel du 17 novembre 2017, articles 2.1 et 2.2",
        "Prévoyance",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    258,
    5,
    258,
    60,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    261,
    5,
    261,
    16,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    261,
    5,
    261,
    37,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    264,
    5,
    265,
    74,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    265,
    22,
    265,
    33,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_31: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    267,
    51,
    267,
    77,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_32: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    270,
    5,
    270,
    30,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_33: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    270,
    5,
    270,
    59,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_34: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    273,
    5,
    273,
    30,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_35: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    273,
    5,
    273,
    59,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_36: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    275,
    3,
    275,
    61,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_37: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    275,
    13,
    275,
    61,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_38: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    276,
    3,
    276,
    61,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_39: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    276,
    13,
    276,
    61,
    &[
        "Accord Syntec du 7 octobre 2015 relatif à la complémentaire santé, article 1.1.5",
        "Frais de santé",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_40: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    314,
    5,
    319,
    79,
    &[
        "Code de la sécurité sociale, article D242-1",
        "Exclusion de l'assiette des cotisations",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_41: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    342,
    5,
    348,
    50,
    &[
        "Code général des impôts, article 83",
        "Déduction du revenu imposable",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_42: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    342,
    34,
    342,
    59,
    &[
        "Code général des impôts, article 83",
        "Déduction du revenu imposable",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

const LOC_POS_43: SourcePosition = SourcePosition::new(
    "legal/protection_sociale.catala_fr",
    377,
    5,
    379,
    34,
    &[
        "Code de la sécurité sociale, article L137-16",
        "Forfait social",
        "Protection sociale complémentaire : prévoyance, frais de santé, forfait social",
    ],
);

pub fn protection_sociale_complementaire(
    protection_sociale_complementaire_in: ProtectionSocialeComplementaireIn,
) -> Result<ProtectionSocialeComplementaire> {
    protection_sociale_complementaire__trace(protection_sociale_complementaire_in, &rt::PuitsMuet)
}

/// Variante de [protection_sociale_complementaire] qui envoie ses traces (debug_print) au puits donné.
pub fn protection_sociale_complementaire__trace(
    protection_sociale_complementaire_in: ProtectionSocialeComplementaireIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<ProtectionSocialeComplementaire> {
    let mut categorie: CategoriePrevoyance;
    categorie = protection_sociale_complementaire_in.categorie_in.clone();
    let mut convention_syntec_applicable: bool;
    convention_syntec_applicable = protection_sociale_complementaire_in
        .convention_syntec_applicable_in
        .clone();
    let mut assujetti_forfait_social: bool;
    assujetti_forfait_social = protection_sociale_complementaire_in
        .assujetti_forfait_social_in
        .clone();
    let mut remuneration_brute: Money;
    remuneration_brute = protection_sociale_complementaire_in
        .remuneration_brute_in
        .clone();
    let mut plafond_periode: Money;
    plafond_periode = protection_sociale_complementaire_in
        .plafond_periode_in
        .clone();
    let mut assiette_tranche_1: Money;
    assiette_tranche_1 = protection_sociale_complementaire_in
        .assiette_tranche_1_in
        .clone();
    let mut assiette_tranche_2: Money;
    assiette_tranche_2 = protection_sociale_complementaire_in
        .assiette_tranche_2_in
        .clone();
    let mut taux_prevoyance: TauxPrevoyance;
    taux_prevoyance = protection_sociale_complementaire_in
        .taux_prevoyance_in
        .clone();
    let mut sante_cotisation_salariale: Money;
    sante_cotisation_salariale = protection_sociale_complementaire_in
        .sante_cotisation_salariale_in
        .clone();
    let mut sante_cotisation_patronale: Money;
    sante_cotisation_patronale = protection_sociale_complementaire_in
        .sante_cotisation_patronale_in
        .clone();
    let mut prevoyance_part_salariale_maximale: Option<Decimal>;
    prevoyance_part_salariale_maximale = protection_sociale_complementaire_in
        .prevoyance_part_salariale_maximale_in
        .clone();
    let mut forfait_social_taux: Decimal;
    forfait_social_taux = protection_sociale_complementaire_in
        .forfait_social_taux_in
        .clone();
    let mut limites: LimitesProtectionSociale;
    limites = protection_sociale_complementaire_in.limites_in.clone();
    let mut total_sante: Option<(Money, SourcePosition)>;
    total_sante = Some((
        rt::o_add_mon_mon(
            sante_cotisation_salariale.clone(),
            sante_cotisation_patronale.clone(),
        )?,
        LOC_POS_26,
    ));
    let mut prevoyance_tranche_1: cotisations::LigneCotisation;
    let mut prevoyance_tranche_1__1: Option<(cotisations::LigneCotisation, SourcePosition)> =
        Some((
            cotisations::ligne(
                assiette_tranche_1.clone(),
                taux_prevoyance.salarial_tranche_1.clone(),
                assiette_tranche_1.clone(),
                taux_prevoyance.patronal_tranche_1.clone(),
            )?,
            LOC_POS_13,
        ));
    match &prevoyance_tranche_1__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            prevoyance_tranche_1 = arg.0.clone();
        }
    }
    let mut prevoyance_tranche_2: cotisations::LigneCotisation;
    let mut prevoyance_tranche_2__1: Option<(cotisations::LigneCotisation, SourcePosition)> =
        Some((
            cotisations::ligne(
                assiette_tranche_2.clone(),
                taux_prevoyance.salarial_tranche_2.clone(),
                assiette_tranche_2.clone(),
                taux_prevoyance.patronal_tranche_2.clone(),
            )?,
            LOC_POS_14,
        ));
    match &prevoyance_tranche_2__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            prevoyance_tranche_2 = arg.0.clone();
        }
    }
    let mut total_prevoyance_salarial: Option<(Money, SourcePosition)>;
    total_prevoyance_salarial = Some((
        rt::o_add_mon_mon(
            prevoyance_tranche_1.montant_salarial.clone(),
            prevoyance_tranche_2.montant_salarial.clone(),
        )?,
        LOC_POS_15,
    ));
    let mut total_prevoyance_patronal: Option<(Money, SourcePosition)>;
    total_prevoyance_patronal = Some((
        rt::o_add_mon_mon(
            prevoyance_tranche_1.montant_patronal.clone(),
            prevoyance_tranche_2.montant_patronal.clone(),
        )?,
        LOC_POS_16,
    ));
    let mut total_salarial: Money;
    let mut total_salarial__1: Money;
    match &total_prevoyance_salarial {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_32],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            total_salarial__1 = arg.0.clone();
        }
    }
    let mut total_salarial__2: Option<(Money, SourcePosition)> = Some((
        rt::o_add_mon_mon(
            total_salarial__1.clone(),
            sante_cotisation_salariale.clone(),
        )?,
        LOC_POS_33,
    ));
    match &total_salarial__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            total_salarial = arg.0.clone();
        }
    }
    let mut total_patronal: Money;
    let mut total_patronal__1: Money;
    match &total_prevoyance_patronal {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_34],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            total_patronal__1 = arg.0.clone();
        }
    }
    let mut total_patronal__2: Option<(Money, SourcePosition)> = Some((
        rt::o_add_mon_mon(
            total_patronal__1.clone(),
            sante_cotisation_patronale.clone(),
        )?,
        LOC_POS_35,
    ));
    match &total_patronal__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            total_patronal = arg.0.clone();
        }
    }
    let mut forfait_social: cotisations::LigneCotisation;
    let mut forfait_social__1: cotisations::LigneCotisation;
    if assujetti_forfait_social.clone() {
        forfait_social__1 =
            cotisations::ligne_patronale(total_patronal.clone(), forfait_social_taux.clone())?;
    } else {
        forfait_social__1 = cotisations::ligne_nulle__valeur()?;
    }
    let mut forfait_social__2: Option<(cotisations::LigneCotisation, SourcePosition)> =
        Some((forfait_social__1.clone(), LOC_POS_43));
    match &forfait_social__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            forfait_social = arg.0.clone();
        }
    }
    let mut part_patronale_frais_de_sante: Money;
    let mut part_patronale_frais_de_sante__1: Option<(Money, SourcePosition)> =
        Some((sante_cotisation_patronale.clone(), LOC_POS_31));
    match &part_patronale_frais_de_sante__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_5],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            part_patronale_frais_de_sante = arg.0.clone();
        }
    }
    let mut sante_couverture_presente: bool;
    let mut sante_couverture_presente__1: Money;
    match &total_sante {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_27],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            sante_couverture_presente__1 = arg.0.clone();
        }
    }
    let mut sante_couverture_presente__2: Option<(bool, SourcePosition)> = Some((
        rt::o_gt(
            LOC_POS_28,
            sante_couverture_presente__1.clone(),
            arrondis::zero_euro__valeur()?,
        )?,
        LOC_POS_28,
    ));
    match &sante_couverture_presente__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_6],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            sante_couverture_presente = arg.0.clone();
        }
    }
    let mut sante_part_employeur_respectee: bool;
    let mut sante_part_employeur_respectee__1: Money;
    match &total_sante {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_30],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            sante_part_employeur_respectee__1 = arg.0.clone();
        }
    }
    let mut sante_part_employeur_respectee__2: Option<(bool, SourcePosition)> = Some((
        rt::o_gte(
            LOC_POS_29,
            rt::o_torat_mon(sante_cotisation_patronale.clone())?,
            rt::o_mult_rat_rat(
                rt::o_torat_mon(sante_part_employeur_respectee__1.clone())?,
                limites.sante_part_employeur_minimale.clone(),
            )?,
        )?,
        LOC_POS_29,
    ));
    match &sante_part_employeur_respectee__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_7],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            sante_part_employeur_respectee = arg.0.clone();
        }
    }
    let mut prevoyance_regime_branche_present: bool;
    let mut prevoyance_regime_branche_present__1: bool;
    if convention_syntec_applicable.clone() {
        prevoyance_regime_branche_present__1 = rt::o_gt(
            LOC_POS_18,
            rt::o_add_rat_rat(
                taux_prevoyance.salarial_tranche_1.clone(),
                taux_prevoyance.patronal_tranche_1.clone(),
            )?,
            rt::o_torat_int(rt::integer_of_i64(0i64))?,
        )?;
    } else {
        prevoyance_regime_branche_present__1 = true;
    }
    let mut prevoyance_regime_branche_present__2: Option<(bool, SourcePosition)> =
        Some((prevoyance_regime_branche_present__1.clone(), LOC_POS_17));
    match &prevoyance_regime_branche_present__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_8],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            prevoyance_regime_branche_present = arg.0.clone();
        }
    }
    let mut prevoyance_part_salariale_respectee: bool;
    let mut prevoyance_part_salariale_respectee__1: bool;
    if convention_syntec_applicable.clone() {
        match &prevoyance_part_salariale_maximale {
            None => {
                prevoyance_part_salariale_respectee__1 = false;
            }
            Some(part_maximale) => {
                let part_maximale = part_maximale.clone();
                let mut prevoyance_part_salariale_respectee__2: Money;
                match &total_prevoyance_salarial {
                    None => {
                        return Err(rt::Error::new(
                            rt::ErrorKind::NoValue,
                            vec![LOC_POS_21],
                            None,
                        ));
                    }
                    Some(arg) => {
                        let arg = arg.clone();
                        prevoyance_part_salariale_respectee__2 = arg.0.clone();
                    }
                }
                let mut prevoyance_part_salariale_respectee__3: Money;
                match &total_prevoyance_salarial {
                    None => {
                        return Err(rt::Error::new(
                            rt::ErrorKind::NoValue,
                            vec![LOC_POS_22],
                            None,
                        ));
                    }
                    Some(arg) => {
                        let arg = arg.clone();
                        prevoyance_part_salariale_respectee__3 = arg.0.clone();
                    }
                }
                let mut prevoyance_part_salariale_respectee__4: Money;
                match &total_prevoyance_patronal {
                    None => {
                        return Err(rt::Error::new(
                            rt::ErrorKind::NoValue,
                            vec![LOC_POS_23],
                            None,
                        ));
                    }
                    Some(arg) => {
                        let arg = arg.clone();
                        prevoyance_part_salariale_respectee__4 = arg.0.clone();
                    }
                }
                prevoyance_part_salariale_respectee__1 = rt::o_lte(
                    LOC_POS_20,
                    rt::o_torat_mon(prevoyance_part_salariale_respectee__2.clone())?,
                    rt::o_mult_rat_rat(
                        rt::o_torat_mon(rt::o_add_mon_mon(
                            prevoyance_part_salariale_respectee__3.clone(),
                            prevoyance_part_salariale_respectee__4.clone(),
                        )?)?,
                        part_maximale.clone(),
                    )?,
                )?;
            }
        }
    } else {
        prevoyance_part_salariale_respectee__1 = true;
    }
    let mut prevoyance_part_salariale_respectee__2: Option<(bool, SourcePosition)> =
        Some((prevoyance_part_salariale_respectee__1.clone(), LOC_POS_19));
    match &prevoyance_part_salariale_respectee__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_9],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            prevoyance_part_salariale_respectee = arg.0.clone();
        }
    }
    let mut prevoyance_cadre_minimum_respecte: bool;
    let mut prevoyance_cadre_minimum_respecte__1: bool;
    match &categorie {
        CategoriePrevoyance::Cadre(_) => {
            prevoyance_cadre_minimum_respecte__1 = rt::o_gte(
                LOC_POS_25,
                taux_prevoyance.patronal_tranche_1.clone(),
                limites.prevoyance_cadre_taux_employeur_minimal.clone(),
            )?;
        }
        CategoriePrevoyance::NonCadre(_) => {
            prevoyance_cadre_minimum_respecte__1 = true;
        }
    }
    let mut prevoyance_cadre_minimum_respecte__2: Option<(bool, SourcePosition)> =
        Some((prevoyance_cadre_minimum_respecte__1.clone(), LOC_POS_24));
    match &prevoyance_cadre_minimum_respecte__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_10],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            prevoyance_cadre_minimum_respecte = arg.0.clone();
        }
    }
    let mut dans_limite_exclusion_assiette: bool;
    let mut dans_limite_exclusion_assiette__1: Option<(bool, SourcePosition)> = Some((
        rt::o_lte(
            LOC_POS_40,
            rt::o_torat_mon(total_patronal.clone())?,
            decimal_fr::min(
                rt::o_add_rat_rat(
                    rt::o_mult_rat_rat(
                        rt::o_torat_mon(plafond_periode.clone())?,
                        limites.exclusion_fraction_plafond.clone(),
                    )?,
                    rt::o_mult_rat_rat(
                        rt::o_torat_mon(remuneration_brute.clone())?,
                        limites.exclusion_fraction_remuneration.clone(),
                    )?,
                )?,
                rt::o_mult_rat_rat(
                    rt::o_torat_mon(plafond_periode.clone())?,
                    limites.exclusion_plafond_fraction.clone(),
                )?,
            )?,
        )?,
        LOC_POS_40,
    ));
    match &dans_limite_exclusion_assiette__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_11],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            dans_limite_exclusion_assiette = arg.0.clone();
        }
    }
    let mut dans_limite_deduction_impot: bool;
    let mut dans_limite_deduction_impot__1: Money;
    match &total_prevoyance_patronal {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_42],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            dans_limite_deduction_impot__1 = arg.0.clone();
        }
    }
    let mut dans_limite_deduction_impot__2: Option<(bool, SourcePosition)> = Some((
        rt::o_lte(
            LOC_POS_41,
            rt::o_torat_mon(rt::o_add_mon_mon(
                total_salarial.clone(),
                dans_limite_deduction_impot__1.clone(),
            )?)?,
            decimal_fr::min(
                rt::o_add_rat_rat(
                    rt::o_mult_rat_rat(
                        rt::o_torat_mon(plafond_periode.clone())?,
                        limites.deduction_fraction_plafond.clone(),
                    )?,
                    rt::o_mult_rat_rat(
                        rt::o_torat_mon(remuneration_brute.clone())?,
                        limites.deduction_fraction_remuneration.clone(),
                    )?,
                )?,
                rt::o_mult_rat_rat(
                    rt::o_mult_rat_rat(
                        rt::o_torat_mon(plafond_periode.clone())?,
                        limites.deduction_plafond_multiple.clone(),
                    )?,
                    limites.deduction_plafond_fraction.clone(),
                )?,
            )?,
        )?,
        LOC_POS_41,
    ));
    match &dans_limite_deduction_impot__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_12],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            dans_limite_deduction_impot = arg.0.clone();
        }
    }
    if (!rt::o_gte(
        LOC_POS_37,
        sante_cotisation_salariale.clone(),
        arrondis::zero_euro__valeur()?,
    )?) {
        let _ = rt::debug_print(
            __puits,
            "sante_cotisation_salariale",
            &sante_cotisation_salariale.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_36],
            None,
        ));
    }
    if (!rt::o_gte(
        LOC_POS_39,
        sante_cotisation_patronale.clone(),
        arrondis::zero_euro__valeur()?,
    )?) {
        let _ = rt::debug_print(
            __puits,
            "sante_cotisation_patronale",
            &sante_cotisation_patronale.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_38],
            None,
        ));
    }
    return Ok(ProtectionSocialeComplementaire {
        prevoyance_tranche_1: prevoyance_tranche_1.clone(),
        prevoyance_tranche_2: prevoyance_tranche_2.clone(),
        forfait_social: forfait_social.clone(),
        total_salarial: total_salarial.clone(),
        total_patronal: total_patronal.clone(),
        part_patronale_frais_de_sante: part_patronale_frais_de_sante.clone(),
        sante_couverture_presente: sante_couverture_presente.clone(),
        sante_part_employeur_respectee: sante_part_employeur_respectee.clone(),
        prevoyance_regime_branche_present: prevoyance_regime_branche_present.clone(),
        prevoyance_part_salariale_respectee: prevoyance_part_salariale_respectee.clone(),
        prevoyance_cadre_minimum_respecte: prevoyance_cadre_minimum_respecte.clone(),
        dans_limite_exclusion_assiette: dans_limite_exclusion_assiette.clone(),
        dans_limite_deduction_impot: dans_limite_deduction_impot.clone(),
    });
}

/// Accesseur de [protection_sociale_complementaire] comme valeur de première classe.
pub fn protection_sociale_complementaire__valeur()
-> Result<Rc<dyn Fn(ProtectionSocialeComplementaireIn) -> Result<ProtectionSocialeComplementaire>>>
{
    Ok(Rc::new(protection_sociale_complementaire))
}
