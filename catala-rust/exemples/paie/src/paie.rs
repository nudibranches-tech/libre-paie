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
pub struct CotisationVieillesseIn {
    pub date_paie_in: Date,
    pub brut_in: Money,
    pub apprenti_in: bool,
}

impl CatalaValue for CotisationVieillesseIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "CotisationVieillesse_in",
            fields: vec![
                ("date_paie_in", self.date_paie_in.embed()),
                ("brut_in", self.brut_in.embed()),
                ("apprenti_in", self.apprenti_in.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct CotisationVieillesse {
    pub assiette_plafonnee: Money,
    pub part_salariale: Money,
}

impl CatalaValue for CotisationVieillesse {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "CotisationVieillesse",
            fields: vec![
                ("assiette_plafonnée", self.assiette_plafonnee.embed()),
                ("part_salariale", self.part_salariale.embed()),
            ],
        }
    }
}

#[derive(Clone)]
pub struct Test2026In {}

impl CatalaValue for Test2026In {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "Test2026_in",
            fields: vec![],
        }
    }
}

#[derive(Clone)]
pub struct Test2026 {
    pub r: CotisationVieillesse,
}

impl CatalaValue for Test2026 {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "Test2026",
            fields: vec![("r", self.r.embed())],
        }
    }
}

#[derive(Clone)]
pub struct TestApprentiIn {}

impl CatalaValue for TestApprentiIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "TestApprenti_in",
            fields: vec![],
        }
    }
}

#[derive(Clone)]
pub struct TestApprenti {
    pub r: CotisationVieillesse,
}

impl CatalaValue for TestApprenti {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "TestApprenti",
            fields: vec![("r", self.r.embed())],
        }
    }
}

#[derive(Clone)]
pub struct Test2027In {}

impl CatalaValue for Test2027In {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "Test2027_in",
            fields: vec![],
        }
    }
}

#[derive(Clone)]
pub struct Test2027 {
    pub r: CotisationVieillesse,
}

