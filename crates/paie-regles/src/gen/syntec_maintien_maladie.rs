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
use crate::syntec_modalites;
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
pub struct ParametresLoi {
    pub jours_par_taux_de_base: Integer,
    pub jours_ajoutes_par_periode: Integer,
    pub annees_par_periode: Integer,
    pub annees_anciennete_requises: Integer,
    pub jours_par_taux_maximum: Integer,
    pub jours_de_carence: Integer,
    pub taux_premiere_periode: Decimal,
    pub taux_seconde_periode: Decimal,
}

impl CatalaValue for ParametresLoi {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ParametresLoi",
            fields: vec![
                (
                    "jours_par_taux_de_base",
                    self.jours_par_taux_de_base.embed(),
                ),
                (
                    "jours_ajoutes_par_periode",
                    self.jours_ajoutes_par_periode.embed(),
                ),
                ("annees_par_periode", self.annees_par_periode.embed()),
                (
                    "annees_anciennete_requises",
                    self.annees_anciennete_requises.embed(),
                ),
                (
                    "jours_par_taux_maximum",
                    self.jours_par_taux_maximum.embed(),
                ),
                ("jours_de_carence", self.jours_de_carence.embed()),
                ("taux_premiere_periode", self.taux_premiere_periode.embed()),
                ("taux_seconde_periode", self.taux_seconde_periode.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct ParametresSyntec {
    pub annees_anciennete_requises: Integer,
    pub annees_palier_etam: Integer,
    pub etam_jours_plein_avant_palier: Integer,
    pub etam_jours_reduit_avant_palier: Integer,
    pub etam_jours_plein_apres_palier: Integer,
    pub etam_jours_reduit_apres_palier: Integer,
    pub ic_jours_plein: Integer,
    pub ic_jours_reduit: Integer,
    pub taux_plein: Decimal,
    pub taux_reduit: Decimal,
}

impl CatalaValue for ParametresSyntec {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ParametresSyntec",
            fields: vec![
                (
                    "annees_anciennete_requises",
                    self.annees_anciennete_requises.embed(),
                ),
                ("annees_palier_etam", self.annees_palier_etam.embed()),
                (
                    "etam_jours_plein_avant_palier",
                    self.etam_jours_plein_avant_palier.embed(),
                ),
                (
                    "etam_jours_reduit_avant_palier",
                    self.etam_jours_reduit_avant_palier.embed(),
                ),
                (
                    "etam_jours_plein_apres_palier",
                    self.etam_jours_plein_apres_palier.embed(),
                ),
                (
                    "etam_jours_reduit_apres_palier",
                    self.etam_jours_reduit_apres_palier.embed(),
                ),
                ("ic_jours_plein", self.ic_jours_plein.embed()),
                ("ic_jours_reduit", self.ic_jours_reduit.embed()),
                ("taux_plein", self.taux_plein.embed()),
                ("taux_reduit", self.taux_reduit.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct MaintienSalaireIn {
    pub categorie_in: syntec_modalites::Categorie,
    pub origine_in: OrigineArret,
    pub annees_anciennete_in: Integer,
    pub conditions_legales_remplies_in: bool,
    pub convention_syntec_applicable_in: bool,
    pub parametres_loi_in: ParametresLoi,
    pub parametres_syntec_in: ParametresSyntec,
    pub jours_arret_periode_in: Integer,
    pub jours_meme_arret_anterieurs_in: Integer,
    pub jours_indemnises_douze_mois_loi_in: Integer,
    pub jours_indemnises_douze_mois_convention_in: Integer,
    pub salaire_journalier_reference_loi_in: Money,
    pub salaire_journalier_reference_convention_in: Money,
    pub ijss_brutes_jours_indemnises_loi_in: Money,
    pub prevoyance_employeur_jours_indemnises_loi_in: Money,
    pub ijss_brutes_jours_indemnises_convention_in: Money,
    pub prevoyance_jours_indemnises_convention_in: Money,
    pub plafond_net_convention_in: Money,
    pub complement_contractuel_in: Option<Money>,
    pub subrogation_in: bool,
    pub ijss_nettes_periode_in: Money,
}

impl CatalaValue for MaintienSalaireIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "MaintienSalaire_in",
            fields: vec![
                ("categorie_in", self.categorie_in.embed()),
                ("origine_in", self.origine_in.embed()),
                ("annees_anciennete_in", self.annees_anciennete_in.embed()),
                (
                    "conditions_legales_remplies_in",
                    self.conditions_legales_remplies_in.embed(),
                ),
                (
                    "convention_syntec_applicable_in",
                    self.convention_syntec_applicable_in.embed(),
                ),
                ("parametres_loi_in", self.parametres_loi_in.embed()),
                ("parametres_syntec_in", self.parametres_syntec_in.embed()),
                (
                    "jours_arret_periode_in",
                    self.jours_arret_periode_in.embed(),
                ),
                (
                    "jours_meme_arret_anterieurs_in",
                    self.jours_meme_arret_anterieurs_in.embed(),
                ),
                (
                    "jours_indemnises_douze_mois_loi_in",
                    self.jours_indemnises_douze_mois_loi_in.embed(),
                ),
                (
                    "jours_indemnises_douze_mois_convention_in",
                    self.jours_indemnises_douze_mois_convention_in.embed(),
                ),
                (
                    "salaire_journalier_reference_loi_in",
                    self.salaire_journalier_reference_loi_in.embed(),
                ),
                (
                    "salaire_journalier_reference_convention_in",
                    self.salaire_journalier_reference_convention_in.embed(),
                ),
                (
                    "ijss_brutes_jours_indemnises_loi_in",
                    self.ijss_brutes_jours_indemnises_loi_in.embed(),
                ),
                (
                    "prevoyance_employeur_jours_indemnises_loi_in",
                    self.prevoyance_employeur_jours_indemnises_loi_in.embed(),
                ),
                (
                    "ijss_brutes_jours_indemnises_convention_in",
                    self.ijss_brutes_jours_indemnises_convention_in.embed(),
                ),
                (
                    "prevoyance_jours_indemnises_convention_in",
                    self.prevoyance_jours_indemnises_convention_in.embed(),
                ),
                (
                    "plafond_net_convention_in",
                    self.plafond_net_convention_in.embed(),
                ),
                (
                    "complement_contractuel_in",
                    self.complement_contractuel_in.embed(),
                ),
                ("subrogation_in", self.subrogation_in.embed()),
                (
                    "ijss_nettes_periode_in",
                    self.ijss_nettes_periode_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct MaintienSalaire {
    pub jours_carence_loi: Integer,
    pub jours_loi_premier_taux: Integer,
    pub jours_loi_second_taux: Integer,
    pub jours_convention_taux_plein: Integer,
    pub jours_convention_taux_reduit: Integer,
    pub garantie_loi: Money,
    pub garantie_convention: Money,
    pub indemnite_complementaire: Money,
    pub source: SourceIndemnite,
    pub ijss_versees_par_l_employeur: Money,
}

impl CatalaValue for MaintienSalaire {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "MaintienSalaire",
            fields: vec![
                ("jours_carence_loi", self.jours_carence_loi.embed()),
                (
                    "jours_loi_premier_taux",
                    self.jours_loi_premier_taux.embed(),
                ),
                ("jours_loi_second_taux", self.jours_loi_second_taux.embed()),
                (
                    "jours_convention_taux_plein",
                    self.jours_convention_taux_plein.embed(),
                ),
                (
                    "jours_convention_taux_reduit",
                    self.jours_convention_taux_reduit.embed(),
                ),
                ("garantie_loi", self.garantie_loi.embed()),
                ("garantie_convention", self.garantie_convention.embed()),
                (
                    "indemnite_complementaire",
                    self.indemnite_complementaire.embed(),
                ),
                ("source", self.source.embed()),
                (
                    "ijss_versees_par_l_employeur",
                    self.ijss_versees_par_l_employeur.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub enum OrigineArret {
    AccidentDuTravailOuMaladieProfessionnelle(()),
    AccidentDeTrajet(()),
    MaladieOuAccidentNonProfessionnel(()),
}

impl CatalaValue for OrigineArret {
    fn embed(&self) -> Value {
        match self {
            OrigineArret::AccidentDuTravailOuMaladieProfessionnelle(x) => Value::Enum {
                name: "OrigineArret",
                index: 0,
                constructor: "AccidentDuTravailOuMaladieProfessionnelle",
                payload: {
                    let _ = x;
                    None
                },
            },
            OrigineArret::AccidentDeTrajet(x) => Value::Enum {
                name: "OrigineArret",
                index: 1,
                constructor: "AccidentDeTrajet",
                payload: {
                    let _ = x;
                    None
                },
            },
            OrigineArret::MaladieOuAccidentNonProfessionnel(x) => Value::Enum {
                name: "OrigineArret",
                index: 2,
                constructor: "MaladieOuAccidentNonProfessionnel",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

#[derive(Clone)]
pub enum SourceIndemnite {
    AucuneIndemnite(()),
    Loi(()),
    Convention(()),
    Contrat(()),
}

impl CatalaValue for SourceIndemnite {
    fn embed(&self) -> Value {
        match self {
            SourceIndemnite::AucuneIndemnite(x) => Value::Enum {
                name: "SourceIndemnite",
                index: 0,
                constructor: "AucuneIndemnite",
                payload: {
                    let _ = x;
                    None
                },
            },
            SourceIndemnite::Loi(x) => Value::Enum {
                name: "SourceIndemnite",
                index: 1,
                constructor: "Loi",
                payload: {
                    let _ = x;
                    None
                },
            },
            SourceIndemnite::Convention(x) => Value::Enum {
                name: "SourceIndemnite",
                index: 2,
                constructor: "Convention",
                payload: {
                    let _ = x;
                    None
                },
            },
            SourceIndemnite::Contrat(x) => Value::Enum {
                name: "SourceIndemnite",
                index: 3,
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
    "syntec/syntec_maintien_maladie.catala_fr",
    156,
    12,
    156,
    29,
    &[
        "Déclarations",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    157,
    12,
    157,
    34,
    &[
        "Déclarations",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    158,
    12,
    158,
    33,
    &[
        "Déclarations",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    159,
    12,
    159,
    39,
    &[
        "Déclarations",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    160,
    12,
    160,
    40,
    &[
        "Déclarations",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    161,
    12,
    161,
    24,
    &[
        "Déclarations",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    162,
    12,
    162,
    31,
    &[
        "Déclarations",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    163,
    12,
    163,
    36,
    &[
        "Déclarations",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    164,
    12,
    164,
    18,
    &[
        "Déclarations",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    165,
    12,
    165,
    40,
    &[
        "Déclarations",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    191,
    5,
    192,
    70,
    &[
        "Code du travail, article L1226-1",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    192,
    8,
    192,
    70,
    &[
        "Code du travail, article L1226-1",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    248,
    5,
    253,
    51,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    252,
    11,
    253,
    49,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    256,
    5,
    259,
    72,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    259,
    54,
    259,
    71,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    262,
    29,
    262,
    60,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    266,
    18,
    266,
    82,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    267,
    22,
    267,
    23,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    270,
    5,
    274,
    14,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    274,
    7,
    274,
    14,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    276,
    45,
    276,
    84,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    278,
    31,
    278,
    62,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    281,
    5,
    284,
    12,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    281,
    8,
    281,
    20,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    283,
    9,
    283,
    18,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    283,
    21,
    283,
    30,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    283,
    33,
    283,
    56,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    283,
    62,
    283,
    80,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    287,
    5,
    291,
    12,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    287,
    8,
    287,
    20,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_31: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    289,
    9,
    289,
    18,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_32: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    289,
    21,
    289,
    30,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_33: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    289,
    33,
    289,
    56,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_34: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    290,
    9,
    290,
    27,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_35: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    290,
    30,
    290,
    48,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_36: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    290,
    51,
    290,
    69,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_37: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    294,
    5,
    297,
    88,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_38: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    300,
    5,
    305,
    29,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_39: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    300,
    8,
    300,
    20,
    &[
        "Code du travail, article D1226-5",
        "La loi",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_40: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    401,
    5,
    402,
    73,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_41: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    402,
    8,
    402,
    73,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_42: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    406,
    18,
    406,
    82,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_43: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    407,
    22,
    407,
    50,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_44: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    411,
    5,
    411,
    52,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_45: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    414,
    5,
    414,
    53,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_46: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    419,
    5,
    419,
    48,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_47: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    420,
    8,
    420,
    65,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_48: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    421,
    22,
    421,
    69,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_49: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    426,
    5,
    426,
    48,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_50: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    427,
    8,
    427,
    65,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_51: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    428,
    22,
    428,
    70,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_52: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    432,
    18,
    432,
    71,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_53: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    433,
    22,
    433,
    54,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_54: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    437,
    18,
    437,
    71,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_55: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    438,
    22,
    438,
    55,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_56: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    447,
    32,
    447,
    70,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_57: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    450,
    5,
    453,
    12,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_58: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    450,
    8,
    450,
    27,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_59: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    452,
    9,
    452,
    19,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_60: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    452,
    22,
    452,
    32,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_61: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    452,
    60,
    452,
    82,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_62: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    456,
    5,
    460,
    12,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_63: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    456,
    8,
    456,
    27,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_64: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    458,
    9,
    458,
    19,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_65: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    458,
    22,
    458,
    32,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_66: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    459,
    9,
    459,
    31,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_67: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    459,
    34,
    459,
    56,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_68: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    459,
    59,
    459,
    82,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_69: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    463,
    5,
    466,
    89,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_70: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    479,
    5,
    485,
    53,
    &[
        "Convention collective, article 9.2",
        "La convention Syntec",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_71: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    493,
    46,
    493,
    59,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_72: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    498,
    18,
    498,
    37,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_73: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    498,
    41,
    498,
    61,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_74: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    498,
    41,
    498,
    77,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_75: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    498,
    64,
    498,
    77,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_76: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    499,
    22,
    499,
    42,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_77: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    506,
    7,
    506,
    66,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_78: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    506,
    31,
    506,
    44,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_79: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    506,
    46,
    506,
    66,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_80: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    509,
    5,
    511,
    30,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_81: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    511,
    17,
    511,
    30,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_82: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    515,
    5,
    516,
    42,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_83: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    515,
    8,
    515,
    21,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_84: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    515,
    8,
    515,
    42,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_85: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    521,
    18,
    521,
    37,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_86: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    521,
    41,
    521,
    61,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_87: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    521,
    41,
    521,
    77,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_88: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    521,
    64,
    521,
    77,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_89: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    522,
    22,
    522,
    48,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_90: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    529,
    7,
    529,
    66,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_91: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    529,
    31,
    529,
    44,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_92: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    529,
    46,
    529,
    66,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_93: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    531,
    22,
    531,
    45,
    &[
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_94: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    556,
    50,
    556,
    68,
    &[
        "Code de la sécurité sociale, article R323-11",
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

const LOC_POS_95: SourcePosition = SourcePosition::new(
    "syntec/syntec_maintien_maladie.catala_fr",
    561,
    22,
    561,
    41,
    &[
        "Code de la sécurité sociale, article R323-11",
        "Hiérarchie et résultat",
        "Maintien de salaire en cas de maladie ou d'accident : loi et Syntec",
    ],
);

pub fn chevauchement(
    debut: Integer,
    fin: Integer,
    debut_tranche: Integer,
    fin_tranche: Integer,
) -> Result<Integer> {
    return Ok(integer_fr::max(
        rt::integer_of_i64(0i64),
        rt::o_sub_int_int(
            integer_fr::min(fin.clone(), fin_tranche.clone())?,
            integer_fr::max(debut.clone(), debut_tranche.clone())?,
        )?,
    )?);
}

/// Accesseur de [chevauchement] comme valeur de première classe.
pub fn chevauchement__valeur()
-> Result<Rc<dyn Fn(Integer, Integer, Integer, Integer) -> Result<Integer>>> {
    Ok(Rc::new(chevauchement))
}

pub fn maintien_salaire(maintien_salaire_in: MaintienSalaireIn) -> Result<MaintienSalaire> {
    let mut categorie: syntec_modalites::Categorie;
    categorie = maintien_salaire_in.categorie_in.clone();
    let mut origine: OrigineArret;
    origine = maintien_salaire_in.origine_in.clone();
    let mut annees_anciennete: Integer;
    annees_anciennete = maintien_salaire_in.annees_anciennete_in.clone();
    let mut conditions_legales_remplies: bool;
    conditions_legales_remplies = maintien_salaire_in.conditions_legales_remplies_in.clone();
    let mut convention_syntec_applicable: bool;
    convention_syntec_applicable = maintien_salaire_in.convention_syntec_applicable_in.clone();
    let mut parametres_loi: ParametresLoi;
    parametres_loi = maintien_salaire_in.parametres_loi_in.clone();
    let mut parametres_syntec: ParametresSyntec;
    parametres_syntec = maintien_salaire_in.parametres_syntec_in.clone();
    let mut jours_arret_periode: Integer;
    jours_arret_periode = maintien_salaire_in.jours_arret_periode_in.clone();
    let mut jours_meme_arret_anterieurs: Integer;
    jours_meme_arret_anterieurs = maintien_salaire_in.jours_meme_arret_anterieurs_in.clone();
    let mut jours_indemnises_douze_mois_loi: Integer;
    jours_indemnises_douze_mois_loi = maintien_salaire_in
        .jours_indemnises_douze_mois_loi_in
        .clone();
    let mut jours_indemnises_douze_mois_convention: Integer;
    jours_indemnises_douze_mois_convention = maintien_salaire_in
        .jours_indemnises_douze_mois_convention_in
        .clone();
    let mut salaire_journalier_reference_loi: Money;
    salaire_journalier_reference_loi = maintien_salaire_in
        .salaire_journalier_reference_loi_in
        .clone();
    let mut salaire_journalier_reference_convention: Money;
    salaire_journalier_reference_convention = maintien_salaire_in
        .salaire_journalier_reference_convention_in
        .clone();
    let mut ijss_brutes_jours_indemnises_loi: Money;
    ijss_brutes_jours_indemnises_loi = maintien_salaire_in
        .ijss_brutes_jours_indemnises_loi_in
        .clone();
    let mut prevoyance_employeur_jours_indemnises_loi: Money;
    prevoyance_employeur_jours_indemnises_loi = maintien_salaire_in
        .prevoyance_employeur_jours_indemnises_loi_in
        .clone();
    let mut ijss_brutes_jours_indemnises_convention: Money;
    ijss_brutes_jours_indemnises_convention = maintien_salaire_in
        .ijss_brutes_jours_indemnises_convention_in
        .clone();
    let mut prevoyance_jours_indemnises_convention: Money;
    prevoyance_jours_indemnises_convention = maintien_salaire_in
        .prevoyance_jours_indemnises_convention_in
        .clone();
    let mut plafond_net_convention: Money;
    plafond_net_convention = maintien_salaire_in.plafond_net_convention_in.clone();
    let mut complement_contractuel: Option<Money>;
    complement_contractuel = maintien_salaire_in.complement_contractuel_in.clone();
    let mut subrogation: bool;
    subrogation = maintien_salaire_in.subrogation_in.clone();
    let mut ijss_nettes_periode: Money;
    ijss_nettes_periode = maintien_salaire_in.ijss_nettes_periode_in.clone();
    let mut eligible_loi: Option<(bool, SourcePosition)>;
    eligible_loi = Some((
        (conditions_legales_remplies.clone()
            && rt::o_gte(
                LOC_POS_11,
                annees_anciennete.clone(),
                parametres_loi.annees_anciennete_requises.clone(),
            )?),
        LOC_POS_10,
    ));
    let mut eligible_convention: Option<(bool, SourcePosition)>;
    let mut eligible_convention__1: Option<(bool, SourcePosition)>;
    if rt::o_eq(
        LOC_POS_42,
        origine.clone(),
        OrigineArret::AccidentDuTravailOuMaladieProfessionnelle(()),
    )? {
        eligible_convention__1 = Some((convention_syntec_applicable.clone(), LOC_POS_43));
    } else {
        eligible_convention__1 = None;
    }
    match &eligible_convention__1 {
        None => {
            eligible_convention = Some((
                (convention_syntec_applicable.clone()
                    && rt::o_gte(
                        LOC_POS_41,
                        annees_anciennete.clone(),
                        parametres_syntec.annees_anciennete_requises.clone(),
                    )?),
                LOC_POS_40,
            ));
        }
        Some(x) => {
            let x = x.clone();
            eligible_convention = Some(x.clone());
        }
    }
    let mut periodes_entieres: Option<(Integer, SourcePosition)>;
    periodes_entieres = Some((
        integer_fr::max(
            rt::integer_of_i64(0i64),
            rt::o_toint_rat(decimal_fr::arrondi_par_defaut(rt::o_div_int_int(
                LOC_POS_13,
                rt::o_sub_int_int(
                    annees_anciennete.clone(),
                    parametres_loi.annees_anciennete_requises.clone(),
                )?,
                parametres_loi.annees_par_periode.clone(),
            )?)?)?,
        )?,
        LOC_POS_12,
    ));
    let mut jours_loi_par_taux: Option<(Integer, SourcePosition)>;
    let mut jours_loi_par_taux__1: Integer;
    match &periodes_entieres {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_15],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_loi_par_taux__1 = arg.0.clone();
        }
    }
    jours_loi_par_taux = Some((
        integer_fr::min(
            parametres_loi.jours_par_taux_maximum.clone(),
            rt::o_add_int_int(
                parametres_loi.jours_par_taux_de_base.clone(),
                rt::o_mult_int_int(
                    parametres_loi.jours_ajoutes_par_periode.clone(),
                    jours_loi_par_taux__1.clone(),
                )?,
            )?,
        )?,
        LOC_POS_14,
    ));
    let mut jours_conv_plein_droit: Option<(Integer, SourcePosition)>;
    let mut jours_conv_plein_droit__1: Option<(Integer, SourcePosition)>;
    if (rt::o_eq(
        LOC_POS_46,
        categorie.clone(),
        syntec_modalites::Categorie::Etam(()),
    )? && rt::o_gte(
        LOC_POS_47,
        annees_anciennete.clone(),
        parametres_syntec.annees_palier_etam.clone(),
    )?) {
        jours_conv_plein_droit__1 = Some((
            parametres_syntec.etam_jours_plein_apres_palier.clone(),
            LOC_POS_48,
        ));
    } else {
        jours_conv_plein_droit__1 = None;
    }
    let mut jours_conv_plein_droit__2: Option<(Integer, SourcePosition)>;
    if rt::o_eq(
        LOC_POS_52,
        categorie.clone(),
        syntec_modalites::Categorie::IngenieurCadre(()),
    )? {
        jours_conv_plein_droit__2 = Some((parametres_syntec.ic_jours_plein.clone(), LOC_POS_53));
    } else {
        jours_conv_plein_droit__2 = None;
    }
    let mut jours_conv_plein_droit__3: Option<(Integer, SourcePosition)> =
        rt::handle_exceptions(rt::array::<Option<(Integer, SourcePosition)>>(vec![
            jours_conv_plein_droit__1.clone(),
            jours_conv_plein_droit__2.clone(),
        ]))?;
    match &jours_conv_plein_droit__3 {
        None => {
            jours_conv_plein_droit = Some((
                parametres_syntec.etam_jours_plein_avant_palier.clone(),
                LOC_POS_44,
            ));
        }
        Some(x) => {
            let x = x.clone();
            jours_conv_plein_droit = Some(x.clone());
        }
    }
    let mut jours_conv_reduit_droit: Option<(Integer, SourcePosition)>;
    let mut jours_conv_reduit_droit__1: Option<(Integer, SourcePosition)>;
    if (rt::o_eq(
        LOC_POS_49,
        categorie.clone(),
        syntec_modalites::Categorie::Etam(()),
    )? && rt::o_gte(
        LOC_POS_50,
        annees_anciennete.clone(),
        parametres_syntec.annees_palier_etam.clone(),
    )?) {
        jours_conv_reduit_droit__1 = Some((
            parametres_syntec.etam_jours_reduit_apres_palier.clone(),
            LOC_POS_51,
        ));
    } else {
        jours_conv_reduit_droit__1 = None;
    }
    let mut jours_conv_reduit_droit__2: Option<(Integer, SourcePosition)>;
    if rt::o_eq(
        LOC_POS_54,
        categorie.clone(),
        syntec_modalites::Categorie::IngenieurCadre(()),
    )? {
        jours_conv_reduit_droit__2 = Some((parametres_syntec.ic_jours_reduit.clone(), LOC_POS_55));
    } else {
        jours_conv_reduit_droit__2 = None;
    }
    let mut jours_conv_reduit_droit__3: Option<(Integer, SourcePosition)> =
        rt::handle_exceptions(rt::array::<Option<(Integer, SourcePosition)>>(vec![
            jours_conv_reduit_droit__1.clone(),
            jours_conv_reduit_droit__2.clone(),
        ]))?;
    match &jours_conv_reduit_droit__3 {
        None => {
            jours_conv_reduit_droit = Some((
                parametres_syntec.etam_jours_reduit_avant_palier.clone(),
                LOC_POS_45,
            ));
        }
        Some(x) => {
            let x = x.clone();
            jours_conv_reduit_droit = Some(x.clone());
        }
    }
    let mut carence: Option<(Integer, SourcePosition)>;
    let mut carence__1: Option<(Integer, SourcePosition)>;
    if rt::o_eq(
        LOC_POS_17,
        origine.clone(),
        OrigineArret::AccidentDuTravailOuMaladieProfessionnelle(()),
    )? {
        carence__1 = Some((rt::integer_of_i64(0i64), LOC_POS_18));
    } else {
        carence__1 = None;
    }
    match &carence__1 {
        None => {
            carence = Some((parametres_loi.jours_de_carence.clone(), LOC_POS_16));
        }
        Some(x) => {
            let x = x.clone();
            carence = Some(x.clone());
        }
    }
    let mut debut_conv: Option<(Integer, SourcePosition)>;
    debut_conv = Some((jours_indemnises_douze_mois_convention.clone(), LOC_POS_56));
    let mut debut_loi: Option<(Integer, SourcePosition)>;
    debut_loi = Some((jours_indemnises_douze_mois_loi.clone(), LOC_POS_22));
    let mut jours_carence_loi: Integer;
    let mut jours_carence_loi__1: Integer;
    match &carence {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_20],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_carence_loi__1 = arg.0.clone();
        }
    }
    let mut jours_carence_loi__2: Option<(Integer, SourcePosition)> = Some((
        chevauchement(
            jours_meme_arret_anterieurs.clone(),
            rt::o_add_int_int(
                jours_meme_arret_anterieurs.clone(),
                jours_arret_periode.clone(),
            )?,
            rt::integer_of_i64(0i64),
            jours_carence_loi__1.clone(),
        )?,
        LOC_POS_19,
    ));
    match &jours_carence_loi__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_carence_loi = arg.0.clone();
        }
    }
    let mut jours_indemnisables_loi: Option<(Integer, SourcePosition)>;
    jours_indemnisables_loi = Some((
        rt::o_sub_int_int(jours_arret_periode.clone(), jours_carence_loi.clone())?,
        LOC_POS_21,
    ));
    let mut jours_loi_premier_taux: Integer;
    let mut jours_loi_premier_taux__1: Integer;
    let mut jours_loi_premier_taux__2: bool;
    match &eligible_loi {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_24],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_loi_premier_taux__2 = arg.0.clone();
        }
    }
    if jours_loi_premier_taux__2.clone() {
        let mut jours_loi_premier_taux__3: Integer;
        match &debut_loi {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_25],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_loi_premier_taux__3 = arg.0.clone();
            }
        }
        let mut jours_loi_premier_taux__4: Integer;
        match &debut_loi {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_26],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_loi_premier_taux__4 = arg.0.clone();
            }
        }
        let mut jours_loi_premier_taux__5: Integer;
        match &jours_indemnisables_loi {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_27],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_loi_premier_taux__5 = arg.0.clone();
            }
        }
        let mut jours_loi_premier_taux__6: Integer;
        match &jours_loi_par_taux {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_28],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_loi_premier_taux__6 = arg.0.clone();
            }
        }
        jours_loi_premier_taux__1 = chevauchement(
            jours_loi_premier_taux__3.clone(),
            rt::o_add_int_int(
                jours_loi_premier_taux__4.clone(),
                jours_loi_premier_taux__5.clone(),
            )?,
            rt::integer_of_i64(0i64),
            jours_loi_premier_taux__6.clone(),
        )?;
    } else {
        jours_loi_premier_taux__1 = rt::integer_of_i64(0i64);
    }
    let mut jours_loi_premier_taux__3: Option<(Integer, SourcePosition)> =
        Some((jours_loi_premier_taux__1.clone(), LOC_POS_23));
    match &jours_loi_premier_taux__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_loi_premier_taux = arg.0.clone();
        }
    }
    let mut jours_loi_second_taux: Integer;
    let mut jours_loi_second_taux__1: Integer;
    let mut jours_loi_second_taux__2: bool;
    match &eligible_loi {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_30],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_loi_second_taux__2 = arg.0.clone();
        }
    }
    if jours_loi_second_taux__2.clone() {
        let mut jours_loi_second_taux__3: Integer;
        match &debut_loi {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_31],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_loi_second_taux__3 = arg.0.clone();
            }
        }
        let mut jours_loi_second_taux__4: Integer;
        match &debut_loi {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_32],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_loi_second_taux__4 = arg.0.clone();
            }
        }
        let mut jours_loi_second_taux__5: Integer;
        match &jours_indemnisables_loi {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_33],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_loi_second_taux__5 = arg.0.clone();
            }
        }
        let mut jours_loi_second_taux__6: Integer;
        match &jours_loi_par_taux {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_34],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_loi_second_taux__6 = arg.0.clone();
            }
        }
        let mut jours_loi_second_taux__7: Integer;
        match &jours_loi_par_taux {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_35],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_loi_second_taux__7 = arg.0.clone();
            }
        }
        let mut jours_loi_second_taux__8: Integer;
        match &jours_loi_par_taux {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_36],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_loi_second_taux__8 = arg.0.clone();
            }
        }
        jours_loi_second_taux__1 = chevauchement(
            jours_loi_second_taux__3.clone(),
            rt::o_add_int_int(
                jours_loi_second_taux__4.clone(),
                jours_loi_second_taux__5.clone(),
            )?,
            jours_loi_second_taux__6.clone(),
            rt::o_add_int_int(
                jours_loi_second_taux__7.clone(),
                jours_loi_second_taux__8.clone(),
            )?,
        )?;
    } else {
        jours_loi_second_taux__1 = rt::integer_of_i64(0i64);
    }
    let mut jours_loi_second_taux__3: Option<(Integer, SourcePosition)> =
        Some((jours_loi_second_taux__1.clone(), LOC_POS_29));
    match &jours_loi_second_taux__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_loi_second_taux = arg.0.clone();
        }
    }
    let mut jours_convention_taux_plein: Integer;
    let mut jours_convention_taux_plein__1: Integer;
    let mut jours_convention_taux_plein__2: bool;
    match &eligible_convention {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_58],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_convention_taux_plein__2 = arg.0.clone();
        }
    }
    if jours_convention_taux_plein__2.clone() {
        let mut jours_convention_taux_plein__3: Integer;
        match &debut_conv {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_59],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_convention_taux_plein__3 = arg.0.clone();
            }
        }
        let mut jours_convention_taux_plein__4: Integer;
        match &debut_conv {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_60],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_convention_taux_plein__4 = arg.0.clone();
            }
        }
        let mut jours_convention_taux_plein__5: Integer;
        match &jours_conv_plein_droit {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_61],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_convention_taux_plein__5 = arg.0.clone();
            }
        }
        jours_convention_taux_plein__1 = chevauchement(
            jours_convention_taux_plein__3.clone(),
            rt::o_add_int_int(
                jours_convention_taux_plein__4.clone(),
                jours_arret_periode.clone(),
            )?,
            rt::integer_of_i64(0i64),
            jours_convention_taux_plein__5.clone(),
        )?;
    } else {
        jours_convention_taux_plein__1 = rt::integer_of_i64(0i64);
    }
    let mut jours_convention_taux_plein__3: Option<(Integer, SourcePosition)> =
        Some((jours_convention_taux_plein__1.clone(), LOC_POS_57));
    match &jours_convention_taux_plein__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_convention_taux_plein = arg.0.clone();
        }
    }
    let mut jours_convention_taux_reduit: Integer;
    let mut jours_convention_taux_reduit__1: Integer;
    let mut jours_convention_taux_reduit__2: bool;
    match &eligible_convention {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_63],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_convention_taux_reduit__2 = arg.0.clone();
        }
    }
    if jours_convention_taux_reduit__2.clone() {
        let mut jours_convention_taux_reduit__3: Integer;
        match &debut_conv {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_64],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_convention_taux_reduit__3 = arg.0.clone();
            }
        }
        let mut jours_convention_taux_reduit__4: Integer;
        match &debut_conv {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_65],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_convention_taux_reduit__4 = arg.0.clone();
            }
        }
        let mut jours_convention_taux_reduit__5: Integer;
        match &jours_conv_plein_droit {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_66],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_convention_taux_reduit__5 = arg.0.clone();
            }
        }
        let mut jours_convention_taux_reduit__6: Integer;
        match &jours_conv_plein_droit {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_67],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_convention_taux_reduit__6 = arg.0.clone();
            }
        }
        let mut jours_convention_taux_reduit__7: Integer;
        match &jours_conv_reduit_droit {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_68],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                jours_convention_taux_reduit__7 = arg.0.clone();
            }
        }
        jours_convention_taux_reduit__1 = chevauchement(
            jours_convention_taux_reduit__3.clone(),
            rt::o_add_int_int(
                jours_convention_taux_reduit__4.clone(),
                jours_arret_periode.clone(),
            )?,
            jours_convention_taux_reduit__5.clone(),
            rt::o_add_int_int(
                jours_convention_taux_reduit__6.clone(),
                jours_convention_taux_reduit__7.clone(),
            )?,
        )?;
    } else {
        jours_convention_taux_reduit__1 = rt::integer_of_i64(0i64);
    }
    let mut jours_convention_taux_reduit__3: Option<(Integer, SourcePosition)> =
        Some((jours_convention_taux_reduit__1.clone(), LOC_POS_62));
    match &jours_convention_taux_reduit__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            jours_convention_taux_reduit = arg.0.clone();
        }
    }
    let mut garantie_loi: Money;
    let mut garantie_loi__1: Option<(Money, SourcePosition)> = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            rt::o_torat_mon(salaire_journalier_reference_loi.clone())?,
            rt::o_add_rat_rat(
                rt::o_mult_rat_rat(
                    rt::o_torat_int(jours_loi_premier_taux.clone())?,
                    parametres_loi.taux_premiere_periode.clone(),
                )?,
                rt::o_mult_rat_rat(
                    rt::o_torat_int(jours_loi_second_taux.clone())?,
                    parametres_loi.taux_seconde_periode.clone(),
                )?,
            )?,
        )?)?,
        LOC_POS_37,
    ));
    match &garantie_loi__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_5],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            garantie_loi = arg.0.clone();
        }
    }
    let mut indemnite_loi: Option<(Money, SourcePosition)>;
    let mut indemnite_loi__1: Money;
    let mut indemnite_loi__2: bool;
    match &eligible_loi {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_39],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            indemnite_loi__2 = arg.0.clone();
        }
    }
    if indemnite_loi__2.clone() {
        indemnite_loi__1 = money_fr::max(
            arrondis::zero_euro__valeur()?,
            rt::o_sub_mon_mon(
                rt::o_sub_mon_mon(
                    garantie_loi.clone(),
                    ijss_brutes_jours_indemnises_loi.clone(),
                )?,
                prevoyance_employeur_jours_indemnises_loi.clone(),
            )?,
        )?;
    } else {
        indemnite_loi__1 = arrondis::zero_euro__valeur()?;
    }
    indemnite_loi = Some((indemnite_loi__1.clone(), LOC_POS_38));
    let mut garantie_convention: Money;
    let mut garantie_convention__1: Option<(Money, SourcePosition)> = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            rt::o_torat_mon(salaire_journalier_reference_convention.clone())?,
            rt::o_add_rat_rat(
                rt::o_mult_rat_rat(
                    rt::o_torat_int(jours_convention_taux_plein.clone())?,
                    parametres_syntec.taux_plein.clone(),
                )?,
                rt::o_mult_rat_rat(
                    rt::o_torat_int(jours_convention_taux_reduit.clone())?,
                    parametres_syntec.taux_reduit.clone(),
                )?,
            )?,
        )?)?,
        LOC_POS_69,
    ));
    match &garantie_convention__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_6],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            garantie_convention = arg.0.clone();
        }
    }
    let mut indemnite_convention: Option<(Money, SourcePosition)>;
    let mut complement: Money;
    complement = money_fr::max(
        arrondis::zero_euro__valeur()?,
        rt::o_sub_mon_mon(
            rt::o_sub_mon_mon(
                garantie_convention.clone(),
                ijss_brutes_jours_indemnises_convention.clone(),
            )?,
            prevoyance_jours_indemnises_convention.clone(),
        )?,
    )?;
    indemnite_convention = Some((
        money_fr::min(complement.clone(), plafond_net_convention.clone())?,
        LOC_POS_70,
    ));
    let mut indemnite_complementaire: Money;
    let mut indemnite_complementaire__1: Option<(Money, SourcePosition)>;
    let mut indemnite_complementaire__2: Option<(Money, SourcePosition)>;
    let mut indemnite_complementaire__3: Option<(Money, SourcePosition)>;
    let mut indemnite_complementaire__4: bool;
    match &complement_contractuel {
        None => {
            indemnite_complementaire__4 = false;
        }
        Some(montant) => {
            let montant = montant.clone();
            let mut indemnite_complementaire__5: Money;
            match &indemnite_loi {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_78],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    indemnite_complementaire__5 = arg.0.clone();
                }
            }
            let mut indemnite_complementaire__6: Money;
            match &indemnite_convention {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_79],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    indemnite_complementaire__6 = arg.0.clone();
                }
            }
            indemnite_complementaire__4 = rt::o_gt(
                LOC_POS_77,
                montant.clone(),
                money_fr::max(
                    indemnite_complementaire__5.clone(),
                    indemnite_complementaire__6.clone(),
                )?,
            )?;
        }
    }
    if indemnite_complementaire__4.clone() {
        let mut indemnite_complementaire__5: Money;
        match &complement_contractuel {
            None => match &indemnite_loi {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_81],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    indemnite_complementaire__5 = arg.0.clone();
                }
            },
            Some(montant) => {
                let montant = montant.clone();
                indemnite_complementaire__5 = montant.clone();
            }
        }
        indemnite_complementaire__3 = Some((indemnite_complementaire__5.clone(), LOC_POS_80));
    } else {
        indemnite_complementaire__3 = None;
    }
    match &indemnite_complementaire__3 {
        None => {
            let mut indemnite_complementaire__5: bool;
            match &eligible_convention {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_72],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    indemnite_complementaire__5 = arg.0.clone();
                }
            }
            let mut indemnite_complementaire__6: Money;
            match &indemnite_convention {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_73],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    indemnite_complementaire__6 = arg.0.clone();
                }
            }
            let mut indemnite_complementaire__7: Money;
            match &indemnite_loi {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_75],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    indemnite_complementaire__7 = arg.0.clone();
                }
            }
            if (indemnite_complementaire__5.clone()
                && rt::o_gt(
                    LOC_POS_74,
                    indemnite_complementaire__6.clone(),
                    indemnite_complementaire__7.clone(),
                )?)
            {
                let mut indemnite_complementaire__8: Money;
                match &indemnite_convention {
                    None => {
                        return Err(rt::Error::new(
                            rt::ErrorKind::NoValue,
                            vec![LOC_POS_76],
                            None,
                        ));
                    }
                    Some(arg) => {
                        let arg = arg.clone();
                        indemnite_complementaire__8 = arg.0.clone();
                    }
                }
                indemnite_complementaire__2 =
                    Some((indemnite_complementaire__8.clone(), LOC_POS_76));
            } else {
                indemnite_complementaire__2 = None;
            }
        }
        Some(x) => {
            let x = x.clone();
            indemnite_complementaire__2 = Some(x.clone());
        }
    }
    match &indemnite_complementaire__2 {
        None => {
            let mut indemnite_complementaire__5: Money;
            match &indemnite_loi {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_71],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    indemnite_complementaire__5 = arg.0.clone();
                }
            }
            indemnite_complementaire__1 = Some((indemnite_complementaire__5.clone(), LOC_POS_71));
        }
        Some(x) => {
            let x = x.clone();
            indemnite_complementaire__1 = Some(x.clone());
        }
    }
    match &indemnite_complementaire__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_7],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            indemnite_complementaire = arg.0.clone();
        }
    }
    let mut source: SourceIndemnite;
    let mut source__1: Option<(SourceIndemnite, SourcePosition)>;
    let mut source__2: Option<(SourceIndemnite, SourcePosition)>;
    let mut source__3: Option<(SourceIndemnite, SourcePosition)>;
    let mut source__4: bool;
    match &complement_contractuel {
        None => {
            source__4 = false;
        }
        Some(montant) => {
            let montant = montant.clone();
            let mut source__5: Money;
            match &indemnite_loi {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_91],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    source__5 = arg.0.clone();
                }
            }
            let mut source__6: Money;
            match &indemnite_convention {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_92],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    source__6 = arg.0.clone();
                }
            }
            source__4 = rt::o_gt(
                LOC_POS_90,
                montant.clone(),
                money_fr::max(source__5.clone(), source__6.clone())?,
            )?;
        }
    }
    if source__4.clone() {
        source__3 = Some((SourceIndemnite::Contrat(()), LOC_POS_93));
    } else {
        source__3 = None;
    }
    match &source__3 {
        None => {
            let mut source__5: bool;
            match &eligible_convention {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_85],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    source__5 = arg.0.clone();
                }
            }
            let mut source__6: Money;
            match &indemnite_convention {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_86],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    source__6 = arg.0.clone();
                }
            }
            let mut source__7: Money;
            match &indemnite_loi {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_88],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    source__7 = arg.0.clone();
                }
            }
            if (source__5.clone() && rt::o_gt(LOC_POS_87, source__6.clone(), source__7.clone())?) {
                source__2 = Some((SourceIndemnite::Convention(()), LOC_POS_89));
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
            let mut source__5: SourceIndemnite;
            let mut source__6: Money;
            match &indemnite_loi {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_83],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    source__6 = arg.0.clone();
                }
            }
            if rt::o_gt(
                LOC_POS_84,
                source__6.clone(),
                arrondis::zero_euro__valeur()?,
            )? {
                source__5 = SourceIndemnite::Loi(());
            } else {
                source__5 = SourceIndemnite::AucuneIndemnite(());
            }
            source__1 = Some((source__5.clone(), LOC_POS_82));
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
                vec![LOC_POS_8],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            source = arg.0.clone();
        }
    }
    let mut ijss_versees_par_l_employeur: Money;
    let mut ijss_versees_par_l_employeur__1: Option<(Money, SourcePosition)>;
    let mut ijss_versees_par_l_employeur__2: Option<(Money, SourcePosition)>;
    if subrogation.clone() {
        ijss_versees_par_l_employeur__2 = Some((ijss_nettes_periode.clone(), LOC_POS_95));
    } else {
        ijss_versees_par_l_employeur__2 = None;
    }
    match &ijss_versees_par_l_employeur__2 {
        None => {
            ijss_versees_par_l_employeur__1 = Some((arrondis::zero_euro__valeur()?, LOC_POS_94));
        }
        Some(x) => {
            let x = x.clone();
            ijss_versees_par_l_employeur__1 = Some(x.clone());
        }
    }
    match &ijss_versees_par_l_employeur__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_9],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            ijss_versees_par_l_employeur = arg.0.clone();
        }
    }
    return Ok(MaintienSalaire {
        jours_carence_loi: jours_carence_loi.clone(),
        jours_loi_premier_taux: jours_loi_premier_taux.clone(),
        jours_loi_second_taux: jours_loi_second_taux.clone(),
        jours_convention_taux_plein: jours_convention_taux_plein.clone(),
        jours_convention_taux_reduit: jours_convention_taux_reduit.clone(),
        garantie_loi: garantie_loi.clone(),
        garantie_convention: garantie_convention.clone(),
        indemnite_complementaire: indemnite_complementaire.clone(),
        source: source.clone(),
        ijss_versees_par_l_employeur: ijss_versees_par_l_employeur.clone(),
    });
}

/// Accesseur de [maintien_salaire] comme valeur de première classe.
pub fn maintien_salaire__valeur() -> Result<Rc<dyn Fn(MaintienSalaireIn) -> Result<MaintienSalaire>>>
{
    Ok(Rc::new(maintien_salaire))
}
