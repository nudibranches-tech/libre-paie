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
pub struct TauxCotisations {
    pub maladie_employeur: Decimal,
    pub vieillesse_plafonnee_salarie: Decimal,
    pub vieillesse_plafonnee_employeur: Decimal,
    pub vieillesse_deplafonnee_salarie: Decimal,
    pub vieillesse_deplafonnee_employeur: Decimal,
    pub allocations_familiales_employeur: Decimal,
    pub at_mp_taux: Decimal,
    pub csa_employeur: Decimal,
    pub fnal_employeur: Decimal,
    pub chomage_employeur: Decimal,
    pub ags_employeur: Decimal,
    pub contribution_dialogue_social: Decimal,
    pub versement_mobilite_taux: Decimal,
    pub aa_t1_salarie: Decimal,
    pub aa_t1_employeur: Decimal,
    pub aa_t2_salarie: Decimal,
    pub aa_t2_employeur: Decimal,
    pub aa_ceg_t1_salarie: Decimal,
    pub aa_ceg_t1_employeur: Decimal,
    pub aa_ceg_t2_salarie: Decimal,
    pub aa_ceg_t2_employeur: Decimal,
    pub aa_cet_salarie: Decimal,
    pub aa_cet_employeur: Decimal,
    pub apec_salarie: Decimal,
    pub apec_employeur: Decimal,
    pub csg_deductible: Decimal,
    pub csg_non_deductible: Decimal,
    pub crds: Decimal,
    pub csg_abattement: Decimal,
    pub csg_abattement_limite_pass: Decimal,
    pub plafond_chomage_ags_multiple_pass: Decimal,
    pub apec_limite_plafonds: Decimal,
    pub aa_t1_limite_pass: Decimal,
    pub aa_t2_limite_pass: Decimal,
}

