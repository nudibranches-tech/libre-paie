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
pub struct LotHeures {
    pub heures: Decimal,
    pub taux_horaire: Money,
    pub majoration_appliquee: Decimal,
    pub majoration_limite: Decimal,
}

impl CatalaValue for LotHeures {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "LotHeures",
            fields: vec![
                ("heures", self.heures.embed()),
                ("taux_horaire", self.taux_horaire.embed()),
                ("majoration_appliquee", self.majoration_appliquee.embed()),
                ("majoration_limite", self.majoration_limite.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct ReductionSalarialeIn {
    pub lots_in: Array<LotHeures>,
    pub vieillesse_plafonnee_salarie_in: Decimal,
    pub vieillesse_deplafonnee_salarie_in: Decimal,
    pub aa_t1_salarie_in: Decimal,
    pub aa_ceg_t1_salarie_in: Decimal,
    pub remuneration_totale_in: Money,
    pub plafond_periode_in: Money,
    pub cotisations_vieillesse_salariales_totales_in: Money,
    pub hs_reduction_salariale_taux_max_in: Decimal,
    pub cotisations_dues_au_titre_des_heures_in: Money,
    pub cotisations_vieillesse_legales_dues_in: Money,
}

impl CatalaValue for ReductionSalarialeIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ReductionSalariale_in",
            fields: vec![
                ("lots_in", self.lots_in.embed()),
                (
                    "vieillesse_plafonnee_salarie_in",
                    self.vieillesse_plafonnee_salarie_in.embed(),
                ),
                (
                    "vieillesse_deplafonnee_salarie_in",
                    self.vieillesse_deplafonnee_salarie_in.embed(),
                ),
                ("aa_t1_salarie_in", self.aa_t1_salarie_in.embed()),
                ("aa_ceg_t1_salarie_in", self.aa_ceg_t1_salarie_in.embed()),
                (
                    "remuneration_totale_in",
                    self.remuneration_totale_in.embed(),
                ),
                ("plafond_periode_in", self.plafond_periode_in.embed()),
                (
                    "cotisations_vieillesse_salariales_totales_in",
                    self.cotisations_vieillesse_salariales_totales_in.embed(),
                ),
                (
                    "hs_reduction_salariale_taux_max_in",
                    self.hs_reduction_salariale_taux_max_in.embed(),
                ),
                (
                    "cotisations_dues_au_titre_des_heures_in",
                    self.cotisations_dues_au_titre_des_heures_in.embed(),
                ),
                (
                    "cotisations_vieillesse_legales_dues_in",
                    self.cotisations_vieillesse_legales_dues_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct ReductionSalariale {
    pub remuneration_eligible: Money,
    pub reduction: Money,
}

impl CatalaValue for ReductionSalariale {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ReductionSalariale",
            fields: vec![
                ("remuneration_eligible", self.remuneration_eligible.embed()),
                ("reduction", self.reduction.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct DeductionPatronaleIn {
    pub eligible_in: bool,
    pub heures_in: Decimal,
    pub hs_deduction_forfaitaire_patronale_in: Money,
    pub sommes_dues_urssaf_in: Money,
}

impl CatalaValue for DeductionPatronaleIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "DeductionPatronale_in",
            fields: vec![
                ("eligible_in", self.eligible_in.embed()),
                ("heures_in", self.heures_in.embed()),
                (
                    "hs_deduction_forfaitaire_patronale_in",
                    self.hs_deduction_forfaitaire_patronale_in.embed(),
                ),
                ("sommes_dues_urssaf_in", self.sommes_dues_urssaf_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct DeductionPatronale {
    pub deduction: Money,
}

impl CatalaValue for DeductionPatronale {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "DeductionPatronale",
            fields: vec![("deduction", self.deduction.embed())],
        }
    }
}

#[derive(Clone)]
pub struct ExonerationImpotIn {
    pub remuneration_eligible_in: Money,
    pub cotisations_salariales_deductibles_au_titre_des_heures_in: Money,
    pub reduction_salariale_in: Money,
    pub csg_deductible_au_titre_des_heures_in: Money,
    pub hs_exoneration_ir_plafond_in: Money,
    pub cumul_exonere_anterieur_in: Money,
}

impl CatalaValue for ExonerationImpotIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ExonerationImpot_in",
            fields: vec![
                (
                    "remuneration_eligible_in",
                    self.remuneration_eligible_in.embed(),
                ),
                (
                    "cotisations_salariales_deductibles_au_titre_des_heures_in",
                    self.cotisations_salariales_deductibles_au_titre_des_heures_in
                        .embed(),
                ),
                (
                    "reduction_salariale_in",
                    self.reduction_salariale_in.embed(),
                ),
                (
                    "csg_deductible_au_titre_des_heures_in",
                    self.csg_deductible_au_titre_des_heures_in.embed(),
                ),
                (
                    "hs_exoneration_ir_plafond_in",
                    self.hs_exoneration_ir_plafond_in.embed(),
                ),
                (
                    "cumul_exonere_anterieur_in",
                    self.cumul_exonere_anterieur_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct ExonerationImpot {
    pub remuneration_nette_imposable_des_heures: Money,
    pub montant_exonere: Money,
}

impl CatalaValue for ExonerationImpot {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ExonerationImpot",
            fields: vec![
                (
                    "remuneration_nette_imposable_des_heures",
                    self.remuneration_nette_imposable_des_heures.embed(),
                ),
                ("montant_exonere", self.montant_exonere.embed()),
            ],
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    61,
    12,
    61,
    33,
    &[
        "Déclarations",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    62,
    12,
    62,
    21,
    &[
        "Déclarations",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    72,
    12,
    72,
    21,
    &[
        "Déclarations",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    82,
    12,
    82,
    51,
    &[
        "Déclarations",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    83,
    12,
    83,
    27,
    &[
        "Déclarations",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    143,
    5,
    149,
    82,
    &[
        "Code de la sécurité sociale, article D241-21",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    152,
    5,
    153,
    40,
    &[
        "Code de la sécurité sociale, article D241-21",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    157,
    5,
    157,
    84,
    &[
        "Code de la sécurité sociale, article D241-21",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    157,
    20,
    157,
    51,
    &[
        "Code de la sécurité sociale, article D241-21",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    161,
    18,
    161,
    55,
    &[
        "Code de la sécurité sociale, article D241-21",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    163,
    5,
    166,
    38,
    &[
        "Code de la sécurité sociale, article D241-21",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    164,
    7,
    165,
    44,
    &[
        "Code de la sécurité sociale, article D241-21",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    169,
    5,
    173,
    45,
    &[
        "Code de la sécurité sociale, article D241-21",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    170,
    59,
    170,
    73,
    &[
        "Code de la sécurité sociale, article D241-21",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    205,
    31,
    205,
    49,
    &[
        "Code de la sécurité sociale, articles L241-18",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    211,
    5,
    213,
    25,
    &[
        "Code de la sécurité sociale, articles L241-18",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    232,
    5,
    236,
    46,
    &[
        "Code général des impôts, article 81 quater",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "legal/heures_supplementaires.catala_fr",
    239,
    5,
    241,
    96,
    &[
        "Code général des impôts, article 81 quater",
        "Heures supplémentaires : réduction salariale, déduction patronale, exonération d'impôt",
    ],
);

pub fn reduction_salariale(
    reduction_salariale_in: ReductionSalarialeIn,
) -> Result<ReductionSalariale> {
    let mut lots: Array<LotHeures>;
    lots = reduction_salariale_in.lots_in.clone();
    let mut vieillesse_plafonnee_salarie: Decimal;
    vieillesse_plafonnee_salarie = reduction_salariale_in
        .vieillesse_plafonnee_salarie_in
        .clone();
    let mut vieillesse_deplafonnee_salarie: Decimal;
    vieillesse_deplafonnee_salarie = reduction_salariale_in
        .vieillesse_deplafonnee_salarie_in
        .clone();
    let mut aa_t1_salarie: Decimal;
    aa_t1_salarie = reduction_salariale_in.aa_t1_salarie_in.clone();
    let mut aa_ceg_t1_salarie: Decimal;
    aa_ceg_t1_salarie = reduction_salariale_in.aa_ceg_t1_salarie_in.clone();
    let mut remuneration_totale: Money;
    remuneration_totale = reduction_salariale_in.remuneration_totale_in.clone();
    let mut plafond_periode: Money;
    plafond_periode = reduction_salariale_in.plafond_periode_in.clone();
    let mut cotisations_vieillesse_salariales_totales: Money;
    cotisations_vieillesse_salariales_totales = reduction_salariale_in
        .cotisations_vieillesse_salariales_totales_in
        .clone();
    let mut hs_reduction_salariale_taux_max: Decimal;
    hs_reduction_salariale_taux_max = reduction_salariale_in
        .hs_reduction_salariale_taux_max_in
        .clone();
    let mut cotisations_dues_au_titre_des_heures: Money;
    cotisations_dues_au_titre_des_heures = reduction_salariale_in
        .cotisations_dues_au_titre_des_heures_in
        .clone();
    let mut cotisations_vieillesse_legales_dues: Money;
    cotisations_vieillesse_legales_dues = reduction_salariale_in
        .cotisations_vieillesse_legales_dues_in
        .clone();
    let mut somme_taux_vieillesse_salariaux: Option<(Decimal, SourcePosition)>;
    somme_taux_vieillesse_salariaux = Some((
        rt::o_add_rat_rat(
            rt::o_add_rat_rat(
                rt::o_add_rat_rat(
                    vieillesse_plafonnee_salarie.clone(),
                    vieillesse_deplafonnee_salarie.clone(),
                )?,
                aa_t1_salarie.clone(),
            )?,
            aa_ceg_t1_salarie.clone(),
        )?,
        LOC_POS_6,
    ));
    let mut taux_reduction: Option<(Decimal, SourcePosition)>;
    let mut taux_reduction__1: Option<(Decimal, SourcePosition)>;
    if rt::o_gt(
        LOC_POS_9,
        remuneration_totale.clone(),
        plafond_periode.clone(),
    )? {
        taux_reduction__1 = Some((
            decimal_fr::min(
                rt::o_div_rat_rat(
                    LOC_POS_11,
                    rt::o_torat_mon(cotisations_vieillesse_salariales_totales.clone())?,
                    rt::o_torat_mon(remuneration_totale.clone())?,
                )?,
                hs_reduction_salariale_taux_max.clone(),
            )?,
            LOC_POS_10,
        ));
    } else {
        taux_reduction__1 = None;
    }
    match &taux_reduction__1 {
        None => {
            let mut taux_reduction__2: Decimal;
            match &somme_taux_vieillesse_salariaux {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_8],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    taux_reduction__2 = arg.0.clone();
                }
            }
            taux_reduction = Some((
                decimal_fr::min(
                    taux_reduction__2.clone(),
                    hs_reduction_salariale_taux_max.clone(),
                )?,
                LOC_POS_7,
            ));
        }
        Some(x) => {
            let x = x.clone();
            taux_reduction = Some(x.clone());
        }
    }
    let mut remuneration_eligible: Money;
    let mut remuneration_eligible__1: Rc<dyn Fn(LotHeures) -> Result<Money>>;
    let remuneration_eligible__1: Rc<dyn Fn(LotHeures) -> Result<Money>> = {
        Rc::new(move |lot: LotHeures| -> Result<Money> {
            return Ok(arrondis::montant_au_taux(
                lot.taux_horaire.clone(),
                rt::o_mult_rat_rat(
                    lot.heures.clone(),
                    rt::o_add_rat_rat(
                        rt::o_torat_int(rt::integer_of_i64(1i64))?,
                        decimal_fr::min(
                            lot.majoration_appliquee.clone(),
                            lot.majoration_limite.clone(),
                        )?,
                    )?,
                )?,
            )?);
        })
    };
    let mut remuneration_eligible__2: Option<(Money, SourcePosition)> = Some((
        money_fr::somme(rt::o_map(&*remuneration_eligible__1, lots.clone())?)?,
        LOC_POS_5,
    ));
    match &remuneration_eligible__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            remuneration_eligible = arg.0.clone();
        }
    }
    let mut reduction: Money;
    let mut reduction__1: Decimal;
    match &taux_reduction {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_13],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            reduction__1 = arg.0.clone();
        }
    }
    let mut reduction__2: Option<(Money, SourcePosition)> = Some((
        money_fr::min(
            arrondis::montant_au_taux(remuneration_eligible.clone(), reduction__1.clone())?,
            money_fr::min(
                cotisations_dues_au_titre_des_heures.clone(),
                cotisations_vieillesse_legales_dues.clone(),
            )?,
        )?,
        LOC_POS_12,
    ));
    match &reduction__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            reduction = arg.0.clone();
        }
    }
    return Ok(ReductionSalariale {
        remuneration_eligible: remuneration_eligible.clone(),
        reduction: reduction.clone(),
    });
}

/// Accesseur de [reduction_salariale] comme valeur de première classe.
pub fn reduction_salariale__valeur()
-> Result<Rc<dyn Fn(ReductionSalarialeIn) -> Result<ReductionSalariale>>> {
    Ok(Rc::new(reduction_salariale))
}

pub fn deduction_patronale(
    deduction_patronale_in: DeductionPatronaleIn,
) -> Result<DeductionPatronale> {
    let mut eligible: bool;
    eligible = deduction_patronale_in.eligible_in.clone();
    let mut heures: Decimal;
    heures = deduction_patronale_in.heures_in.clone();
    let mut hs_deduction_forfaitaire_patronale: Money;
    hs_deduction_forfaitaire_patronale = deduction_patronale_in
        .hs_deduction_forfaitaire_patronale_in
        .clone();
    let mut sommes_dues_urssaf: Money;
    sommes_dues_urssaf = deduction_patronale_in.sommes_dues_urssaf_in.clone();
    let mut deduction: Money;
    let mut deduction__1: Option<(Money, SourcePosition)>;
    let mut deduction__2: Option<(Money, SourcePosition)>;
    if eligible.clone() {
        deduction__2 = Some((
            money_fr::min(
                arrondis::montant_au_taux(
                    hs_deduction_forfaitaire_patronale.clone(),
                    heures.clone(),
                )?,
                sommes_dues_urssaf.clone(),
            )?,
            LOC_POS_15,
        ));
    } else {
        deduction__2 = None;
    }
    match &deduction__2 {
        None => {
            deduction__1 = Some((arrondis::zero_euro__valeur()?, LOC_POS_14));
        }
        Some(x) => {
            let x = x.clone();
            deduction__1 = Some(x.clone());
        }
    }
    match &deduction__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            deduction = arg.0.clone();
        }
    }
    return Ok(DeductionPatronale {
        deduction: deduction.clone(),
    });
}

/// Accesseur de [deduction_patronale] comme valeur de première classe.
pub fn deduction_patronale__valeur()
-> Result<Rc<dyn Fn(DeductionPatronaleIn) -> Result<DeductionPatronale>>> {
    Ok(Rc::new(deduction_patronale))
}

pub fn exoneration_impot(exoneration_impot_in: ExonerationImpotIn) -> Result<ExonerationImpot> {
    let mut remuneration_eligible: Money;
    remuneration_eligible = exoneration_impot_in.remuneration_eligible_in.clone();
    let mut cotisations_salariales_deductibles_au_titre_des_heures: Money;
    cotisations_salariales_deductibles_au_titre_des_heures = exoneration_impot_in
        .cotisations_salariales_deductibles_au_titre_des_heures_in
        .clone();
    let mut reduction_salariale__1: Money;
    reduction_salariale__1 = exoneration_impot_in.reduction_salariale_in.clone();
    let mut csg_deductible_au_titre_des_heures: Money;
    csg_deductible_au_titre_des_heures = exoneration_impot_in
        .csg_deductible_au_titre_des_heures_in
        .clone();
    let mut hs_exoneration_ir_plafond: Money;
    hs_exoneration_ir_plafond = exoneration_impot_in.hs_exoneration_ir_plafond_in.clone();
    let mut cumul_exonere_anterieur: Money;
    cumul_exonere_anterieur = exoneration_impot_in.cumul_exonere_anterieur_in.clone();
    let mut remuneration_nette_imposable_des_heures: Money;
    let mut remuneration_nette_imposable_des_heures__1: Option<(Money, SourcePosition)> = Some((
        money_fr::max(
            arrondis::zero_euro__valeur()?,
            rt::o_sub_mon_mon(
                rt::o_sub_mon_mon(
                    remuneration_eligible.clone(),
                    rt::o_sub_mon_mon(
                        cotisations_salariales_deductibles_au_titre_des_heures.clone(),
                        reduction_salariale__1.clone(),
                    )?,
                )?,
                csg_deductible_au_titre_des_heures.clone(),
            )?,
        )?,
        LOC_POS_16,
    ));
    match &remuneration_nette_imposable_des_heures__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            remuneration_nette_imposable_des_heures = arg.0.clone();
        }
    }
    let mut montant_exonere: Money;
    let mut montant_exonere__1: Option<(Money, SourcePosition)> = Some((
        money_fr::min(
            remuneration_nette_imposable_des_heures.clone(),
            money_fr::max(
                arrondis::zero_euro__valeur()?,
                rt::o_sub_mon_mon(
                    hs_exoneration_ir_plafond.clone(),
                    cumul_exonere_anterieur.clone(),
                )?,
            )?,
        )?,
        LOC_POS_17,
    ));
    match &montant_exonere__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            montant_exonere = arg.0.clone();
        }
    }
    return Ok(ExonerationImpot {
        remuneration_nette_imposable_des_heures: remuneration_nette_imposable_des_heures.clone(),
        montant_exonere: montant_exonere.clone(),
    });
}

/// Accesseur de [exoneration_impot] comme valeur de première classe.
pub fn exoneration_impot__valeur()
-> Result<Rc<dyn Fn(ExonerationImpotIn) -> Result<ExonerationImpot>>> {
    Ok(Rc::new(exoneration_impot))
}
