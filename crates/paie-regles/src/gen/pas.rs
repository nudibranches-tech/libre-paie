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
pub struct TranchePas {
    pub borne_inf: Money,
    pub borne_sup: Option<Money>,
    pub taux: Decimal,
}

impl CatalaValue for TranchePas {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "TranchePas",
            fields: vec![
                ("borne_inf", self.borne_inf.embed()),
                ("borne_sup", self.borne_sup.embed()),
                ("taux", self.taux.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct PrelevementSourceIn {
    pub assiette_in: Money,
    pub taux_personnalise_in: Option<Decimal>,
    pub option_taux_non_personnalise_in: bool,
    pub pas_taux_non_personnalise_in: Array<TranchePas>,
    pub coefficient_periode_in: Decimal,
    pub contrat_court_premiers_mois_in: bool,
    pub pas_abattement_contrats_courts_in: Money,
}

impl CatalaValue for PrelevementSourceIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PrelevementSource_in",
            fields: vec![
                ("assiette_in", self.assiette_in.embed()),
                ("taux_personnalise_in", self.taux_personnalise_in.embed()),
                (
                    "option_taux_non_personnalise_in",
                    self.option_taux_non_personnalise_in.embed(),
                ),
                (
                    "pas_taux_non_personnalise_in",
                    self.pas_taux_non_personnalise_in.embed(),
                ),
                (
                    "coefficient_periode_in",
                    self.coefficient_periode_in.embed(),
                ),
                (
                    "contrat_court_premiers_mois_in",
                    self.contrat_court_premiers_mois_in.embed(),
                ),
                (
                    "pas_abattement_contrats_courts_in",
                    self.pas_abattement_contrats_courts_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct PrelevementSource {
    pub type_taux: TypeTaux,
    pub taux: Decimal,
    pub base: Money,
    pub montant: Money,
}

impl CatalaValue for PrelevementSource {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PrelevementSource",
            fields: vec![
                ("type_taux", self.type_taux.embed()),
                ("taux", self.taux.embed()),
                ("base", self.base.embed()),
                ("montant", self.montant.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub enum TypeTaux {
    Personnalise(()),
    NonPersonnalise(()),
}

impl CatalaValue for TypeTaux {
    fn embed(&self) -> Value {
        match self {
            TypeTaux::Personnalise(x) => Value::Enum {
                name: "TypeTaux",
                index: 0,
                constructor: "Personnalise",
                payload: {
                    let _ = x;
                    None
                },
            },
            TypeTaux::NonPersonnalise(x) => Value::Enum {
                name: "TypeTaux",
                index: 1,
                constructor: "NonPersonnalise",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    47,
    11,
    47,
    24,
    &[
        "Déclarations",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    49,
    12,
    49,
    21,
    &[
        "Déclarations",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    50,
    12,
    50,
    16,
    &[
        "Déclarations",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    51,
    12,
    51,
    16,
    &[
        "Déclarations",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    52,
    12,
    52,
    19,
    &[
        "Déclarations",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    92,
    31,
    92,
    55,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    98,
    22,
    98,
    43,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    101,
    5,
    106,
    30,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    102,
    26,
    102,
    37,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    106,
    19,
    106,
    30,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    143,
    33,
    143,
    41,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    146,
    40,
    146,
    59,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    150,
    53,
    150,
    88,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    152,
    5,
    152,
    82,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    156,
    53,
    156,
    88,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    157,
    22,
    157,
    34,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    160,
    5,
    161,
    48,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    161,
    29,
    161,
    47,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    164,
    5,
    176,
    17,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    167,
    9,
    167,
    20,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    167,
    9,
    167,
    52,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    169,
    40,
    169,
    51,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    169,
    40,
    169,
    76,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    176,
    7,
    176,
    17,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    179,
    5,
    181,
    37,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    181,
    26,
    181,
    37,
    &[
        "Code général des impôts, article 204 H",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    193,
    29,
    193,
    67,
    &[
        "Montant",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    195,
    3,
    195,
    43,
    &[
        "Montant",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "legal/pas.catala_fr",
    195,
    13,
    195,
    43,
    &[
        "Montant",
        "Prélèvement à la source de l'impôt sur le revenu",
    ],
);

pub fn prelevement_source(prelevement_source_in: PrelevementSourceIn) -> Result<PrelevementSource> {
    prelevement_source__trace(prelevement_source_in, &rt::PuitsMuet)
}

/// Variante de [prelevement_source] qui envoie ses traces (debug_print) au puits donné.
pub fn prelevement_source__trace(
    prelevement_source_in: PrelevementSourceIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<PrelevementSource> {
    let mut assiette: Money;
    assiette = prelevement_source_in.assiette_in.clone();
    let mut taux_personnalise: Option<Decimal>;
    taux_personnalise = prelevement_source_in.taux_personnalise_in.clone();
    let mut option_taux_non_personnalise: bool;
    option_taux_non_personnalise = prelevement_source_in
        .option_taux_non_personnalise_in
        .clone();
    let mut pas_taux_non_personnalise: Array<TranchePas>;
    pas_taux_non_personnalise = prelevement_source_in.pas_taux_non_personnalise_in.clone();
    let mut coefficient_periode: Decimal;
    coefficient_periode = prelevement_source_in.coefficient_periode_in.clone();
    let mut contrat_court_premiers_mois: bool;
    contrat_court_premiers_mois = prelevement_source_in.contrat_court_premiers_mois_in.clone();
    let mut pas_abattement_contrats_courts: Money;
    pas_abattement_contrats_courts = prelevement_source_in
        .pas_abattement_contrats_courts_in
        .clone();
    let mut type_taux: TypeTaux;
    let mut type_taux__1: Option<(TypeTaux, SourcePosition)>;
    let mut type_taux__2: Option<(TypeTaux, SourcePosition)>;
    let mut type_taux__3: bool;
    match &taux_personnalise {
        None => {
            type_taux__3 = false;
        }
        Some(_) => {
            type_taux__3 = true;
        }
    }
    if (type_taux__3.clone() && (!option_taux_non_personnalise.clone())) {
        type_taux__2 = Some((TypeTaux::Personnalise(()), LOC_POS_6));
    } else {
        type_taux__2 = None;
    }
    match &type_taux__2 {
        None => {
            type_taux__1 = Some((TypeTaux::NonPersonnalise(()), LOC_POS_5));
        }
        Some(x) => {
            let x = x.clone();
            type_taux__1 = Some(x.clone());
        }
    }
    match &type_taux__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            type_taux = arg.0.clone();
        }
    }
    let mut base_grille: Option<(Money, SourcePosition)>;
    let mut base_grille__1: Option<(Money, SourcePosition)>;
    if (contrat_court_premiers_mois.clone()
        && (!rt::o_eq(LOC_POS_12, type_taux.clone(), TypeTaux::Personnalise(()))?))
    {
        base_grille__1 = Some((
            money_fr::max(
                arrondis::zero_euro__valeur()?,
                rt::o_sub_mon_mon(assiette.clone(), pas_abattement_contrats_courts.clone())?,
            )?,
            LOC_POS_13,
        ));
    } else {
        base_grille__1 = None;
    }
    match &base_grille__1 {
        None => {
            base_grille = Some((assiette.clone(), LOC_POS_10));
        }
        Some(x) => {
            let x = x.clone();
            base_grille = Some(x.clone());
        }
    }
    let mut coefficient_bornes: Option<(Decimal, SourcePosition)>;
    let mut coefficient_bornes__1: Option<(Decimal, SourcePosition)>;
    if (contrat_court_premiers_mois.clone()
        && (!rt::o_eq(LOC_POS_14, type_taux.clone(), TypeTaux::Personnalise(()))?))
    {
        coefficient_bornes__1 = Some((rt::o_torat_int(rt::integer_of_i64(1i64))?, LOC_POS_15));
    } else {
        coefficient_bornes__1 = None;
    }
    match &coefficient_bornes__1 {
        None => {
            coefficient_bornes = Some((coefficient_periode.clone(), LOC_POS_11));
        }
        Some(x) => {
            let x = x.clone();
            coefficient_bornes = Some(x.clone());
        }
    }
    let mut borne_ajustee: Rc<dyn Fn(Money) -> Result<Money>>;
    let borne_ajustee: Rc<dyn Fn(Money) -> Result<Money>> = {
        let coefficient_bornes = coefficient_bornes.clone();
        Rc::new(move |borne: Money| -> Result<Money> {
            let mut borne_ajustee__1: Decimal;
            match &coefficient_bornes {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_17],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    borne_ajustee__1 = arg.0.clone();
                }
            }
            let mut borne_ajustee__2: Option<(Money, SourcePosition)> = Some((
                arrondis::arrondi_centime_plus_proche(rt::o_mult_rat_rat(
                    rt::o_torat_mon(borne.clone())?,
                    borne_ajustee__1.clone(),
                )?)?,
                LOC_POS_16,
            ));
            match &borne_ajustee__2 {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_0],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    return Ok(arg.0.clone());
                }
            }
        })
    };
    let mut taux_grille: Option<(Decimal, SourcePosition)>;
    let mut tranche: Option<TranchePas>;
    let mut tranche__1: Rc<dyn Fn(TranchePas) -> Result<bool>>;
    let tranche__1: Rc<dyn Fn(TranchePas) -> Result<bool>> = {
        let base_grille = base_grille.clone();
        let borne_ajustee = borne_ajustee.clone();
        Rc::new(move |t: TranchePas| -> Result<bool> {
            let mut tranche__2: Money;
            match &base_grille {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_19],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    tranche__2 = arg.0.clone();
                }
            }
            let mut tranche__3: bool;
            let mut tranche__4: Option<Money> = t.borne_sup.clone();
            match &tranche__4 {
                None => {
                    tranche__3 = true;
                }
                Some(borne__1) => {
                    let borne__1 = borne__1.clone();
                    let mut tranche__5: Money;
                    match &base_grille {
                        None => {
                            return Err(rt::Error::new(
                                rt::ErrorKind::NoValue,
                                vec![LOC_POS_21],
                                None,
                            ));
                        }
                        Some(arg) => {
                            let arg = arg.clone();
                            tranche__5 = arg.0.clone();
                        }
                    }
                    tranche__3 = rt::o_lt(
                        LOC_POS_22,
                        tranche__5.clone(),
                        (borne_ajustee)(borne__1.clone())?,
                    )?;
                }
            }
            return Ok((rt::o_gte(
                LOC_POS_20,
                tranche__2.clone(),
                (borne_ajustee)(t.borne_inf.clone())?,
            )? && tranche__3.clone()));
        })
    };
    tranche = rt::o_find(&*tranche__1, pas_taux_non_personnalise.clone())?;
    let mut taux_grille__1: Decimal;
    match &tranche {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::Impossible,
                vec![LOC_POS_23],
                Some("aucune tranche de la grille ne couvre l'assiette".to_owned()),
            ));
        }
        Some(t__1) => {
            let t__1 = t__1.clone();
            taux_grille__1 = t__1.taux.clone();
        }
    }
    taux_grille = Some((taux_grille__1.clone(), LOC_POS_18));
    let mut taux: Decimal;
    let mut taux__1: Decimal;
    match &type_taux {
        TypeTaux::Personnalise(_) => match &taux_personnalise {
            None => match &taux_grille {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_9],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    taux__1 = arg.0.clone();
                }
            },
            Some(t__1) => {
                let t__1 = t__1.clone();
                taux__1 = t__1.clone();
            }
        },
        TypeTaux::NonPersonnalise(_) => match &taux_grille {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_8],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                taux__1 = arg.0.clone();
            }
        },
    }
    let mut taux__2: Option<(Decimal, SourcePosition)> = Some((taux__1.clone(), LOC_POS_7));
    match &taux__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            taux = arg.0.clone();
        }
    }
    let mut base: Money;
    let mut base__1: Money;
    match &type_taux {
        TypeTaux::Personnalise(_) => {
            base__1 = assiette.clone();
        }
        TypeTaux::NonPersonnalise(_) => match &base_grille {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_25],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                base__1 = arg.0.clone();
            }
        },
    }
    let mut base__2: Option<(Money, SourcePosition)> = Some((base__1.clone(), LOC_POS_24));
    match &base__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            base = arg.0.clone();
        }
    }
    let mut montant: Money;
    let mut montant__1: Option<(Money, SourcePosition)> = Some((
        arrondis::montant_au_taux(base.clone(), taux.clone())?,
        LOC_POS_26,
    ));
    match &montant__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            montant = arg.0.clone();
        }
    }
    if (!rt::o_gte(LOC_POS_28, assiette.clone(), arrondis::zero_euro__valeur()?)?) {
        let _ = rt::debug_print(__puits, "assiette", &assiette.clone());
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_27],
            None,
        ));
    }
    return Ok(PrelevementSource {
        type_taux: type_taux.clone(),
        taux: taux.clone(),
        base: base.clone(),
        montant: montant.clone(),
    });
}

/// Accesseur de [prelevement_source] comme valeur de première classe.
pub fn prelevement_source__valeur()
-> Result<Rc<dyn Fn(PrelevementSourceIn) -> Result<PrelevementSource>>> {
    Ok(Rc::new(prelevement_source))
}
