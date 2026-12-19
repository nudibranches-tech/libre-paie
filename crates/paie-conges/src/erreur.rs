//! Erreurs typées : le module échoue fermé, sans valeur par défaut.

use paie_regles::runtime::Error as ErreurCatala;
use snafu::Snafu;

/// Erreur du module congés.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum ErreurConges {
    /// Entrée refusée : le champ en cause est nommé.
    #[snafu(display("entrée invalide : {champ} : {raison}"))]
    EntreeInvalide {
        /// Champ en cause.
        champ: &'static str,
        /// Raison.
        raison: String,
    },
    /// Un paramètre nécessaire manque dans l'instantané fourni.
    #[snafu(display("paramètre {identifiant} absent de l'instantané"))]
    ParametreAbsent {
        /// Identifiant du paramètre.
        identifiant: &'static str,
    },
    /// La valeur d'un paramètre n'a pas le type attendu.
    #[snafu(display("paramètre {identifiant} : {attendu} attendu"))]
    TypeParametre {
        /// Identifiant du paramètre.
        identifiant: &'static str,
        /// Type attendu.
        attendu: &'static str,
    },
    /// Une règle Catala a échoué.
    #[snafu(display("règle {scope} : {source}"))]
    Regle {
        /// Champ d'application Catala.
        scope: &'static str,
        /// Erreur du runtime.
        #[snafu(source(from(ErreurCatala, Box::new)))]
        source: Box<ErreurCatala>,
    },
    /// Calcul de date ou de nombre impossible (dépassement, date inexistante).
    #[snafu(display("calcul impossible : {raison}"))]
    Calcul {
        /// Raison.
        raison: String,
    },
    /// Un mouvement incohérent est refusé par le journal.
    #[snafu(display("mouvement refusé : {raison}"))]
    Mouvement {
        /// Raison.
        raison: String,
    },
    /// Solde insuffisant et la politique du dossier est de bloquer.
    #[snafu(display("solde insuffisant : il manque {manque} jour(s)"))]
    SoldeInsuffisant {
        /// Jours manquants, écrits sous leur forme canonique.
        manque: String,
    },
    /// Une transition du workflow est interdite.
    #[snafu(display("transition refusée : {raison}"))]
    Transition {
        /// Raison.
        raison: String,
    },
    /// La demande chevauche une autre demande active du même salarié.
    #[snafu(display("chevauchement avec la demande {avec}"))]
    Chevauchement {
        /// Identifiant de la demande en conflit.
        avec: u64,
    },
    /// Situation que ce module ne sait pas encore traiter : il refuse plutôt que de se tromper.
    #[snafu(display("non pris en charge : {quoi}"))]
    NonPrisEnCharge {
        /// Ce qui est refusé.
        quoi: String,
    },
}

/// Résultat du module.
pub type Resultat<T> = Result<T, ErreurConges>;
