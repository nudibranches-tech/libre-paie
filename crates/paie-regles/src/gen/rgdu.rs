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
pub struct EtatPuissance {
    pub reste: Decimal,
    pub produit: Decimal,
    pub racine: Decimal,
}

impl CatalaValue for EtatPuissance {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "EtatPuissance",
            fields: vec![
                ("reste", self.reste.embed()),
                ("produit", self.produit.embed()),
                ("racine", self.racine.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct SmicReferenceMoisIn {
    pub rgdu_smic_reference_horaire_in: Money,
    pub minimum_branche_horaire_in: Option<Money>,
    pub rgdu_heures_annuelles_reference_in: Decimal,
    pub heures_contractuelles_mensuelles_in: Decimal,
    pub forfait_jours_in: bool,
    pub jours_forfait_annuel_in: Decimal,
    pub jours_forfait_reference_in: Decimal,
    pub heures_supplementaires_et_complementaires_in: Decimal,
    pub remuneration_affectee_due_in: Money,
    pub remuneration_affectee_si_present_in: Money,
}

impl CatalaValue for SmicReferenceMoisIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "SmicReferenceMois_in",
            fields: vec![
                (
                    "rgdu_smic_reference_horaire_in",
                    self.rgdu_smic_reference_horaire_in.embed(),
                ),
                (
                    "minimum_branche_horaire_in",
                    self.minimum_branche_horaire_in.embed(),
                ),
                (
                    "rgdu_heures_annuelles_reference_in",
                    self.rgdu_heures_annuelles_reference_in.embed(),
                ),
                (
                    "heures_contractuelles_mensuelles_in",
                    self.heures_contractuelles_mensuelles_in.embed(),
                ),
                ("forfait_jours_in", self.forfait_jours_in.embed()),
                (
                    "jours_forfait_annuel_in",
                    self.jours_forfait_annuel_in.embed(),
                ),
                (
                    "jours_forfait_reference_in",
                    self.jours_forfait_reference_in.embed(),
                ),
                (
                    "heures_supplementaires_et_complementaires_in",
                    self.heures_supplementaires_et_complementaires_in.embed(),
                ),
                (
                    "remuneration_affectee_due_in",
                    self.remuneration_affectee_due_in.embed(),
                ),
                (
                    "remuneration_affectee_si_present_in",
                    self.remuneration_affectee_si_present_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct SmicReferenceMois {
    pub smic_mois: Money,
}

impl CatalaValue for SmicReferenceMois {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "SmicReferenceMois",
            fields: vec![("smic_mois", self.smic_mois.embed())],
        }
    }
}

#[derive(Clone)]
pub struct CoefficientRgduIn {
    pub rgdu_tmin_in: Decimal,
    pub rgdu_tdelta_in: Decimal,
    pub rgdu_p_in: Decimal,
    pub rgdu_seuil_sortie_multiple_smic_in: Decimal,
    pub somme_taux_effectifs_in: Decimal,
    pub smic_reference_in: Money,
    pub remuneration_in: Money,
}

impl CatalaValue for CoefficientRgduIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "CoefficientRgdu_in",
            fields: vec![
                ("rgdu_tmin_in", self.rgdu_tmin_in.embed()),
                ("rgdu_tdelta_in", self.rgdu_tdelta_in.embed()),
                ("rgdu_p_in", self.rgdu_p_in.embed()),
                (
                    "rgdu_seuil_sortie_multiple_smic_in",
                    self.rgdu_seuil_sortie_multiple_smic_in.embed(),
                ),
                (
                    "somme_taux_effectifs_in",
                    self.somme_taux_effectifs_in.embed(),
                ),
                ("smic_reference_in", self.smic_reference_in.embed()),
                ("remuneration_in", self.remuneration_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct CoefficientRgdu {
    pub coefficient: Decimal,
}

impl CatalaValue for CoefficientRgdu {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "CoefficientRgdu",
            fields: vec![("coefficient", self.coefficient.embed())],
        }
    }
}

#[derive(Clone)]
pub struct RgduMoisIn {
    pub eligible_in: bool,
    pub mode_in: ModeRegularisation,
    pub dernier_mois_in: bool,
    pub rgdu_tmin_in: Decimal,
    pub rgdu_tdelta_in: Decimal,
    pub rgdu_p_in: Decimal,
    pub rgdu_seuil_sortie_multiple_smic_in: Decimal,
    pub somme_taux_effectifs_in: Decimal,
    pub remuneration_mois_in: Money,
    pub smic_mois_in: Money,
    pub cumul_remuneration_anterieure_in: Money,
    pub cumul_smic_anterieur_in: Money,
    pub cumul_reduction_anterieure_in: Money,
}

impl CatalaValue for RgduMoisIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "RgduMois_in",
            fields: vec![
                ("eligible_in", self.eligible_in.embed()),
                ("mode_in", self.mode_in.embed()),
                ("dernier_mois_in", self.dernier_mois_in.embed()),
                ("rgdu_tmin_in", self.rgdu_tmin_in.embed()),
                ("rgdu_tdelta_in", self.rgdu_tdelta_in.embed()),
                ("rgdu_p_in", self.rgdu_p_in.embed()),
                (
                    "rgdu_seuil_sortie_multiple_smic_in",
                    self.rgdu_seuil_sortie_multiple_smic_in.embed(),
                ),
                (
                    "somme_taux_effectifs_in",
                    self.somme_taux_effectifs_in.embed(),
                ),
                ("remuneration_mois_in", self.remuneration_mois_in.embed()),
                ("smic_mois_in", self.smic_mois_in.embed()),
                (
                    "cumul_remuneration_anterieure_in",
                    self.cumul_remuneration_anterieure_in.embed(),
                ),
                (
                    "cumul_smic_anterieur_in",
                    self.cumul_smic_anterieur_in.embed(),
                ),
                (
                    "cumul_reduction_anterieure_in",
                    self.cumul_reduction_anterieure_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct RgduMois {
    pub coefficient: Decimal,
    pub reduction_cumulee: Money,
    pub reduction_mois: Money,
}

impl CatalaValue for RgduMois {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "RgduMois",
            fields: vec![
                ("coefficient", self.coefficient.embed()),
                ("reduction_cumulee", self.reduction_cumulee.embed()),
                ("reduction_mois", self.reduction_mois.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct TauxRgduIn {
    pub maladie_employeur_in: Decimal,
    pub vieillesse_plafonnee_employeur_in: Decimal,
    pub vieillesse_deplafonnee_employeur_in: Decimal,
    pub allocations_familiales_employeur_in: Decimal,
    pub fnal_employeur_in: Decimal,
    pub csa_employeur_in: Decimal,
    pub chomage_employeur_in: Decimal,
    pub at_mp_taux_in: Decimal,
    pub rgdu_at_mp_taux_imputable_max_in: Decimal,
    pub rgdu_part_retraite_complementaire_imputable_in: Decimal,
    pub rgdu_tmin_in: Decimal,
    pub rgdu_tdelta_in: Decimal,
}

impl CatalaValue for TauxRgduIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "TauxRgdu_in",
            fields: vec![
                ("maladie_employeur_in", self.maladie_employeur_in.embed()),
                (
                    "vieillesse_plafonnee_employeur_in",
                    self.vieillesse_plafonnee_employeur_in.embed(),
                ),
                (
                    "vieillesse_deplafonnee_employeur_in",
                    self.vieillesse_deplafonnee_employeur_in.embed(),
                ),
                (
                    "allocations_familiales_employeur_in",
                    self.allocations_familiales_employeur_in.embed(),
                ),
                ("fnal_employeur_in", self.fnal_employeur_in.embed()),
                ("csa_employeur_in", self.csa_employeur_in.embed()),
                ("chomage_employeur_in", self.chomage_employeur_in.embed()),
                ("at_mp_taux_in", self.at_mp_taux_in.embed()),
                (
                    "rgdu_at_mp_taux_imputable_max_in",
                    self.rgdu_at_mp_taux_imputable_max_in.embed(),
                ),
                (
                    "rgdu_part_retraite_complementaire_imputable_in",
                    self.rgdu_part_retraite_complementaire_imputable_in.embed(),
                ),
                ("rgdu_tmin_in", self.rgdu_tmin_in.embed()),
                ("rgdu_tdelta_in", self.rgdu_tdelta_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct TauxRgdu {
    pub somme_taux_effectifs: Decimal,
    pub somme_taux_urssaf: Decimal,
    pub valeur_maximale_coefficient: Decimal,
}

impl CatalaValue for TauxRgdu {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "TauxRgdu",
            fields: vec![
                ("somme_taux_effectifs", self.somme_taux_effectifs.embed()),
                ("somme_taux_urssaf", self.somme_taux_urssaf.embed()),
                (
                    "valeur_maximale_coefficient",
                    self.valeur_maximale_coefficient.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct VentilationRgduIn {
    pub reduction_in: Money,
    pub valeur_maximale_coefficient_in: Decimal,
    pub somme_taux_urssaf_in: Decimal,
}

impl CatalaValue for VentilationRgduIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "VentilationRgdu_in",
            fields: vec![
                ("reduction_in", self.reduction_in.embed()),
                (
                    "valeur_maximale_coefficient_in",
                    self.valeur_maximale_coefficient_in.embed(),
                ),
                ("somme_taux_urssaf_in", self.somme_taux_urssaf_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct VentilationRgdu {
    pub part_urssaf: Money,
    pub part_retraite_complementaire: Money,
}

impl CatalaValue for VentilationRgdu {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "VentilationRgdu",
            fields: vec![
                ("part_urssaf", self.part_urssaf.embed()),
                (
                    "part_retraite_complementaire",
                    self.part_retraite_complementaire.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub enum ModeRegularisation {
    Progressive(()),
    Annuelle(()),
}

impl CatalaValue for ModeRegularisation {
    fn embed(&self) -> Value {
        match self {
            ModeRegularisation::Progressive(x) => Value::Enum {
                name: "ModeRegularisation",
                index: 0,
                constructor: "Progressive",
                payload: {
                    let _ = x;
                    None
                },
            },
            ModeRegularisation::Annuelle(x) => Value::Enum {
                name: "ModeRegularisation",
                index: 1,
                constructor: "Annuelle",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    70,
    40,
    70,
    72,
    &[
        "Puissance non entière",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    70,
    46,
    70,
    53,
    &[
        "Puissance non entière",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    81,
    66,
    81,
    72,
    &[
        "Puissance non entière",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    81,
    76,
    81,
    82,
    &[
        "Puissance non entière",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    93,
    12,
    93,
    37,
    &[
        "Puissance non entière",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    96,
    12,
    96,
    34,
    &[
        "Puissance non entière",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    111,
    5,
    111,
    41,
    &[
        "Puissance non entière",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    111,
    15,
    111,
    41,
    &[
        "Puissance non entière",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    147,
    12,
    147,
    21,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    157,
    8,
    157,
    44,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    179,
    12,
    179,
    23,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    203,
    12,
    203,
    23,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    204,
    12,
    204,
    29,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    205,
    12,
    205,
    26,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    235,
    12,
    235,
    32,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    236,
    12,
    236,
    29,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    237,
    12,
    237,
    39,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    245,
    12,
    245,
    23,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    246,
    12,
    246,
    40,
    &[
        "Déclarations",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    361,
    41,
    361,
    68,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    367,
    5,
    370,
    44,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    373,
    5,
    373,
    54,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    377,
    5,
    379,
    71,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    379,
    7,
    379,
    71,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    379,
    43,
    379,
    70,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    385,
    5,
    385,
    84,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    385,
    36,
    385,
    84,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    388,
    5,
    389,
    71,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    388,
    8,
    388,
    61,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    389,
    11,
    389,
    71,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    392,
    5,
    395,
    53,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_31: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    393,
    7,
    393,
    26,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_32: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    394,
    9,
    394,
    36,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_33: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    394,
    39,
    394,
    52,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_34: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    394,
    55,
    394,
    71,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_35: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    397,
    3,
    397,
    74,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_36: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    397,
    13,
    397,
    74,
    &[
        "La dérogation des branches (II bis)",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_37: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    436,
    5,
    436,
    87,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_38: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    438,
    37,
    438,
    62,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_39: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    438,
    49,
    438,
    62,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_40: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    441,
    5,
    441,
    38,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_41: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    441,
    5,
    442,
    78,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_42: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    442,
    28,
    442,
    59,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_43: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    446,
    5,
    449,
    69,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_44: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    447,
    7,
    447,
    22,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_45: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    449,
    23,
    449,
    36,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_46: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    449,
    53,
    449,
    57,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_47: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    454,
    5,
    454,
    39,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_48: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    455,
    8,
    456,
    72,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_49: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    457,
    22,
    457,
    34,
    &[
        "Le coefficient",
        "Code de la sécurité sociale, article D241-7",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_50: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    499,
    5,
    507,
    6,
    &[
        "Code de la sécurité sociale, article D241-9",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_51: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    510,
    5,
    518,
    6,
    &[
        "Code de la sécurité sociale, article D241-9",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_52: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    522,
    5,
    526,
    41,
    &[
        "Code de la sécurité sociale, article D241-9",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_53: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    523,
    22,
    523,
    40,
    &[
        "Code de la sécurité sociale, article D241-9",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_54: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    525,
    29,
    525,
    47,
    &[
        "Code de la sécurité sociale, article D241-9",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_55: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    526,
    13,
    526,
    29,
    &[
        "Code de la sécurité sociale, article D241-9",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_56: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    529,
    5,
    540,
    71,
    &[
        "Code de la sécurité sociale, article D241-9",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_57: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    544,
    5,
    544,
    51,
    &[
        "Code de la sécurité sociale, article D241-9",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_58: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    556,
    22,
    556,
    40,
    &[
        "Code de la sécurité sociale, article D241-9",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_59: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    593,
    5,
    597,
    50,
    &[
        "Code de la sécurité sociale, article L241-13",
        "Taux du périmètre de la réduction",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_60: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    600,
    5,
    600,
    71,
    &[
        "Code de la sécurité sociale, article L241-13",
        "Taux du périmètre de la réduction",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_61: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    603,
    5,
    604,
    91,
    &[
        "Code de la sécurité sociale, article L241-13",
        "Taux du périmètre de la réduction",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_62: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    628,
    5,
    629,
    67,
    &[
        "Code de la sécurité sociale, article D241-7 VI : imputation",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_63: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    629,
    18,
    629,
    67,
    &[
        "Code de la sécurité sociale, article D241-7 VI : imputation",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_64: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    631,
    50,
    631,
    73,
    &[
        "Code de la sécurité sociale, article D241-7 VI : imputation",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_65: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    633,
    3,
    633,
    61,
    &[
        "Code de la sécurité sociale, article D241-7 VI : imputation",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

const LOC_POS_66: SourcePosition = SourcePosition::new(
    "legal/rgdu.catala_fr",
    633,
    13,
    633,
    61,
    &[
        "Code de la sécurité sociale, article D241-7 VI : imputation",
        "Réduction générale dégressive unique (RGDU)",
    ],
);

pub fn smic_reference_mois(
    smic_reference_mois_in: SmicReferenceMoisIn,
) -> Result<SmicReferenceMois> {
    smic_reference_mois__trace(smic_reference_mois_in, &rt::PuitsMuet)
}

/// Variante de [smic_reference_mois] qui envoie ses traces (debug_print) au puits donné.
pub fn smic_reference_mois__trace(
    smic_reference_mois_in: SmicReferenceMoisIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<SmicReferenceMois> {
    let mut rgdu_smic_reference_horaire: Money;
    rgdu_smic_reference_horaire = smic_reference_mois_in
        .rgdu_smic_reference_horaire_in
        .clone();
    let mut minimum_branche_horaire: Option<Money>;
    minimum_branche_horaire = smic_reference_mois_in.minimum_branche_horaire_in.clone();
    let mut rgdu_heures_annuelles_reference: Decimal;
    rgdu_heures_annuelles_reference = smic_reference_mois_in
        .rgdu_heures_annuelles_reference_in
        .clone();
    let mut heures_contractuelles_mensuelles: Decimal;
    heures_contractuelles_mensuelles = smic_reference_mois_in
        .heures_contractuelles_mensuelles_in
        .clone();
    let mut forfait_jours: bool;
    forfait_jours = smic_reference_mois_in.forfait_jours_in.clone();
    let mut jours_forfait_annuel: Decimal;
    jours_forfait_annuel = smic_reference_mois_in.jours_forfait_annuel_in.clone();
    let mut jours_forfait_reference: Decimal;
    jours_forfait_reference = smic_reference_mois_in.jours_forfait_reference_in.clone();
    let mut heures_supplementaires_et_complementaires: Decimal;
    heures_supplementaires_et_complementaires = smic_reference_mois_in
        .heures_supplementaires_et_complementaires_in
        .clone();
    let mut remuneration_affectee_due: Money;
    remuneration_affectee_due = smic_reference_mois_in.remuneration_affectee_due_in.clone();
    let mut remuneration_affectee_si_present: Money;
    remuneration_affectee_si_present = smic_reference_mois_in
        .remuneration_affectee_si_present_in
        .clone();
    let mut smic_horaire_retenu: Option<(Money, SourcePosition)>;
    let mut smic_horaire_retenu__1: Option<(Money, SourcePosition)>;
    let mut smic_horaire_retenu__2: bool;
    match &minimum_branche_horaire {
        None => {
            smic_horaire_retenu__2 = false;
        }
        Some(_) => {
            smic_horaire_retenu__2 = true;
        }
    }
    if smic_horaire_retenu__2.clone() {
        let mut smic_horaire_retenu__3: Money;
        match &minimum_branche_horaire {
            None => {
                smic_horaire_retenu__3 = rgdu_smic_reference_horaire.clone();
            }
            Some(valeur_branche) => {
                let valeur_branche = valeur_branche.clone();
                smic_horaire_retenu__3 =
                    money_fr::min(valeur_branche.clone(), rgdu_smic_reference_horaire.clone())?;
            }
        }
        smic_horaire_retenu__1 = Some((smic_horaire_retenu__3.clone(), LOC_POS_20));
    } else {
        smic_horaire_retenu__1 = None;
    }
    match &smic_horaire_retenu__1 {
        None => {
            smic_horaire_retenu = Some((rgdu_smic_reference_horaire.clone(), LOC_POS_19));
        }
        Some(x) => {
            let x = x.clone();
            smic_horaire_retenu = Some(x.clone());
        }
    }
    let mut heures_mensuelles_reference: Option<(Decimal, SourcePosition)>;
    heures_mensuelles_reference = Some((
        rt::o_div_rat_rat(
            LOC_POS_21,
            rgdu_heures_annuelles_reference.clone(),
            rt::o_torat_int(rt::integer_of_i64(12i64))?,
        )?,
        LOC_POS_21,
    ));
    let mut rapport_duree: Option<(Decimal, SourcePosition)>;
    let mut rapport_duree__1: Option<(Decimal, SourcePosition)>;
    if forfait_jours.clone() {
        rapport_duree__1 = Some((
            decimal_fr::min(
                rt::o_torat_int(rt::integer_of_i64(1i64))?,
                rt::o_div_rat_rat(
                    LOC_POS_26,
                    jours_forfait_annuel.clone(),
                    jours_forfait_reference.clone(),
                )?,
            )?,
            LOC_POS_25,
        ));
    } else {
        rapport_duree__1 = None;
    }
    match &rapport_duree__1 {
        None => {
            let mut rapport_duree__2: Decimal;
            match &heures_mensuelles_reference {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_24],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    rapport_duree__2 = arg.0.clone();
                }
            }
            rapport_duree = Some((
                decimal_fr::min(
                    rt::o_torat_int(rt::integer_of_i64(1i64))?,
                    rt::o_div_rat_rat(
                        LOC_POS_23,
                        heures_contractuelles_mensuelles.clone(),
                        rapport_duree__2.clone(),
                    )?,
                )?,
                LOC_POS_22,
            ));
        }
        Some(x) => {
            let x = x.clone();
            rapport_duree = Some(x.clone());
        }
    }
    let mut rapport_presence: Option<(Decimal, SourcePosition)>;
    let mut rapport_presence__1: Decimal;
    if rt::o_eq(
        LOC_POS_28,
        remuneration_affectee_si_present.clone(),
        arrondis::zero_euro__valeur()?,
    )? {
        rapport_presence__1 = rt::o_torat_int(rt::integer_of_i64(1i64))?;
    } else {
        rapport_presence__1 = rt::o_div_mon_mon(
            LOC_POS_29,
            remuneration_affectee_due.clone(),
            remuneration_affectee_si_present.clone(),
        )?;
    }
    rapport_presence = Some((rapport_presence__1.clone(), LOC_POS_27));
    let mut smic_mois: Money;
    let mut smic_mois__1: Money;
    match &smic_horaire_retenu {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_31],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            smic_mois__1 = arg.0.clone();
        }
    }
    let mut smic_mois__2: Decimal;
    match &heures_mensuelles_reference {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_32],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            smic_mois__2 = arg.0.clone();
        }
    }
    let mut smic_mois__3: Decimal;
    match &rapport_duree {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_33],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            smic_mois__3 = arg.0.clone();
        }
    }
    let mut smic_mois__4: Decimal;
    match &rapport_presence {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_34],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            smic_mois__4 = arg.0.clone();
        }
    }
    let mut smic_mois__5: Option<(Money, SourcePosition)> = Some((
        arrondis::montant_au_taux(
            smic_mois__1.clone(),
            rt::o_add_rat_rat(
                rt::o_mult_rat_rat(
                    rt::o_mult_rat_rat(smic_mois__2.clone(), smic_mois__3.clone())?,
                    smic_mois__4.clone(),
                )?,
                heures_supplementaires_et_complementaires.clone(),
            )?,
        )?,
        LOC_POS_30,
    ));
    match &smic_mois__5 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_8],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            smic_mois = arg.0.clone();
        }
    }
    if (!rt::o_lte(
        LOC_POS_36,
        remuneration_affectee_due.clone(),
        remuneration_affectee_si_present.clone(),
    )?) {
        let _ = rt::debug_print(
            __puits,
            "remuneration_affectee_si_present",
            &remuneration_affectee_si_present.clone(),
        );
        let _ = rt::debug_print(
            __puits,
            "remuneration_affectee_due",
            &remuneration_affectee_due.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_35],
            None,
        ));
    }
    return Ok(SmicReferenceMois {
        smic_mois: smic_mois.clone(),
    });
}

/// Accesseur de [smic_reference_mois] comme valeur de première classe.
pub fn smic_reference_mois__valeur()
-> Result<Rc<dyn Fn(SmicReferenceMoisIn) -> Result<SmicReferenceMois>>> {
    Ok(Rc::new(smic_reference_mois))
}

pub fn ventilation_rgdu(ventilation_rgdu_in: VentilationRgduIn) -> Result<VentilationRgdu> {
    ventilation_rgdu__trace(ventilation_rgdu_in, &rt::PuitsMuet)
}

/// Variante de [ventilation_rgdu] qui envoie ses traces (debug_print) au puits donné.
pub fn ventilation_rgdu__trace(
    ventilation_rgdu_in: VentilationRgduIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<VentilationRgdu> {
    let mut reduction: Money;
    reduction = ventilation_rgdu_in.reduction_in.clone();
    let mut valeur_maximale_coefficient: Decimal;
    valeur_maximale_coefficient = ventilation_rgdu_in.valeur_maximale_coefficient_in.clone();
    let mut somme_taux_urssaf: Decimal;
    somme_taux_urssaf = ventilation_rgdu_in.somme_taux_urssaf_in.clone();
    let mut part_urssaf: Money;
    let mut part_urssaf__1: Option<(Money, SourcePosition)> = Some((
        arrondis::montant_au_taux(
            reduction.clone(),
            rt::o_div_rat_rat(
                LOC_POS_63,
                somme_taux_urssaf.clone(),
                valeur_maximale_coefficient.clone(),
            )?,
        )?,
        LOC_POS_62,
    ));
    match &part_urssaf__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_17],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            part_urssaf = arg.0.clone();
        }
    }
    let mut part_retraite_complementaire: Money;
    let mut part_retraite_complementaire__1: Option<(Money, SourcePosition)> = Some((
        rt::o_sub_mon_mon(reduction.clone(), part_urssaf.clone())?,
        LOC_POS_64,
    ));
    match &part_retraite_complementaire__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_18],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            part_retraite_complementaire = arg.0.clone();
        }
    }
    if (!rt::o_lte(
        LOC_POS_66,
        somme_taux_urssaf.clone(),
        valeur_maximale_coefficient.clone(),
    )?) {
        let _ = rt::debug_print(__puits, "somme_taux_urssaf", &somme_taux_urssaf.clone());
        let _ = rt::debug_print(
            __puits,
            "valeur_maximale_coefficient",
            &valeur_maximale_coefficient.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_65],
            None,
        ));
    }
    return Ok(VentilationRgdu {
        part_urssaf: part_urssaf.clone(),
        part_retraite_complementaire: part_retraite_complementaire.clone(),
    });
}

/// Accesseur de [ventilation_rgdu] comme valeur de première classe.
pub fn ventilation_rgdu__valeur() -> Result<Rc<dyn Fn(VentilationRgduIn) -> Result<VentilationRgdu>>>
{
    Ok(Rc::new(ventilation_rgdu))
}

pub fn precision_calcul() -> Result<Integer> {
    Ok(rt::integer_of_i64(30i64))
}

/// Accesseur uniforme de [precision_calcul].
pub fn precision_calcul__valeur() -> Result<Integer> {
    precision_calcul()
}

pub fn racine_carree(x: Decimal) -> Result<Decimal> {
    let mut depart: Decimal;
    depart = decimal_fr::max(x.clone(), rt::o_torat_int(rt::integer_of_i64(1i64))?)?;
    let mut racine_carree__1: Rc<dyn Fn(Decimal, Integer) -> Result<Decimal>>;
    let racine_carree__1: Rc<dyn Fn(Decimal, Integer) -> Result<Decimal>> = {
        let x = x.clone();
        Rc::new(move |y: Decimal, iteration: Integer| -> Result<Decimal> {
            return Ok(decimal_fr::arrondi_a_la_decimale(
                rt::o_div_rat_rat(
                    LOC_POS_0,
                    rt::o_add_rat_rat(
                        y.clone(),
                        rt::o_div_rat_rat(LOC_POS_1, x.clone(), y.clone())?,
                    )?,
                    rt::o_torat_int(rt::integer_of_i64(2i64))?,
                )?,
                precision_calcul()?,
            )?);
        })
    };
    return Ok(rt::o_fold(
        &*racine_carree__1,
        depart.clone(),
        list_fr::sequence(rt::integer_of_i64(1i64), rt::integer_of_i64(64i64))?,
    )?);
}

/// Accesseur de [racine_carree] comme valeur de première classe.
pub fn racine_carree__valeur() -> Result<Rc<dyn Fn(Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(racine_carree))
}

pub fn puissance(x: Decimal, p: Decimal) -> Result<Decimal> {
    puissance__trace(x, p, &rt::PuitsMuet)
}

/// Variante de [puissance] qui envoie ses traces (debug_print) au puits donné.
pub fn puissance__trace(x: Decimal, p: Decimal, __puits: &dyn rt::PuitsTrace) -> Result<Decimal> {
    let mut partie_entiere: Decimal;
    partie_entiere = decimal_fr::arrondi_par_defaut(p.clone())?;
    let mut n: Integer;
    n = rt::o_toint_rat(partie_entiere.clone())?;
    let mut puissance_entiere: Decimal;
    let mut puissance_entiere__1: Rc<dyn Fn(Decimal, Integer) -> Result<Decimal>>;
    let puissance_entiere__1: Rc<dyn Fn(Decimal, Integer) -> Result<Decimal>> = {
        let x = x.clone();
        Rc::new(move |acc: Decimal, i: Integer| -> Result<Decimal> {
            return Ok(rt::o_mult_rat_rat(acc.clone(), x.clone())?);
        })
    };
    let mut puissance_entiere__2: Rc<dyn Fn(Integer) -> Result<bool>>;
    let puissance_entiere__2: Rc<dyn Fn(Integer) -> Result<bool>> = {
        let n = n.clone();
        Rc::new(move |k: Integer| -> Result<bool> {
            return Ok((rt::o_gte(LOC_POS_2, k.clone(), rt::integer_of_i64(1i64))?
                && rt::o_lte(LOC_POS_3, k.clone(), n.clone())?));
        })
    };
    puissance_entiere = rt::o_fold(
        &*puissance_entiere__1,
        rt::o_torat_int(rt::integer_of_i64(1i64))?,
        rt::o_filter(
            &*puissance_entiere__2,
            list_fr::sequence(
                rt::integer_of_i64(0i64),
                rt::o_add_int_int(n.clone(), rt::integer_of_i64(1i64))?,
            )?,
        )?,
    )?;
    let mut fin: EtatPuissance;
    let mut fin__1: Rc<dyn Fn(EtatPuissance, Integer) -> Result<EtatPuissance>>;
    let fin__1: Rc<dyn Fn(EtatPuissance, Integer) -> Result<EtatPuissance>> = {
        Rc::new(
            move |etat: EtatPuissance, bit: Integer| -> Result<EtatPuissance> {
                if rt::o_eq(
                    LOC_POS_4,
                    etat.reste.clone(),
                    rt::o_torat_int(rt::integer_of_i64(0i64))?,
                )? {
                    return Ok(etat.clone());
                } else {
                    let mut racine: Decimal;
                    racine = racine_carree(etat.racine.clone())?;
                    let mut double: Decimal;
                    double = rt::o_mult_rat_rat(
                        etat.reste.clone(),
                        rt::o_torat_int(rt::integer_of_i64(2i64))?,
                    )?;
                    if rt::o_gte(
                        LOC_POS_5,
                        double.clone(),
                        rt::o_torat_int(rt::integer_of_i64(1i64))?,
                    )? {
                        return Ok(EtatPuissance {
                            reste: rt::o_sub_rat_rat(
                                double.clone(),
                                rt::o_torat_int(rt::integer_of_i64(1i64))?,
                            )?,
                            produit: decimal_fr::arrondi_a_la_decimale(
                                rt::o_mult_rat_rat(etat.produit.clone(), racine.clone())?,
                                precision_calcul()?,
                            )?,
                            racine: racine.clone(),
                        });
                    } else {
                        return Ok(EtatPuissance {
                            reste: double.clone(),
                            produit: etat.produit.clone(),
                            racine: racine.clone(),
                        });
                    }
                }
            },
        )
    };
    fin = rt::o_fold(
        &*fin__1,
        EtatPuissance {
            reste: rt::o_sub_rat_rat(p.clone(), partie_entiere.clone())?,
            produit: rt::o_torat_int(rt::integer_of_i64(1i64))?,
            racine: x.clone(),
        },
        list_fr::sequence(rt::integer_of_i64(1i64), rt::integer_of_i64(32i64))?,
    )?;
    if (!rt::o_eq(
        LOC_POS_7,
        fin.reste.clone(),
        rt::o_torat_int(rt::integer_of_i64(0i64))?,
    )?) {
        let _ = rt::debug_print(__puits, "fin", &fin.clone());
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_6],
            None,
        ));
    }
    return Ok(rt::o_mult_rat_rat(
        puissance_entiere.clone(),
        fin.produit.clone(),
    )?);
}

/// Accesseur de [puissance] comme valeur de première classe.
pub fn puissance__valeur() -> Result<Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(puissance))
}

pub fn tdelta_retenu_selon_taux_effectifs(
    tmin: Decimal,
    tdelta: Decimal,
    somme_taux_effectifs: Decimal,
) -> Result<Decimal> {
    let mut tdelta_retenu_selon_taux_effectifs__1: Decimal;
    if rt::o_gt(
        LOC_POS_9,
        rt::o_add_rat_rat(tmin.clone(), tdelta.clone())?,
        somme_taux_effectifs.clone(),
    )? {
        tdelta_retenu_selon_taux_effectifs__1 = decimal_fr::max(
            rt::o_torat_int(rt::integer_of_i64(0i64))?,
            rt::o_sub_rat_rat(somme_taux_effectifs.clone(), tmin.clone())?,
        )?;
    } else {
        tdelta_retenu_selon_taux_effectifs__1 = tdelta.clone();
    }
    return Ok(tdelta_retenu_selon_taux_effectifs__1.clone());
}

/// Accesseur de [tdelta_retenu_selon_taux_effectifs] comme valeur de première classe.
pub fn tdelta_retenu_selon_taux_effectifs__valeur()
-> Result<Rc<dyn Fn(Decimal, Decimal, Decimal) -> Result<Decimal>>> {
    Ok(Rc::new(tdelta_retenu_selon_taux_effectifs))
}

pub fn coefficient_rgdu(coefficient_rgdu_in: CoefficientRgduIn) -> Result<CoefficientRgdu> {
    let mut rgdu_tmin: Decimal;
    rgdu_tmin = coefficient_rgdu_in.rgdu_tmin_in.clone();
    let mut rgdu_tdelta: Decimal;
    rgdu_tdelta = coefficient_rgdu_in.rgdu_tdelta_in.clone();
    let mut rgdu_p: Decimal;
    rgdu_p = coefficient_rgdu_in.rgdu_p_in.clone();
    let mut rgdu_seuil_sortie_multiple_smic: Decimal;
    rgdu_seuil_sortie_multiple_smic = coefficient_rgdu_in
        .rgdu_seuil_sortie_multiple_smic_in
        .clone();
    let mut somme_taux_effectifs: Decimal;
    somme_taux_effectifs = coefficient_rgdu_in.somme_taux_effectifs_in.clone();
    let mut smic_reference: Money;
    smic_reference = coefficient_rgdu_in.smic_reference_in.clone();
    let mut remuneration: Money;
    remuneration = coefficient_rgdu_in.remuneration_in.clone();
    let mut tdelta_retenu: Option<(Decimal, SourcePosition)>;
    tdelta_retenu = Some((
        tdelta_retenu_selon_taux_effectifs(
            rgdu_tmin.clone(),
            rgdu_tdelta.clone(),
            somme_taux_effectifs.clone(),
        )?,
        LOC_POS_37,
    ));
    let mut valeur_maximale: Option<(Decimal, SourcePosition)>;
    let mut valeur_maximale__1: Decimal;
    match &tdelta_retenu {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_39],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            valeur_maximale__1 = arg.0.clone();
        }
    }
    valeur_maximale = Some((
        rt::o_add_rat_rat(rgdu_tmin.clone(), valeur_maximale__1.clone())?,
        LOC_POS_38,
    ));
    let mut base: Option<(Decimal, SourcePosition)>;
    base = Some((
        rt::o_mult_rat_rat(
            rt::o_div_rat_rat(
                LOC_POS_40,
                rt::o_torat_int(rt::integer_of_i64(1i64))?,
                rt::o_torat_int(rt::integer_of_i64(2i64))?,
            )?,
            rt::o_sub_rat_rat(
                rt::o_mult_rat_rat(
                    rt::o_torat_int(rt::integer_of_i64(3i64))?,
                    rt::o_div_mon_mon(LOC_POS_42, smic_reference.clone(), remuneration.clone())?,
                )?,
                rt::o_torat_int(rt::integer_of_i64(1i64))?,
            )?,
        )?,
        LOC_POS_41,
    ));
    let mut coefficient: Decimal;
    let mut coefficient__1: Option<(Decimal, SourcePosition)>;
    let mut coefficient__2: Option<(Decimal, SourcePosition)>;
    if (rt::o_lte(
        LOC_POS_47,
        remuneration.clone(),
        arrondis::zero_euro__valeur()?,
    )? || rt::o_gte(
        LOC_POS_48,
        rt::o_torat_mon(remuneration.clone())?,
        rt::o_mult_rat_rat(
            rt::o_torat_mon(smic_reference.clone())?,
            rgdu_seuil_sortie_multiple_smic.clone(),
        )?,
    )?) {
        coefficient__2 = Some((rt::o_torat_int(rt::integer_of_i64(0i64))?, LOC_POS_49));
    } else {
        coefficient__2 = None;
    }
    match &coefficient__2 {
        None => {
            let mut coefficient__3: Decimal;
            match &valeur_maximale {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_44],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    coefficient__3 = arg.0.clone();
                }
            }
            let mut coefficient__4: Decimal;
            match &tdelta_retenu {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_45],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    coefficient__4 = arg.0.clone();
                }
            }
            let mut coefficient__5: Decimal;
            match &base {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_46],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    coefficient__5 = arg.0.clone();
                }
            }
            coefficient__1 = Some((
                decimal_fr::min(
                    coefficient__3.clone(),
                    arrondis::arrondi_dix_millieme_plus_proche(rt::o_add_rat_rat(
                        rgdu_tmin.clone(),
                        rt::o_mult_rat_rat(
                            coefficient__4.clone(),
                            puissance(coefficient__5.clone(), rgdu_p.clone())?,
                        )?,
                    )?)?,
                )?,
                LOC_POS_43,
            ));
        }
        Some(x) => {
            let x = x.clone();
            coefficient__1 = Some(x.clone());
        }
    }
    match &coefficient__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_10],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            coefficient = arg.0.clone();
        }
    }
    return Ok(CoefficientRgdu {
        coefficient: coefficient.clone(),
    });
}

/// Accesseur de [coefficient_rgdu] comme valeur de première classe.
pub fn coefficient_rgdu__valeur() -> Result<Rc<dyn Fn(CoefficientRgduIn) -> Result<CoefficientRgdu>>>
{
    Ok(Rc::new(coefficient_rgdu))
}

pub fn rgdu_mois(rgdu_mois_in: RgduMoisIn) -> Result<RgduMois> {
    let mut eligible: bool;
    eligible = rgdu_mois_in.eligible_in.clone();
    let mut mode: ModeRegularisation;
    mode = rgdu_mois_in.mode_in.clone();
    let mut dernier_mois: bool;
    dernier_mois = rgdu_mois_in.dernier_mois_in.clone();
    let mut rgdu_tmin: Decimal;
    rgdu_tmin = rgdu_mois_in.rgdu_tmin_in.clone();
    let mut rgdu_tdelta: Decimal;
    rgdu_tdelta = rgdu_mois_in.rgdu_tdelta_in.clone();
    let mut rgdu_p: Decimal;
    rgdu_p = rgdu_mois_in.rgdu_p_in.clone();
    let mut rgdu_seuil_sortie_multiple_smic: Decimal;
    rgdu_seuil_sortie_multiple_smic = rgdu_mois_in.rgdu_seuil_sortie_multiple_smic_in.clone();
    let mut somme_taux_effectifs: Decimal;
    somme_taux_effectifs = rgdu_mois_in.somme_taux_effectifs_in.clone();
    let mut remuneration_mois: Money;
    remuneration_mois = rgdu_mois_in.remuneration_mois_in.clone();
    let mut smic_mois: Money;
    smic_mois = rgdu_mois_in.smic_mois_in.clone();
    let mut cumul_remuneration_anterieure: Money;
    cumul_remuneration_anterieure = rgdu_mois_in.cumul_remuneration_anterieure_in.clone();
    let mut cumul_smic_anterieur: Money;
    cumul_smic_anterieur = rgdu_mois_in.cumul_smic_anterieur_in.clone();
    let mut cumul_reduction_anterieure: Money;
    cumul_reduction_anterieure = rgdu_mois_in.cumul_reduction_anterieure_in.clone();
    let mut coefficient_mois: Option<(CoefficientRgdu, SourcePosition)>;
    let mut result: CoefficientRgdu;
    result = coefficient_rgdu(CoefficientRgduIn {
        rgdu_tmin_in: rgdu_tmin.clone(),
        rgdu_tdelta_in: rgdu_tdelta.clone(),
        rgdu_p_in: rgdu_p.clone(),
        rgdu_seuil_sortie_multiple_smic_in: rgdu_seuil_sortie_multiple_smic.clone(),
        somme_taux_effectifs_in: somme_taux_effectifs.clone(),
        smic_reference_in: smic_mois.clone(),
        remuneration_in: remuneration_mois.clone(),
    })?;
    let mut result__1: CoefficientRgdu;
    result__1 = CoefficientRgdu {
        coefficient: result.coefficient.clone(),
    };
    coefficient_mois = Some((result__1.clone(), LOC_POS_50));
    let mut coefficient_cumule: Option<(CoefficientRgdu, SourcePosition)>;
    let mut result__2: CoefficientRgdu;
    result__2 = coefficient_rgdu(CoefficientRgduIn {
        rgdu_tmin_in: rgdu_tmin.clone(),
        rgdu_tdelta_in: rgdu_tdelta.clone(),
        rgdu_p_in: rgdu_p.clone(),
        rgdu_seuil_sortie_multiple_smic_in: rgdu_seuil_sortie_multiple_smic.clone(),
        somme_taux_effectifs_in: somme_taux_effectifs.clone(),
        smic_reference_in: rt::o_add_mon_mon(cumul_smic_anterieur.clone(), smic_mois.clone())?,
        remuneration_in: rt::o_add_mon_mon(
            cumul_remuneration_anterieure.clone(),
            remuneration_mois.clone(),
        )?,
    })?;
    let mut result__3: CoefficientRgdu;
    result__3 = CoefficientRgdu {
        coefficient: result__2.coefficient.clone(),
    };
    coefficient_cumule = Some((result__3.clone(), LOC_POS_51));
    let mut coefficient: Decimal;
    let mut coefficient__1: Decimal;
    match &mode {
        ModeRegularisation::Progressive(_) => {
            let mut coefficient__2: CoefficientRgdu;
            match &coefficient_cumule {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_53],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    coefficient__2 = arg.0.clone();
                }
            }
            coefficient__1 = coefficient__2.coefficient.clone();
        }
        ModeRegularisation::Annuelle(_) => {
            if dernier_mois.clone() {
                let mut coefficient__2: CoefficientRgdu;
                match &coefficient_cumule {
                    None => {
                        return Err(rt::Error::new(
                            rt::ErrorKind::NoValue,
                            vec![LOC_POS_54],
                            None,
                        ));
                    }
                    Some(arg) => {
                        let arg = arg.clone();
                        coefficient__2 = arg.0.clone();
                    }
                }
                coefficient__1 = coefficient__2.coefficient.clone();
            } else {
                let mut coefficient__2: CoefficientRgdu;
                match &coefficient_mois {
                    None => {
                        return Err(rt::Error::new(
                            rt::ErrorKind::NoValue,
                            vec![LOC_POS_55],
                            None,
                        ));
                    }
                    Some(arg) => {
                        let arg = arg.clone();
                        coefficient__2 = arg.0.clone();
                    }
                }
                coefficient__1 = coefficient__2.coefficient.clone();
            }
        }
    }
    let mut coefficient__2: Option<(Decimal, SourcePosition)> =
        Some((coefficient__1.clone(), LOC_POS_52));
    match &coefficient__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_11],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            coefficient = arg.0.clone();
        }
    }
    let mut reduction_cumulee: Money;
    let mut reduction_cumulee__1: Money;
    match &mode {
        ModeRegularisation::Progressive(_) => {
            reduction_cumulee__1 = arrondis::montant_au_taux(
                rt::o_add_mon_mon(
                    cumul_remuneration_anterieure.clone(),
                    remuneration_mois.clone(),
                )?,
                coefficient.clone(),
            )?;
        }
        ModeRegularisation::Annuelle(_) => {
            if dernier_mois.clone() {
                reduction_cumulee__1 = arrondis::montant_au_taux(
                    rt::o_add_mon_mon(
                        cumul_remuneration_anterieure.clone(),
                        remuneration_mois.clone(),
                    )?,
                    coefficient.clone(),
                )?;
            } else {
                reduction_cumulee__1 = rt::o_add_mon_mon(
                    cumul_reduction_anterieure.clone(),
                    arrondis::montant_au_taux(remuneration_mois.clone(), coefficient.clone())?,
                )?;
            }
        }
    }
    let mut reduction_cumulee__2: Option<(Money, SourcePosition)> =
        Some((reduction_cumulee__1.clone(), LOC_POS_56));
    match &reduction_cumulee__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_12],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            reduction_cumulee = arg.0.clone();
        }
    }
    let mut reduction_mois: Money;
    let mut reduction_mois__1: Option<(Money, SourcePosition)>;
    let mut reduction_mois__2: Option<(Money, SourcePosition)>;
    if (!eligible.clone()) {
        reduction_mois__2 = Some((arrondis::zero_euro__valeur()?, LOC_POS_58));
    } else {
        reduction_mois__2 = None;
    }
    match &reduction_mois__2 {
        None => {
            reduction_mois__1 = Some((
                rt::o_sub_mon_mon(
                    reduction_cumulee.clone(),
                    cumul_reduction_anterieure.clone(),
                )?,
                LOC_POS_57,
            ));
        }
        Some(x) => {
            let x = x.clone();
            reduction_mois__1 = Some(x.clone());
        }
    }
    match &reduction_mois__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_13],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            reduction_mois = arg.0.clone();
        }
    }
    return Ok(RgduMois {
        coefficient: coefficient.clone(),
        reduction_cumulee: reduction_cumulee.clone(),
        reduction_mois: reduction_mois.clone(),
    });
}

