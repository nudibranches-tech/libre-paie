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
pub struct PalierAnciennete {
    pub annees: Integer,
    pub jours: Decimal,
}

impl CatalaValue for PalierAnciennete {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PalierAnciennete",
            fields: vec![
                ("annees", self.annees.embed()),
                ("jours", self.jours.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct AcquisitionCongesIn {
    pub mois_travail_effectif_in: Decimal,
    pub mois_arret_non_professionnel_in: Decimal,
    pub mois_arret_avec_maintien_conventionnel_in: Decimal,
    pub convention_syntec_applicable_in: bool,
    pub jours_par_mois_in: Decimal,
    pub jours_par_mois_arret_non_professionnel_in: Decimal,
    pub plafond_jours_arret_non_professionnel_in: Decimal,
    pub plafond_jours_total_in: Decimal,
}

impl CatalaValue for AcquisitionCongesIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "AcquisitionConges_in",
            fields: vec![
                (
                    "mois_travail_effectif_in",
                    self.mois_travail_effectif_in.embed(),
                ),
                (
                    "mois_arret_non_professionnel_in",
                    self.mois_arret_non_professionnel_in.embed(),
                ),
                (
                    "mois_arret_avec_maintien_conventionnel_in",
                    self.mois_arret_avec_maintien_conventionnel_in.embed(),
                ),
                (
                    "convention_syntec_applicable_in",
                    self.convention_syntec_applicable_in.embed(),
                ),
                ("jours_par_mois_in", self.jours_par_mois_in.embed()),
                (
                    "jours_par_mois_arret_non_professionnel_in",
                    self.jours_par_mois_arret_non_professionnel_in.embed(),
                ),
                (
                    "plafond_jours_arret_non_professionnel_in",
                    self.plafond_jours_arret_non_professionnel_in.embed(),
                ),
                (
                    "plafond_jours_total_in",
                    self.plafond_jours_total_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct AcquisitionConges {
    pub jours_acquis_travail: Decimal,
    pub jours_acquis_arret: Decimal,
    pub jours_acquis: Decimal,
}

impl CatalaValue for AcquisitionConges {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "AcquisitionConges",
            fields: vec![
                ("jours_acquis_travail", self.jours_acquis_travail.embed()),
                ("jours_acquis_arret", self.jours_acquis_arret.embed()),
                ("jours_acquis", self.jours_acquis.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct EquivalenceMoisIn {
    pub jours_calendaires_presence_in: Decimal,
    pub jours_lundi_samedi_presence_in: Decimal,
    pub semaines_par_mois_in: Decimal,
    pub jours_travail_par_mois_in: Decimal,
}

impl CatalaValue for EquivalenceMoisIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "EquivalenceMois_in",
            fields: vec![
                (
                    "jours_calendaires_presence_in",
                    self.jours_calendaires_presence_in.embed(),
                ),
                (
                    "jours_lundi_samedi_presence_in",
                    self.jours_lundi_samedi_presence_in.embed(),
                ),
                ("semaines_par_mois_in", self.semaines_par_mois_in.embed()),
                (
                    "jours_travail_par_mois_in",
                    self.jours_travail_par_mois_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct EquivalenceMois {
    pub part_mois: Decimal,
}

impl CatalaValue for EquivalenceMois {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "EquivalenceMois",
            fields: vec![("part_mois", self.part_mois.embed())],
        }
    }
}

#[derive(Clone)]
pub struct CongesAncienneteIn {
    pub annees_anciennete_in: Integer,
    pub paliers_in: Array<PalierAnciennete>,
}

impl CatalaValue for CongesAncienneteIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "CongesAnciennete_in",
            fields: vec![
                ("annees_anciennete_in", self.annees_anciennete_in.embed()),
                ("paliers_in", self.paliers_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct CongesAnciennete {
    pub jours_ouvres_supplementaires: Decimal,
}

impl CatalaValue for CongesAnciennete {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "CongesAnciennete",
            fields: vec![(
                "jours_ouvres_supplementaires",
                self.jours_ouvres_supplementaires.embed(),
            )],
        }
    }
}

#[derive(Clone)]
pub struct ReportMaladieIn {
    pub date_reprise_in: Date,
    pub date_information_in: Date,
    pub duree_report_in: Duration,
    pub delai_information_in: Duration,
    pub suspendu_depuis_un_an_a_la_fin_de_la_reference_in: bool,
    pub date_fin_periode_reference_in: Date,
}

impl CatalaValue for ReportMaladieIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ReportMaladie_in",
            fields: vec![
                ("date_reprise_in", self.date_reprise_in.embed()),
                ("date_information_in", self.date_information_in.embed()),
                ("duree_report_in", self.duree_report_in.embed()),
                ("delai_information_in", self.delai_information_in.embed()),
                (
                    "suspendu_depuis_un_an_a_la_fin_de_la_reference_in",
                    self.suspendu_depuis_un_an_a_la_fin_de_la_reference_in
                        .embed(),
                ),
                (
                    "date_fin_periode_reference_in",
                    self.date_fin_periode_reference_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct ReportMaladie {
    pub date_limite_information: Date,
    pub information_dans_le_delai: bool,
    pub report_expire_avant_la_reprise: bool,
    pub fin_periode_report: Date,
}

impl CatalaValue for ReportMaladie {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ReportMaladie",
            fields: vec![
                (
                    "date_limite_information",
                    self.date_limite_information.embed(),
                ),
                (
                    "information_dans_le_delai",
                    self.information_dans_le_delai.embed(),
                ),
                (
                    "report_expire_avant_la_reprise",
                    self.report_expire_avant_la_reprise.embed(),
                ),
                ("fin_periode_report", self.fin_periode_report.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct IndemniteCongesIn {
    pub remuneration_reference_in: Money,
    pub remuneration_arrets_non_professionnels_in: Money,
    pub fraction_indemnite_in: Decimal,
    pub prise_en_compte_arrets_non_professionnels_in: Decimal,
    pub jours_indemnises_in: Decimal,
    pub jours_droit_in: Decimal,
    pub jours_fractionnement_in: Decimal,
    pub remuneration_maintien_in: Money,
}

impl CatalaValue for IndemniteCongesIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "IndemniteConges_in",
            fields: vec![
                (
                    "remuneration_reference_in",
                    self.remuneration_reference_in.embed(),
                ),
                (
                    "remuneration_arrets_non_professionnels_in",
                    self.remuneration_arrets_non_professionnels_in.embed(),
                ),
                ("fraction_indemnite_in", self.fraction_indemnite_in.embed()),
                (
                    "prise_en_compte_arrets_non_professionnels_in",
                    self.prise_en_compte_arrets_non_professionnels_in.embed(),
                ),
                ("jours_indemnises_in", self.jours_indemnises_in.embed()),
                ("jours_droit_in", self.jours_droit_in.embed()),
                (
                    "jours_fractionnement_in",
                    self.jours_fractionnement_in.embed(),
                ),
                (
                    "remuneration_maintien_in",
                    self.remuneration_maintien_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct IndemniteConges {
    pub indemnite_dixieme: Money,
    pub indemnite: Money,
    pub maintien_plus_favorable: bool,
}

impl CatalaValue for IndemniteConges {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "IndemniteConges",
            fields: vec![
                ("indemnite_dixieme", self.indemnite_dixieme.embed()),
                ("indemnite", self.indemnite.embed()),
                (
                    "maintien_plus_favorable",
                    self.maintien_plus_favorable.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct PeriodePriseIn {
    pub date_prise_in: Date,
    pub date_fin_exercice_in: Date,
    pub mois_debut_in: Integer,
    pub mois_fin_in: Integer,
}

impl CatalaValue for PeriodePriseIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PeriodePrise_in",
            fields: vec![
                ("date_prise_in", self.date_prise_in.embed()),
                ("date_fin_exercice_in", self.date_fin_exercice_in.embed()),
                ("mois_debut_in", self.mois_debut_in.embed()),
                ("mois_fin_in", self.mois_fin_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct PeriodePrise {
    pub hors_periode: bool,
}

impl CatalaValue for PeriodePrise {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PeriodePrise",
            fields: vec![("hors_periode", self.hors_periode.embed())],
        }
    }
}

#[derive(Clone)]
pub struct FractionnementIn {
    pub jours_hors_periode_in: Decimal,
    pub jours_principal_dus_in: Decimal,
    pub jours_hors_periode_ouvres_in: Decimal,
    pub jours_principal_dus_ouvres_in: Decimal,
    pub accord_individuel_derogation_in: bool,
    pub convention_syntec_applicable_in: bool,
    pub plafond_principal_in: Decimal,
    pub seuil_un_jour_in: Decimal,
    pub seuil_deux_jours_in: Decimal,
    pub jours_un_jour_in: Decimal,
    pub jours_deux_jours_in: Decimal,
    pub syntec_plafond_principal_in: Decimal,
    pub syntec_seuil_un_jour_in: Decimal,
    pub syntec_seuil_deux_jours_in: Decimal,
    pub syntec_jours_un_jour_in: Decimal,
    pub syntec_jours_deux_jours_in: Decimal,
}

impl CatalaValue for FractionnementIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "Fractionnement_in",
            fields: vec![
                ("jours_hors_periode_in", self.jours_hors_periode_in.embed()),
                (
                    "jours_principal_dus_in",
                    self.jours_principal_dus_in.embed(),
                ),
                (
                    "jours_hors_periode_ouvres_in",
                    self.jours_hors_periode_ouvres_in.embed(),
                ),
                (
                    "jours_principal_dus_ouvres_in",
                    self.jours_principal_dus_ouvres_in.embed(),
                ),
                (
                    "accord_individuel_derogation_in",
                    self.accord_individuel_derogation_in.embed(),
                ),
                (
                    "convention_syntec_applicable_in",
                    self.convention_syntec_applicable_in.embed(),
                ),
                ("plafond_principal_in", self.plafond_principal_in.embed()),
                ("seuil_un_jour_in", self.seuil_un_jour_in.embed()),
                ("seuil_deux_jours_in", self.seuil_deux_jours_in.embed()),
                ("jours_un_jour_in", self.jours_un_jour_in.embed()),
                ("jours_deux_jours_in", self.jours_deux_jours_in.embed()),
                (
                    "syntec_plafond_principal_in",
                    self.syntec_plafond_principal_in.embed(),
                ),
                (
                    "syntec_seuil_un_jour_in",
                    self.syntec_seuil_un_jour_in.embed(),
                ),
                (
                    "syntec_seuil_deux_jours_in",
                    self.syntec_seuil_deux_jours_in.embed(),
                ),
                (
                    "syntec_jours_un_jour_in",
                    self.syntec_jours_un_jour_in.embed(),
                ),
                (
                    "syntec_jours_deux_jours_in",
                    self.syntec_jours_deux_jours_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct Fractionnement {
    pub jours_supplementaires: Decimal,
    pub en_jours_ouvres: bool,
}

impl CatalaValue for Fractionnement {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "Fractionnement",
            fields: vec![
                ("jours_supplementaires", self.jours_supplementaires.embed()),
                ("en_jours_ouvres", self.en_jours_ouvres.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct EquivalenceOuvresIn {
    pub equivalence_ouvres_in: Decimal,
    pub semaine_decomptee_in: Decimal,
    pub jours_semaine_ouvrables_in: Decimal,
}

impl CatalaValue for EquivalenceOuvresIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "EquivalenceOuvres_in",
            fields: vec![
                ("equivalence_ouvres_in", self.equivalence_ouvres_in.embed()),
                ("semaine_decomptee_in", self.semaine_decomptee_in.embed()),
                (
                    "jours_semaine_ouvrables_in",
                    self.jours_semaine_ouvrables_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct EquivalenceOuvres {
    pub rapport_retenu: Decimal,
}

impl CatalaValue for EquivalenceOuvres {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "EquivalenceOuvres",
            fields: vec![("rapport_retenu", self.rapport_retenu.embed())],
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    52,
    12,
    52,
    32,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    53,
    12,
    53,
    30,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    54,
    12,
    54,
    24,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    69,
    12,
    69,
    21,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    76,
    12,
    76,
    40,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    91,
    12,
    91,
    35,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    92,
    12,
    92,
    37,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    93,
    12,
    93,
    42,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    94,
    12,
    94,
    30,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    114,
    12,
    114,
    29,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    115,
    12,
    115,
    21,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    116,
    12,
    116,
    35,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    127,
    12,
    127,
    24,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    165,
    12,
    165,
    33,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    167,
    12,
    167,
    27,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    177,
    12,
    177,
    26,
    &[
        "Déclarations",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    213,
    5,
    213,
    48,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    213,
    5,
    213,
    68,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    216,
    5,
    216,
    57,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    219,
    5,
    221,
    49,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    221,
    23,
    221,
    36,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    221,
    38,
    221,
    48,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    223,
    3,
    223,
    55,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    223,
    13,
    223,
    55,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    224,
    3,
    224,
    70,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    224,
    13,
    224,
    70,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    225,
    3,
    225,
    45,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    225,
    13,
    225,
    45,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    226,
    3,
    226,
    50,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    226,
    13,
    226,
    50,
    &[
        "Code du travail, article L3141-4",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    294,
    48,
    294,
    69,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_31: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    296,
    46,
    296,
    74,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_32: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    302,
    5,
    302,
    67,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_33: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    308,
    5,
    308,
    74,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_34: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    311,
    5,
    311,
    48,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_35: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    311,
    22,
    311,
    48,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_36: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    314,
    5,
    316,
    74,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_37: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    316,
    49,
    316,
    73,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_38: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    319,
    5,
    322,
    53,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_39: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    324,
    3,
    324,
    83,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_40: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    324,
    13,
    324,
    83,
    &[
        "Convention Syntec, article 5.5",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_41: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    349,
    5,
    353,
    40,
    &[
        "Convention Syntec, article 5.1, 2. Congés d'ancienneté",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_42: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    351,
    17,
    351,
    51,
    &[
        "Convention Syntec, article 5.1, 2. Congés d'ancienneté",
        "Acquisition",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_43: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    406,
    5,
    406,
    68,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_44: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    409,
    5,
    409,
    48,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_45: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    412,
    5,
    412,
    77,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_46: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    415,
    52,
    415,
    56,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_47: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    420,
    22,
    420,
    52,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_48: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    420,
    22,
    420,
    68,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_49: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    424,
    5,
    424,
    67,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_50: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    430,
    5,
    432,
    77,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_51: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    431,
    11,
    431,
    41,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_52: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    432,
    11,
    432,
    41,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_53: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    432,
    11,
    432,
    77,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_54: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    432,
    44,
    432,
    77,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_55: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    434,
    3,
    434,
    45,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_56: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    434,
    13,
    434,
    45,
    &[
        "Code du travail, article L3141-19-3",
        "Report pour maladie",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_57: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    498,
    5,
    498,
    39,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_58: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    501,
    5,
    506,
    64,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_59: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    506,
    11,
    506,
    63,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_60: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    506,
    31,
    506,
    62,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_61: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    509,
    5,
    509,
    46,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_62: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    512,
    31,
    512,
    48,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_63: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    517,
    22,
    517,
    43,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_64: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    519,
    3,
    519,
    44,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_65: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    519,
    13,
    519,
    44,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_66: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    520,
    3,
    520,
    49,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_67: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    520,
    13,
    520,
    49,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_68: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    521,
    3,
    521,
    47,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_69: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    521,
    13,
    521,
    47,
    &[
        "Code du travail, article L3141-28",
        "Indemnité de congés payés",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_70: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    593,
    5,
    593,
    53,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_71: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    593,
    25,
    593,
    53,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_72: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    596,
    5,
    596,
    53,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_73: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    596,
    5,
    600,
    60,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_74: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    596,
    40,
    596,
    53,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_75: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    597,
    8,
    597,
    56,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_76: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    597,
    43,
    597,
    56,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_77: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    598,
    9,
    598,
    57,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_78: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    598,
    44,
    598,
    57,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_79: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    599,
    13,
    599,
    57,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_80: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    600,
    16,
    600,
    58,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_81: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    604,
    5,
    606,
    23,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_82: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    604,
    8,
    604,
    47,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_83: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    609,
    5,
    611,
    23,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_84: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    609,
    8,
    609,
    55,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_85: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    609,
    29,
    609,
    55,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_86: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    610,
    32,
    610,
    58,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_87: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    614,
    5,
    616,
    23,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_88: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    614,
    8,
    614,
    61,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_89: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    619,
    5,
    621,
    23,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_90: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    619,
    8,
    619,
    69,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_91: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    619,
    36,
    619,
    69,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_92: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    620,
    39,
    620,
    72,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_93: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    625,
    5,
    630,
    29,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_94: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    627,
    10,
    627,
    23,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_95: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    627,
    10,
    627,
    43,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_96: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    629,
    12,
    629,
    25,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_97: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    629,
    12,
    629,
    42,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_98: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    636,
    5,
    643,
    29,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_99: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    638,
    10,
    638,
    30,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_100: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    638,
    10,
    638,
    57,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_101: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    641,
    12,
    641,
    32,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_102: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    641,
    12,
    641,
    56,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_103: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    645,
    37,
    645,
    65,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_104: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    648,
    30,
    648,
    73,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_105: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    649,
    36,
    649,
    54,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_106: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    650,
    3,
    650,
    43,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_107: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    650,
    13,
    650,
    43,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_108: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    650,
    35,
    650,
    43,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_109: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    651,
    3,
    651,
    47,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

const LOC_POS_110: SourcePosition = SourcePosition::new(
    "conges/conges_payes.catala_fr",
    651,
    13,
    651,
    47,
    &[
        "Équivalence jours ouvrés et jours ouvrables",
        "Fractionnement",
        "Congés payés : acquisition, report pour maladie, indemnité",
    ],
);

pub fn acquisition_conges(acquisition_conges_in: AcquisitionCongesIn) -> Result<AcquisitionConges> {
    acquisition_conges__trace(acquisition_conges_in, &rt::PuitsMuet)
}

/// Variante de [acquisition_conges] qui envoie ses traces (debug_print) au puits donné.
pub fn acquisition_conges__trace(
    acquisition_conges_in: AcquisitionCongesIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<AcquisitionConges> {
    let mut mois_travail_effectif: Decimal;
    mois_travail_effectif = acquisition_conges_in.mois_travail_effectif_in.clone();
    let mut mois_arret_non_professionnel: Decimal;
    mois_arret_non_professionnel = acquisition_conges_in
        .mois_arret_non_professionnel_in
        .clone();
    let mut mois_arret_avec_maintien_conventionnel: Decimal;
    mois_arret_avec_maintien_conventionnel = acquisition_conges_in
        .mois_arret_avec_maintien_conventionnel_in
        .clone();
    let mut convention_syntec_applicable: bool;
    convention_syntec_applicable = acquisition_conges_in
        .convention_syntec_applicable_in
        .clone();
    let mut jours_par_mois: Decimal;
    jours_par_mois = acquisition_conges_in.jours_par_mois_in.clone();
    let mut jours_par_mois_arret_non_professionnel: Decimal;
    jours_par_mois_arret_non_professionnel = acquisition_conges_in
        .jours_par_mois_arret_non_professionnel_in
        .clone();
    let mut plafond_jours_arret_non_professionnel: Decimal;
    plafond_jours_arret_non_professionnel = acquisition_conges_in
        .plafond_jours_arret_non_professionnel_in
        .clone();
    let mut plafond_jours_total: Decimal;
    plafond_jours_total = acquisition_conges_in.plafond_jours_total_in.clone();
    let mut mois_comptes_comme_travail: Option<(Decimal, SourcePosition)>;
    let mut mois_comptes_comme_travail__1: Option<(Decimal, SourcePosition)>;
    if convention_syntec_applicable.clone() {
        mois_comptes_comme_travail__1 = Some((
            rt::o_add_rat_rat(
                mois_travail_effectif.clone(),
                mois_arret_avec_maintien_conventionnel.clone(),
            )?,
            LOC_POS_32,
        ));
    } else {
        mois_comptes_comme_travail__1 = None;
    }
    match &mois_comptes_comme_travail__1 {
        None => {
            mois_comptes_comme_travail = Some((mois_travail_effectif.clone(), LOC_POS_30));
        }
        Some(x) => {
            let x = x.clone();
            mois_comptes_comme_travail = Some(x.clone());
        }
    }
    let mut mois_comptes_comme_arret: Option<(Decimal, SourcePosition)>;
    let mut mois_comptes_comme_arret__1: Option<(Decimal, SourcePosition)>;
    if convention_syntec_applicable.clone() {
        mois_comptes_comme_arret__1 = Some((
            rt::o_sub_rat_rat(
                mois_arret_non_professionnel.clone(),
                mois_arret_avec_maintien_conventionnel.clone(),
            )?,
            LOC_POS_33,
        ));
    } else {
        mois_comptes_comme_arret__1 = None;
    }
    match &mois_comptes_comme_arret__1 {
        None => {
            mois_comptes_comme_arret = Some((mois_arret_non_professionnel.clone(), LOC_POS_31));
        }
        Some(x) => {
            let x = x.clone();
            mois_comptes_comme_arret = Some(x.clone());
        }
    }
    let mut jours_acquis_travail: Decimal;
    let mut jours_acquis_travail__1: Decimal;
    match &mois_comptes_comme_travail {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_35],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_acquis_travail__1 = arg.0.clone();
        }
    }
    let mut jours_acquis_travail__2: Option<(Decimal, SourcePosition)> = Some((
        rt::o_mult_rat_rat(jours_par_mois.clone(), jours_acquis_travail__1.clone())?,
        LOC_POS_34,
    ));
    match &jours_acquis_travail__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_acquis_travail = arg.0.clone();
        }
    }
    let mut jours_acquis_arret: Decimal;
    let mut jours_acquis_arret__1: Decimal;
    match &mois_comptes_comme_arret {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_37],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_acquis_arret__1 = arg.0.clone();
        }
    }
    let mut jours_acquis_arret__2: Option<(Decimal, SourcePosition)> = Some((
        decimal_fr::min(
            plafond_jours_arret_non_professionnel.clone(),
            rt::o_mult_rat_rat(
                jours_par_mois_arret_non_professionnel.clone(),
                jours_acquis_arret__1.clone(),
            )?,
        )?,
        LOC_POS_36,
    ));
    match &jours_acquis_arret__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_acquis_arret = arg.0.clone();
        }
    }
    let mut jours_acquis: Decimal;
    let mut jours_acquis__1: Option<(Decimal, SourcePosition)> = Some((
        decimal_fr::min(
            plafond_jours_total.clone(),
            arrondis::entier_immediatement_superieur(rt::o_add_rat_rat(
                jours_acquis_travail.clone(),
                jours_acquis_arret.clone(),
            )?)?,
        )?,
        LOC_POS_38,
    ));
    match &jours_acquis__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_acquis = arg.0.clone();
        }
    }
    if (!rt::o_lte(
        LOC_POS_40,
        mois_arret_avec_maintien_conventionnel.clone(),
        mois_arret_non_professionnel.clone(),
    )?) {
        let _ = rt::debug_print(
            __puits,
            "mois_arret_avec_maintien_conventionnel",
            &mois_arret_avec_maintien_conventionnel.clone(),
        );
        let _ = rt::debug_print(
            __puits,
            "mois_arret_non_professionnel",
            &mois_arret_non_professionnel.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_39],
            None,
        ));
    }
    return Ok(AcquisitionConges {
        jours_acquis_travail: jours_acquis_travail.clone(),
        jours_acquis_arret: jours_acquis_arret.clone(),
        jours_acquis: jours_acquis.clone(),
    });
}

/// Accesseur de [acquisition_conges] comme valeur de première classe.
pub fn acquisition_conges__valeur()
-> Result<Rc<dyn Fn(AcquisitionCongesIn) -> Result<AcquisitionConges>>> {
    Ok(Rc::new(acquisition_conges))
}

pub fn equivalence_mois(equivalence_mois_in: EquivalenceMoisIn) -> Result<EquivalenceMois> {
    equivalence_mois__trace(equivalence_mois_in, &rt::PuitsMuet)
}

/// Variante de [equivalence_mois] qui envoie ses traces (debug_print) au puits donné.
pub fn equivalence_mois__trace(
    equivalence_mois_in: EquivalenceMoisIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<EquivalenceMois> {
    let mut jours_calendaires_presence: Decimal;
    jours_calendaires_presence = equivalence_mois_in.jours_calendaires_presence_in.clone();
    let mut jours_lundi_samedi_presence: Decimal;
    jours_lundi_samedi_presence = equivalence_mois_in.jours_lundi_samedi_presence_in.clone();
    let mut semaines_par_mois: Decimal;
    semaines_par_mois = equivalence_mois_in.semaines_par_mois_in.clone();
    let mut jours_travail_par_mois: Decimal;
    jours_travail_par_mois = equivalence_mois_in.jours_travail_par_mois_in.clone();
    let mut part_semaines: Option<(Decimal, SourcePosition)>;
    part_semaines = Some((
        rt::o_div_rat_rat(
            LOC_POS_17,
            rt::o_div_rat_rat(
                LOC_POS_16,
                jours_calendaires_presence.clone(),
                rt::o_torat_int(rt::integer_of_i64(7i64))?,
            )?,
            semaines_par_mois.clone(),
        )?,
        LOC_POS_17,
    ));
    let mut part_jours: Option<(Decimal, SourcePosition)>;
    part_jours = Some((
        rt::o_div_rat_rat(
            LOC_POS_18,
            jours_lundi_samedi_presence.clone(),
            jours_travail_par_mois.clone(),
        )?,
        LOC_POS_18,
    ));
    let mut part_mois: Decimal;
    let mut part_mois__1: Decimal;
    match &part_semaines {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_20],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            part_mois__1 = arg.0.clone();
        }
    }
    let mut part_mois__2: Decimal;
    match &part_jours {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_21],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            part_mois__2 = arg.0.clone();
        }
    }
    let mut part_mois__3: Option<(Decimal, SourcePosition)> = Some((
        decimal_fr::min(
            rt::o_torat_int(rt::integer_of_i64(1i64))?,
            decimal_fr::max(part_mois__1.clone(), part_mois__2.clone())?,
        )?,
        LOC_POS_19,
    ));
    match &part_mois__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            part_mois = arg.0.clone();
        }
    }
    if (!rt::o_gte(
        LOC_POS_23,
        jours_calendaires_presence.clone(),
        rt::o_torat_int(rt::integer_of_i64(0i64))?,
    )?) {
        let _ = rt::debug_print(
            __puits,
            "jours_calendaires_presence",
            &jours_calendaires_presence.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_22],
            None,
        ));
    }
    if (!rt::o_lte(
        LOC_POS_25,
        jours_lundi_samedi_presence.clone(),
        jours_calendaires_presence.clone(),
    )?) {
        let _ = rt::debug_print(
            __puits,
            "jours_lundi_samedi_presence",
            &jours_lundi_samedi_presence.clone(),
        );
        let _ = rt::debug_print(
            __puits,
            "jours_calendaires_presence",
            &jours_calendaires_presence.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_24],
            None,
        ));
    }
    if (!rt::o_gt(
        LOC_POS_27,
        semaines_par_mois.clone(),
        rt::o_torat_int(rt::integer_of_i64(0i64))?,
    )?) {
        let _ = rt::debug_print(__puits, "semaines_par_mois", &semaines_par_mois.clone());
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_26],
            None,
        ));
    }
    if (!rt::o_gt(
        LOC_POS_29,
        jours_travail_par_mois.clone(),
        rt::o_torat_int(rt::integer_of_i64(0i64))?,
    )?) {
        let _ = rt::debug_print(
            __puits,
            "jours_travail_par_mois",
            &jours_travail_par_mois.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_28],
            None,
        ));
    }
    return Ok(EquivalenceMois {
        part_mois: part_mois.clone(),
    });
}

/// Accesseur de [equivalence_mois] comme valeur de première classe.
pub fn equivalence_mois__valeur() -> Result<Rc<dyn Fn(EquivalenceMoisIn) -> Result<EquivalenceMois>>>
{
    Ok(Rc::new(equivalence_mois))
}

pub fn conges_anciennete(conges_anciennete_in: CongesAncienneteIn) -> Result<CongesAnciennete> {
    let mut annees_anciennete: Integer;
    annees_anciennete = conges_anciennete_in.annees_anciennete_in.clone();
    let mut paliers: Array<PalierAnciennete>;
    paliers = conges_anciennete_in.paliers_in.clone();
    let mut jours_ouvres_supplementaires: Decimal;
    let mut jours_ouvres_supplementaires__1: Decimal;
    let mut jours_ouvres_supplementaires__2: Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>>;
    let jours_ouvres_supplementaires__2: Rc<dyn Fn(Decimal, Decimal) -> Result<Decimal>> = {
        Rc::new(move |x: Decimal, y: Decimal| -> Result<Decimal> {
            if rt::o_gt(LOC_POS_41, x.clone(), y.clone())? {
                return Ok(x.clone());
            } else {
                return Ok(y.clone());
            }
        })
    };
    let mut jours_ouvres_supplementaires__3: Rc<dyn Fn(PalierAnciennete) -> Result<Decimal>>;
    let jours_ouvres_supplementaires__3: Rc<dyn Fn(PalierAnciennete) -> Result<Decimal>> = {
        Rc::new(move |palier: PalierAnciennete| -> Result<Decimal> {
            return Ok(palier.jours.clone());
        })
    };
    let mut jours_ouvres_supplementaires__4: Rc<dyn Fn(PalierAnciennete) -> Result<bool>>;
    let jours_ouvres_supplementaires__4: Rc<dyn Fn(PalierAnciennete) -> Result<bool>> = {
        let annees_anciennete = annees_anciennete.clone();
        Rc::new(move |palier__1: PalierAnciennete| -> Result<bool> {
            return Ok(rt::o_lte(
                LOC_POS_42,
                palier__1.annees.clone(),
                annees_anciennete.clone(),
            )?);
        })
    };
    let mut jours_ouvres_supplementaires__5: Option<Decimal> = rt::o_reduce(
        &*jours_ouvres_supplementaires__2,
        rt::o_map(
            &*jours_ouvres_supplementaires__3,
            rt::o_filter(&*jours_ouvres_supplementaires__4, paliers.clone())?,
        )?,
    )?;
    match &jours_ouvres_supplementaires__5 {
        None => {
            jours_ouvres_supplementaires__1 = rt::o_torat_int(rt::integer_of_i64(0i64))?;
        }
        Some(x__1) => {
            let x__1 = x__1.clone();
            jours_ouvres_supplementaires__1 = x__1.clone();
        }
    }
    let mut jours_ouvres_supplementaires__6: Option<(Decimal, SourcePosition)> =
        Some((jours_ouvres_supplementaires__1.clone(), LOC_POS_41));
    match &jours_ouvres_supplementaires__6 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_ouvres_supplementaires = arg.0.clone();
        }
    }
    return Ok(CongesAnciennete {
        jours_ouvres_supplementaires: jours_ouvres_supplementaires.clone(),
    });
}

/// Accesseur de [conges_anciennete] comme valeur de première classe.
pub fn conges_anciennete__valeur()
-> Result<Rc<dyn Fn(CongesAncienneteIn) -> Result<CongesAnciennete>>> {
    Ok(Rc::new(conges_anciennete))
}

pub fn report_maladie(report_maladie_in: ReportMaladieIn) -> Result<ReportMaladie> {
    report_maladie__trace(report_maladie_in, &rt::PuitsMuet)
}

/// Variante de [report_maladie] qui envoie ses traces (debug_print) au puits donné.
pub fn report_maladie__trace(
    report_maladie_in: ReportMaladieIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<ReportMaladie> {
    let mut date_reprise: Date;
    date_reprise = report_maladie_in.date_reprise_in.clone();
    let mut date_information: Date;
    date_information = report_maladie_in.date_information_in.clone();
    let mut duree_report: Duration;
    duree_report = report_maladie_in.duree_report_in.clone();
    let mut delai_information: Duration;
    delai_information = report_maladie_in.delai_information_in.clone();
    let mut suspendu_depuis_un_an_a_la_fin_de_la_reference: bool;
    suspendu_depuis_un_an_a_la_fin_de_la_reference = report_maladie_in
        .suspendu_depuis_un_an_a_la_fin_de_la_reference_in
        .clone();
    let mut date_fin_periode_reference: Date;
    date_fin_periode_reference = report_maladie_in.date_fin_periode_reference_in.clone();
    let mut fin_report_depuis_la_reference: Option<(Date, SourcePosition)>;
    fin_report_depuis_la_reference = Some((
        date_fr::ajout_arrondi_superieur(date_fin_periode_reference.clone(), duree_report.clone())?,
        LOC_POS_45,
    ));
    let mut date_limite_information: Date;
    let mut date_limite_information__1: Option<(Date, SourcePosition)> = Some((
        date_fr::ajout_arrondi_superieur(date_reprise.clone(), delai_information.clone())?,
        LOC_POS_43,
    ));
    match &date_limite_information__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_5],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            date_limite_information = arg.0.clone();
        }
    }
    let mut information_dans_le_delai: bool;
    let mut information_dans_le_delai__1: Option<(bool, SourcePosition)> = Some((
        rt::o_lte(
            LOC_POS_44,
            date_information.clone(),
            date_limite_information.clone(),
        )?,
        LOC_POS_44,
    ));
    match &information_dans_le_delai__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_6],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            information_dans_le_delai = arg.0.clone();
        }
    }
    let mut report_expire_avant_la_reprise: bool;
    let mut report_expire_avant_la_reprise__1: Option<(bool, SourcePosition)>;
    let mut report_expire_avant_la_reprise__2: Option<(bool, SourcePosition)>;
    if suspendu_depuis_un_an_a_la_fin_de_la_reference.clone() {
        let mut report_expire_avant_la_reprise__3: Date;
        match &fin_report_depuis_la_reference {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_47],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                report_expire_avant_la_reprise__3 = arg.0.clone();
            }
        }
        report_expire_avant_la_reprise__2 = Some((
            rt::o_lte(
                LOC_POS_48,
                report_expire_avant_la_reprise__3.clone(),
                date_reprise.clone(),
            )?,
            LOC_POS_48,
        ));
    } else {
        report_expire_avant_la_reprise__2 = None;
    }
    match &report_expire_avant_la_reprise__2 {
        None => {
            report_expire_avant_la_reprise__1 = Some((false, LOC_POS_46));
        }
        Some(x) => {
            let x = x.clone();
            report_expire_avant_la_reprise__1 = Some(x.clone());
        }
    }
    match &report_expire_avant_la_reprise__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_7],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            report_expire_avant_la_reprise = arg.0.clone();
        }
    }
    let mut fin_periode_report: Date;
    let mut fin_periode_report__1: Option<(Date, SourcePosition)>;
    let mut fin_periode_report__2: Option<(Date, SourcePosition)>;
    if suspendu_depuis_un_an_a_la_fin_de_la_reference.clone() {
        let mut fin_periode_report__3: Date;
        if report_expire_avant_la_reprise.clone() {
            match &fin_report_depuis_la_reference {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_51],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    fin_periode_report__3 = arg.0.clone();
                }
            }
        } else {
            let mut fin_periode_report__4: Date;
            match &fin_report_depuis_la_reference {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_52],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    fin_periode_report__4 = arg.0.clone();
                }
            }
            fin_periode_report__3 = rt::o_add_dat_dur(
                rt::DateRounding::AbortOnRound,
                LOC_POS_53,
                fin_periode_report__4.clone(),
                rt::o_sub_dat_dat(LOC_POS_54, date_information.clone(), date_reprise.clone())?,
            )?;
        }
        fin_periode_report__2 = Some((fin_periode_report__3.clone(), LOC_POS_50));
    } else {
        fin_periode_report__2 = None;
    }
    match &fin_periode_report__2 {
        None => {
            fin_periode_report__1 = Some((
                date_fr::ajout_arrondi_superieur(date_information.clone(), duree_report.clone())?,
                LOC_POS_49,
            ));
        }
        Some(x) => {
            let x = x.clone();
            fin_periode_report__1 = Some(x.clone());
        }
    }
    match &fin_periode_report__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_8],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            fin_periode_report = arg.0.clone();
        }
    }
    if (!rt::o_gte(LOC_POS_56, date_information.clone(), date_reprise.clone())?) {
        let _ = rt::debug_print(__puits, "date_information", &date_information.clone());
        let _ = rt::debug_print(__puits, "date_reprise", &date_reprise.clone());
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_55],
            None,
        ));
    }
    return Ok(ReportMaladie {
        date_limite_information: date_limite_information.clone(),
        information_dans_le_delai: information_dans_le_delai.clone(),
        report_expire_avant_la_reprise: report_expire_avant_la_reprise.clone(),
        fin_periode_report: fin_periode_report.clone(),
    });
}

