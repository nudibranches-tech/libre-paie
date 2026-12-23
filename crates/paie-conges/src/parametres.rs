//! Paramètres du référentiel lus par ce module, et lecture dans un instantané.
//!
//! Aucune valeur n'est écrite ici : ni durée, ni seuil, ni fraction (principe 2).

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::ToPrimitive;
use paie_moteur::Besoin;
use paie_referentiel::{Cle, Contenu, Instantane, Statut};

use crate::erreur::{
    EntreeInvalideSnafu, ErreurConges, ParametreAbsentSnafu, Resultat, TypeParametreSnafu,
};

/// Identifiants du référentiel lus par ce module.
pub mod ids {
    #![allow(missing_docs)]
    pub const JOURS_PAR_MOIS: &str = "conges-jours-par-mois";
    pub const JOURS_PAR_MOIS_ARRET: &str = "conges-jours-par-mois-arret-non-professionnel";
    pub const PLAFOND_ARRET: &str = "conges-plafond-jours-arret-non-professionnel";
    pub const PLAFOND: &str = "conges-plafond-jours";
    pub const REPORT_MOIS: &str = "conges-report-maladie-mois";
    pub const DELAI_INFORMATION_MOIS: &str = "conges-delai-information-mois";
    pub const FRACTION_INDEMNITE: &str = "conges-indemnite-fraction";
    pub const PRISE_EN_COMPTE_ARRETS: &str = "conges-prise-en-compte-arrets-non-professionnels";
    pub const FRACTIONNEMENT_SEUIL_UN: &str = "conges-fractionnement-seuil-un-jour";
    pub const FRACTIONNEMENT_SEUIL_DEUX: &str = "conges-fractionnement-seuil-deux-jours";
    pub const FRACTIONNEMENT_JOURS_UN: &str = "conges-fractionnement-jours-un-jour";
    pub const FRACTIONNEMENT_JOURS_DEUX: &str = "conges-fractionnement-jours-deux-jours";
    pub const PRISE_MOIS_DEBUT: &str = "conges-periode-prise-mois-debut";
    pub const PRISE_MOIS_FIN: &str = "conges-periode-prise-mois-fin";
    pub const FRACTIONNEMENT_PLAFOND_PRINCIPAL: &str =
        "conges-fractionnement-plafond-principal-jours";
    pub const SEMAINE_OUVRABLE: &str = "conges-semaine-jours-ouvrables";
    pub const EQUIVALENCE_SEMAINES: &str = "conges-equivalence-semaines-par-mois";
    pub const EQUIVALENCE_JOURS: &str = "conges-equivalence-jours-par-mois";
    pub const SYNTEC_SEUIL_UN: &str = "conges-syntec-fractionnement-seuil-un-jour";
    pub const SYNTEC_SEUIL_DEUX: &str = "conges-syntec-fractionnement-seuil-deux-jours";
    pub const SYNTEC_JOURS_UN: &str = "conges-syntec-fractionnement-jours-un-jour";
    pub const SYNTEC_JOURS_DEUX: &str = "conges-syntec-fractionnement-jours-deux-jours";
    pub const SYNTEC_PLAFOND_PRINCIPAL: &str =
        "conges-syntec-fractionnement-plafond-principal-jours";
    pub const SYNTEC_RATIO_OUVRES: &str = "conges-ratio-ouvres-ouvrables";
    pub const SYNTEC_ANCIENNETE: &str = "conges-anciennete-jours";
}