impl CatalaValue for Test2027 {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "Test2027",
            fields: vec![("r", self.r.embed())],
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    20,
    12,
    20,
    30,
    &[
        "Déclarations",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    21,
    12,
    21,
    26,
    &[
        "Déclarations",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    31,
    18,
    31,
    43,
    &[
        "Arrêté fixant le plafond de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    31,
    47,
    31,
    72,
    &[
        "Arrêté fixant le plafond de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    32,
    22,
    32,
    29,
    &[
        "Arrêté fixant le plafond de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    35,
    18,
    35,
    43,
    &[
        "Arrêté fixant le plafond de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    35,
    47,
    35,
    72,
    &[
        "Arrêté fixant le plafond de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    36,
    22,
    36,
    29,
    &[
        "Arrêté fixant le plafond de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    45,
    35,
    45,
    41,
    &[
        "Article D242-4 du code de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    46,
    37,
    46,
    43,
    &[
        "Article D242-4 du code de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    48,
    5,
    48,
    55,
    &[
        "Article D242-4 du code de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    48,
    8,
    48,
    26,
    &[
        "Article D242-4 du code de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    48,
    15,
    48,
    26,
    &[
        "Article D242-4 du code de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    48,
    33,
    48,
    44,
    &[
        "Article D242-4 du code de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    52,
    5,
    52,
    64,
    &[
        "Article D242-4 du code de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    52,
    26,
    52,
    39,
    &[
        "Article D242-4 du code de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    52,
    49,
    52,
    64,
    &[
        "Article D242-4 du code de la sécurité sociale",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    61,
    30,
    61,
    45,
    &[
        "Article L6243-2 du code du travail (exception apprentis, simplifiée)",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_18: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    62,
    22,
    62,
    25,
    &[
        "Article L6243-2 du code du travail (exception apprentis, simplifiée)",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_19: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    70,
    12,
    70,
    13,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_20: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    74,
    5,
    78,
    6,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_21: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    79,
    3,
    79,
    43,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_22: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    79,
    13,
    79,
    43,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_23: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    80,
    3,
    80,
    40,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_24: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    80,
    13,
    80,
    40,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_25: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    86,
    12,
    86,
    13,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_26: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    90,
    5,
    94,
    6,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_27: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    95,
    3,
    95,
    35,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_28: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    95,
    13,
    95,
    35,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_29: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    99,
    12,
    99,
    13,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

const LOC_POS_30: SourcePosition = SourcePosition::new(
    "paie.catala_fr",
    103,
    5,
    107,
    6,
    &[
        "Tests",
        "Mini-paie de démonstration du backend Catala → Rust",
    ],
);

pub fn cotisation_vieillesse(
    cotisation_vieillesse_in: CotisationVieillesseIn,
) -> Result<CotisationVieillesse> {
    let mut date_paie: Date;
    date_paie = cotisation_vieillesse_in.date_paie_in.clone();
    let mut brut: Money;
    brut = cotisation_vieillesse_in.brut_in.clone();
    let mut apprenti: bool;
    apprenti = cotisation_vieillesse_in.apprenti_in.clone();
    let mut pss_mensuel: Option<(Money, SourcePosition)>;
    let mut pss_mensuel__1: Option<(Money, SourcePosition)>;
    if (rt::o_gte(
        LOC_POS_2,
        date_paie.clone(),
        Date::literal(
            2025,
            1,
            1,
            SourcePosition::new(
                "paie.catala_fr",
                31,
                31,
                31,
                43,
                &[
                    "Arrêté fixant le plafond de la sécurité sociale",
                    "Mini-paie de démonstration du backend Catala → Rust",
                ],
            ),
        )?,
    )? && rt::o_lte(
        LOC_POS_3,
        date_paie.clone(),
        Date::literal(
            2025,
            12,
            31,
            SourcePosition::new(
                "paie.catala_fr",
                31,
                60,
                31,
                72,
                &[
                    "Arrêté fixant le plafond de la sécurité sociale",
                    "Mini-paie de démonstration du backend Catala → Rust",
                ],
            ),
        )?,
    )?) {
        pss_mensuel__1 = Some((rt::money_of_cents_i64(392500i64), LOC_POS_4));
    } else {
        pss_mensuel__1 = None;
    }
    let mut pss_mensuel__2: Option<(Money, SourcePosition)>;
    if (rt::o_gte(
        LOC_POS_5,
        date_paie.clone(),
        Date::literal(
            2026,
            1,
            1,
            SourcePosition::new(
                "paie.catala_fr",
                35,
                31,
                35,
                43,
                &[
                    "Arrêté fixant le plafond de la sécurité sociale",
                    "Mini-paie de démonstration du backend Catala → Rust",
                ],
            ),
        )?,
    )? && rt::o_lte(
        LOC_POS_6,
        date_paie.clone(),
        Date::literal(
            2026,
            12,
            31,
            SourcePosition::new(
                "paie.catala_fr",
                35,
                60,
                35,
                72,
                &[
                    "Arrêté fixant le plafond de la sécurité sociale",
                    "Mini-paie de démonstration du backend Catala → Rust",
                ],
            ),
        )?,
    )?) {
        pss_mensuel__2 = Some((rt::money_of_cents_i64(400500i64), LOC_POS_7));
    } else {
        pss_mensuel__2 = None;
    }
    pss_mensuel = rt::handle_exceptions(rt::array::<Option<(Money, SourcePosition)>>(vec![
        pss_mensuel__1.clone(),
        pss_mensuel__2.clone(),
    ]))?;
    let mut taux_plafonne: Option<(Decimal, SourcePosition)>;
    taux_plafonne = Some((rt::decimal_of_str("69", "1000")?, LOC_POS_8));
    let mut taux_deplafonne: Option<(Decimal, SourcePosition)>;
    taux_deplafonne = Some((rt::decimal_of_str("1", "250")?, LOC_POS_9));
    let mut assiette_plafonnee: Money;
    let mut assiette_plafonnee__1: Money;
    let mut assiette_plafonnee__2: Money;
    match &pss_mensuel {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_12],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette_plafonnee__2 = arg.0.clone();
        }
    }
    if rt::o_gt(LOC_POS_11, brut.clone(), assiette_plafonnee__2.clone())? {
        match &pss_mensuel {
            None => {
                return Err(rt::Error::new(
                    rt::ErrorKind::NoValue,
                    vec![LOC_POS_13],
                    None,
                ));
            }
            Some(arg) => {
                let arg = arg.clone();
                assiette_plafonnee__1 = arg.0.clone();
            }
        }
    } else {
        assiette_plafonnee__1 = brut.clone();
    }
    let mut assiette_plafonnee__3: Option<(Money, SourcePosition)> =
        Some((assiette_plafonnee__1.clone(), LOC_POS_10));
    match &assiette_plafonnee__3 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            assiette_plafonnee = arg.0.clone();
        }
    }
    let mut part_salariale: Money;
    let mut part_salariale__1: Option<(Money, SourcePosition)>;
    let mut part_salariale__2: Option<(Money, SourcePosition)>;
    if (apprenti.clone() && rt::o_lte(LOC_POS_17, brut.clone(), rt::money_of_cents_i64(150000i64))?)
    {
        part_salariale__2 = Some((rt::money_of_cents_i64(0i64), LOC_POS_18));
    } else {
        part_salariale__2 = None;
    }
    match &part_salariale__2 {
        None => {
            let mut part_salariale__3: Decimal;
            match &taux_plafonne {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_15],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    part_salariale__3 = arg.0.clone();
                }
            }
            let mut part_salariale__4: Decimal;
            match &taux_deplafonne {
                None => {
                    return Err(rt::Error::new(
                        rt::ErrorKind::NoValue,
                        vec![LOC_POS_16],
                        None,
                    ));
                }
                Some(arg) => {
                    let arg = arg.clone();
                    part_salariale__4 = arg.0.clone();
                }
            }
            part_salariale__1 = Some((
                rt::o_add_mon_mon(
                    rt::o_mult_mon_rat(assiette_plafonnee.clone(), part_salariale__3.clone())?,
                    rt::o_mult_mon_rat(brut.clone(), part_salariale__4.clone())?,
                )?,
                LOC_POS_14,
            ));
        }
        Some(x) => {
            let x = x.clone();
            part_salariale__1 = Some(x.clone());
        }
    }
    match &part_salariale__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            part_salariale = arg.0.clone();
        }
    }
    return Ok(CotisationVieillesse {
        assiette_plafonnee: assiette_plafonnee.clone(),
        part_salariale: part_salariale.clone(),
    });
}

/// Accesseur de [cotisation_vieillesse] comme valeur de première classe.
pub fn cotisation_vieillesse__valeur(
) -> Result<Rc<dyn Fn(CotisationVieillesseIn) -> Result<CotisationVieillesse>>> {
    Ok(Rc::new(cotisation_vieillesse))
}

pub fn test2026(test2026_in: Test2026In) -> Result<Test2026> {
    test2026__trace(test2026_in, &rt::PuitsMuet)
}

/// Variante de [test2026] qui envoie ses traces (debug_print) au puits donné.
pub fn test2026__trace(test2026_in: Test2026In, __puits: &dyn rt::PuitsTrace) -> Result<Test2026> {
    let mut r: CotisationVieillesse;
    let mut result: CotisationVieillesse;
    result = cotisation_vieillesse(CotisationVieillesseIn {
        date_paie_in: Date::literal(
            2026,
            11,
            30,
            SourcePosition::new(
                "paie.catala_fr",
                75,
                21,
                75,
                33,
                &[
                    "Tests",
                    "Mini-paie de démonstration du backend Catala → Rust",
                ],
            ),
        )?,
        brut_in: rt::money_of_cents_i64(500000i64),
        apprenti_in: false,
    })?;
    let mut result__1: CotisationVieillesse;
    result__1 = CotisationVieillesse {
        assiette_plafonnee: result.assiette_plafonnee.clone(),
        part_salariale: result.part_salariale.clone(),
    };
    let mut r__1: Option<(CotisationVieillesse, SourcePosition)> =
        Some((result__1.clone(), LOC_POS_20));
    match &r__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_19],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            r = arg.0.clone();
        }
    }
    if (!rt::o_eq(
        LOC_POS_22,
        r.assiette_plafonnee.clone(),
        rt::money_of_cents_i64(400500i64),
    )?) {
        let _ = rt::debug_print(__puits, "r", &r.clone());
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_21],
            None,
        ));
    }
    if (!rt::o_eq(
        LOC_POS_24,
        r.part_salariale.clone(),
        rt::money_of_cents_i64(29635i64),
    )?) {
        let _ = rt::debug_print(__puits, "r", &r.clone());
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_23],
            None,
        ));
    }
    return Ok(Test2026 { r: r.clone() });
}

/// Accesseur de [test2026] comme valeur de première classe.
pub fn test2026__valeur() -> Result<Rc<dyn Fn(Test2026In) -> Result<Test2026>>> {
    Ok(Rc::new(test2026))
}

pub fn test_apprenti(test_apprenti_in: TestApprentiIn) -> Result<TestApprenti> {
    test_apprenti__trace(test_apprenti_in, &rt::PuitsMuet)
}

/// Variante de [test_apprenti] qui envoie ses traces (debug_print) au puits donné.
pub fn test_apprenti__trace(
    test_apprenti_in: TestApprentiIn,
    __puits: &dyn rt::PuitsTrace,
) -> Result<TestApprenti> {
    let mut r: CotisationVieillesse;
    let mut result: CotisationVieillesse;
    result = cotisation_vieillesse(CotisationVieillesseIn {
        date_paie_in: Date::literal(
            2025,
            3,
            31,
            SourcePosition::new(
                "paie.catala_fr",
                91,
                21,
                91,
                33,
                &[
                    "Tests",
                    "Mini-paie de démonstration du backend Catala → Rust",
                ],
            ),
        )?,
        brut_in: rt::money_of_cents_i64(120000i64),
        apprenti_in: true,
    })?;
    let mut result__1: CotisationVieillesse;
    result__1 = CotisationVieillesse {
        assiette_plafonnee: result.assiette_plafonnee.clone(),
        part_salariale: result.part_salariale.clone(),
    };
    let mut r__1: Option<(CotisationVieillesse, SourcePosition)> =
        Some((result__1.clone(), LOC_POS_26));
    match &r__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_25],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            r = arg.0.clone();
        }
    }
    if (!rt::o_eq(
        LOC_POS_28,
        r.part_salariale.clone(),
        rt::money_of_cents_i64(0i64),
    )?) {
        let _ = rt::debug_print(__puits, "r", &r.clone());
        return Err(rt::Error::new(
            rt::ErrorKind::AssertionFailed,
            vec![LOC_POS_27],
            None,
        ));
    }
    return Ok(TestApprenti { r: r.clone() });
}

