//! Rapport du validateur natif : anomalies levées **et** contrôles du catalogue non évalués
//! (FR-005). Il ne contient jamais de valeur lue dans le fichier (NIR, nom…) : seulement des
//! identifiants de rubrique, de contrôle et des numéros de ligne (FR-009).

use std::collections::BTreeSet;

/// D'où vient une anomalie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origine {
    /// Format physique (§3.4).
    Physique,
    /// Structure du message : ordre, parent, cardinalité, rubrique inconnue.
    Structure,
    /// Contrôle générique de rubrique (§4.4.1) : longueur, nature, caractères, format,
    /// énumération, usage.
    Generique,
    /// Contrôle explicite du catalogue (`controles.toml`).
    Catalogue,
}

/// Une anomalie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anomalie {
    /// Identifiant du contrôle : identifiant du cahier (`S21.G00.30.001/CCH-11`, `CST-03`) ou
    /// identifiant générique de libre-paie (`<rubrique>/GEN-…`).
    pub controle: String,
    /// Rubrique en cause.
    pub rubrique: Option<String>,
    /// Ligne du fichier (0 si sans objet).
    pub ligne: usize,
    /// Bloquant (rejet de la déclaration) ou signalement.
    pub bloquant: bool,
    /// Origine.
    pub origine: Origine,
    /// Explication rédigée par libre-paie, sans valeur du fichier.
    pub detail: String,
}

/// Rapport de validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rapport {
    /// Anomalies, dans l'ordre du fichier.
    pub anomalies: Vec<Anomalie>,
    /// Contrôles du catalogue évalués (implémentés).
    pub evalues: BTreeSet<String>,
    /// Contrôles du catalogue **non évalués**, avec le motif : non implémentés, table externe,
    /// historique, non automatisables. Le validateur ne prétend jamais les avoir faits.
    pub non_evalues: Vec<(String, MotifNonEvalue)>,
}

/// Pourquoi un contrôle du catalogue n'est pas évalué.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MotifNonEvalue {
    /// Décidable sur le fichier, mais pas encore implémenté.
    NonImplemente,
    /// Exige une table de référence externe non capturée.
    TableExterne,
    /// Exige les déclarations antérieures.
    Historique,
    /// Règle éditoriale, à trancher à la main.
    NonAutomatisable,
}

impl Rapport {
    /// Anomalies bloquantes.
    pub fn bloquantes(&self) -> impl Iterator<Item = &Anomalie> {
        self.anomalies.iter().filter(|a| a.bloquant)
    }

    /// Vrai s'il n'y a aucune anomalie bloquante. Ce n'est **pas** un certificat de conformité :
    /// les contrôles de [`Rapport::non_evalues`] n'ont pas été faits.
    #[must_use]
    pub fn sans_anomalie_bloquante(&self) -> bool {
        self.bloquantes().next().is_none()
    }

    /// Identifiants des contrôles levés (sans doublon).
    #[must_use]
    pub fn controles_leves(&self) -> BTreeSet<&str> {
        self.anomalies.iter().map(|a| a.controle.as_str()).collect()
    }
}
