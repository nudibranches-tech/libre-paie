//! Choix du dossier employeur : ce que le moteur ne décide pas à sa place.

use paie_moteur::Nombre;
use paie_referentiel::time::{Date, Weekday};
use serde::{Deserialize, Serialize};

use crate::calc::{date, jour_suivant, veille};
use crate::erreur::{EntreeInvalideSnafu, Resultat};

/// Unité de décompte des congés, **choisie par le dossier** (accord d'entreprise, usage).
///
/// Le compteur est tenu dans cette unité. La loi compte en jours ouvrables (L. 3141-3) : pour un
/// dossier en jours ouvrés, l'acquisition légale est convertie avec l'équivalence de la convention
/// (Syntec : référentiel) ou du dossier ([`ConfigConges::ratio_ouvres`]), sans arrondi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UniteJours {
    /// Jours ouvrables : tous les jours sauf le repos hebdomadaire et les jours fériés chômés.
    Ouvrables,
    /// Jours ouvrés : les jours habituellement travaillés dans l'entreprise.
    Ouvres,
}

/// Conduite à tenir quand une demande dépasse le solde, **choisie par le dossier**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolitiqueSolde {
    /// La demande est acceptée et le dépassement est signalé (solde négatif visible).
    Signaler,
    /// La demande est refusée.
    Bloquer,
}

/// Jour de la semaine, sérialisable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JourSemaine {
    /// Lundi.
    Lundi,
    /// Mardi.
    Mardi,
    /// Mercredi.
    Mercredi,
    /// Jeudi.
    Jeudi,
    /// Vendredi.
    Vendredi,
    /// Samedi.
    Samedi,
    /// Dimanche.
    Dimanche,
}

impl From<Weekday> for JourSemaine {
    fn from(w: Weekday) -> Self {
        match w {
            Weekday::Monday => Self::Lundi,
            Weekday::Tuesday => Self::Mardi,
            Weekday::Wednesday => Self::Mercredi,
            Weekday::Thursday => Self::Jeudi,
            Weekday::Friday => Self::Vendredi,
            Weekday::Saturday => Self::Samedi,
            Weekday::Sunday => Self::Dimanche,
        }
    }
}

/// Jour et mois d'une date récurrente (début de la période de référence).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct JourMois {
    mois: u8,
    jour: u8,
}

impl JourMois {
    /// Construit un jour et mois valides l'année 1, non bissextile (le 29 février est refusé).
    ///
    /// # Errors
    /// Date inexistante.
    pub fn new(mois: u8, jour: u8) -> Resultat<Self> {
        date(1, mois, jour).map_err(|_| {
            EntreeInvalideSnafu {
                champ: "debut_periode_reference",
                raison: format!("jour {jour} du mois {mois} inexistant"),
            }
            .build()
        })?;
        Ok(Self { mois, jour })
    }

    /// Mois (1 à 12).
    #[must_use]
    pub fn mois(self) -> u8 {
        self.mois
    }

    /// Jour du mois.
    #[must_use]
    pub fn jour(self) -> u8 {
        self.jour
    }
}

/// Exercice de congés : année civile du premier jour de la période de référence.
///
/// Avec une période de référence du 1er juin au 31 mai, l'exercice 2026 couvre du 01/06/2026 au
/// 31/05/2027 (la maquette 08 l'affiche « 2026-2027 »).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Exercice(pub i32);

impl Exercice {
    /// Exercice précédent.
    ///
    /// # Errors
    /// Dépassement de l'année.
    pub fn precedent(self) -> Resultat<Self> {
        self.0.checked_sub(1).map(Self).ok_or_else(depassement)
    }

    /// Exercice suivant.
    ///
    /// # Errors
    /// Dépassement de l'année.
    pub fn suivant(self) -> Resultat<Self> {
        self.0.checked_add(1).map(Self).ok_or_else(depassement)
    }
}

fn depassement() -> crate::erreur::ErreurConges {
    crate::erreur::CalculSnafu {
        raison: "année hors du calendrier".to_owned(),
    }
    .build()
}

