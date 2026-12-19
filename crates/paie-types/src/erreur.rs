use snafu::Snafu;

/// Erreur de construction ou d'opération sur un type de base.
#[derive(Debug, Clone, PartialEq, Eq, Snafu)]
#[snafu(visibility(pub))]
pub enum ErreurTypes {
    /// Une opération sur un montant dépasse la capacité de la représentation.
    #[snafu(display("dépassement de capacité sur un montant"))]
    DepassementMontant,
    /// Une valeur n'est pas un nombre entier de centimes.
    #[snafu(display("fraction de centime : la valeur n'est pas un nombre entier de centimes"))]
    FractionDeCentime,
    /// Un dénominateur est nul ou négatif.
    #[snafu(display("dénominateur invalide : il doit être strictement positif"))]
    DenominateurInvalide,
    /// Un montant écrit en texte n'est pas valide.
    #[snafu(display("montant invalide : {texte:?}"))]
    MontantInvalide {
        /// Le texte refusé.
        texte: String,
    },
    /// Un mois de paie est hors de 1 à 12.
    #[snafu(display("mois invalide : {mois} (attendu de 1 à 12)"))]
    MoisInvalide {
        /// Le mois refusé.
        mois: u8,
    },
    /// Une année de paie est hors de la plage acceptée.
    #[snafu(display("année invalide : {annee} (attendu de 1900 à 9999)"))]
    AnneeInvalide {
        /// L'année refusée.
        annee: u16,
    },
    /// Une période écrite en texte n'est pas au format `AAAA-MM`.
    #[snafu(display("période invalide : {texte:?} (attendu AAAA-MM)"))]
    PeriodeInvalide {
        /// Le texte refusé.
        texte: String,
    },
    /// Un identifiant écrit en texte n'est pas un UUID valide.
    #[snafu(display("identifiant invalide : {texte:?}"))]
    IdentifiantInvalide {
        /// Le texte refusé.
        texte: String,
    },
}