/// Accesseur de [report_maladie] comme valeur de première classe.
pub fn report_maladie__valeur() -> Result<Rc<dyn Fn(ReportMaladieIn) -> Result<ReportMaladie>>> {
    Ok(Rc::new(report_maladie))
}

pub fn indemnite_conges(indemnite_conges_in: IndemniteCongesIn) -> Result<IndemniteConges> {
    indemnite_conges__trace(indemnite_conges_in, &rt::PuitsMuet)
}

/// Variante de [indemnite_conges] qui envoie ses traces (debug_print) au puits donné.
pub fn indemnite_conges__trace(
    indemnite_conges_in: IndemniteCongesIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<IndemniteConges> {
    let mut remuneration_reference: Money;
    remuneration_reference = indemnite_conges_in.remuneration_reference_in.clone();
    let mut remuneration_arrets_non_professionnels: Money;
    remuneration_arrets_non_professionnels = indemnite_conges_in
        .remuneration_arrets_non_professionnels_in
        .clone();
    let mut fraction_indemnite: Decimal;
    fraction_indemnite = indemnite_conges_in.fraction_indemnite_in.clone();
    let mut prise_en_compte_arrets_non_professionnels: Decimal;
    prise_en_compte_arrets_non_professionnels = indemnite_conges_in
        .prise_en_compte_arrets_non_professionnels_in
        .clone();
    let mut jours_indemnises: Decimal;
    jours_indemnises = indemnite_conges_in.jours_indemnises_in.clone();
    let mut jours_droit: Decimal;
    jours_droit = indemnite_conges_in.jours_droit_in.clone();
    let mut jours_fractionnement: Decimal;
    jours_fractionnement = indemnite_conges_in.jours_fractionnement_in.clone();
    let mut remuneration_maintien: Money;
    remuneration_maintien = indemnite_conges_in.remuneration_maintien_in.clone();
    let mut jours_droit_hors_fractionnement: Option<(Decimal, SourcePosition)>;
    jours_droit_hors_fractionnement = Some((
        rt::o_sub_rat_rat(jours_droit.clone(), jours_fractionnement.clone())?,
        LOC_POS_57,
    ));
    let mut indemnite_dixieme: Money;
    let mut indemnite_dixieme__1: Decimal;
    match &jours_droit_hors_fractionnement {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_60],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            indemnite_dixieme__1 = arg.0.clone();
        }
    }
    let mut indemnite_dixieme__2: Option<(Money, SourcePosition)> = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            rt::o_mult_rat_rat(
                rt::o_add_rat_rat(
                    rt::o_torat_mon(remuneration_reference.clone())?,
                    rt::o_mult_rat_rat(
                        rt::o_torat_mon(remuneration_arrets_non_professionnels.clone())?,
                        prise_en_compte_arrets_non_professionnels.clone(),
                    )?,
                )?,
                fraction_indemnite.clone(),
            )?,
            rt::o_div_rat_rat(
                LOC_POS_59,
                jours_indemnises.clone(),
                indemnite_dixieme__1.clone(),
            )?,
        )?)?,
        LOC_POS_58,
    ));
    match &indemnite_dixieme__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_9],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            indemnite_dixieme = arg.0.clone();
        }
    }
    let mut maintien_plus_favorable: bool;
    let mut maintien_plus_favorable__1: Option<(bool, SourcePosition)> = Some((
        rt::o_gt(
            LOC_POS_61,
            remuneration_maintien.clone(),
            indemnite_dixieme.clone(),
        )?,
        LOC_POS_61,
    ));
    match &maintien_plus_favorable__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_11],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            maintien_plus_favorable = arg.0.clone();
        }
    }
    let mut indemnite: Money;
    let mut indemnite__1: Option<(Money, SourcePosition)>;
    let mut indemnite__2: Option<(Money, SourcePosition)>;
    if maintien_plus_favorable.clone() {
        indemnite__2 = Some((remuneration_maintien.clone(), LOC_POS_63));
    } else {
        indemnite__2 = None;
    }
    match &indemnite__2 {
        None => {
            indemnite__1 = Some((indemnite_dixieme.clone(), LOC_POS_62));
        }
        Some(x) => {
            let x = x.clone();
            indemnite__1 = Some(x.clone());
        }
    }
    match &indemnite__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_10],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            indemnite = arg.0.clone();
        }
    }
    if (!rt::o_lte(LOC_POS_65, jours_indemnises.clone(), jours_droit.clone())?) {
        let _ = rt::debug_print(__puits, "jours_droit", &jours_droit.clone());
        let _ = rt::debug_print(__puits, "jours_indemnises", &jours_indemnises.clone());
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_64],
            None,
        ));
    }
    if (!rt::o_gte(
        LOC_POS_67,
        jours_fractionnement.clone(),
        rt::o_torat_int(rt::integer_of_i64(0i64))?,
    )?) {
        let _ = rt::debug_print(
            __puits,
            "jours_fractionnement",
            &jours_fractionnement.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_66],
            None,
        ));
    }
    if (!rt::o_lt(
        LOC_POS_69,
        jours_fractionnement.clone(),
        jours_droit.clone(),
    )?) {
        let _ = rt::debug_print(
            __puits,
            "jours_fractionnement",
            &jours_fractionnement.clone(),
        );
        let _ = rt::debug_print(__puits, "jours_droit", &jours_droit.clone());
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_68],
            None,
        ));
    }
    return Ok(IndemniteConges {
        indemnite_dixieme: indemnite_dixieme.clone(),
        indemnite: indemnite.clone(),
        maintien_plus_favorable: maintien_plus_favorable.clone(),
    });
}