/// Accesseur de [rgdu_mois] comme valeur de première classe.
pub fn rgdu_mois__valeur() -> Result<Rc<dyn Fn(RgduMoisIn) -> Result<RgduMois>>> {
    Ok(Rc::new(rgdu_mois))
}

pub fn taux_rgdu(taux_rgdu_in: TauxRgduIn) -> Result<TauxRgdu> {
    let mut maladie_employeur: Decimal;
    maladie_employeur = taux_rgdu_in.maladie_employeur_in.clone();
    let mut vieillesse_plafonnee_employeur: Decimal;
    vieillesse_plafonnee_employeur = taux_rgdu_in.vieillesse_plafonnee_employeur_in.clone();
    let mut vieillesse_deplafonnee_employeur: Decimal;
    vieillesse_deplafonnee_employeur = taux_rgdu_in.vieillesse_deplafonnee_employeur_in.clone();
    let mut allocations_familiales_employeur: Decimal;
    allocations_familiales_employeur = taux_rgdu_in.allocations_familiales_employeur_in.clone();
    let mut fnal_employeur: Decimal;
    fnal_employeur = taux_rgdu_in.fnal_employeur_in.clone();
    let mut csa_employeur: Decimal;
    csa_employeur = taux_rgdu_in.csa_employeur_in.clone();
    let mut chomage_employeur: Decimal;
    chomage_employeur = taux_rgdu_in.chomage_employeur_in.clone();
    let mut at_mp_taux: Decimal;
    at_mp_taux = taux_rgdu_in.at_mp_taux_in.clone();
    let mut rgdu_at_mp_taux_imputable_max: Decimal;
    rgdu_at_mp_taux_imputable_max = taux_rgdu_in.rgdu_at_mp_taux_imputable_max_in.clone();
    let mut rgdu_part_retraite_complementaire_imputable: Decimal;
    rgdu_part_retraite_complementaire_imputable = taux_rgdu_in
        .rgdu_part_retraite_complementaire_imputable_in
        .clone();
    let mut rgdu_tmin: Decimal;
    rgdu_tmin = taux_rgdu_in.rgdu_tmin_in.clone();
    let mut rgdu_tdelta: Decimal;
    rgdu_tdelta = taux_rgdu_in.rgdu_tdelta_in.clone();
    let mut somme_taux_effectifs: Decimal;
    let mut somme_taux_effectifs__1: Option<(Decimal, SourcePosition)> = Some((
        rt::o_add_rat_rat(
            rt::o_add_rat_rat(
                rt::o_add_rat_rat(
                    rt::o_add_rat_rat(
                        rt::o_add_rat_rat(
                            rt::o_add_rat_rat(
                                rt::o_add_rat_rat(
                                    rt::o_add_rat_rat(
                                        maladie_employeur.clone(),
                                        vieillesse_plafonnee_employeur.clone(),
                                    )?,
                                    vieillesse_deplafonnee_employeur.clone(),
                                )?,
                                allocations_familiales_employeur.clone(),
                            )?,
                            fnal_employeur.clone(),
                        )?,
                        csa_employeur.clone(),
                    )?,
                    chomage_employeur.clone(),
                )?,
                decimal_fr::min(at_mp_taux.clone(), rgdu_at_mp_taux_imputable_max.clone())?,
            )?,
            rgdu_part_retraite_complementaire_imputable.clone(),
        )?,
        LOC_POS_59,
    ));
    match &somme_taux_effectifs__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_14],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            somme_taux_effectifs = arg.0.clone();
        }
    }
    let mut somme_taux_urssaf: Decimal;
    let mut somme_taux_urssaf__1: Option<(Decimal, SourcePosition)> = Some((
        rt::o_sub_rat_rat(
            somme_taux_effectifs.clone(),
            rgdu_part_retraite_complementaire_imputable.clone(),
        )?,
        LOC_POS_60,
    ));
    match &somme_taux_urssaf__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_15],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            somme_taux_urssaf = arg.0.clone();
        }
    }
    let mut valeur_maximale_coefficient: Decimal;
    let mut valeur_maximale_coefficient__1: Option<(Decimal, SourcePosition)> = Some((
        rt::o_add_rat_rat(
            rgdu_tmin.clone(),
            tdelta_retenu_selon_taux_effectifs(
                rgdu_tmin.clone(),
                rgdu_tdelta.clone(),
                somme_taux_effectifs.clone(),
            )?,
        )?,
        LOC_POS_61,
    ));
    match &valeur_maximale_coefficient__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_16],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            valeur_maximale_coefficient = arg.0.clone();
        }
    }
    return Ok(TauxRgdu {
        somme_taux_effectifs: somme_taux_effectifs.clone(),
        somme_taux_urssaf: somme_taux_urssaf.clone(),
        valeur_maximale_coefficient: valeur_maximale_coefficient.clone(),
    });
}

/// Accesseur de [taux_rgdu] comme valeur de première classe.
pub fn taux_rgdu__valeur() -> Result<Rc<dyn Fn(TauxRgduIn) -> Result<TauxRgdu>>> {
    Ok(Rc::new(taux_rgdu))
}