/// Tous les paramètres à résoudre dans le référentiel avant d'appeler
/// [`ParametresConges::depuis_instantane`]. À joindre aux besoins de
/// `paie_moteur::besoins` pour un seul instantané.
#[must_use]
pub fn besoins_conges() -> Vec<Besoin> {
    use ids::*;
    [
        JOURS_PAR_MOIS,
        JOURS_PAR_MOIS_ARRET,
        PLAFOND_ARRET,
        PLAFOND,
        REPORT_MOIS,
        DELAI_INFORMATION_MOIS,
        FRACTION_INDEMNITE,
        PRISE_EN_COMPTE_ARRETS,
        FRACTIONNEMENT_SEUIL_UN,
        FRACTIONNEMENT_SEUIL_DEUX,
        FRACTIONNEMENT_JOURS_UN,
        FRACTIONNEMENT_JOURS_DEUX,
        PRISE_MOIS_DEBUT,
        PRISE_MOIS_FIN,
        FRACTIONNEMENT_PLAFOND_PRINCIPAL,
        SEMAINE_OUVRABLE,
    ]
    .into_iter()
    .map(|identifiant| Besoin {
        identifiant,
        cle: Cle::default(),
    })
    .chain(
        [
            SYNTEC_SEUIL_UN,
            SYNTEC_SEUIL_DEUX,
            SYNTEC_JOURS_UN,
            SYNTEC_JOURS_DEUX,
            SYNTEC_PLAFOND_PRINCIPAL,
            SYNTEC_RATIO_OUVRES,
            SYNTEC_ANCIENNETE,
        ]
        .into_iter()
        .map(|identifiant| Besoin {
            identifiant,
            cle: cle_syntec(),
        }),
    )
    .collect()
}

/// Paramètres de l'équivalence de L. 3141-4 (`EquivalenceMois`), lus seulement pour un mois couvert
/// en partie par le contrat : à résoudre à la date du mois, à l'instant de connaissance de la
/// clôture.
#[must_use]
pub fn besoins_equivalence() -> Vec<Besoin> {
    [ids::EQUIVALENCE_SEMAINES, ids::EQUIVALENCE_JOURS]
        .into_iter()
        .map(|identifiant| Besoin {
            identifiant,
            cle: Cle::default(),
        })
        .collect()
}

/// Paramètres de l'équivalence de L. 3141-4 : quatre semaines ou vingt-quatre jours de travail
/// valent un mois de travail effectif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParametresEquivalence {
    /// Semaines de travail assimilées à un mois.
    pub semaines_par_mois: BigRational,
    /// Jours de travail assimilés à un mois.
    pub jours_par_mois: BigRational,
    /// Identifiants des valeurs lues encore `non_validee`.
    pub valeurs_non_validees: Vec<String>,
}

impl ParametresEquivalence {
    /// Lit les paramètres de [`besoins_equivalence`] dans un instantané.
    ///
    /// # Errors
    /// Paramètre absent ou mal typé.
    pub fn depuis_instantane(instantane: &Instantane) -> Result<Self, ErreurConges> {
        let mut non_validees: Vec<String> = besoins_equivalence()
            .iter()
            .filter_map(|b| lire(instantane, b.identifiant, &b.cle).ok())
            .filter(|v| v.statut() == Statut::NonValidee)
            .map(|v| v.valeur.id.clone())
            .collect();
        non_validees.sort();
        Ok(Self {
            semaines_par_mois: nombre(instantane, ids::EQUIVALENCE_SEMAINES)?,
            jours_par_mois: nombre(instantane, ids::EQUIVALENCE_JOURS)?,
            valeurs_non_validees: non_validees,
        })
    }
}

/// Paramètres de l'indemnité de congés payés seule (`IndemniteConges`) : les mêmes que lit le
/// moteur pour le bulletin. À résoudre au même instant de connaissance que le bulletin.
#[must_use]
pub fn besoins_indemnite() -> Vec<Besoin> {
    [ids::FRACTION_INDEMNITE, ids::PRISE_EN_COMPTE_ARRETS]
        .into_iter()
        .map(|identifiant| Besoin {
            identifiant,
            cle: Cle::default(),
        })
        .collect()
}