/// Accesseur de [indemnite_conges] comme valeur de première classe.
pub fn indemnite_conges__valeur() -> Result<Rc<dyn Fn(IndemniteCongesIn) -> Result<IndemniteConges>>>
{
    Ok(Rc::new(indemnite_conges))
}

pub fn periode_prise(periode_prise_in: PeriodePriseIn) -> Result<PeriodePrise> {
    let mut date_prise: Date;
    date_prise = periode_prise_in.date_prise_in.clone();
    let mut date_fin_exercice: Date;
    date_fin_exercice = periode_prise_in.date_fin_exercice_in.clone();
    let mut mois_debut: Integer;
    mois_debut = periode_prise_in.mois_debut_in.clone();
    let mut mois_fin: Integer;
    mois_fin = periode_prise_in.mois_fin_in.clone();
    let mut annee_periode: Option<(Integer, SourcePosition)>;
    annee_periode = Some((
        date_fr::acces_annee(rt::o_add_dat_dur(
            rt::DateRounding::AbortOnRound,
            LOC_POS_71,
            date_fin_exercice.clone(),
            Duration::new(0, 0, 1),
        )?)?,
        LOC_POS_70,
    ));
    let mut hors_periode: bool;
    let mut hors_periode__1: Integer;
    match &annee_periode {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_74],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            hors_periode__1 = arg.0.clone();
        }
    }
    let mut hors_periode__2: Integer;
    match &annee_periode {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_76],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            hors_periode__2 = arg.0.clone();
        }
    }
    let mut hors_periode__3: Integer;
    match &annee_periode {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_78],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            hors_periode__3 = arg.0.clone();
        }
    }
    let mut hors_periode__4: Option<(bool, SourcePosition)> = Some((
        (rt::o_lt(
            LOC_POS_72,
            date_fr::acces_annee(date_prise.clone())?,
            hors_periode__1.clone(),
        )? || (rt::o_gt(
            LOC_POS_75,
            date_fr::acces_annee(date_prise.clone())?,
            hors_periode__2.clone(),
        )? || (rt::o_eq(
            LOC_POS_77,
            date_fr::acces_annee(date_prise.clone())?,
            hors_periode__3.clone(),
        )? && (rt::o_lt(
            LOC_POS_79,
            date_fr::acces_mois(date_prise.clone())?,
            mois_debut.clone(),
        )? || rt::o_gt(
            LOC_POS_80,
            date_fr::acces_mois(date_prise.clone())?,
            mois_fin.clone(),
        )?)))),
        LOC_POS_73,
    ));
    match &hors_periode__4 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_12],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            hors_periode = arg.0.clone();
        }
    }
    return Ok(PeriodePrise {
        hors_periode: hors_periode.clone(),
    });
}

