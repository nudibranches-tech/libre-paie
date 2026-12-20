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
pub struct ChampVersementSanteIn {
    pub nature_contrat_in: NatureContrat,
    pub date_debut_contrat_in: Date,
    pub temps_de_travail_in: TempsDeTravail,
    pub contrat_mois_maximum_in: Integer,
    pub heures_hebdomadaires_maximum_in: Decimal,
    pub jours_forfait_reference_in: Decimal,
}

impl CatalaValue for ChampVersementSanteIn {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ChampVersementSante_in",
            fields: vec![
                ("nature_contrat_in", self.nature_contrat_in.embed()),
                ("date_debut_contrat_in", self.date_debut_contrat_in.embed()),
                ("temps_de_travail_in", self.temps_de_travail_in.embed()),
                (
                    "contrat_mois_maximum_in",
                    self.contrat_mois_maximum_in.embed(),
                ),
                (
                    "heures_hebdomadaires_maximum_in",
                    self.heures_hebdomadaires_maximum_in.embed(),
                ),
                (
                    "jours_forfait_reference_in",
                    self.jours_forfait_reference_in.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub struct ChampVersementSante {
    pub contrat_de_courte_duree: bool,
    pub duree_du_contrat_inconnue: bool,
    pub temps_de_travail_reduit: bool,
    pub horaire_hebdomadaire_inconnu: bool,
    pub forfait_jours_reduit: bool,
    pub regime_collectif_applicable: bool,
}

impl CatalaValue for ChampVersementSante {
    fn embed(&self) -> Value {
        Value::Struct {
            name: "ChampVersementSante",
            fields: vec![
                (
                    "contrat_de_courte_duree",
                    self.contrat_de_courte_duree.embed(),
                ),
                (
                    "duree_du_contrat_inconnue",
                    self.duree_du_contrat_inconnue.embed(),
                ),
                (
                    "temps_de_travail_reduit",
                    self.temps_de_travail_reduit.embed(),
                ),
                (
                    "horaire_hebdomadaire_inconnu",
                    self.horaire_hebdomadaire_inconnu.embed(),
                ),
                ("forfait_jours_reduit", self.forfait_jours_reduit.embed()),
                (
                    "regime_collectif_applicable",
                    self.regime_collectif_applicable.embed(),
                ),
            ],
        }
    }
}

#[derive(Clone)]
pub enum TermeContrat {
    TermePrecis(Date),
    SansTermePrecis(()),
}

impl CatalaValue for TermeContrat {
    fn embed(&self) -> Value {
        match self {
            TermeContrat::TermePrecis(x) => Value::Enum {
                name: "TermeContrat",
                index: 0,
                constructor: "TermePrecis",
                payload: Some(Box::new(x.embed())),
            },
            TermeContrat::SansTermePrecis(x) => Value::Enum {
                name: "TermeContrat",
                index: 1,
                constructor: "SansTermePrecis",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

#[derive(Clone)]
pub enum NatureContrat {
    DureeIndeterminee(()),
    DureeDeterminee(TermeContrat),
    NonRenseignee(()),
}

impl CatalaValue for NatureContrat {
    fn embed(&self) -> Value {
        match self {
            NatureContrat::DureeIndeterminee(x) => Value::Enum {
                name: "NatureContrat",
                index: 0,
                constructor: "DureeIndeterminee",
                payload: {
                    let _ = x;
                    None
                },
            },
            NatureContrat::DureeDeterminee(x) => Value::Enum {
                name: "NatureContrat",
                index: 1,
                constructor: "DureeDeterminee",
                payload: Some(Box::new(x.embed())),
            },
            NatureContrat::NonRenseignee(x) => Value::Enum {
                name: "NatureContrat",
                index: 2,
                constructor: "NonRenseignee",
                payload: {
                    let _ = x;
                    None
                },
            },
        }
    }
}

#[derive(Clone)]
pub enum TempsDeTravail {
    HoraireHebdomadaire(Decimal),
    TempsPleinSansHoraireHebdomadaire(()),
    TempsPartielSansHoraireHebdomadaire(()),
    ForfaitJours(Decimal),
}

impl CatalaValue for TempsDeTravail {
    fn embed(&self) -> Value {
        match self {
            TempsDeTravail::HoraireHebdomadaire(x) => Value::Enum {
                name: "TempsDeTravail",
                index: 0,
                constructor: "HoraireHebdomadaire",
                payload: Some(Box::new(x.embed())),
            },
            TempsDeTravail::TempsPleinSansHoraireHebdomadaire(x) => Value::Enum {
                name: "TempsDeTravail",
                index: 1,
                constructor: "TempsPleinSansHoraireHebdomadaire",
                payload: {
                    let _ = x;
                    None
                },
            },
            TempsDeTravail::TempsPartielSansHoraireHebdomadaire(x) => Value::Enum {
                name: "TempsDeTravail",
                index: 2,
                constructor: "TempsPartielSansHoraireHebdomadaire",
                payload: {
                    let _ = x;
                    None
                },
            },
            TempsDeTravail::ForfaitJours(x) => Value::Enum {
                name: "TempsDeTravail",
                index: 3,
                constructor: "ForfaitJours",
                payload: Some(Box::new(x.embed())),
            },
        }
    }
}

const LOC_POS_0: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    66,
    12,
    66,
    35,
    &[
        "Déclarations",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_1: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    67,
    12,
    67,
    37,
    &[
        "Déclarations",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_2: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    68,
    12,
    68,
    35,
    &[
        "Déclarations",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_3: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    69,
    12,
    69,
    40,
    &[
        "Déclarations",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_4: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    70,
    12,
    70,
    32,
    &[
        "Déclarations",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_5: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    71,
    12,
    71,
    39,
    &[
        "Déclarations",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_6: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    171,
    5,
    171,
    55,
    &[
        "Durée du contrat",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_7: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    171,
    26,
    171,
    55,
    &[
        "Durée du contrat",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_8: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    174,
    5,
    180,
    27,
    &[
        "Durée du contrat",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_9: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    177,
    36,
    177,
    67,
    &[
        "Durée du contrat",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_10: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    177,
    43,
    177,
    67,
    &[
        "Durée du contrat",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_11: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    183,
    5,
    189,
    27,
    &[
        "Durée du contrat",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_12: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    215,
    5,
    220,
    40,
    &[
        "Durée du travail",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_13: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    217,
    7,
    217,
    45,
    &[
        "Durée du travail",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_14: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    223,
    5,
    227,
    40,
    &[
        "Durée du travail",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_15: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    230,
    5,
    234,
    67,
    &[
        "Durée du travail",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_16: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    234,
    36,
    234,
    67,
    &[
        "Durée du travail",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

const LOC_POS_17: SourcePosition = SourcePosition::new(
    "legal/versement_sante.catala_fr",
    245,
    5,
    249,
    32,
    &[
        "Régime collectif",
        "Versement santé : salariés hors du régime collectif de frais de santé",
    ],
);

pub fn champ_versement_sante(
    champ_versement_sante_in: ChampVersementSanteIn,
) -> Result<ChampVersementSante> {
    let mut nature_contrat: NatureContrat;
    nature_contrat = champ_versement_sante_in.nature_contrat_in.clone();
    let mut date_debut_contrat: Date;
    date_debut_contrat = champ_versement_sante_in.date_debut_contrat_in.clone();
    let mut temps_de_travail: TempsDeTravail;
    temps_de_travail = champ_versement_sante_in.temps_de_travail_in.clone();
    let mut contrat_mois_maximum: Integer;
    contrat_mois_maximum = champ_versement_sante_in.contrat_mois_maximum_in.clone();
    let mut heures_hebdomadaires_maximum: Decimal;
    heures_hebdomadaires_maximum = champ_versement_sante_in
        .heures_hebdomadaires_maximum_in
        .clone();
    let mut jours_forfait_reference: Decimal;
    jours_forfait_reference = champ_versement_sante_in.jours_forfait_reference_in.clone();
    let mut fin_de_la_duree_maximale: Option<(Date, SourcePosition)>;
    fin_de_la_duree_maximale = Some((
        rt::o_add_dat_dur(
            rt::DateRounding::RoundUp,
            LOC_POS_6,
            date_debut_contrat.clone(),
            rt::o_mult_dur_int(
                LOC_POS_7,
                Duration::new(0, 1, 0),
                contrat_mois_maximum.clone(),
            )?,
        )?,
        LOC_POS_6,
    ));
    let mut contrat_de_courte_duree: bool;
    let mut contrat_de_courte_duree__1: bool;
    match &nature_contrat {
        NatureContrat::DureeIndeterminee(_) => {
            contrat_de_courte_duree__1 = false;
        }
        NatureContrat::DureeDeterminee(terme) => {
            let terme = terme.clone();
            match &terme {
                TermeContrat::TermePrecis(fin) => {
                    let fin = fin.clone();
                    let mut contrat_de_courte_duree__2: Date;
                    match &fin_de_la_duree_maximale {
                        None => {
                            return Err(rt::Error::new(
                                rt::ErrorKind::NoValue,
                                vec![LOC_POS_10],
                                None,
                            ));
                        }
                        Some(arg) => {
                            let arg = arg.clone();
                            contrat_de_courte_duree__2 = arg.0.clone();
                        }
                    }
                    contrat_de_courte_duree__1 =
                        rt::o_lte(LOC_POS_9, fin.clone(), contrat_de_courte_duree__2.clone())?;
                }
                TermeContrat::SansTermePrecis(_) => {
                    contrat_de_courte_duree__1 = false;
                }
            }
        }
        NatureContrat::NonRenseignee(_) => {
            contrat_de_courte_duree__1 = false;
        }
    }
    let mut contrat_de_courte_duree__2: Option<(bool, SourcePosition)> =
        Some((contrat_de_courte_duree__1.clone(), LOC_POS_8));
    match &contrat_de_courte_duree__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_0],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            contrat_de_courte_duree = arg.0.clone();
        }
    }
    let mut duree_du_contrat_inconnue: bool;
    let mut duree_du_contrat_inconnue__1: bool;
    match &nature_contrat {
        NatureContrat::DureeIndeterminee(_) => {
            duree_du_contrat_inconnue__1 = false;
        }
        NatureContrat::DureeDeterminee(terme) => {
            let terme = terme.clone();
            match &terme {
                TermeContrat::TermePrecis(fin) => {
                    let fin = fin.clone();
                    duree_du_contrat_inconnue__1 = false;
                }
                TermeContrat::SansTermePrecis(_) => {
                    duree_du_contrat_inconnue__1 = true;
                }
            }
        }
        NatureContrat::NonRenseignee(_) => {
            duree_du_contrat_inconnue__1 = true;
        }
    }
    let mut duree_du_contrat_inconnue__2: Option<(bool, SourcePosition)> =
        Some((duree_du_contrat_inconnue__1.clone(), LOC_POS_11));
    match &duree_du_contrat_inconnue__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_1],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            duree_du_contrat_inconnue = arg.0.clone();
        }
    }
    let mut temps_de_travail_reduit: bool;
    let mut temps_de_travail_reduit__1: bool;
    match &temps_de_travail {
        TempsDeTravail::HoraireHebdomadaire(heures) => {
            let heures = heures.clone();
            temps_de_travail_reduit__1 = rt::o_lte(
                LOC_POS_13,
                heures.clone(),
                heures_hebdomadaires_maximum.clone(),
            )?;
        }
        TempsDeTravail::TempsPleinSansHoraireHebdomadaire(_) => {
            temps_de_travail_reduit__1 = false;
        }
        TempsDeTravail::TempsPartielSansHoraireHebdomadaire(_) => {
            temps_de_travail_reduit__1 = false;
        }
        TempsDeTravail::ForfaitJours(jours) => {
            let jours = jours.clone();
            temps_de_travail_reduit__1 = false;
        }
    }
    let mut temps_de_travail_reduit__2: Option<(bool, SourcePosition)> =
        Some((temps_de_travail_reduit__1.clone(), LOC_POS_12));
    match &temps_de_travail_reduit__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_2],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            temps_de_travail_reduit = arg.0.clone();
        }
    }
    let mut horaire_hebdomadaire_inconnu: bool;
    let mut horaire_hebdomadaire_inconnu__1: bool;
    match &temps_de_travail {
        TempsDeTravail::HoraireHebdomadaire(heures) => {
            let heures = heures.clone();
            horaire_hebdomadaire_inconnu__1 = false;
        }
        TempsDeTravail::TempsPleinSansHoraireHebdomadaire(_) => {
            horaire_hebdomadaire_inconnu__1 = false;
        }
        TempsDeTravail::TempsPartielSansHoraireHebdomadaire(_) => {
            horaire_hebdomadaire_inconnu__1 = true;
        }
        TempsDeTravail::ForfaitJours(jours) => {
            let jours = jours.clone();
            horaire_hebdomadaire_inconnu__1 = false;
        }
    }
    let mut horaire_hebdomadaire_inconnu__2: Option<(bool, SourcePosition)> =
        Some((horaire_hebdomadaire_inconnu__1.clone(), LOC_POS_14));
    match &horaire_hebdomadaire_inconnu__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_3],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            horaire_hebdomadaire_inconnu = arg.0.clone();
        }
    }
    let mut forfait_jours_reduit: bool;
    let mut forfait_jours_reduit__1: bool;
    match &temps_de_travail {
        TempsDeTravail::HoraireHebdomadaire(heures) => {
            let heures = heures.clone();
            forfait_jours_reduit__1 = false;
        }
        TempsDeTravail::TempsPleinSansHoraireHebdomadaire(_) => {
            forfait_jours_reduit__1 = false;
        }
        TempsDeTravail::TempsPartielSansHoraireHebdomadaire(_) => {
            forfait_jours_reduit__1 = false;
        }
        TempsDeTravail::ForfaitJours(jours) => {
            let jours = jours.clone();
            forfait_jours_reduit__1 =
                rt::o_lt(LOC_POS_16, jours.clone(), jours_forfait_reference.clone())?;
        }
    }
    let mut forfait_jours_reduit__2: Option<(bool, SourcePosition)> =
        Some((forfait_jours_reduit__1.clone(), LOC_POS_15));
    match &forfait_jours_reduit__2 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_4],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            forfait_jours_reduit = arg.0.clone();
        }
    }
    let mut regime_collectif_applicable: bool;
    let mut regime_collectif_applicable__1: Option<(bool, SourcePosition)> = Some((
        ((!contrat_de_courte_duree.clone())
            && ((!duree_du_contrat_inconnue.clone())
                && ((!temps_de_travail_reduit.clone())
                    && ((!horaire_hebdomadaire_inconnu.clone())
                        && (!forfait_jours_reduit.clone()))))),
        LOC_POS_17,
    ));
    match &regime_collectif_applicable__1 {
        None => {
            return Err(rt::Error::new(
                rt::ErrorKind::NoValue,
                vec![LOC_POS_5],
                None,
            ));
        }
        Some(arg) => {
            let arg = arg.clone();
            regime_collectif_applicable = arg.0.clone();
        }
    }
    return Ok(ChampVersementSante {
        contrat_de_courte_duree: contrat_de_courte_duree.clone(),
        duree_du_contrat_inconnue: duree_du_contrat_inconnue.clone(),
        temps_de_travail_reduit: temps_de_travail_reduit.clone(),
        horaire_hebdomadaire_inconnu: horaire_hebdomadaire_inconnu.clone(),
        forfait_jours_reduit: forfait_jours_reduit.clone(),
        regime_collectif_applicable: regime_collectif_applicable.clone(),
    });
}

/// Accesseur de [champ_versement_sante] comme valeur de première classe.
pub fn champ_versement_sante__valeur()
-> Result<Rc<dyn Fn(ChampVersementSanteIn) -> Result<ChampVersementSante>>> {
    Ok(Rc::new(champ_versement_sante))
}