/// Paramètres de l'indemnité de congés payés (L. 3141-24 I).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParametresIndemnite {
    /// Fraction de la rémunération de référence qui donne l'indemnité (le dixième).
    pub fraction_indemnite: BigRational,
    /// Prise en compte des arrêts non professionnels dans la rémunération de référence.
    pub prise_en_compte_arrets: BigRational,
    /// Identifiants des valeurs lues encore `non_validee`.
    pub valeurs_non_validees: Vec<String>,
}

impl ParametresIndemnite {
    /// Lit les paramètres de [`besoins_indemnite`] dans un instantané.
    ///
    /// # Errors
    /// Paramètre absent ou mal typé.
    pub fn depuis_instantane(instantane: &Instantane) -> Result<Self, ErreurConges> {
        let mut non_validees: Vec<String> = besoins_indemnite()
            .iter()
            .filter_map(|b| lire(instantane, b.identifiant, &b.cle).ok())
            .filter(|v| v.statut() == Statut::NonValidee)
            .map(|v| v.valeur.id.clone())
            .collect();
        non_validees.sort();
        Ok(Self {
            fraction_indemnite: nombre(instantane, ids::FRACTION_INDEMNITE)?,
            prise_en_compte_arrets: nombre(instantane, ids::PRISE_EN_COMPTE_ARRETS)?,
            valeurs_non_validees: non_validees,
        })
    }
}

impl ParametresConges {
    /// Les paramètres de l'indemnité parmi ceux-ci.
    #[must_use]
    pub fn indemnite(&self) -> ParametresIndemnite {
        ParametresIndemnite {
            fraction_indemnite: self.fraction_indemnite.clone(),
            prise_en_compte_arrets: self.prise_en_compte_arrets.clone(),
            valeurs_non_validees: self
                .valeurs_non_validees
                .iter()
                .filter(|id| {
                    id.starts_with(ids::FRACTION_INDEMNITE)
                        || id.starts_with(ids::PRISE_EN_COMPTE_ARRETS)
                })
                .cloned()
                .collect(),
        }
    }
}

/// Clé de la convention Syntec dans le référentiel.
fn cle_syntec() -> Cle {
    Cle::nouvelle([("idcc", IDCC_SYNTEC)])
}

/// IDCC de la convention Syntec : sélectionne les paramètres conventionnels.
const IDCC_SYNTEC: &str = "1486";

/// Paramètres réglementaires des congés à la date du fait générateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParametresConges {
    /// Jours ouvrables acquis par mois de travail effectif.
    pub jours_par_mois: BigRational,
    /// Jours ouvrables acquis par mois d'arrêt non professionnel.
    pub jours_par_mois_arret: BigRational,
    /// Plafond de jours acquis au titre des arrêts non professionnels.
    pub plafond_arret: BigRational,
    /// Plafond de jours acquis sur la période de référence.
    pub plafond: BigRational,
    /// Durée du report pour maladie, en mois.
    pub report_mois: i64,
    /// Délai d'information du salarié après la reprise, en mois.
    pub delai_information_mois: i64,
    /// Fraction de la rémunération de référence qui donne l'indemnité (le dixième).
    pub fraction_indemnite: BigRational,
    /// Prise en compte des arrêts non professionnels dans la rémunération de référence.
    pub prise_en_compte_arrets: BigRational,
    /// Jours hors période de prise ouvrant le premier supplément de fractionnement.
    pub fractionnement_seuil_un: BigRational,
    /// Jours hors période de prise ouvrant le second supplément.
    pub fractionnement_seuil_deux: BigRational,
    /// Jours supplémentaires au premier seuil.
    pub fractionnement_jours_un: BigRational,
    /// Jours supplémentaires au second seuil.
    pub fractionnement_jours_deux: BigRational,
    /// Premier mois (inclus) de la période de prise.
    pub prise_mois_debut: BigInt,
    /// Dernier mois (inclus) de la période de prise.
    pub prise_mois_fin: BigInt,
    /// Jours ouvrables de congé principal au-delà desquels les jours hors période ne comptent pas.
    pub fractionnement_plafond_principal: BigRational,
    /// Jours d'une semaine ouvrable (plancher de l'équivalence ouvrés / ouvrables).
    pub semaine_ouvrable: BigRational,
    /// Syntec 5.1, 3. : jours ouvrés hors période ouvrant le premier supplément.
    pub syntec_seuil_un: BigRational,
    /// Syntec 5.1, 3. : jours ouvrés hors période ouvrant le second supplément.
    pub syntec_seuil_deux: BigRational,
    /// Syntec 5.1, 3. : jours ouvrés supplémentaires au premier seuil.
    pub syntec_jours_un: BigRational,
    /// Syntec 5.1, 3. : jours ouvrés supplémentaires au second seuil.
    pub syntec_jours_deux: BigRational,
    /// Syntec 5.1, 3. : jours ouvrés de congé principal comptés (cinquième semaine exclue).
    pub syntec_plafond_principal: BigRational,
    /// Syntec 5.1, 1. : jours ouvrés pour un jour ouvrable.
    pub syntec_ratio_ouvres: BigRational,
    /// Syntec 5.1, 2. : paliers d'ancienneté (années révolues, jours ouvrés supplémentaires).
    pub syntec_paliers_anciennete: Vec<(BigInt, BigRational)>,
    /// Identifiants des valeurs lues encore `non_validee` (ADR-0007) : le résultat qui en dépend
    /// n'est pas émissible.
    pub valeurs_non_validees: Vec<String>,
}