/// Accesseur de [periode_prise] comme valeur de première classe.
pub fn periode_prise__valeur() -> Result<Rc<dyn Fn(PeriodePriseIn) -> Result<PeriodePrise>>> {
    Ok(Rc::new(periode_prise))
}

pub fn fractionnement(fractionnement_in: FractionnementIn) -> Result<Fractionnement> {
    let mut jours_hors_periode: Decimal;
    jours_hors_periode = fractionnement_in.jours_hors_periode_in.clone();
    let mut jours_principal_dus: Decimal;
    jours_principal_dus = fractionnement_in.jours_principal_dus_in.clone();
    let mut jours_hors_periode_ouvres: Decimal;
    jours_hors_periode_ouvres = fractionnement_in.jours_hors_periode_ouvres_in.clone();
    let mut jours_principal_dus_ouvres: Decimal;
    jours_principal_dus_ouvres = fractionnement_in.jours_principal_dus_ouvres_in.clone();
    let mut accord_individuel_derogation: bool;
    accord_individuel_derogation = fractionnement_in.accord_individuel_derogation_in.clone();
    let mut convention_syntec_applicable: bool;
    convention_syntec_applicable = fractionnement_in.convention_syntec_applicable_in.clone();
    let mut plafond_principal: Decimal;
    plafond_principal = fractionnement_in.plafond_principal_in.clone();
    let mut seuil_un_jour: Decimal;
    seuil_un_jour = fractionnement_in.seuil_un_jour_in.clone();
    let mut seuil_deux_jours: Decimal;
    seuil_deux_jours = fractionnement_in.seuil_deux_jours_in.clone();
    let mut jours_un_jour: Decimal;
    jours_un_jour = fractionnement_in.jours_un_jour_in.clone();
    let mut jours_deux_jours: Decimal;
    jours_deux_jours = fractionnement_in.jours_deux_jours_in.clone();
    let mut syntec_plafond_principal: Decimal;
    syntec_plafond_principal = fractionnement_in.syntec_plafond_principal_in.clone();
    let mut syntec_seuil_un_jour: Decimal;
    syntec_seuil_un_jour = fractionnement_in.syntec_seuil_un_jour_in.clone();
    let mut syntec_seuil_deux_jours: Decimal;
    syntec_seuil_deux_jours = fractionnement_in.syntec_seuil_deux_jours_in.clone();
    let mut syntec_jours_un_jour: Decimal;
    syntec_jours_un_jour = fractionnement_in.syntec_jours_un_jour_in.clone();
    let mut syntec_jours_deux_jours: Decimal;
    syntec_jours_deux_jours = fractionnement_in.syntec_jours_deux_jours_in.clone();
    let mut jours_au_dela_du_principal: Option<(Decimal, SourcePosition)>;
    let mut jours_au_dela_du_principal__1: Decimal;
    if rt::o_gt(
        LOC_POS_82,
        jours_principal_dus.clone(),
        plafond_principal.clone(),
    )? {
        jours_au_dela_du_principal__1 =
            rt::o_sub_rat_rat(jours_principal_dus.clone(), plafond_principal.clone())?;
    } else {
        jours_au_dela_du_principal__1 = rt::o_torat_int(rt::integer_of_i64(0i64))?;
    }
    jours_au_dela_du_principal = Some((jours_au_dela_du_principal__1.clone(), LOC_POS_81));
    let mut jours_comptes: Option<(Decimal, SourcePosition)>;
    let mut jours_comptes__1: Decimal;
    let mut jours_comptes__2: Decimal;
    match &jours_au_dela_du_principal {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_85],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_comptes__2 = arg.0.clone();
        }
    }
    if rt::o_gt(
        LOC_POS_84,
        jours_hors_periode.clone(),
        jours_comptes__2.clone(),
    )? {
        let mut jours_comptes__3: Decimal;
        match &jours_au_dela_du_principal {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_86],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_comptes__3 = arg.0.clone();
            }
        }
        jours_comptes__1 = rt::o_sub_rat_rat(jours_hors_periode.clone(), jours_comptes__3.clone())?;
    } else {
        jours_comptes__1 = rt::o_torat_int(rt::integer_of_i64(0i64))?;
    }
    jours_comptes = Some((jours_comptes__1.clone(), LOC_POS_83));
    let mut jours_au_dela_du_principal_syntec: Option<(Decimal, SourcePosition)>;
    let mut jours_au_dela_du_principal_syntec__1: Decimal;
    if rt::o_gt(
        LOC_POS_88,
        jours_principal_dus_ouvres.clone(),
        syntec_plafond_principal.clone(),
    )? {
        jours_au_dela_du_principal_syntec__1 = rt::o_sub_rat_rat(
            jours_principal_dus_ouvres.clone(),
            syntec_plafond_principal.clone(),
        )?;
    } else {
        jours_au_dela_du_principal_syntec__1 = rt::o_torat_int(rt::integer_of_i64(0i64))?;
    }
    jours_au_dela_du_principal_syntec =
        Some((jours_au_dela_du_principal_syntec__1.clone(), LOC_POS_87));
    let mut jours_comptes_syntec: Option<(Decimal, SourcePosition)>;
    let mut jours_comptes_syntec__1: Decimal;
    let mut jours_comptes_syntec__2: Decimal;
    match &jours_au_dela_du_principal_syntec {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_91],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_comptes_syntec__2 = arg.0.clone();
        }
    }
    if rt::o_gt(
        LOC_POS_90,
        jours_hors_periode_ouvres.clone(),
        jours_comptes_syntec__2.clone(),
    )? {
        let mut jours_comptes_syntec__3: Decimal;
        match &jours_au_dela_du_principal_syntec {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_92],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_comptes_syntec__3 = arg.0.clone();
            }
        }
        jours_comptes_syntec__1 = rt::o_sub_rat_rat(
            jours_hors_periode_ouvres.clone(),
            jours_comptes_syntec__3.clone(),
        )?;
    } else {
        jours_comptes_syntec__1 = rt::o_torat_int(rt::integer_of_i64(0i64))?;
    }
    jours_comptes_syntec = Some((jours_comptes_syntec__1.clone(), LOC_POS_89));
    let mut jours_supplementaires: Decimal;
    let mut jours_supplementaires__1: Option<(Decimal, SourcePosition)>;
    let mut jours_supplementaires__2: Option<(Decimal, SourcePosition)>;
    if convention_syntec_applicable.clone() {
        let mut jours_supplementaires__3: Decimal;
        if accord_individuel_derogation.clone() {
            jours_supplementaires__3 = rt::o_torat_int(rt::integer_of_i64(0i64))?;
        } else {
            let mut jours_supplementaires__4: Decimal;
            match &jours_comptes_syntec {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_99],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    jours_supplementaires__4 = arg.0.clone();
                }
            }
            if rt::o_gte(
                LOC_POS_100,
                jours_supplementaires__4.clone(),
                syntec_seuil_deux_jours.clone(),
            )? {
                jours_supplementaires__3 = syntec_jours_deux_jours.clone();
            } else {
                let mut jours_supplementaires__5: Decimal;
                match &jours_comptes_syntec {
                    None => {
                        return Err(rt::Error::new(
                            rt::ErrorKind::NoValue,
                            vec![LOC_POS_101],
                            None,
                        ));
                    }
                    Some(arg) => {
                        let arg = arg.clone();
                        jours_supplementaires__5 = arg.0.clone();
                    }
                }
                if rt::o_gte(
                    LOC_POS_102,
                    jours_supplementaires__5.clone(),
                    syntec_seuil_un_jour.clone(),
                )? {
                    jours_supplementaires__3 = syntec_jours_un_jour.clone();
                } else {
                    jours_supplementaires__3 = rt::o_torat_int(rt::integer_of_i64(0i64))?;
                }
            }
        }
        jours_supplementaires__2 = Some((jours_supplementaires__3.clone(), LOC_POS_98));
    } else {
        jours_supplementaires__2 = None;
    }
    match &jours_supplementaires__2 {
        None => {
            let mut jours_supplementaires__3: Decimal;
            if accord_individuel_derogation.clone() {
                jours_supplementaires__3 = rt::o_torat_int(rt::integer_of_i64(0i64))?;
            } else {
                let mut jours_supplementaires__4: Decimal;
                match &jours_comptes {
                    None => {
                        return Err(rt::Error::new(
                            rt::ErrorKind::NoValue,
                            vec![LOC_POS_94],
                            None,
                        ));
                    }
                    Some(arg) => {
                        let arg = arg.clone();
                        jours_supplementaires__4 = arg.0.clone();
                    }
                }
                if rt::o_gte(
                    LOC_POS_95,
                    jours_supplementaires__4.clone(),
                    seuil_deux_jours.clone(),
                )? {
                    jours_supplementaires__3 = jours_deux_jours.clone();
                } else {
                    let mut jours_supplementaires__5: Decimal;
                    match &jours_comptes {
                        None => {
                            return Err(rt::Error::new(
                                rt::ErrorKind::NoValue,
                                vec![LOC_POS_96],
                                None,
                            ));
                        }
                        Some(arg) => {
                            let arg = arg.clone();
                            jours_supplementaires__5 = arg.0.clone();
                        }
                    }
                    if rt::o_gte(
                        LOC_POS_97,
                        jours_supplementaires__5.clone(),
                        seuil_un_jour.clone(),
                    )? {
                        jours_supplementaires__3 = jours_un_jour.clone();
                    } else {
                        jours_supplementaires__3 = rt::o_torat_int(rt::integer_of_i64(0i64))?;
                    }
                }
            }
            jours_supplementaires__1 = Some((jours_supplementaires__3.clone(), LOC_POS_93));
        }
        Some(x) => {
            let x = x.clone();
            jours_supplementaires__1 = Some(x.clone());
        }
    }
    match &jours_supplementaires__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_13],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_supplementaires = arg.0.clone();
        }
    }
    let mut en_jours_ouvres: bool;
    let mut en_jours_ouvres__1: Option<(bool, SourcePosition)> =
        Some((convention_syntec_applicable.clone(), LOC_POS_103));
    match &en_jours_ouvres__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_14],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            en_jours_ouvres = arg.0.clone();
        }
    }
    return Ok(Fractionnement {
        jours_supplementaires: jours_supplementaires.clone(),
        en_jours_ouvres: en_jours_ouvres.clone(),
    });
}

