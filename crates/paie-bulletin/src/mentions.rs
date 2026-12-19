//! Ce que le moteur ne sait pas : l'identité de l'employeur et du salarié, la date de paiement,
//! les heures payées, les dates de congé. Ces informations viennent du dossier ; le moteur n'en
//! reçoit aucune (il est pur et sans donnée nominative).
//!
//! Aucune valeur par défaut : une mention requise qui manque est une erreur
//! ([`ErreurBulletin::MentionManquante`](crate::ErreurBulletin::MentionManquante)).

use paie_moteur::Nombre;
use paie_referentiel::time::Date;

/// Employeur (R. 3243-1 1°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Employeur {
    /// Nom (raison sociale).
    pub nom: String,
    /// Adresse, une ligne par élément.
    pub adresse: Vec<String>,
}

/// Établissement dont dépend le salarié (R. 3243-1 1° et 2°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EtablissementMentions {
    /// Désignation de l'établissement, si l'employeur en a plusieurs (R. 3243-1 1°).
    pub designation: Option<String>,
    /// Numéro SIRET (14 chiffres) de l'établissement d'emploi (R. 3243-1 2°).
    pub siret: String,
    /// Code de la nomenclature d'activité de l'établissement, par exemple `6202A` (R. 3243-1 2°).
    pub code_activite: String,
}

/// Convention collective de branche applicable (R. 3243-1 3°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConventionCollective {
    /// Intitulé de la convention.
    pub intitule: String,
    /// Identifiant IDCC (doit être celui du dossier fourni au moteur).
    pub idcc: String,
}

/// Position dans la classification conventionnelle (R. 3243-1 4°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    /// Position, niveau ou coefficient hiérarchique, tel qu'écrit dans la convention.
    pub position: String,
}

/// Salarié (R. 3243-1 4°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentiteSalarie {
    /// Nom du salarié.
    pub nom: String,
    /// Matricule interne, s'il existe.
    pub matricule: Option<String>,
    /// Emploi occupé.
    pub emploi: String,
    /// Position dans la classification conventionnelle ; requise si une convention s'applique.
    pub classification: Option<Classification>,
}

/// Période de congé annuel comprise dans la période de paie (R. 3243-1 12°).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeriodeConge {
    /// Premier jour de congé.
    pub du: Date,
    /// Dernier jour de congé.
    pub au: Date,
}

/// Toutes les mentions que le moteur ne porte pas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mentions {
    /// Employeur.
    pub employeur: Employeur,
    /// Établissement.
    pub etablissement: EtablissementMentions,
    /// Convention collective ; `None` si le dossier n'en a pas (le bulletin renvoie alors au code
    /// du travail, R. 3243-1 3°).
    pub convention: Option<ConventionCollective>,
    /// Salarié.
    pub salarie: IdentiteSalarie,
    /// Date de paiement de la somme versée (R. 3243-1 11°).
    pub date_paiement: Date,
    /// Heures rémunérées au taux normal sur la période (R. 3243-1 5°). Requis pour un salarié
    /// payé à l'heure ou au mois ; sans objet pour un forfait en jours, dont le volume vient des
    /// entrées du moteur.
    pub heures_taux_normal: Option<Nombre>,
    /// Période de congé annuel dans le mois ; requise quand le moteur a payé des congés pris.
    pub conge: Option<PeriodeConge>,
}
