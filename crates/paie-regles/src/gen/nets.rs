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
pub struct NetsIn {
    pub remuneration_brute_in: Money,
    pub cotisations_salariales_in: Money,
    pub cotisations_salariales_facultatives_in: Money,
    pub cotisations_salariales_non_deductibles_in: Money,
    pub reduction_salariale_heures_supplementaires_in: Money,
    pub csg_deductible_in: Money,
    pub csg_non_deductible_in: Money,
    pub crds_in: Money,
    pub sommes_brutes_hors_remuneration_in: Money,
    pub part_patronale_frais_de_sante_in: Money,
    pub heures_supplementaires_exonerees_impot_in: Money,
    pub salaire_apprenti_exonere_impot_in: Money,
    pub prelevement_a_la_source_in: Money,
    pub versements_non_soumis_in: Money,
    pub autres_retenues_in: Money,
}

impl CatalaValue for NetsIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "Nets_in",
            fields: vec![
                ("remuneration_brute_in", self.remuneration_brute_in.embed()),
                (
                    "cotisations_salariales_in",
                    self.cotisations_salariales_in.embed(),
                ),
                (
                    "cotisations_salariales_facultatives_in",
                    self.cotisations_salariales_facultatives_in.embed(),
                ),
                (
                    "cotisations_salariales_non_deductibles_in",
                    self.cotisations_salariales_non_deductibles_in.embed(),
                ),
                (
                    "reduction_salariale_heures_supplementaires_in",
                    self.reduction_salariale_heures_supplementaires_in.embed(),
                ),
                ("csg_deductible_in", self.csg_deductible_in.embed()),
                ("csg_non_deductible_in", self.csg_non_deductible_in.embed()),
                ("crds_in", self.crds_in.embed()),
                (
                    "sommes_brutes_hors_remuneration_in",
                    self.sommes_brutes_hors_remuneration_in.embed(),
                ),
                (
                    "part_patronale_frais_de_sante_in",
                    self.part_patronale_frais_de_sante_in.embed(),
                ),
                (
                    "heures_supplementaires_exonerees_impot_in",
                    self.heures_supplementaires_exonerees_impot_in.embed(),
                ),
                (
                    "salaire_apprenti_exonere_impot_in",
                    self.salaire_apprenti_exonere_impot_in.embed(),
                ),
                (
                    "prelevement_a_la_source_in",
                    self.prelevement_a_la_source_in.embed(),
                ),
                (
                    "versements_non_soumis_in",
                    self.versements_non_soumis_in.embed(),
                ),
                ("autres_retenues_in", self.autres_retenues_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct Nets {
    pub total_retenues_sociales: Money,
    pub net_a_payer_avant_impot: Money,
    pub montant_net_social: Money,
    pub net_imposable: Money,
    pub net_a_payer: Money,
}

impl CatalaValue for Nets {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "Nets",
            fields: vec![
                (
                    "total_retenues_sociales",
                    self.total_retenues_sociales.embed(),
                ),
                (
                    "net_a_payer_avant_impot",
                    self.net_a_payer_avant_impot.embed(),
                ),
                ("montant_net_social", self.montant_net_social.embed()),
                ("net_imposable", self.net_imposable.embed()),
                ("net_a_payer", self.net_a_payer.embed()),
            ],
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    46,
    12,
    46,
    35,
    &["Déclarations", "Net social, net imposable et net à payer"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    47,
    12,
    47,
    35,
    &["Déclarations", "Net social, net imposable et net à payer"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    48,
    12,
    48,
    30,
    &["Déclarations", "Net social, net imposable et net à payer"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    49,
    12,
    49,
    25,
    &["Déclarations", "Net social, net imposable et net à payer"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    50,
    12,
    50,
    23,
    &["Déclarations", "Net social, net imposable et net à payer"],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    68,
    5,
    68,
    72,
    &[
        "Code de la sécurité sociale, article L241-17",
        "Cotisations effectivement dues par le salarié",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    71,
    5,
    71,
    32,
    &[
        "Code de la sécurité sociale, article L241-17",
        "Cotisations effectivement dues par le salarié",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    71,
    5,
    71,
    77,
    &[
        "Code de la sécurité sociale, article L241-17",
        "Cotisations effectivement dues par le salarié",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    74,
    5,
    74,
    49,
    &[
        "Code de la sécurité sociale, article L241-17",
        "Cotisations effectivement dues par le salarié",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    76,
    3,
    76,
    77,
    &[
        "Code de la sécurité sociale, article L241-17",
        "Cotisations effectivement dues par le salarié",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    76,
    13,
    76,
    77,
    &[
        "Code de la sécurité sociale, article L241-17",
        "Cotisations effectivement dues par le salarié",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    77,
    3,
    77,
    74,
    &[
        "Code de la sécurité sociale, article L241-17",
        "Cotisations effectivement dues par le salarié",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    77,
    13,
    77,
    74,
    &[
        "Code de la sécurité sociale, article L241-17",
        "Cotisations effectivement dues par le salarié",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    116,
    5,
    118,
    49,
    &[
        "Code de la sécurité sociale, article R844-1",
        "Montant net social",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    117,
    8,
    117,
    35,
    &[
        "Code de la sécurité sociale, article R844-1",
        "Montant net social",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    163,
    5,
    168,
    37,
    &[
        "Code général des impôts, article 81 bis",
        "Net imposable",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    164,
    8,
    164,
    35,
    &[
        "Code général des impôts, article 81 bis",
        "Net imposable",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    187,
    5,
    188,
    46,
    &[
        "Code du travail, article R3243-1",
        "Net à payer",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    190,
    3,
    190,
    46,
    &[
        "Code du travail, article R3243-1",
        "Net à payer",
        "Net social, net imposable et net à payer",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "legal/nets.catala_fr",
    190,
    13,
    190,
    46,
    &[
        "Code du travail, article R3243-1",
        "Net à payer",
        "Net social, net imposable et net à payer",
    ],
);

pub fn nets(nets_in: NetsIn) -> Result<Nets> {
    nets__trace(nets_in, &rt::PuitsMuet)
}

/// Variante de [nets] qui envoie ses traces (debug_print) au puits donné.
pub fn nets__trace(nets_in: NetsIn, __puits: &dyn rt::PuitsTrace) -> Result<Nets> {
    let mut remuneration_brute: Money;
    remuneration_brute = nets_in.remuneration_brute_in.clone();
    let mut cotisations_salariales: Money;
    cotisations_salariales = nets_in.cotisations_salariales_in.clone();
    let mut cotisations_salariales_facultatives: Money;
    cotisations_salariales_facultatives = nets_in.cotisations_salariales_facultatives_in.clone();
    let mut cotisations_salariales_non_deductibles: Money;
    cotisations_salariales_non_deductibles =
        nets_in.cotisations_salariales_non_deductibles_in.clone();
    let mut reduction_salariale_heures_supplementaires: Money;
    reduction_salariale_heures_supplementaires = nets_in
        .reduction_salariale_heures_supplementaires_in
        .clone();
    let mut csg_deductible: Money;
    csg_deductible = nets_in.csg_deductible_in.clone();
    let mut csg_non_deductible: Money;
    csg_non_deductible = nets_in.csg_non_deductible_in.clone();
    let mut crds: Money;
    crds = nets_in.crds_in.clone();
    let mut sommes_brutes_hors_remuneration: Money;
    sommes_brutes_hors_remuneration = nets_in.sommes_brutes_hors_remuneration_in.clone();
    let mut part_patronale_frais_de_sante: Money;
    part_patronale_frais_de_sante = nets_in.part_patronale_frais_de_sante_in.clone();
    let mut heures_supplementaires_exonerees_impot: Money;
    heures_supplementaires_exonerees_impot =
        nets_in.heures_supplementaires_exonerees_impot_in.clone();
    let mut salaire_apprenti_exonere_impot: Money;
    salaire_apprenti_exonere_impot = nets_in.salaire_apprenti_exonere_impot_in.clone();
    let mut prelevement_a_la_source: Money;
    prelevement_a_la_source = nets_in.prelevement_a_la_source_in.clone();
    let mut versements_non_soumis: Money;
    versements_non_soumis = nets_in.versements_non_soumis_in.clone();
    let mut autres_retenues: Money;
    autres_retenues = nets_in.autres_retenues_in.clone();
    let mut cotisations_salariales_dues: Option<(Money, SourcePosition)>;
    cotisations_salariales_dues = Some((
        rt::o_sub_mon_mon(
            cotisations_salariales.clone(),
            reduction_salariale_heures_supplementaires.clone(),
        )?,
        LOC_POS_5,
    ));
    let mut total_retenues_sociales: Money;
    let mut total_retenues_sociales__1: Money;
    match &cotisations_salariales_dues {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_6],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            total_retenues_sociales__1 = arg.0.clone();
        }
    }
    let mut total_retenues_sociales__2: Option<(Money, SourcePosition)> = Some((
        rt::o_add_mon_mon(
            rt::o_add_mon_mon(
                rt::o_add_mon_mon(total_retenues_sociales__1.clone(), csg_deductible.clone())?,
                csg_non_deductible.clone(),
            )?,
            crds.clone(),
        )?,
        LOC_POS_7,
    ));
    match &total_retenues_sociales__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            total_retenues_sociales = arg.0.clone();
        }
    }
    let mut net_a_payer_avant_impot: Money;
    let mut net_a_payer_avant_impot__1: Option<(Money, SourcePosition)> = Some((
        rt::o_sub_mon_mon(remuneration_brute.clone(), total_retenues_sociales.clone())?,
        LOC_POS_8,
    ));
    match &net_a_payer_avant_impot__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            net_a_payer_avant_impot = arg.0.clone();
        }
    }
    let mut montant_net_social: Money;
    let mut montant_net_social__1: Money;
    match &cotisations_salariales_dues {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_14],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            montant_net_social__1 = arg.0.clone();
        }
    }
    let mut montant_net_social__2: Option<(Money, SourcePosition)> = Some((
        rt::o_sub_mon_mon(
            rt::o_sub_mon_mon(
                rt::o_sub_mon_mon(
                    rt::o_sub_mon_mon(
                        rt::o_add_mon_mon(
                            remuneration_brute.clone(),
                            sommes_brutes_hors_remuneration.clone(),
                        )?,
                        rt::o_sub_mon_mon(
                            montant_net_social__1.clone(),
                            cotisations_salariales_facultatives.clone(),
                        )?,
                    )?,
                    csg_deductible.clone(),
                )?,
                csg_non_deductible.clone(),
            )?,
            crds.clone(),
        )?,
        LOC_POS_13,
    ));
    match &montant_net_social__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            montant_net_social = arg.0.clone();
        }
    }
    let mut net_imposable: Money;
    let mut net_imposable__1: Money;
    match &cotisations_salariales_dues {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_16],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            net_imposable__1 = arg.0.clone();
        }
    }
    let mut net_imposable__2: Option<(Money, SourcePosition)> = Some((
        rt::o_sub_mon_mon(
            rt::o_sub_mon_mon(
                rt::o_add_mon_mon(
                    rt::o_sub_mon_mon(
                        rt::o_sub_mon_mon(
                            remuneration_brute.clone(),
                            rt::o_sub_mon_mon(
                                net_imposable__1.clone(),
                                cotisations_salariales_non_deductibles.clone(),
                            )?,
                        )?,
                        csg_deductible.clone(),
                    )?,
                    part_patronale_frais_de_sante.clone(),
                )?,
                heures_supplementaires_exonerees_impot.clone(),
            )?,
            salaire_apprenti_exonere_impot.clone(),
        )?,
        LOC_POS_15,
    ));
    match &net_imposable__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            net_imposable = arg.0.clone();
        }
    }
    let mut net_a_payer: Money;
    let mut net_a_payer__1: Option<(Money, SourcePosition)> = Some((
        rt::o_sub_mon_mon(
            rt::o_add_mon_mon(
                rt::o_sub_mon_mon(
                    net_a_payer_avant_impot.clone(),
                    prelevement_a_la_source.clone(),
                )?,
                versements_non_soumis.clone(),
            )?,
            autres_retenues.clone(),
        )?,
        LOC_POS_17,
    ));
    match &net_a_payer__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            net_a_payer = arg.0.clone();
        }
    }
    if (!rt::o_gte(
        LOC_POS_10,
        reduction_salariale_heures_supplementaires.clone(),
        arrondis::zero_euro__valeur()?,
    )?) {
        let _ = rt::debug_print(
            __puits,
            "reduction_salariale_heures_supplementaires",
            &reduction_salariale_heures_supplementaires.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_9],
            None,
        ));
    }
    if (!rt::o_lte(
        LOC_POS_12,
        cotisations_salariales_facultatives.clone(),
        cotisations_salariales.clone(),
    )?) {
        let _ = rt::debug_print(
            __puits,
            "cotisations_salariales_facultatives",
            &cotisations_salariales_facultatives.clone(),
        );
        let _ = rt::debug_print(
            __puits,
            "cotisations_salariales",
            &cotisations_salariales.clone(),
        );
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_11],
            None,
        ));
    }
    if (!rt::o_gte(
        LOC_POS_19,
        net_a_payer.clone(),
        arrondis::zero_euro__valeur()?,
    )?) {
        let _ = rt::debug_print(__puits, "net_a_payer", &net_a_payer.clone());
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_18],
            None,
        ));
    }
    return Ok(Nets {
        total_retenues_sociales: total_retenues_sociales.clone(),
        net_a_payer_avant_impot: net_a_payer_avant_impot.clone(),
        montant_net_social: montant_net_social.clone(),
        net_imposable: net_imposable.clone(),
        net_a_payer: net_a_payer.clone(),
    });
}

/// Accesseur de [nets] comme valeur de première classe.
pub fn nets__valeur() -> Result<Rc<dyn Fn(NetsIn) -> Result<Nets>>> {
    Ok(Rc::new(nets))
}