fn lire<'a>(
    instantane: &'a Instantane,
    identifiant: &'static str,
    cle: &Cle,
) -> Resultat<&'a paie_referentiel::ValeurResolue> {
    instantane
        .valeurs()
        .iter()
        .find(|v| v.identifiant == identifiant && &v.cle == cle)
        .ok_or_else(|| ParametreAbsentSnafu { identifiant }.build())
}

fn nombre_cle(
    instantane: &Instantane,
    identifiant: &'static str,
    cle: &Cle,
) -> Resultat<BigRational> {
    match lire(instantane, identifiant, cle)?.contenu() {
        Contenu::Decimal(r) => Ok(r.clone()),
        Contenu::Entier(n) => Ok(BigRational::from_integer(n.clone())),
        _ => TypeParametreSnafu {
            identifiant,
            attendu: "nombre",
        }
        .fail(),
    }
}

fn nombre(instantane: &Instantane, identifiant: &'static str) -> Resultat<BigRational> {
    nombre_cle(instantane, identifiant, &Cle::default())
}

fn entier(instantane: &Instantane, identifiant: &'static str) -> Resultat<BigInt> {
    match lire(instantane, identifiant, &Cle::default())?.contenu() {
        Contenu::Entier(n) => Ok(n.clone()),
        _ => TypeParametreSnafu {
            identifiant,
            attendu: "entier",
        }
        .fail(),
    }
}

fn paliers(instantane: &Instantane, cle: &Cle) -> Resultat<Vec<(BigInt, BigRational)>> {
    match lire(instantane, ids::SYNTEC_ANCIENNETE, cle)?.contenu() {
        Contenu::Bareme(tranches) => tranches
            .iter()
            .map(|t| {
                if t.borne_inf.denom() == &BigInt::from(1) {
                    Ok((t.borne_inf.numer().clone(), t.valeur.clone()))
                } else {
                    EntreeInvalideSnafu {
                        champ: ids::SYNTEC_ANCIENNETE,
                        raison: "borne d'ancienneté non entière".to_owned(),
                    }
                    .fail()
                }
            })
            .collect(),
        _ => TypeParametreSnafu {
            identifiant: ids::SYNTEC_ANCIENNETE,
            attendu: "barème",
        }
        .fail(),
    }
}

