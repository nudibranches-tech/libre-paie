//! Erreurs typées du moteur : il échoue fermé, sans valeur par défaut.

use paie_referentiel::{ErreurInstantane, ErreurResolution};
use paie_regles::runtime::Error as ErreurCatala;
use paie_types::ErreurTypes;
use snafu::Snafu;

/// Erreur de résolution de l'instantané ou de calcul du bulletin.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum ErreurCalcul {
    /// Des paramètres n'ont aucune valeur à la date d'effet, telle que connue à l'instant donné.
    #[snafu(display("paramètres sans valeur au {date_effet} (connus au {connu_a}) : {}", identifiants.join(", ")))]
    ParametresAbsents {
        /// Identifiants absents, triés.
        identifiants: Vec<String>,
        /// Date d'effet demandée.
        date_effet: String,
        /// Instant de connaissance demandé.
        connu_a: String,
    },
    /// La lecture d'un paramètre a échoué pour une autre raison qu'une valeur absente.
    #[snafu(display("lecture du paramètre {identifiant} impossible : {source}"))]
    Resolution {
        /// Identifiant du paramètre.
        identifiant: String,
        /// Cause.
        #[snafu(source(from(ErreurResolution, Box::new)))]
        source: Box<ErreurResolution>,
    },
    /// L'instantané n'a pas pu être figé.
    #[snafu(display("instantané invalide : {source}"))]
    Instantane {
        /// Cause.
        #[snafu(source(from(ErreurInstantane, Box::new)))]
        source: Box<ErreurInstantane>,
    },
    /// L'instantané a été résolu à une autre date que le fait générateur des entrées.
    #[snafu(display("instantané résolu au {recue}, fait générateur au {attendue}"))]
    DateInstantane {
        /// Date du fait générateur des entrées.
        attendue: String,
        /// Date d'effet de l'instantané.
        recue: String,
    },
    /// Un paramètre nécessaire manque dans l'instantané fourni.
    #[snafu(display("paramètre {identifiant} {cle} absent de l'instantané"))]
    ParametreAbsent {
        /// Identifiant.
        identifiant: String,
        /// Clé demandée.
        cle: String,
    },
    /// La valeur d'un paramètre n'a pas le type attendu par la règle.
    #[snafu(display("paramètre {identifiant} : {attendu} attendu"))]
    TypeParametre {
        /// Identifiant.
        identifiant: String,
        /// Type attendu.
        attendu: &'static str,
    },
    /// Situation que le moteur ne sait pas encore calculer : il refuse plutôt que de se tromper.
    #[snafu(display("non pris en charge par le moteur : {quoi}"))]
    NonPrisEnCharge {
        /// Ce qui est refusé.
        quoi: String,
    },
    /// Entrée refusée avant tout calcul : le champ en cause est nommé (chemin dans les entrées,
    /// par exemple `variables.primes[0].montant`).
    #[snafu(display("entrée invalide : {champ} : {raison}"))]
    EntreeInvalide {
        /// Champ en cause.
        champ: String,
        /// Raison.
        raison: String,
    },
    /// Une règle Catala a échoué (aucune règle applicable, conflit, assertion…).
    #[snafu(display("règle {scope} : {source}"))]
    Regle {
        /// Champ d'application Catala.
        scope: &'static str,
        /// Erreur du runtime, avec les positions dans `regles/`.
        #[snafu(source(from(ErreurCatala, Box::new)))]
        source: Box<ErreurCatala>,
    },
    /// Conversion ou opération sur un montant impossible (dépassement, fraction de centime).
    #[snafu(display("montant {contexte} : {source}"))]
    Montant {
        /// Ce qui était calculé.
        contexte: &'static str,
        /// Cause.
        source: ErreurTypes,
    },
    /// La justification d'une ligne est introuvable dans `regles/` (dérive entre le moteur et les règles).
    #[snafu(display("justification introuvable : {scope}.{variable} dans {fichier}"))]
    Justification {
        /// Champ d'application.
        scope: &'static str,
        /// Variable.
        variable: &'static str,
        /// Fichier.
        fichier: &'static str,
    },
}

/// Résultat du moteur.
pub type Resultat<T> = Result<T, ErreurCalcul>;