impl CatalaValue for TauxCotisations {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "TauxCotisations",
            fields: vec![
                ("maladie_employeur", self.maladie_employeur.embed()),
                (
                    "vieillesse_plafonnee_salarie",
                    self.vieillesse_plafonnee_salarie.embed(),
                ),
                (
                    "vieillesse_plafonnee_employeur",
                    self.vieillesse_plafonnee_employeur.embed(),
                ),
                (
                    "vieillesse_deplafonnee_salarie",
                    self.vieillesse_deplafonnee_salarie.embed(),
                ),
                (
                    "vieillesse_deplafonnee_employeur",
                    self.vieillesse_deplafonnee_employeur.embed(),
                ),
                (
                    "allocations_familiales_employeur",
                    self.allocations_familiales_employeur.embed(),
                ),
                ("at_mp_taux", self.at_mp_taux.embed()),
                ("csa_employeur", self.csa_employeur.embed()),
                ("fnal_employeur", self.fnal_employeur.embed()),
                ("chomage_employeur", self.chomage_employeur.embed()),
                ("ags_employeur", self.ags_employeur.embed()),
                (
                    "contribution_dialogue_social",
                    self.contribution_dialogue_social.embed(),
                ),
                (
                    "versement_mobilite_taux",
                    self.versement_mobilite_taux.embed(),
                ),
                ("aa_t1_salarie", self.aa_t1_salarie.embed()),
                ("aa_t1_employeur", self.aa_t1_employeur.embed()),
                ("aa_t2_salarie", self.aa_t2_salarie.embed()),
                ("aa_t2_employeur", self.aa_t2_employeur.embed()),
                ("aa_ceg_t1_salarie", self.aa_ceg_t1_salarie.embed()),
                ("aa_ceg_t1_employeur", self.aa_ceg_t1_employeur.embed()),
                ("aa_ceg_t2_salarie", self.aa_ceg_t2_salarie.embed()),
                ("aa_ceg_t2_employeur", self.aa_ceg_t2_employeur.embed()),
                ("aa_cet_salarie", self.aa_cet_salarie.embed()),
                ("aa_cet_employeur", self.aa_cet_employeur.embed()),
                ("apec_salarie", self.apec_salarie.embed()),
                ("apec_employeur", self.apec_employeur.embed()),
                ("csg_deductible", self.csg_deductible.embed()),
                ("csg_non_deductible", self.csg_non_deductible.embed()),
                ("crds", self.crds.embed()),
                ("csg_abattement", self.csg_abattement.embed()),
                (
                    "csg_abattement_limite_pass",
                    self.csg_abattement_limite_pass.embed(),
                ),
                (
                    "plafond_chomage_ags_multiple_pass",
                    self.plafond_chomage_ags_multiple_pass.embed(),
                ),
                ("apec_limite_plafonds", self.apec_limite_plafonds.embed()),
                ("aa_t1_limite_pass", self.aa_t1_limite_pass.embed()),
                ("aa_t2_limite_pass", self.aa_t2_limite_pass.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct CumulsAnnuels {
    pub remuneration: Money,
    pub plafond: Money,
    pub tranche_1: Money,
    pub tranche_2: Money,
    pub chomage: Money,
    pub apec: Money,
    pub cet: Money,
    pub revenus_csg: Money,
    pub csg_dans_la_limite: Money,
}

impl CatalaValue for CumulsAnnuels {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "CumulsAnnuels",
            fields: vec![
                ("remuneration", self.remuneration.embed()),
                ("plafond", self.plafond.embed()),
                ("tranche_1", self.tranche_1.embed()),
                ("tranche_2", self.tranche_2.embed()),
                ("chomage", self.chomage.embed()),
                ("apec", self.apec.embed()),
                ("cet", self.cet.embed()),
                ("revenus_csg", self.revenus_csg.embed()),
                ("csg_dans_la_limite", self.csg_dans_la_limite.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct LigneCotisation {
    pub assiette_salariale: Money,
    pub taux_salarial: Decimal,
    pub montant_salarial: Money,
    pub assiette_patronale: Money,
    pub taux_patronal: Decimal,
    pub montant_patronal: Money,
}

impl CatalaValue for LigneCotisation {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "LigneCotisation",
            fields: vec![
                ("assiette_salariale", self.assiette_salariale.embed()),
                ("taux_salarial", self.taux_salarial.embed()),
                ("montant_salarial", self.montant_salarial.embed()),
                ("assiette_patronale", self.assiette_patronale.embed()),
                ("taux_patronal", self.taux_patronal.embed()),
                ("montant_patronal", self.montant_patronal.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct CotisationsLegalesIn {
    pub remuneration_brute_in: Money,
    pub plafond_periode_in: Money,
    pub cumuls_anterieurs_in: CumulsAnnuels,
    pub taux_in: TauxCotisations,
    pub categorie_effectif_in: CategorieEffectif,
    pub cadre_in: bool,
    pub assujetti_assurance_chomage_in: bool,
    pub assujetti_versement_mobilite_in: bool,
    pub apprenti_in: bool,
    pub plafond_exoneration_apprenti_in: Money,
    pub elements_csg_sans_reduction_in: Money,
}

impl CatalaValue for CotisationsLegalesIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "CotisationsLegales_in",
            fields: vec![
                ("remuneration_brute_in", self.remuneration_brute_in.embed()),
                ("plafond_periode_in", self.plafond_periode_in.embed()),
                ("cumuls_anterieurs_in", self.cumuls_anterieurs_in.embed()),
                ("taux_in", self.taux_in.embed()),
                ("categorie_effectif_in", self.categorie_effectif_in.embed()),
                ("cadre_in", self.cadre_in.embed()),
                (
                    "assujetti_assurance_chomage_in",
                    self.assujetti_assurance_chomage_in.embed(),
                ),
                (
                    "assujetti_versement_mobilite_in",
                    self.assujetti_versement_mobilite_in.embed(),
                ),
                ("apprenti_in", self.apprenti_in.embed()),
                (
                    "plafond_exoneration_apprenti_in",
                    self.plafond_exoneration_apprenti_in.embed(),
                ),
                (
                    "elements_csg_sans_reduction_in",
                    self.elements_csg_sans_reduction_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct CotisationsLegales {
    pub maladie: LigneCotisation,
    pub vieillesse_plafonnee: LigneCotisation,
    pub vieillesse_deplafonnee: LigneCotisation,
    pub allocations_familiales: LigneCotisation,
    pub accidents_du_travail: LigneCotisation,
    pub csa: LigneCotisation,
    pub fnal: LigneCotisation,
    pub chomage: LigneCotisation,
    pub ags: LigneCotisation,
    pub dialogue_social: LigneCotisation,
    pub versement_mobilite: LigneCotisation,
    pub retraite_t1: LigneCotisation,
    pub retraite_t2: LigneCotisation,
    pub ceg_t1: LigneCotisation,
    pub ceg_t2: LigneCotisation,
    pub cet: LigneCotisation,
    pub apec: LigneCotisation,
    pub assiette_csg_crds: Money,
    pub csg_deductible: Money,
    pub csg_non_deductible: Money,
    pub crds: Money,
    pub total_cotisations_salariales: Money,
    pub total_cotisations_patronales: Money,
    pub total_retenues_salariales: Money,
    pub cumuls_posterieurs: CumulsAnnuels,
}

impl CatalaValue for CotisationsLegales {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "CotisationsLegales",
            fields: vec![
                ("maladie", self.maladie.embed()),
                ("vieillesse_plafonnee", self.vieillesse_plafonnee.embed()),
                (
                    "vieillesse_deplafonnee",
                    self.vieillesse_deplafonnee.embed(),
                ),
                (
                    "allocations_familiales",
                    self.allocations_familiales.embed(),
                ),
                ("accidents_du_travail", self.accidents_du_travail.embed()),
                ("csa", self.csa.embed()),
                ("fnal", self.fnal.embed()),
                ("chomage", self.chomage.embed()),
                ("ags", self.ags.embed()),
                ("dialogue_social", self.dialogue_social.embed()),
                ("versement_mobilite", self.versement_mobilite.embed()),
                ("retraite_t1", self.retraite_t1.embed()),
                ("retraite_t2", self.retraite_t2.embed()),
                ("ceg_t1", self.ceg_t1.embed()),
                ("ceg_t2", self.ceg_t2.embed()),
                ("cet", self.cet.embed()),
                ("apec", self.apec.embed()),
                ("assiette_csg_crds", self.assiette_csg_crds.embed()),
                ("csg_deductible", self.csg_deductible.embed()),
                ("csg_non_deductible", self.csg_non_deductible.embed()),
                ("crds", self.crds.embed()),
                (
                    "total_cotisations_salariales",
                    self.total_cotisations_salariales.embed(),
                ),
                (
                    "total_cotisations_patronales",
                    self.total_cotisations_patronales.embed(),
                ),
                (
                    "total_retenues_salariales",
                    self.total_retenues_salariales.embed(),
                ),
                ("cumuls_posterieurs", self.cumuls_posterieurs.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct PlafondExonerationApprentiIn {
    pub smic_horaire_in: Money,
    pub duree_legale_mensuelle_in: Decimal,
    pub fraction_du_smic_in: Decimal,
    pub rapport_presence_in: Decimal,
}

impl CatalaValue for PlafondExonerationApprentiIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PlafondExonerationApprenti_in",
            fields: vec![
                ("smic_horaire_in", self.smic_horaire_in.embed()),
                (
                    "duree_legale_mensuelle_in",
                    self.duree_legale_mensuelle_in.embed(),
                ),
                ("fraction_du_smic_in", self.fraction_du_smic_in.embed()),
                ("rapport_presence_in", self.rapport_presence_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct PlafondExonerationApprenti {
    pub plafond: Money,
}

impl CatalaValue for PlafondExonerationApprenti {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PlafondExonerationApprenti",
            fields: vec![("plafond", self.plafond.embed())],
        }
    }
}

#[derive(Clone)]
pub enum CategorieEffectif {
    MoinsDe50(()),
    CinquanteEtPlus(()),
}

impl CatalaValue for CategorieEffectif {
    fn embed(&self) -> Value {
        match self {
            CategorieEffectif::MoinsDe50(x) => Value::Enum {
                name: "CategorieEffectif",
                index: 0,
                constructor: "MoinsDe50",
                payload: {
                    let _ = x;
                    None
                },
            },
            CategorieEffectif::CinquanteEtPlus(x) => Value::Enum {
                name: "CategorieEffectif",
                index: 1,
                constructor: "CinquanteEtPlus",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    207,
    12,
    207,
    19,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    208,
    12,
    208,
    32,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    209,
    12,
    209,
    34,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    210,
    12,
    210,
    34,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    211,
    12,
    211,
    32,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    212,
    12,
    212,
    15,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    213,
    12,
    213,
    16,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    214,
    12,
    214,
    19,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    215,
    12,
    215,
    15,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    216,
    12,
    216,
    27,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    217,
    12,
    217,
    30,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    218,
    12,
    218,
    23,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    219,
    12,
    219,
    23,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    220,
    12,
    220,
    18,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    221,
    12,
    221,
    18,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    222,
    12,
    222,
    15,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    223,
    12,
    223,
    16,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    225,
    12,
    225,
    29,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    226,
    12,
    226,
    26,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    227,
    12,
    227,
    30,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    228,
    12,
    228,
    16,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    230,
    12,
    230,
    40,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    231,
    12,
    231,
    40,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    232,
    12,
    232,
    37,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    233,
    12,
    233,
    30,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    246,
    12,
    246,
    19,
    &[
        "Déclarations",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    257,
    5,
    265,
    6,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    268,
    5,
    276,
    6,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    279,
    5,
    287,
    6,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    290,
    5,
    298,
    6,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    301,
    5,
    311,
    6,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_31: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    304,
    21,
    304,
    30,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_32: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    305,
    21,
    305,
    30,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_33: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    306,
    19,
    306,
    35,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_34: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    307,
    16,
    307,
    29,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_35: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    308,
    15,
    308,
    35,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_36: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    309,
    55,
    309,
    75,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_37: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    310,
    30,
    310,
    48,
    &[
        "Assiettes plafonnées du mois",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_38: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    341,
    5,
    343,
    28,
    &[
        "Code du travail, article D6243-5",
        "Apprentis",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_39: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    356,
    52,
    356,
    70,
    &[
        "Code du travail, article D6243-5",
        "Apprentis",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_40: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    361,
    22,
    361,
    50,
    &[
        "Code du travail, article D6243-5",
        "Apprentis",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_41: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    364,
    5,
    364,
    92,
    &[
        "Code du travail, article D6243-5",
        "Apprentis",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_42: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    364,
    61,
    364,
    91,
    &[
        "Code du travail, article D6243-5",
        "Apprentis",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_43: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    366,
    5,
    366,
    100,
    &[
        "Code du travail, article D6243-5",
        "Apprentis",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_44: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    366,
    40,
    366,
    49,
    &[
        "Code du travail, article D6243-5",
        "Apprentis",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_45: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    366,
    69,
    366,
    99,
    &[
        "Code du travail, article D6243-5",
        "Apprentis",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_46: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    380,
    5,
    380,
    66,
    &[
        "Code de la sécurité sociale, article D242-3",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_47: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    410,
    5,
    414,
    42,
    &[
        "Code de la sécurité sociale, article L241-3",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_48: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    411,
    7,
    411,
    35,
    &[
        "Code de la sécurité sociale, article L241-3",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_49: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    413,
    7,
    413,
    16,
    &[
        "Code de la sécurité sociale, article L241-3",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_50: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    417,
    5,
    421,
    44,
    &[
        "Code de la sécurité sociale, article L241-3",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_51: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    418,
    7,
    418,
    34,
    &[
        "Code de la sécurité sociale, article L241-3",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_52: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    434,
    5,
    434,
    81,
    &[
        "Code de la sécurité sociale, article L241-6",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_53: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    449,
    5,
    449,
    59,
    &[
        "Code de la sécurité sociale, article L241-5",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_54: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    462,
    5,
    462,
    70,
    &[
        "Code de la sécurité sociale, article L137-40",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_55: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    486,
    5,
    490,
    65,
    &[
        "Code de la construction et de l'habitation, article L813-5",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_56: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    488,
    26,
    488,
    35,
    &[
        "Code de la construction et de l'habitation, article L813-5",
        "Sécurité sociale : maladie, vieillesse, famille, accidents du travail",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_57: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    516,
    5,
    516,
    81,
    &[
        "Code du travail, article L3253-18",
        "Assurance chômage et garantie des salaires",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_58: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    516,
    24,
    516,
    40,
    &[
        "Code du travail, article L3253-18",
        "Assurance chômage et garantie des salaires",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_59: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    521,
    22,
    521,
    33,
    &[
        "Code du travail, article L3253-18",
        "Assurance chômage et garantie des salaires",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_60: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    524,
    5,
    524,
    70,
    &[
        "Code du travail, article L3253-18",
        "Assurance chômage et garantie des salaires",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_61: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    541,
    5,
    541,
    77,
    &[
        "Code du travail, article L2135-15-1",
        "Autres contributions patronales",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_62: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    564,
    40,
    564,
    51,
    &[
        "Code général des collectivités territoriales, articles L2333-64",
        "Autres contributions patronales",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_63: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    570,
    5,
    570,
    80,
    &[
        "Code général des collectivités territoriales, articles L2333-64",
        "Autres contributions patronales",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_64: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    604,
    5,
    608,
    27,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_65: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    605,
    7,
    605,
    35,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_66: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    607,
    7,
    607,
    16,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_67: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    611,
    5,
    615,
    27,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_68: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    612,
    7,
    612,
    16,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_69: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    614,
    7,
    614,
    16,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_70: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    618,
    5,
    622,
    31,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_71: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    619,
    7,
    619,
    35,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_72: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    621,
    7,
    621,
    16,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_73: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    625,
    5,
    629,
    31,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_74: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    626,
    7,
    626,
    16,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_75: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    628,
    7,
    628,
    16,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_76: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    632,
    5,
    635,
    29,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_77: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    632,
    8,
    633,
    55,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_78: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    634,
    11,
    634,
    20,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_79: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    634,
    40,
    634,
    49,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_80: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    638,
    5,
    639,
    76,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_81: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    638,
    26,
    638,
    46,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_82: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    642,
    26,
    642,
    37,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_83: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    648,
    5,
    652,
    26,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_84: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    649,
    7,
    649,
    20,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_85: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    651,
    7,
    651,
    20,
    &[
        "Retraite complémentaire Agirc-Arrco (non validé)",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_86: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    685,
    42,
    685,
    69,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_87: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    688,
    5,
    696,
    6,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_88: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    690,
    32,
    690,
    52,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_89: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    699,
    5,
    704,
    6,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_90: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    700,
    28,
    700,
    48,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_91: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    702,
    34,
    702,
    52,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_92: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    706,
    39,
    706,
    51,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_93: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    706,
    39,
    706,
    60,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_94: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    708,
    5,
    708,
    71,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_95: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    710,
    5,
    710,
    75,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_96: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    712,
    5,
    712,
    61,
    &[
        "Code de la sécurité sociale, article L136-1-1",
        "CSG et CRDS",
        "Cotisations et contributions légales du mois",
    ],
);

const LOC_POS_97: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    724,
    5,
    734,
    6,
    &["Totaux", "Cotisations et contributions légales du mois"],
);

const LOC_POS_98: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    737,
    5,
    747,
    6,
    &["Totaux", "Cotisations et contributions légales du mois"],
);

const LOC_POS_99: SourcePosition = SourcePosition::new(
    "legal/cotisations.catala_fr",
    750,
    5,
    750,
    78,
    &["Totaux", "Cotisations et contributions légales du mois"],
);

pub fn plafond_exoneration_apprenti(
    plafond_exoneration_apprenti_in: PlafondExonerationApprentiIn,
) -> Result<PlafondExonerationApprenti> {
    let mut smic_horaire: Money;
    smic_horaire = plafond_exoneration_apprenti_in.smic_horaire_in.clone();
    let mut duree_legale_mensuelle: Decimal;
    duree_legale_mensuelle = plafond_exoneration_apprenti_in
        .duree_legale_mensuelle_in
        .clone();
    let mut fraction_du_smic: Decimal;
    fraction_du_smic = plafond_exoneration_apprenti_in.fraction_du_smic_in.clone();
    let mut rapport_presence: Decimal;
    rapport_presence = plafond_exoneration_apprenti_in.rapport_presence_in.clone();
    let mut plafond: Money;
    let mut plafond__1: Option<(Money, SourcePosition)> = Some((
        arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
            rt::o_mult_rat_rat(
                rt::o_mult_rat_rat(
                    rt::o_torat_mon(smic_horaire.clone())?,
                    duree_legale_mensuelle.clone(),
                )?,
                fraction_du_smic.clone(),
            )?,
            rapport_presence.clone(),
        )?)?,
        LOC_POS_38,
    ));
    match &plafond__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_25],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            plafond = arg.0.clone();
        }
    }
    return Ok(PlafondExonerationApprenti {
        plafond: plafond.clone(),
    });
}

/// Accesseur de [plafond_exoneration_apprenti] comme valeur de première classe.
pub fn plafond_exoneration_apprenti__valeur()
-> Result<Rc<dyn Fn(PlafondExonerationApprentiIn) -> Result<PlafondExonerationApprenti>>> {
    Ok(Rc::new(plafond_exoneration_apprenti))
}

pub fn ligne_nulle() -> Result<LigneCotisation> {
    Ok(LigneCotisation {
        assiette_salariale: arrondis::zero_euro__valeur()?,
        taux_salarial: rt::o_torat_int(rt::integer_of_i64(0i64))?,
        montant_salarial: arrondis::zero_euro__valeur()?,
        assiette_patronale: arrondis::zero_euro__valeur()?,
        taux_patronal: rt::o_torat_int(rt::integer_of_i64(0i64))?,
        montant_patronal: arrondis::zero_euro__valeur()?,
    })
}

/// Accesseur uniforme de [ligne_nulle].
pub fn ligne_nulle__valeur() -> Result<LigneCotisation> {
    ligne_nulle()
}

pub fn ligne_patronale(assiette: Money, taux: Decimal) -> Result<LigneCotisation> {
    return Ok(LigneCotisation {
        assiette_salariale: arrondis::zero_euro__valeur()?,
        taux_salarial: rt::o_torat_int(rt::integer_of_i64(0i64))?,
        montant_salarial: arrondis::zero_euro__valeur()?,
        assiette_patronale: assiette.clone(),
        taux_patronal: taux.clone(),
        montant_patronal: arrondis::montant_au_taux(assiette.clone(), taux.clone())?,
    });
}

/// Accesseur de [ligne_patronale] comme valeur de première classe.
pub fn ligne_patronale__valeur() -> Result<Rc<dyn Fn(Money, Decimal) -> Result<LigneCotisation>>> {
    Ok(Rc::new(ligne_patronale))
}

pub fn ligne(
    assiette_salariale: Money,
    taux_salarial: Decimal,
    assiette_patronale: Money,
    taux_patronal: Decimal,
) -> Result<LigneCotisation> {
    return Ok(LigneCotisation {
        assiette_salariale: assiette_salariale.clone(),
        taux_salarial: taux_salarial.clone(),
        montant_salarial: arrondis::montant_au_taux(
            assiette_salariale.clone(),
            taux_salarial.clone(),
        )?,
        assiette_patronale: assiette_patronale.clone(),
        taux_patronal: taux_patronal.clone(),
        montant_patronal: arrondis::montant_au_taux(
            assiette_patronale.clone(),
            taux_patronal.clone(),
        )?,
    });
}

/// Accesseur de [ligne] comme valeur de première classe.
pub fn ligne__valeur()
-> Result<Rc<dyn Fn(Money, Decimal, Money, Decimal) -> Result<LigneCotisation>>> {
    Ok(Rc::new(ligne))
}

pub fn cotisations_legales(
    cotisations_legales_in: CotisationsLegalesIn,
) -> Result<CotisationsLegales> {
    let mut remuneration_brute: Money;
    remuneration_brute = cotisations_legales_in.remuneration_brute_in.clone();
    let mut plafond_periode: Money;
    plafond_periode = cotisations_legales_in.plafond_periode_in.clone();
    let mut cumuls_anterieurs: CumulsAnnuels;
    cumuls_anterieurs = cotisations_legales_in.cumuls_anterieurs_in.clone();
    let mut taux: TauxCotisations;
    taux = cotisations_legales_in.taux_in.clone();
    let mut categorie_effectif: CategorieEffectif;
    categorie_effectif = cotisations_legales_in.categorie_effectif_in.clone();
    let mut cadre: bool;
    cadre = cotisations_legales_in.cadre_in.clone();
    let mut assujetti_assurance_chomage: bool;
    assujetti_assurance_chomage = cotisations_legales_in
        .assujetti_assurance_chomage_in
        .clone();
    let mut assujetti_versement_mobilite: bool;
    assujetti_versement_mobilite = cotisations_legales_in
        .assujetti_versement_mobilite_in
        .clone();
    let mut apprenti: bool;
    apprenti = cotisations_legales_in.apprenti_in.clone();
    let mut plafond_exoneration_apprenti__1: Money;
    plafond_exoneration_apprenti__1 = cotisations_legales_in
        .plafond_exoneration_apprenti_in
        .clone();
    let mut elements_csg_sans_reduction: Money;
    elements_csg_sans_reduction = cotisations_legales_in
        .elements_csg_sans_reduction_in
        .clone();
    let mut tranche_1: Option<(assiettes::AssietteCumulee, SourcePosition)>;
    let mut result: assiettes::AssietteCumulee;
    result = assiettes::assiette_cumulee(assiettes::AssietteCumuleeIn {
        cumul_remuneration_anterieure_in: cumuls_anterieurs.remuneration.clone(),
        remuneration_periode_in: remuneration_brute.clone(),
        cumul_plafond_anterieur_in: cumuls_anterieurs.plafond.clone(),
        plafond_periode_in: plafond_periode.clone(),
        borne_basse_en_plafonds_in: rt::o_torat_int(rt::integer_of_i64(0i64))?,
        borne_haute_en_plafonds_in: rt::o_torat_int(rt::integer_of_i64(1i64))?,
        cumul_assiette_anterieure_in: cumuls_anterieurs.tranche_1.clone(),
    })?;
    let mut result__1: assiettes::AssietteCumulee;
    result__1 = assiettes::AssietteCumulee {
        assiette_cumulee: result.assiette_cumulee.clone(),
        assiette_periode: result.assiette_periode.clone(),
    };
    tranche_1 = Some((result__1.clone(), LOC_POS_26));
    let mut tranche_2: Option<(assiettes::AssietteCumulee, SourcePosition)>;
    let mut result__2: assiettes::AssietteCumulee;
    result__2 = assiettes::assiette_cumulee(assiettes::AssietteCumuleeIn {
        cumul_remuneration_anterieure_in: cumuls_anterieurs.remuneration.clone(),
        remuneration_periode_in: remuneration_brute.clone(),
        cumul_plafond_anterieur_in: cumuls_anterieurs.plafond.clone(),
        plafond_periode_in: plafond_periode.clone(),
        borne_basse_en_plafonds_in: taux.aa_t1_limite_pass.clone(),
        borne_haute_en_plafonds_in: taux.aa_t2_limite_pass.clone(),
        cumul_assiette_anterieure_in: cumuls_anterieurs.tranche_2.clone(),
    })?;
    let mut result__3: assiettes::AssietteCumulee;
    result__3 = assiettes::AssietteCumulee {
        assiette_cumulee: result__2.assiette_cumulee.clone(),
        assiette_periode: result__2.assiette_periode.clone(),
    };
    tranche_2 = Some((result__3.clone(), LOC_POS_27));
    let mut assiette_chomage: Option<(assiettes::AssietteCumulee, SourcePosition)>;
    let mut result__4: assiettes::AssietteCumulee;
    result__4 = assiettes::assiette_cumulee(assiettes::AssietteCumuleeIn {
        cumul_remuneration_anterieure_in: cumuls_anterieurs.remuneration.clone(),
        remuneration_periode_in: remuneration_brute.clone(),
        cumul_plafond_anterieur_in: cumuls_anterieurs.plafond.clone(),
        plafond_periode_in: plafond_periode.clone(),
        borne_basse_en_plafonds_in: rt::o_torat_int(rt::integer_of_i64(0i64))?,
        borne_haute_en_plafonds_in: taux.plafond_chomage_ags_multiple_pass.clone(),
        cumul_assiette_anterieure_in: cumuls_anterieurs.chomage.clone(),
    })?;
    let mut result__5: assiettes::AssietteCumulee;
    result__5 = assiettes::AssietteCumulee {
        assiette_cumulee: result__4.assiette_cumulee.clone(),
        assiette_periode: result__4.assiette_periode.clone(),
    };
    assiette_chomage = Some((result__5.clone(), LOC_POS_28));
    let mut assiette_apec: Option<(assiettes::AssietteCumulee, SourcePosition)>;
    let mut result__6: assiettes::AssietteCumulee;
    result__6 = assiettes::assiette_cumulee(assiettes::AssietteCumuleeIn {
        cumul_remuneration_anterieure_in: cumuls_anterieurs.remuneration.clone(),
        remuneration_periode_in: remuneration_brute.clone(),
        cumul_plafond_anterieur_in: cumuls_anterieurs.plafond.clone(),
        plafond_periode_in: plafond_periode.clone(),
        borne_basse_en_plafonds_in: rt::o_torat_int(rt::integer_of_i64(0i64))?,
        borne_haute_en_plafonds_in: taux.apec_limite_plafonds.clone(),
        cumul_assiette_anterieure_in: cumuls_anterieurs.apec.clone(),
    })?;
    let mut result__7: assiettes::AssietteCumulee;
    result__7 = assiettes::AssietteCumulee {
        assiette_cumulee: result__6.assiette_cumulee.clone(),
        assiette_periode: result__6.assiette_periode.clone(),
    };
    assiette_apec = Some((result__7.clone(), LOC_POS_29));
    let mut assiette_cet_cumulee: Option<(Money, SourcePosition)>;
    let mut assiette_cet_cumulee__1: Money;
    if rt::o_gt(
        LOC_POS_77,
        rt::o_add_mon_mon(
            cumuls_anterieurs.remuneration.clone(),
            remuneration_brute.clone(),
        )?,
        rt::o_add_mon_mon(cumuls_anterieurs.plafond.clone(), plafond_periode.clone())?,
    )? {
        let mut assiette_cet_cumulee__2: assiettes::AssietteCumulee;
        match &tranche_1 {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_78],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                assiette_cet_cumulee__2 = arg.0.clone();
            }
        }
        let mut assiette_cet_cumulee__3: assiettes::AssietteCumulee;
        match &tranche_2 {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_79],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                assiette_cet_cumulee__3 = arg.0.clone();
            }
        }
        assiette_cet_cumulee__1 = rt::o_add_mon_mon(
            assiette_cet_cumulee__2.assiette_cumulee.clone(),
            assiette_cet_cumulee__3.assiette_cumulee.clone(),
        )?;
    } else {
        assiette_cet_cumulee__1 = arrondis::zero_euro__valeur()?;
    }
    assiette_cet_cumulee = Some((assiette_cet_cumulee__1.clone(), LOC_POS_76));
    let mut exoneration_salariale_apprenti: Option<(Money, SourcePosition)>;
    let mut exoneration_salariale_apprenti__1: Option<(Money, SourcePosition)>;
    if apprenti.clone() {
        exoneration_salariale_apprenti__1 =
            Some((plafond_exoneration_apprenti__1.clone(), LOC_POS_40));
    } else {
        exoneration_salariale_apprenti__1 = None;
    }
    match &exoneration_salariale_apprenti__1 {
        None => {
            exoneration_salariale_apprenti = Some((arrondis::zero_euro__valeur()?, LOC_POS_39));
        }
        Some(x) => {
            let x = x.clone();
            exoneration_salariale_apprenti = Some(x.clone());
        }
    }
    let mut assiette_salariale_totalite: Option<(Money, SourcePosition)>;
    let mut assiette_salariale_totalite__1: Money;
    match &exoneration_salariale_apprenti {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_42],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette_salariale_totalite__1 = arg.0.clone();
        }
    }
    assiette_salariale_totalite = Some((
        money_fr::max(
            arrondis::zero_euro__valeur()?,
            rt::o_sub_mon_mon(
                remuneration_brute.clone(),
                assiette_salariale_totalite__1.clone(),
            )?,
        )?,
        LOC_POS_41,
    ));
    let mut assiette_salariale_tranche_1: Option<(Money, SourcePosition)>;
    let mut assiette_salariale_tranche_1__1: assiettes::AssietteCumulee;
    match &tranche_1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_44],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette_salariale_tranche_1__1 = arg.0.clone();
        }
    }
    let mut assiette_salariale_tranche_1__2: Money;
    match &exoneration_salariale_apprenti {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_45],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette_salariale_tranche_1__2 = arg.0.clone();
        }
    }
    assiette_salariale_tranche_1 = Some((
        money_fr::max(
            arrondis::zero_euro__valeur()?,
            rt::o_sub_mon_mon(
                assiette_salariale_tranche_1__1.assiette_periode.clone(),
                assiette_salariale_tranche_1__2.clone(),
            )?,
        )?,
        LOC_POS_43,
    ));
    let mut revenus_activite_csg: Option<(Money, SourcePosition)>;
    let mut revenus_activite_csg__1: Money;
    match &assiette_salariale_totalite {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_86],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            revenus_activite_csg__1 = arg.0.clone();
        }
    }
    revenus_activite_csg = Some((revenus_activite_csg__1.clone(), LOC_POS_86));
    let mut csg_dans_la_limite: Option<(assiettes::AssietteCumulee, SourcePosition)>;
    let mut result__8: assiettes::AssietteCumulee;
    let mut result__9: Money;
    match &revenus_activite_csg {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_88],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            result__9 = arg.0.clone();
        }
    }
    result__8 = assiettes::assiette_cumulee(assiettes::AssietteCumuleeIn {
        cumul_remuneration_anterieure_in: cumuls_anterieurs.revenus_csg.clone(),
        remuneration_periode_in: result__9.clone(),
        cumul_plafond_anterieur_in: cumuls_anterieurs.plafond.clone(),
        plafond_periode_in: plafond_periode.clone(),
        borne_basse_en_plafonds_in: rt::o_torat_int(rt::integer_of_i64(0i64))?,
        borne_haute_en_plafonds_in: taux.csg_abattement_limite_pass.clone(),
        cumul_assiette_anterieure_in: cumuls_anterieurs.csg_dans_la_limite.clone(),
    })?;
    let mut result__10: assiettes::AssietteCumulee;
    result__10 = assiettes::AssietteCumulee {
        assiette_cumulee: result__8.assiette_cumulee.clone(),
        assiette_periode: result__8.assiette_periode.clone(),
    };
    csg_dans_la_limite = Some((result__10.clone(), LOC_POS_87));
    let mut assiette_csg: Option<(assiettes::AssietteCsgCrds, SourcePosition)>;
    let mut result__11: assiettes::AssietteCsgCrds;
    let mut result__12: Money;
    match &revenus_activite_csg {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_90],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            result__12 = arg.0.clone();
        }
    }
    let mut result__13: assiettes::AssietteCumulee;
    match &csg_dans_la_limite {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_91],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            result__13 = arg.0.clone();
        }
    }
    result__11 = assiettes::assiette_csg_crds(assiettes::AssietteCsgCrdsIn {
        revenus_activite_in: result__12.clone(),
        elements_sans_reduction_in: elements_csg_sans_reduction.clone(),
        revenus_dans_la_limite_in: result__13.assiette_periode.clone(),
        csg_abattement_in: taux.csg_abattement.clone(),
    })?;
    let mut result__14: assiettes::AssietteCsgCrds;
    result__14 = assiettes::AssietteCsgCrds {
        reduction_frais_professionnels: result__11.reduction_frais_professionnels.clone(),
        assiette: result__11.assiette.clone(),
    };
    assiette_csg = Some((result__14.clone(), LOC_POS_89));
    let mut maladie: LigneCotisation;
    let mut maladie__1: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne_patronale(remuneration_brute.clone(), taux.maladie_employeur.clone())?,
        LOC_POS_46,
    ));
    match &maladie__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            maladie = arg.0.clone();
        }
    }
    let mut vieillesse_plafonnee: LigneCotisation;
    let mut vieillesse_plafonnee__1: Money;
    match &assiette_salariale_tranche_1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_48],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            vieillesse_plafonnee__1 = arg.0.clone();
        }
    }
    let mut vieillesse_plafonnee__2: assiettes::AssietteCumulee;
    match &tranche_1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_49],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            vieillesse_plafonnee__2 = arg.0.clone();
        }
    }
    let mut vieillesse_plafonnee__3: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne(
            vieillesse_plafonnee__1.clone(),
            taux.vieillesse_plafonnee_salarie.clone(),
            vieillesse_plafonnee__2.assiette_periode.clone(),
            taux.vieillesse_plafonnee_employeur.clone(),
        )?,
        LOC_POS_47,
    ));
    match &vieillesse_plafonnee__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            vieillesse_plafonnee = arg.0.clone();
        }
    }
    let mut vieillesse_deplafonnee: LigneCotisation;
    let mut vieillesse_deplafonnee__1: Money;
    match &assiette_salariale_totalite {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_51],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            vieillesse_deplafonnee__1 = arg.0.clone();
        }
    }
    let mut vieillesse_deplafonnee__2: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne(
            vieillesse_deplafonnee__1.clone(),
            taux.vieillesse_deplafonnee_salarie.clone(),
            remuneration_brute.clone(),
            taux.vieillesse_deplafonnee_employeur.clone(),
        )?,
        LOC_POS_50,
    ));
    match &vieillesse_deplafonnee__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            vieillesse_deplafonnee = arg.0.clone();
        }
    }
    let mut allocations_familiales: LigneCotisation;
    let mut allocations_familiales__1: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne_patronale(
            remuneration_brute.clone(),
            taux.allocations_familiales_employeur.clone(),
        )?,
        LOC_POS_52,
    ));
    match &allocations_familiales__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            allocations_familiales = arg.0.clone();
        }
    }
    let mut accidents_du_travail: LigneCotisation;
    let mut accidents_du_travail__1: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne_patronale(remuneration_brute.clone(), taux.at_mp_taux.clone())?,
        LOC_POS_53,
    ));
    match &accidents_du_travail__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            accidents_du_travail = arg.0.clone();
        }
    }
    let mut csa: LigneCotisation;
    let mut csa__1: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne_patronale(
            maladie.assiette_patronale.clone(),
            taux.csa_employeur.clone(),
        )?,
        LOC_POS_54,
    ));
    match &csa__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_5],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            csa = arg.0.clone();
        }
    }
    let mut fnal: LigneCotisation;
    let mut fnal__1: LigneCotisation;
    match &categorie_effectif {
        CategorieEffectif::MoinsDe50(_) => {
            let mut fnal__2: assiettes::AssietteCumulee;
            match &tranche_1 {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_56],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    fnal__2 = arg.0.clone();
                }
            }
            fnal__1 = ligne_patronale(
                fnal__2.assiette_periode.clone(),
                taux.fnal_employeur.clone(),
            )?;
        }
        CategorieEffectif::CinquanteEtPlus(_) => {
            fnal__1 = ligne_patronale(remuneration_brute.clone(), taux.fnal_employeur.clone())?;
        }
    }
    let mut fnal__2: Option<(LigneCotisation, SourcePosition)> =
        Some((fnal__1.clone(), LOC_POS_55));
    match &fnal__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_6],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            fnal = arg.0.clone();
        }
    }
    let mut chomage: LigneCotisation;
    let mut chomage__1: Option<(LigneCotisation, SourcePosition)>;
    let mut chomage__2: Option<(LigneCotisation, SourcePosition)>;
    if (!assujetti_assurance_chomage.clone()) {
        chomage__2 = Some((ligne_nulle()?, LOC_POS_59));
    } else {
        chomage__2 = None;
    }
    match &chomage__2 {
        None => {
            let mut chomage__3: assiettes::AssietteCumulee;
            match &assiette_chomage {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_58],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    chomage__3 = arg.0.clone();
                }
            }
            chomage__1 = Some((
                ligne_patronale(
                    chomage__3.assiette_periode.clone(),
                    taux.chomage_employeur.clone(),
                )?,
                LOC_POS_57,
            ));
        }
        Some(x) => {
            let x = x.clone();
            chomage__1 = Some(x.clone());
        }
    }
    match &chomage__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_7],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            chomage = arg.0.clone();
        }
    }
    let mut ags: LigneCotisation;
    let mut ags__1: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne_patronale(
            chomage.assiette_patronale.clone(),
            taux.ags_employeur.clone(),
        )?,
        LOC_POS_60,
    ));
    match &ags__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_8],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            ags = arg.0.clone();
        }
    }
    let mut dialogue_social: LigneCotisation;
    let mut dialogue_social__1: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne_patronale(
            remuneration_brute.clone(),
            taux.contribution_dialogue_social.clone(),
        )?,
        LOC_POS_61,
    ));
    match &dialogue_social__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_9],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            dialogue_social = arg.0.clone();
        }
    }
    let mut versement_mobilite: LigneCotisation;
    let mut versement_mobilite__1: Option<(LigneCotisation, SourcePosition)>;
    let mut versement_mobilite__2: Option<(LigneCotisation, SourcePosition)>;
    if assujetti_versement_mobilite.clone() {
        versement_mobilite__2 = Some((
            ligne_patronale(
                maladie.assiette_patronale.clone(),
                taux.versement_mobilite_taux.clone(),
            )?,
            LOC_POS_63,
        ));
    } else {
        versement_mobilite__2 = None;
    }
    match &versement_mobilite__2 {
        None => {
            versement_mobilite__1 = Some((ligne_nulle()?, LOC_POS_62));
        }
        Some(x) => {
            let x = x.clone();
            versement_mobilite__1 = Some(x.clone());
        }
    }
    match &versement_mobilite__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_10],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            versement_mobilite = arg.0.clone();
        }
    }
    let mut retraite_t1: LigneCotisation;
    let mut retraite_t1__1: Money;
    match &assiette_salariale_tranche_1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_65],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            retraite_t1__1 = arg.0.clone();
        }
    }
    let mut retraite_t1__2: assiettes::AssietteCumulee;
    match &tranche_1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_66],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            retraite_t1__2 = arg.0.clone();
        }
    }
    let mut retraite_t1__3: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne(
            retraite_t1__1.clone(),
            taux.aa_t1_salarie.clone(),
            retraite_t1__2.assiette_periode.clone(),
            taux.aa_t1_employeur.clone(),
        )?,
        LOC_POS_64,
    ));
    match &retraite_t1__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_11],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            retraite_t1 = arg.0.clone();
        }
    }
    let mut retraite_t2: LigneCotisation;
    let mut retraite_t2__1: assiettes::AssietteCumulee;
    match &tranche_2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_68],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            retraite_t2__1 = arg.0.clone();
        }
    }
    let mut retraite_t2__2: assiettes::AssietteCumulee;
    match &tranche_2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_69],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            retraite_t2__2 = arg.0.clone();
        }
    }
    let mut retraite_t2__3: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne(
            retraite_t2__1.assiette_periode.clone(),
            taux.aa_t2_salarie.clone(),
            retraite_t2__2.assiette_periode.clone(),
            taux.aa_t2_employeur.clone(),
        )?,
        LOC_POS_67,
    ));
    match &retraite_t2__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_12],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            retraite_t2 = arg.0.clone();
        }
    }
    let mut ceg_t1: LigneCotisation;
    let mut ceg_t1__1: Money;
    match &assiette_salariale_tranche_1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_71],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            ceg_t1__1 = arg.0.clone();
        }
    }
    let mut ceg_t1__2: assiettes::AssietteCumulee;
    match &tranche_1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_72],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            ceg_t1__2 = arg.0.clone();
        }
    }
    let mut ceg_t1__3: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne(
            ceg_t1__1.clone(),
            taux.aa_ceg_t1_salarie.clone(),
            ceg_t1__2.assiette_periode.clone(),
            taux.aa_ceg_t1_employeur.clone(),
        )?,
        LOC_POS_70,
    ));
    match &ceg_t1__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_13],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            ceg_t1 = arg.0.clone();
        }
    }
    let mut ceg_t2: LigneCotisation;
    let mut ceg_t2__1: assiettes::AssietteCumulee;
    match &tranche_2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_74],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            ceg_t2__1 = arg.0.clone();
        }
    }
    let mut ceg_t2__2: assiettes::AssietteCumulee;
    match &tranche_2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_75],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            ceg_t2__2 = arg.0.clone();
        }
    }
    let mut ceg_t2__3: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne(
            ceg_t2__1.assiette_periode.clone(),
            taux.aa_ceg_t2_salarie.clone(),
            ceg_t2__2.assiette_periode.clone(),
            taux.aa_ceg_t2_employeur.clone(),
        )?,
        LOC_POS_73,
    ));
    match &ceg_t2__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_14],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            ceg_t2 = arg.0.clone();
        }
    }
    let mut cet: LigneCotisation;
    let mut assiette: Money;
    let mut assiette__1: Money;
    match &assiette_cet_cumulee {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_81],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette__1 = arg.0.clone();
        }
    }
    assiette = rt::o_sub_mon_mon(assiette__1.clone(), cumuls_anterieurs.cet.clone())?;
    let mut cet__1: Option<(LigneCotisation, SourcePosition)> = Some((
        ligne(
            assiette.clone(),
            taux.aa_cet_salarie.clone(),
            assiette.clone(),
            taux.aa_cet_employeur.clone(),
        )?,
        LOC_POS_80,
    ));
    match &cet__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_15],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            cet = arg.0.clone();
        }
    }
    let mut apec: LigneCotisation;
    let mut apec__1: Option<(LigneCotisation, SourcePosition)>;
    let mut apec__2: Option<(LigneCotisation, SourcePosition)>;
    if cadre.clone() {
        let mut apec__3: assiettes::AssietteCumulee;
        match &assiette_apec {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_84],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                apec__3 = arg.0.clone();
            }
        }
        let mut apec__4: assiettes::AssietteCumulee;
        match &assiette_apec {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_85],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                apec__4 = arg.0.clone();
            }
        }
        apec__2 = Some((
            ligne(
                apec__3.assiette_periode.clone(),
                taux.apec_salarie.clone(),
                apec__4.assiette_periode.clone(),
                taux.apec_employeur.clone(),
            )?,
            LOC_POS_83,
        ));
    } else {
        apec__2 = None;
    }
    match &apec__2 {
        None => {
            apec__1 = Some((ligne_nulle()?, LOC_POS_82));
        }
        Some(x) => {
            let x = x.clone();
            apec__1 = Some(x.clone());
        }
    }
    match &apec__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_16],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            apec = arg.0.clone();
        }
    }
    let mut assiette_csg_crds: Money;
    let mut assiette_csg_crds__1: assiettes::AssietteCsgCrds;
    match &assiette_csg {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_92],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette_csg_crds__1 = arg.0.clone();
        }
    }
    let mut assiette_csg_crds__2: Option<(Money, SourcePosition)> =
        Some((assiette_csg_crds__1.assiette.clone(), LOC_POS_93));
    match &assiette_csg_crds__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_17],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette_csg_crds = arg.0.clone();
        }
    }
    let mut csg_deductible: Money;
    let mut csg_deductible__1: Option<(Money, SourcePosition)> = Some((
        arrondis::montant_au_taux(assiette_csg_crds.clone(), taux.csg_deductible.clone())?,
        LOC_POS_94,
    ));
    match &csg_deductible__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_18],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            csg_deductible = arg.0.clone();
        }
    }
    let mut csg_non_deductible: Money;
    let mut csg_non_deductible__1: Option<(Money, SourcePosition)> = Some((
        arrondis::montant_au_taux(assiette_csg_crds.clone(), taux.csg_non_deductible.clone())?,
        LOC_POS_95,
    ));
    match &csg_non_deductible__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_19],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            csg_non_deductible = arg.0.clone();
        }
    }
    let mut crds: Money;
    let mut crds__1: Option<(Money, SourcePosition)> = Some((
        arrondis::montant_au_taux(assiette_csg_crds.clone(), taux.crds.clone())?,
        LOC_POS_96,
    ));
    match &crds__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_20],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            crds = arg.0.clone();
        }
    }
    let mut total_cotisations_salariales: Money;
    let mut total_cotisations_salariales__1: Option<(Money, SourcePosition)> = Some((
        money_fr::somme(rt::array::<Money>(vec![
            maladie.montant_salarial.clone(),
            vieillesse_plafonnee.montant_salarial.clone(),
            vieillesse_deplafonnee.montant_salarial.clone(),
            allocations_familiales.montant_salarial.clone(),
            accidents_du_travail.montant_salarial.clone(),
            csa.montant_salarial.clone(),
            fnal.montant_salarial.clone(),
            chomage.montant_salarial.clone(),
            ags.montant_salarial.clone(),
            dialogue_social.montant_salarial.clone(),
            versement_mobilite.montant_salarial.clone(),
            retraite_t1.montant_salarial.clone(),
            retraite_t2.montant_salarial.clone(),
            ceg_t1.montant_salarial.clone(),
            ceg_t2.montant_salarial.clone(),
            cet.montant_salarial.clone(),
            apec.montant_salarial.clone(),
        ]))?,
        LOC_POS_97,
    ));
    match &total_cotisations_salariales__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_21],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            total_cotisations_salariales = arg.0.clone();
        }
    }
    let mut total_cotisations_patronales: Money;
    let mut total_cotisations_patronales__1: Option<(Money, SourcePosition)> = Some((
        money_fr::somme(rt::array::<Money>(vec![
            maladie.montant_patronal.clone(),
            vieillesse_plafonnee.montant_patronal.clone(),
            vieillesse_deplafonnee.montant_patronal.clone(),
            allocations_familiales.montant_patronal.clone(),
            accidents_du_travail.montant_patronal.clone(),
            csa.montant_patronal.clone(),
            fnal.montant_patronal.clone(),
            chomage.montant_patronal.clone(),
            ags.montant_patronal.clone(),
            dialogue_social.montant_patronal.clone(),
            versement_mobilite.montant_patronal.clone(),
            retraite_t1.montant_patronal.clone(),
            retraite_t2.montant_patronal.clone(),
            ceg_t1.montant_patronal.clone(),
            ceg_t2.montant_patronal.clone(),
            cet.montant_patronal.clone(),
            apec.montant_patronal.clone(),
        ]))?,
        LOC_POS_98,
    ));
    match &total_cotisations_patronales__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_22],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            total_cotisations_patronales = arg.0.clone();
        }
    }
    let mut total_retenues_salariales: Money;
    let mut total_retenues_salariales__1: Option<(Money, SourcePosition)> = Some((
        rt::o_add_mon_mon(
            rt::o_add_mon_mon(
                rt::o_add_mon_mon(total_cotisations_salariales.clone(), csg_deductible.clone())?,
                csg_non_deductible.clone(),
            )?,
            crds.clone(),
        )?,
        LOC_POS_99,
    ));
    match &total_retenues_salariales__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_23],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            total_retenues_salariales = arg.0.clone();
        }
    }
    let mut cumuls_posterieurs: CumulsAnnuels;
    let mut cumuls_posterieurs__1: assiettes::AssietteCumulee;
    match &tranche_1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_31],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            cumuls_posterieurs__1 = arg.0.clone();
        }
    }
    let mut cumuls_posterieurs__2: assiettes::AssietteCumulee;
    match &tranche_2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_32],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            cumuls_posterieurs__2 = arg.0.clone();
        }
    }
    let mut cumuls_posterieurs__3: assiettes::AssietteCumulee;
    match &assiette_chomage {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_33],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            cumuls_posterieurs__3 = arg.0.clone();
        }
    }
    let mut cumuls_posterieurs__4: assiettes::AssietteCumulee;
    match &assiette_apec {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_34],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            cumuls_posterieurs__4 = arg.0.clone();
        }
    }
    let mut cumuls_posterieurs__5: Money;
    match &assiette_cet_cumulee {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_35],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            cumuls_posterieurs__5 = arg.0.clone();
        }
    }
    let mut cumuls_posterieurs__6: Money;
    match &revenus_activite_csg {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_36],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            cumuls_posterieurs__6 = arg.0.clone();
        }
    }
    let mut cumuls_posterieurs__7: assiettes::AssietteCumulee;
    match &csg_dans_la_limite {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_37],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            cumuls_posterieurs__7 = arg.0.clone();
        }
    }
    let mut cumuls_posterieurs__8: Option<(CumulsAnnuels, SourcePosition)> = Some((
        CumulsAnnuels {
            remuneration: rt::o_add_mon_mon(
                cumuls_anterieurs.remuneration.clone(),
                remuneration_brute.clone(),
            )?,
            plafond: rt::o_add_mon_mon(cumuls_anterieurs.plafond.clone(), plafond_periode.clone())?,
            tranche_1: cumuls_posterieurs__1.assiette_cumulee.clone(),
            tranche_2: cumuls_posterieurs__2.assiette_cumulee.clone(),
            chomage: cumuls_posterieurs__3.assiette_cumulee.clone(),
            apec: cumuls_posterieurs__4.assiette_cumulee.clone(),
            cet: cumuls_posterieurs__5.clone(),
            revenus_csg: rt::o_add_mon_mon(
                cumuls_anterieurs.revenus_csg.clone(),
                cumuls_posterieurs__6.clone(),
            )?,
            csg_dans_la_limite: cumuls_posterieurs__7.assiette_cumulee.clone(),
        },
        LOC_POS_30,
    ));
    match &cumuls_posterieurs__8 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_24],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            cumuls_posterieurs = arg.0.clone();
        }
    }
    return Ok(CotisationsLegales {
        maladie: maladie.clone(),
        vieillesse_plafonnee: vieillesse_plafonnee.clone(),
        vieillesse_deplafonnee: vieillesse_deplafonnee.clone(),
        allocations_familiales: allocations_familiales.clone(),
        accidents_du_travail: accidents_du_travail.clone(),
        csa: csa.clone(),
        fnal: fnal.clone(),
        chomage: chomage.clone(),
        ags: ags.clone(),
        dialogue_social: dialogue_social.clone(),
        versement_mobilite: versement_mobilite.clone(),
        retraite_t1: retraite_t1.clone(),
        retraite_t2: retraite_t2.clone(),
        ceg_t1: ceg_t1.clone(),
        ceg_t2: ceg_t2.clone(),
        cet: cet.clone(),
        apec: apec.clone(),
        assiette_csg_crds: assiette_csg_crds.clone(),
        csg_deductible: csg_deductible.clone(),
        csg_non_deductible: csg_non_deductible.clone(),
        crds: crds.clone(),
        total_cotisations_salariales: total_cotisations_salariales.clone(),
        total_cotisations_patronales: total_cotisations_patronales.clone(),
        total_retenues_salariales: total_retenues_salariales.clone(),
        cumuls_posterieurs: cumuls_posterieurs.clone(),
    });
}

/// Accesseur de [cotisations_legales] comme valeur de première classe.
pub fn cotisations_legales__valeur()
-> Result<Rc<dyn Fn(CotisationsLegalesIn) -> Result<CotisationsLegales>>> {
    Ok(Rc::new(cotisations_legales))
}