fn petit(instantane: &Instantane, identifiant: &'static str) -> Resultat<i64> {
    entier(instantane, identifiant)?.to_i64().ok_or_else(|| {
        EntreeInvalideSnafu {
            champ: identifiant,
            raison: "entier hors de l'intervalle accepté".to_owned(),
        }
        .build()
    })
}

fn mois(instantane: &Instantane, identifiant: &'static str) -> Resultat<u8> {
    let n = petit(instantane, identifiant)?;
    u8::try_from(n)
        .ok()
        .filter(|m| (1..=12).contains(m))
        .ok_or_else(|| {
            EntreeInvalideSnafu {
                champ: identifiant,
                raison: format!("{n} n'est pas un mois (1 à 12)"),
            }
            .build()
        })
}

impl ParametresConges {
    /// Lit les paramètres dans un instantané. Un paramètre absent ou mal typé est une erreur.
    ///
    /// # Errors
    /// Paramètre absent, mal typé ou hors de son domaine (mois hors de 1 à 12).
    pub fn depuis_instantane(instantane: &Instantane) -> Result<Self, ErreurConges> {
        use ids::*;
        let mut non_validees: Vec<String> = besoins_conges()
            .iter()
            .filter_map(|b| lire(instantane, b.identifiant, &b.cle).ok())
            .filter(|v| v.statut() == Statut::NonValidee)
            .map(|v| v.valeur.id.clone())
            .collect();
        non_validees.sort();
        let syntec = cle_syntec();
        Ok(Self {
            semaine_ouvrable: nombre(instantane, SEMAINE_OUVRABLE)?,
            syntec_seuil_un: nombre_cle(instantane, SYNTEC_SEUIL_UN, &syntec)?,
            syntec_seuil_deux: nombre_cle(instantane, SYNTEC_SEUIL_DEUX, &syntec)?,
            syntec_jours_un: nombre_cle(instantane, SYNTEC_JOURS_UN, &syntec)?,
            syntec_jours_deux: nombre_cle(instantane, SYNTEC_JOURS_DEUX, &syntec)?,
            syntec_plafond_principal: nombre_cle(instantane, SYNTEC_PLAFOND_PRINCIPAL, &syntec)?,
            syntec_ratio_ouvres: nombre_cle(instantane, SYNTEC_RATIO_OUVRES, &syntec)?,
            syntec_paliers_anciennete: paliers(instantane, &syntec)?,
            jours_par_mois: nombre(instantane, JOURS_PAR_MOIS)?,
            jours_par_mois_arret: nombre(instantane, JOURS_PAR_MOIS_ARRET)?,
            plafond_arret: nombre(instantane, PLAFOND_ARRET)?,
            plafond: nombre(instantane, PLAFOND)?,
            report_mois: petit(instantane, REPORT_MOIS)?,
            delai_information_mois: petit(instantane, DELAI_INFORMATION_MOIS)?,
            fraction_indemnite: nombre(instantane, FRACTION_INDEMNITE)?,
            prise_en_compte_arrets: nombre(instantane, PRISE_EN_COMPTE_ARRETS)?,
            fractionnement_seuil_un: nombre(instantane, FRACTIONNEMENT_SEUIL_UN)?,
            fractionnement_seuil_deux: nombre(instantane, FRACTIONNEMENT_SEUIL_DEUX)?,
            fractionnement_jours_un: nombre(instantane, FRACTIONNEMENT_JOURS_UN)?,
            fractionnement_jours_deux: nombre(instantane, FRACTIONNEMENT_JOURS_DEUX)?,
            prise_mois_debut: BigInt::from(mois(instantane, PRISE_MOIS_DEBUT)?),
            prise_mois_fin: BigInt::from(mois(instantane, PRISE_MOIS_FIN)?),
            fractionnement_plafond_principal: nombre(instantane, FRACTIONNEMENT_PLAFOND_PRINCIPAL)?,
            valeurs_non_validees: non_validees,
        })
    }
}