/// Accesseur de [fractionnement] comme valeur de première classe.
pub fn fractionnement__valeur() -> Result<Rc<dyn Fn(FractionnementIn) -> Result<Fractionnement>>> {
    Ok(Rc::new(fractionnement))
}

pub fn equivalence_ouvres(equivalence_ouvres_in: EquivalenceOuvresIn) -> Result<EquivalenceOuvres> {
    equivalence_ouvres__trace(equivalence_ouvres_in, &rt::PuitsMuet)
}

/// Variante de [equivalence_ouvres] qui envoie ses traces (debug_print) au puits donné.
pub fn equivalence_ouvres__trace(
    equivalence_ouvres_in: EquivalenceOuvresIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<EquivalenceOuvres> {
    let mut equivalence_ouvres__1: Decimal;
    equivalence_ouvres__1 = equivalence_ouvres_in.equivalence_ouvres_in.clone();
    let mut semaine_decomptee: Decimal;
    semaine_decomptee = equivalence_ouvres_in.semaine_decomptee_in.clone();
    let mut jours_semaine_ouvrables: Decimal;
    jours_semaine_ouvrables = equivalence_ouvres_in.jours_semaine_ouvrables_in.clone();
    let mut plancher: Option<(Decimal, SourcePosition)>;
    plancher = Some((
        rt::o_div_rat_rat(
            LOC_POS_104,
            semaine_decomptee.clone(),
            jours_semaine_ouvrables.clone(),
        )?,
        LOC_POS_104,
    ));
    let mut rapport_retenu: Decimal;
    let mut rapport_retenu__1: Option<(Decimal, SourcePosition)> =
        Some((equivalence_ouvres__1.clone(), LOC_POS_105));
    match &rapport_retenu__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_15],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            rapport_retenu = arg.0.clone();
        }
    }
    let mut equivalence_ouvres__2: Decimal;
    match &plancher {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_108],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            equivalence_ouvres__2 = arg.0.clone();
        }
    }
    if (!rt::o_gte(
        LOC_POS_107,
        equivalence_ouvres__1.clone(),
        equivalence_ouvres__2.clone(),
    )?) {
        let _ = rt::debug_print(__puits, "plancher", &plancher.clone());
        let _ = rt::debug_print(
            __puits,
            "equivalence_ouvres",
            &equivalence_ouvres__1.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_106],
            None,
        ));
    }
    if (!rt::o_lte(
        LOC_POS_110,
        equivalence_ouvres__1.clone(),
        rt::o_torat_int(rt::integer_of_i64(1i64))?,
    )?) {
        let _ = rt::debug_print(
            __puits,
            "equivalence_ouvres",
            &equivalence_ouvres__1.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_109],
            None,
        ));
    }
    return Ok(EquivalenceOuvres {
        rapport_retenu: rapport_retenu.clone(),
    });
}

/// Accesseur de [equivalence_ouvres] comme valeur de première classe.
pub fn equivalence_ouvres__valeur()
-> Result<Rc<dyn Fn(EquivalenceOuvresIn) -> Result<EquivalenceOuvres>>> {
    Ok(Rc::new(equivalence_ouvres))
}
