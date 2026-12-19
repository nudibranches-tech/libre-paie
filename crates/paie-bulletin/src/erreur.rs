//! Erreurs typées du bulletin : il échoue fermé, il ne remplit jamais une mention par défaut.

use snafu::Snafu;

/// Résultat de la production ou du rendu d'un bulletin.
pub type Resultat<T> = Result<T, ErreurBulletin>;

/// Ce qui empêche de produire ou de rendre le bulletin.
#[derive(Debug, Clone, PartialEq, Eq, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum ErreurBulletin {
    /// Une mention obligatoire de l'article R. 3243-1 n'est pas fournie.
    #[snafu(display("mention obligatoire manquante : {mention}"))]
    MentionManquante {
        /// Mention (alinéa de R. 3243-1 et objet).
        mention: &'static str,
    },
    /// Une mention fournie est invalide ou contredit les entrées du calcul.
    #[snafu(display("mention invalide ({mention}) : {raison}"))]
    MentionInvalide {
        /// Mention concernée.
        mention: &'static str,
        /// Raison du refus.
        raison: String,
    },
    /// Le moteur a produit une rubrique que le modèle de l'arrêté ne sait pas placer.
    #[snafu(display("rubrique du moteur sans place dans le modèle de l'arrêté : {rubrique}"))]
    RubriqueInconnue {
        /// Code de la rubrique.
        rubrique: String,
    },
    /// Les totaux du bulletin ne se recoupent pas avec ceux du moteur.
    #[snafu(display("incohérence entre la sortie du moteur et le bulletin : {raison}"))]
    Incoherence {
        /// Ce qui ne concorde pas.
        raison: String,
    },
    /// Opération arithmétique impossible (dépassement, division par zéro).
    #[snafu(display("calcul de présentation impossible : {operation}"))]
    Arithmetique {
        /// Opération.
        operation: &'static str,
    },
    /// Un caractère ne peut pas être écrit dans le PDF (polices standard, WinAnsi).
    #[snafu(display("caractère non pris en charge par le PDF : {caractere:?}"))]
    CaractereNonPrisEnCharge {
        /// Le caractère refusé.
        caractere: char,
    },
    /// Le PDF n'a pas pu être mis en page.
    #[snafu(display("mise en page du PDF impossible : {raison}"))]
    MiseEnPage {
        /// Raison.
        raison: &'static str,
    },
}
