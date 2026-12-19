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
pub struct PrimeVersee {
    pub nature: NaturePrime,
    pub montant: Money,
    pub versee_a_tous_les_salaries: bool,
    pub partie_versee_entre_mai_et_octobre: bool,
}

impl CatalaValue for PrimeVersee {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PrimeVersee",
            fields: vec![
                ("nature", self.nature.embed()),
                ("montant", self.montant.embed()),
                (
                    "versee_a_tous_les_salaries",
                    self.versee_a_tous_les_salaries.embed(),
                ),
                (
                    "partie_versee_entre_mai_et_octobre",
                    self.partie_versee_entre_mai_et_octobre.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct PrimeVacancesIn {
    pub masse_indemnites_conges_payes_in: Money,
    pub prime_vacances_taux_minimum_in: Decimal,
    pub primes_versees_in: Array<PrimeVersee>,
}

impl CatalaValue for PrimeVacancesIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PrimeVacances_in",
            fields: vec![
                (
                    "masse_indemnites_conges_payes_in",
                    self.masse_indemnites_conges_payes_in.embed(),
                ),
                (
                    "prime_vacances_taux_minimum_in",
                    self.prime_vacances_taux_minimum_in.embed(),
                ),
                ("primes_versees_in", self.primes_versees_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct PrimeVacances {
    pub montant_global_minimum: Money,
    pub montant_primes_imputables: Money,
    pub primes_valent_prime_de_vacances: bool,
    pub montant_a_verser: Money,
}

impl CatalaValue for PrimeVacances {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "PrimeVacances",
            fields: vec![
                (
                    "montant_global_minimum",
                    self.montant_global_minimum.embed(),
                ),
                (
                    "montant_primes_imputables",
                    self.montant_primes_imputables.embed(),
                ),
                (
                    "primes_valent_prime_de_vacances",
                    self.primes_valent_prime_de_vacances.embed(),
                ),
                ("montant_a_verser", self.montant_a_verser.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub enum NaturePrime {
    TreiziemeMois(()),
    IndemnitePrecariteEnqueteurs(()),
    PrimeObjectifsContractuelle(()),
    AutrePrime(()),
}

impl CatalaValue for NaturePrime {
    fn embed(&self) -> Value {
        match self {
            NaturePrime::TreiziemeMois(x) => Value::Enum {
                name: "NaturePrime",
                index: 0,
                constructor: "TreiziemeMois",
                payload: {
                    let _ = x;
                    None
                },
            },
            NaturePrime::IndemnitePrecariteEnqueteurs(x) => Value::Enum {
                name: "NaturePrime",
                index: 1,
                constructor: "IndemnitePrecariteEnqueteurs",
                payload: {
                    let _ = x;
                    None
                },
            },
            NaturePrime::PrimeObjectifsContractuelle(x) => Value::Enum {
                name: "NaturePrime",
                index: 2,
                constructor: "PrimeObjectifsContractuelle",
                payload: {
                    let _ = x;
                    None
                },
            },
            NaturePrime::AutrePrime(x) => Value::Enum {
                name: "NaturePrime",
                index: 3,
                constructor: "AutrePrime",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    39,
    12,
    39,
    34,
    &["Déclarations", "Syntec : prime de vacances"],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    40,
    12,
    40,
    37,
    &["Déclarations", "Syntec : prime de vacances"],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    41,
    12,
    41,
    43,
    &["Déclarations", "Syntec : prime de vacances"],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    42,
    12,
    42,
    28,
    &["Déclarations", "Syntec : prime de vacances"],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    55,
    5,
    56,
    65,
    &[
        "Convention collective, article 7.3",
        "Syntec : prime de vacances",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    92,
    5,
    95,
    47,
    &[
        "Convention collective, article 7.3",
        "Syntec : prime de vacances",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    95,
    10,
    95,
    47,
    &[
        "Convention collective, article 7.3",
        "Syntec : prime de vacances",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    98,
    5,
    99,
    73,
    &[
        "Convention collective, article 7.3",
        "Syntec : prime de vacances",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    99,
    38,
    99,
    55,
    &[
        "Convention collective, article 7.3",
        "Syntec : prime de vacances",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    102,
    5,
    102,
    56,
    &[
        "Convention collective, article 7.3",
        "Syntec : prime de vacances",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    102,
    5,
    104,
    58,
    &[
        "Convention collective, article 7.3",
        "Syntec : prime de vacances",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    103,
    28,
    103,
    45,
    &[
        "Convention collective, article 7.3",
        "Syntec : prime de vacances",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    107,
    38,
    107,
    60,
    &[
        "Convention collective, article 7.3",
        "Syntec : prime de vacances",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "syntec/syntec_prime_vacances.catala_fr",
    112,
    22,
    112,
    40,
    &[
        "Convention collective, article 7.3",
        "Syntec : prime de vacances",
    ],
);

pub fn prime_vacances(prime_vacances_in: PrimeVacancesIn) -> Result<PrimeVacances> {
    let mut masse_indemnites_conges_payes: Money;
    masse_indemnites_conges_payes = prime_vacances_in.masse_indemnites_conges_payes_in.clone();
    let mut prime_vacances_taux_minimum: Decimal;
    prime_vacances_taux_minimum = prime_vacances_in.prime_vacances_taux_minimum_in.clone();
    let mut primes_versees: Array<PrimeVersee>;
    primes_versees = prime_vacances_in.primes_versees_in.clone();
    let mut primes_imputables: Option<(Array<PrimeVersee>, SourcePosition)>;
    let mut primes_imputables__1: Rc<dyn Fn(PrimeVersee) -> Result<bool>>;
    let primes_imputables__1: Rc<dyn Fn(PrimeVersee) -> Result<bool>> = {
        Rc::new(move |prime: PrimeVersee| -> Result<bool> {
            return Ok((prime.versee_a_tous_les_salaries.clone()
                && rt::o_eq(LOC_POS_6, prime.nature.clone(), NaturePrime::AutrePrime(()))?));
        })
    };
    primes_imputables = Some((
        rt::o_filter(&*primes_imputables__1, primes_versees.clone())?,
        LOC_POS_5,
    ));
    let mut montant_global_minimum: Money;
    let mut montant_global_minimum__1: Option<(Money, SourcePosition)> = Some((
        arrondis::montant_au_taux(
            masse_indemnites_conges_payes.clone(),
            prime_vacances_taux_minimum.clone(),
        )?,
        LOC_POS_4,
    ));
    match &montant_global_minimum__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            montant_global_minimum = arg.0.clone();
        }
    }
    let mut montant_primes_imputables: Money;
    let mut montant_primes_imputables__1: Rc<dyn Fn(PrimeVersee) -> Result<Money>>;
    let montant_primes_imputables__1: Rc<dyn Fn(PrimeVersee) -> Result<Money>> = {
        Rc::new(move |prime__1: PrimeVersee| -> Result<Money> {
            return Ok(prime__1.montant.clone());
        })
    };
    let mut montant_primes_imputables__2: Array<PrimeVersee>;
    match &primes_imputables {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_8],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            montant_primes_imputables__2 = arg.0.clone();
        }
    }
    let mut montant_primes_imputables__3: Option<(Money, SourcePosition)> = Some((
        money_fr::somme(rt::o_map(
            &*montant_primes_imputables__1,
            montant_primes_imputables__2.clone(),
        )?)?,
        LOC_POS_7,
    ));
    match &montant_primes_imputables__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            montant_primes_imputables = arg.0.clone();
        }
    }
    let mut primes_valent_prime_de_vacances: bool;
    let mut primes_valent_prime_de_vacances__1: Rc<dyn Fn(PrimeVersee) -> Result<bool>>;
    let primes_valent_prime_de_vacances__1: Rc<dyn Fn(PrimeVersee) -> Result<bool>> = {
        Rc::new(move |prime__2: PrimeVersee| -> Result<bool> {
            return Ok(prime__2.partie_versee_entre_mai_et_octobre.clone());
        })
    };
    let mut primes_valent_prime_de_vacances__2: Array<PrimeVersee>;
    match &primes_imputables {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_11],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            primes_valent_prime_de_vacances__2 = arg.0.clone();
        }
    }
    let mut primes_valent_prime_de_vacances__3: Option<(bool, SourcePosition)> = Some((
        (rt::o_gte(
            LOC_POS_9,
            montant_primes_imputables.clone(),
            montant_global_minimum.clone(),
        )? && (rt::o_find(
            &*primes_valent_prime_de_vacances__1,
            primes_valent_prime_de_vacances__2.clone(),
        )?)
        .is_some()),
        LOC_POS_10,
    ));
    match &primes_valent_prime_de_vacances__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            primes_valent_prime_de_vacances = arg.0.clone();
        }
    }
    let mut montant_a_verser: Money;
    let mut montant_a_verser__1: Option<(Money, SourcePosition)>;
    let mut montant_a_verser__2: Option<(Money, SourcePosition)>;
    if primes_valent_prime_de_vacances.clone() {
        montant_a_verser__2 = Some((arrondis::zero_euro__valeur()?, LOC_POS_13));
    } else {
        montant_a_verser__2 = None;
    }
    match &montant_a_verser__2 {
        None => {
            montant_a_verser__1 = Some((montant_global_minimum.clone(), LOC_POS_12));
        }
        Some(x) => {
            let x = x.clone();
            montant_a_verser__1 = Some(x.clone());
        }
    }
    match &montant_a_verser__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            montant_a_verser = arg.0.clone();
        }
    }
    return Ok(PrimeVacances {
        montant_global_minimum: montant_global_minimum.clone(),
        montant_primes_imputables: montant_primes_imputables.clone(),
        primes_valent_prime_de_vacances: primes_valent_prime_de_vacances.clone(),
        montant_a_verser: montant_a_verser.clone(),
    });
}

/// Accesseur de [prime_vacances] comme valeur de première classe.
pub fn prime_vacances__valeur() -> Result<Rc<dyn Fn(PrimeVacancesIn) -> Result<PrimeVacances>>> {
    Ok(Rc::new(prime_vacances))
}
