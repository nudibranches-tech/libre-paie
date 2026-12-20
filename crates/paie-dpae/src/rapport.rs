//! Rapport du validateur : anomalies levées **et** contrôles du catalogue non évalués, avec leur
//! motif. Le rapport ne contient jamais de valeur lue dans le fichier (NIR, nom, date de
//! naissance…) : seulement des identifiants de rubrique et de contrôle, et des numéros de ligne.

use std::collections::BTreeSet;

/// D'où vient une anomalie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origine {
    /// Format physique (une rubrique par ligne, `rubrique,'valeur'`, ISO 8859-1).
    Physique,
    /// Structure : ordre des blocs, cardinalités du modèle DPAE, rubrique inconnue ou hors de son
    /// bloc, rubrique obligatoire absente ou interdite présente, totaux.
    Structure,
    /// Contrôle générique d'une rubrique : longueur, blancs, format, énumération, date.
    Generique,
    /// Contrôle explicite du cahier technique (`fixtures/dpae/P27V01/controles.toml`).
    Catalogue,
    /// Règle du Code du travail (délai de la déclaration).
    Droit,
}

/// Une anomalie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anomalie {
    /// Identifiant du contrôle : celui du cahier (`S21.G00.40.007/CCH-11`), un contrôle générique
    /// de libre-paie (`<rubrique>/GEN-…`, `CST-03`) ou une règle de droit (`DPAE-DELAI-…`).
    pub controle: String,
    /// Rubrique en cause.
    pub rubrique: Option<String>,
    /// Ligne du fichier (0 si sans objet).
    pub ligne: usize,
    /// Bloquant (la déclaration est refusée) ou simple signalement.
    pub bloquant: bool,
    /// Origine.
    pub origine: Origine,
    /// Explication rédigée par libre-paie, sans aucune valeur lue dans le fichier.
    pub detail: String,
}

/// Pourquoi un contrôle du catalogue n'est pas évalué.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MotifNonEvalue {
    /// Décidable sur le fichier, mais pas implémenté (rubrique que libre-paie n'émet pas).
    NonImplemente,
    /// Exige une table de référence externe (codes postaux, pays, PCS-ESE…) ou le répertoire SIRENE.
    TableExterne,
    /// Exige les déclarations antérieures.
    Historique,
    /// Renvoie à un paragraphe éditorial du cahier : à trancher à la main.
    NonAutomatisable,
    /// Ne vise qu'une autre nature de déclaration, ou un bloc absent du modèle DPAE : la structure
    /// vérifiée par le validateur (nature 10, une seule déclaration, un seul salarié) l'exclut.
    SansObjet,
}

/// Rapport de validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rapport {
    /// Anomalies, dans l'ordre du fichier.
    pub anomalies: Vec<Anomalie>,
    /// Contrôles du catalogue évalués.
    pub evalues: BTreeSet<String>,
    /// Contrôles du catalogue **non évalués**, avec leur motif. Le validateur ne prétend jamais
    /// les avoir faits.
    pub non_evalues: Vec<(String, MotifNonEvalue)>,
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

    /// Identifiants des contrôles levés, sans doublon.
    #[must_use]
    pub fn controles_leves(&self) -> BTreeSet<&str> {
        self.anomalies.iter().map(|a| a.controle.as_str()).collect()
    }
}