/// Configuration de congés d'un dossier employeur.
///
/// Pas de `Default` : chaque choix est explicite (échec fermé).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigConges {
    /// Unité de décompte.
    pub unite: UniteJours,
    /// Conduite en cas de solde insuffisant.
    pub politique_solde: PolitiqueSolde,
    /// Premier jour de la période de référence (accord d'entreprise ou à défaut la loi).
    pub debut_periode_reference: JourMois,
    /// Convention Syntec (IDCC 1486) applicable : conditionne la règle conventionnelle
    /// d'acquisition pendant les arrêts avec maintien de salaire.
    pub convention_syntec: bool,
    /// Jours de la semaine décomptés comme jours de congé (jours ouvrables ou ouvrés).
    pub jours_decomptes: Vec<JourSemaine>,
    /// Équivalence jours ouvrés / jours ouvrables d'un dossier **hors Syntec**, choix du dossier
    /// (aucun texte ne la fixe). Obligatoire pour une unité en jours ouvrés hors Syntec, ignorée
    /// pour Syntec, dont le rapport vient du référentiel (CCN 5.1, 1.). Refusée sous le plancher
    /// (règle `EquivalenceOuvres`, question juridique ouverte).
    pub ratio_ouvres: Option<Nombre>,
    /// Une convention ou un accord (L. 3141-22) stipule son propre fractionnement : la règle de
    /// L. 3141-23, applicable « à défaut de stipulation », n'est alors pas calculée (refus).
    pub stipulation_fractionnement: bool,
}

impl ConfigConges {
    /// Dossier en jours ouvrables : tous les jours sauf le dimanche, repos hebdomadaire.
    #[must_use]
    pub fn ouvrables(politique_solde: PolitiqueSolde, debut: JourMois, syntec: bool) -> Self {
        Self {
            unite: UniteJours::Ouvrables,
            politique_solde,
            debut_periode_reference: debut,
            convention_syntec: syntec,
            jours_decomptes: vec![
                JourSemaine::Lundi,
                JourSemaine::Mardi,
                JourSemaine::Mercredi,
                JourSemaine::Jeudi,
                JourSemaine::Vendredi,
                JourSemaine::Samedi,
            ],
            ratio_ouvres: None,
            stipulation_fractionnement: false,
        }
    }

    /// Dossier en jours ouvrés : du lundi au vendredi. Un dossier à une autre semaine de travail
    /// remplace `jours_decomptes`.
    #[must_use]
    pub fn ouvres(
        politique_solde: PolitiqueSolde,
        debut: JourMois,
        syntec: bool,
        ratio_ouvres: Nombre,
    ) -> Self {
        Self {
            unite: UniteJours::Ouvres,
            politique_solde,
            debut_periode_reference: debut,
            convention_syntec: syntec,
            jours_decomptes: vec![
                JourSemaine::Lundi,
                JourSemaine::Mardi,
                JourSemaine::Mercredi,
                JourSemaine::Jeudi,
                JourSemaine::Vendredi,
            ],
            ratio_ouvres: Some(ratio_ouvres),
            stipulation_fractionnement: false,
        }
    }

    /// Exercice qui contient la date.
    #[must_use]
    pub fn exercice_de(&self, d: Date) -> Exercice {
        let debut = (
            self.debut_periode_reference.mois(),
            self.debut_periode_reference.jour(),
        );
        let courant = (u8::from(d.month()), d.day());
        if courant >= debut {
            Exercice(d.year())
        } else {
            Exercice(d.year().saturating_sub(1))
        }
    }

    /// Premier jour de la période de référence de l'exercice.
    ///
    /// # Errors
    /// Date hors du calendrier.
    pub fn debut_exercice(&self, e: Exercice) -> Resultat<Date> {
        date(
            e.0,
            self.debut_periode_reference.mois(),
            self.debut_periode_reference.jour(),
        )
    }

    /// Dernier jour de la période de référence de l'exercice.
    ///
    /// # Errors
    /// Date hors du calendrier.
    pub fn fin_exercice(&self, e: Exercice) -> Resultat<Date> {
        veille(self.debut_exercice(e.suivant()?)?)
    }

    /// Échéance ordinaire des jours d'un exercice : le dernier jour de l'exercice suivant. C'est
    /// ce qui fait consommer l'exercice N-1 avant l'exercice N. Un report pour maladie la
    /// repousse (voir [`Journal::reporter_maladie`](crate::Journal::reporter_maladie)).
    ///
    /// # Errors
    /// Date hors du calendrier.
    pub fn echeance_ordinaire(&self, e: Exercice) -> Resultat<Date> {
        self.fin_exercice(e.suivant()?)
    }

    /// Vrai si ce jour de la semaine est décompté.
    #[must_use]
    pub fn decompte(&self, d: Date) -> bool {
        self.jours_decomptes
            .contains(&JourSemaine::from(d.weekday()))
    }

    /// Premier jour qui suit la date (utile aux bornes).
    ///
    /// # Errors
    /// Date hors du calendrier.
    pub fn lendemain(d: Date) -> Resultat<Date> {
        jour_suivant(d)
    }
}
