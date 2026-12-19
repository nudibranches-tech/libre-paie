//! Erreurs typées de la crate (`snafu`). Aucune n'est remplacée par une valeur par défaut.

use std::path::PathBuf;

use snafu::Snafu;

use crate::modele::Portee;

/// Échec du chargement du référentiel.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum ErreurChargement {
    /// Un fichier ou un dossier n'a pas pu être lu.
    #[snafu(display("lecture de {} impossible : {source}", chemin.display()))]
    Lecture {
        /// Chemin en cause.
        chemin: PathBuf,
        /// Erreur d'entrée-sortie.
        source: std::io::Error,
    },
    /// Le référentiel ne respecte pas l'ADR-0009. Chaque entrée est un message lisible.
    #[snafu(display("référentiel invalide : {} erreur(s)", erreurs.len()))]
    Invalide {
        /// Messages d'erreur, un par règle violée.
        erreurs: Vec<String>,
    },
}

/// Échec de la lecture des surcharges `tenant` ou `etablissement` (couche de stockage).
#[derive(Debug, Snafu)]
#[snafu(display("lecture des surcharges impossible : {motif}"))]
pub struct ErreurSurcharges {
    /// Cause, sans donnée personnelle.
    pub motif: String,
}

/// Échec de la résolution d'un paramètre. Échec fermé : jamais de valeur par défaut.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum ErreurResolution {
    /// Le paramètre n'existe pas dans le référentiel.
    #[snafu(display("paramètre inconnu : {identifiant}"))]
    ParametreInconnu {
        /// Identifiant demandé.
        identifiant: String,
    },
    /// La clé de sélection ne renseigne pas exactement les dimensions du paramètre.
    #[snafu(display(
        "clé invalide pour {identifiant} : dimensions attendues {attendues:?}, reçues {recues:?}"
    ))]
    CleInvalide {
        /// Paramètre demandé.
        identifiant: String,
        /// Dimensions déclarées par le paramètre.
        attendues: Vec<String>,
        /// Dimensions fournies.
        recues: Vec<String>,
    },
    /// Aucune valeur ne couvre la date d'effet à l'instant de connaissance, à aucune portée.
    #[snafu(display(
        "aucune valeur pour {identifiant} {cle} à la date d'effet {date_effet} connue au {connu_a}"
    ))]
    ValeurAbsente {
        /// Paramètre demandé.
        identifiant: String,
        /// Clé demandée, affichée.
        cle: String,
        /// Date d'effet demandée.
        date_effet: String,
        /// Instant de connaissance demandé.
        connu_a: String,
    },
    /// Les seules valeurs qui couvraient la date ont été annulées, sans antécédent.
    #[snafu(display(
        "valeur annulée sans antécédent pour {identifiant} {cle} à la date d'effet {date_effet} connue au {connu_a}"
    ))]
    ValeurAnnulee {
        /// Paramètre demandé.
        identifiant: String,
        /// Clé demandée, affichée.
        cle: String,
        /// Date d'effet demandée.
        date_effet: String,
        /// Instant de connaissance demandé.
        connu_a: String,
    },
    /// Deux valeurs de même portée couvrent la date avec le même `saisi_le` : la lecture est ambiguë.
    #[snafu(display(
        "lecture ambiguë pour {identifiant} {cle} : {premiere} et {seconde} ont le même saisi_le"
    ))]
    LectureAmbigue {
        /// Paramètre demandé.
        identifiant: String,
        /// Clé demandée, affichée.
        cle: String,
        /// Première valeur en conflit.
        premiere: String,
        /// Seconde valeur en conflit.
        seconde: String,
    },
    /// Une valeur fournie par la couche de stockage n'a pas le type du paramètre.
    #[snafu(display("valeur {valeur_id} incohérente avec le type du paramètre {identifiant}"))]
    TypeIncoherent {
        /// Paramètre demandé.
        identifiant: String,
        /// Valeur fautive.
        valeur_id: String,
    },
    /// Un nombre d'une valeur fournie par la couche de stockage dépasse 64 caractères.
    #[snafu(display(
        "nombre de plus de 64 caractères dans la valeur {valeur_id} de {identifiant}"
    ))]
    NombreTropLong {
        /// Paramètre demandé.
        identifiant: String,
        /// Valeur fautive.
        valeur_id: String,
    },
    /// La couche de stockage n'a pas pu fournir les surcharges d'une portée.
    #[snafu(display("surcharges de portée {portee:?} illisibles pour {identifiant} : {source}"))]
    SurchargesIllisibles {
        /// Paramètre demandé.
        identifiant: String,
        /// Portée interrogée.
        portee: Portee,
        /// Cause.
        source: ErreurSurcharges,
    },
}

/// Échec de la construction d'un [`crate::Instantane`].
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum ErreurInstantane {
    /// Deux valeurs résolues portent sur le même paramètre et la même clé.
    #[snafu(display("valeur dupliquée dans l'instantané : {identifiant} {cle}"))]
    Doublon {
        /// Paramètre en double.
        identifiant: String,
        /// Clé en double, affichée.
        cle: String,
    },
    /// Les valeurs ne partagent pas la même date d'effet ou le même instant de connaissance.
    #[snafu(display("valeurs d'un instantané résolues à des dates différentes : {identifiant}"))]
    DatesDifferentes {
        /// Paramètre dont les dates diffèrent de celles de l'instantané.
        identifiant: String,
    },
}