/// Accesseur de [test_apprenti] comme valeur de première classe.
pub fn test_apprenti__valeur() -> Result<Rc<dyn Fn(TestApprentiIn) -> Result<TestApprenti>>> {
    Ok(Rc::new(test_apprenti))
}

pub fn test2027(test2027_in: Test2027In) -> Result<Test2027> {
    let mut r: CotisationVieillesse;
    let mut result: CotisationVieillesse;
    result = cotisation_vieillesse(CotisationVieillesseIn {
        date_paie_in: Date::literal(
            2027,
            1,
            31,
            SourcePosition::new(
                "paie.catala_fr",
                104,
                21,
                104,
                33,
                &[
                    "Tests",
                    "Mini-paie de démonstration du backend Catala → Rust",
                ],
            ),
        )?,
        brut_in: rt::money_of_cents_i64(300000i64),
        apprenti_in: false,
    })?;
    let mut result__1: CotisationVieillesse;
    result__1 = CotisationVieillesse {
        assiette_plafonnee: result.assiette_plafonnee.clone(),
        part_salariale: result.part_salariale.clone(),
    };
    let mut r__1: Option<(CotisationVieillesse, SourcePosition)> =
        Some((result__1.clone(), LOC_POS_30));
    match &r__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_29],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            r = arg.0.clone();
        }
    }
    return Ok(Test2027 { r: r.clone() });
}

/// Accesseur de [test2027] comme valeur de première classe.
pub fn test2027__valeur() -> Result<Rc<dyn Fn(Test2027In) -> Result<Test2027>>> {
    Ok(Rc::new(test2027))
}

fn test_0() -> Result<Value> {
    let mut test2026_test: Test2026 = test2026(Test2026In {})?;
    Ok(test2026_test.embed())
}

fn test_1() -> Result<Value> {
    let mut test_apprenti_test: TestApprenti = test_apprenti(TestApprentiIn {})?;
    Ok(test_apprenti_test.embed())
}

fn test_2() -> Result<Value> {
    let mut test2027_test: Test2027 = test2027(Test2027In {})?;
    Ok(test2027_test.embed())
}

/// Exécute les champs d'application de test de ce module.
pub fn run_tests(args: &[String]) -> i32 {
    rt::test_harness::run_tests(
        rt::Lang::Fr,
        &[
            rt::test_harness::TestScope {
                name: "Test2026",
                run: test_0,
            },
            rt::test_harness::TestScope {
                name: "TestApprenti",
                run: test_1,
            },
            rt::test_harness::TestScope {
                name: "Test2027",
                run: test_2,
            },
        ],
        args,
    )
}
