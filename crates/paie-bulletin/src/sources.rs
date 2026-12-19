//! Les mentions obligatoires et leur source juridique : chaque mention est rattachée à son
//! article (identifiant LEGI de la DILA) et à la date de consultation. Les tests `regle_*`
//! reprennent cette table : une mention sans source n'existe pas.

/// Source d'une mention : article, identifiant de version dans la base LEGI et date de lecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    /// Texte cité (code, article, alinéa).
    pub texte: &'static str,
    /// Identifiant de la version de l'article dans la base LEGI de la DILA.
    pub legi: &'static str,
    /// Date de lecture dans la base LEGI (archive du 08/11/2026 et mises à jour jusqu'au 18/12/2026).
    pub consulte_le: &'static str,
}

const CONSULTE: &str = "2026-12-19";

const R3243_1: &str = "LEGIARTI000048841718";
const ARRETE_1: &str = "LEGIARTI000049854119";

/// Une mention du bulletin et ce qui l'impose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mention {
    /// R. 3243-1 1° : nom et adresse de l'employeur, désignation de l'établissement.
    Employeur,
    /// R. 3243-1 2° : code d'activité (NAF) et numéro SIRET.
    ActiviteEtSiret,
    /// R. 3243-1 3° : convention collective, ou renvoi au code du travail.
    Convention,
    /// R. 3243-1 4° : nom, emploi, position dans la classification.
    Salarie,
    /// R. 3243-1 5° : période, heures au taux normal et majorées, taux appliqués.
    PeriodeEtHeures,
    /// R. 3243-1 5° a : nature et volume du forfait.
    Forfait,
    /// R. 3243-1 6° : accessoires de salaire soumis à cotisations.
    Accessoires,
    /// R. 3243-1 7° : rémunération brute.
    Brut,
    /// R. 3243-1 8° a : assiette, taux et montant des cotisations, avant exonérations.
    Cotisations,
    /// R. 3243-1 8° b : versements et retenues autres que les cotisations.
    VersementsEtRetenues,
    /// R. 3243-1 9° : assiette, taux, montant du prélèvement à la source, somme sans retenue.
    PrelevementALaSource,
    /// R. 3243-1 9° bis : montant net social.
    NetSocial,
    /// R. 3243-1 10° : somme effectivement reçue.
    NetAPayer,
    /// R. 3243-1 11° : date de paiement.
    DatePaiement,
    /// R. 3243-1 12° : dates de congé et indemnité.
    Conges,
    /// R. 3243-1 13° : total des exonérations et exemptions.
    Exonerations,
    /// R. 3243-1 14° : total versé par l'employeur.
    TotalVerseEmployeur,
    /// R. 3243-1 15° : rubrique du bulletin de paie sur service-public.fr.
    ServicePublic,
    /// R. 3243-5 : mention incitant à conserver le bulletin sans limitation de durée.
    Conservation,
    /// Arrêté du 25/02/2016, art. 1er III et V : net imposable et cumul annuel.
    NetImposable,
    /// Arrêté du 25/02/2016, art. 1er IV et V : montant net des heures exonérées, mois et cumul.
    HeuresExonerees,
}

impl Mention {
    /// Toutes les mentions, dans l'ordre de l'article.
    pub const TOUTES: [Self; 21] = [
        Self::Employeur,
        Self::ActiviteEtSiret,
        Self::Convention,
        Self::Salarie,
        Self::PeriodeEtHeures,
        Self::Forfait,
        Self::Accessoires,
        Self::Brut,
        Self::Cotisations,
        Self::VersementsEtRetenues,
        Self::PrelevementALaSource,
        Self::NetSocial,
        Self::NetAPayer,
        Self::DatePaiement,
        Self::Conges,
        Self::Exonerations,
        Self::TotalVerseEmployeur,
        Self::ServicePublic,
        Self::Conservation,
        Self::NetImposable,
        Self::HeuresExonerees,
    ];

    /// Article, identifiant LEGI et date de lecture.
    #[must_use]
    pub const fn source(self) -> Source {
        let (texte, legi) = match self {
            Self::Employeur => ("Code du travail, R. 3243-1, 1°", R3243_1),
            Self::ActiviteEtSiret => ("Code du travail, R. 3243-1, 2°", R3243_1),
            Self::Convention => ("Code du travail, R. 3243-1, 3°", R3243_1),
            Self::Salarie => ("Code du travail, R. 3243-1, 4°", R3243_1),
            Self::PeriodeEtHeures => ("Code du travail, R. 3243-1, 5°", R3243_1),
            Self::Forfait => ("Code du travail, R. 3243-1, 5° a", R3243_1),
            Self::Accessoires => ("Code du travail, R. 3243-1, 6°", R3243_1),
            Self::Brut => ("Code du travail, R. 3243-1, 7°", R3243_1),
            Self::Cotisations => (
                "Code du travail, R. 3243-1, 8° a ; R. 3243-2 ; arrêté du 25/02/2016, art. 1er I et 3",
                R3243_1,
            ),
            Self::VersementsEtRetenues => ("Code du travail, R. 3243-1, 8° b", R3243_1),
            Self::PrelevementALaSource => (
                "Code du travail, R. 3243-1, 9° ; arrêté du 25/02/2016, art. 1er V",
                R3243_1,
            ),
            Self::NetSocial => (
                "Code du travail, R. 3243-1, 9° bis ; arrêté du 25/02/2016, art. 1er II",
                R3243_1,
            ),
            Self::NetAPayer => ("Code du travail, R. 3243-1, 10°", R3243_1),
            Self::DatePaiement => ("Code du travail, R. 3243-1, 11°", R3243_1),
            Self::Conges => ("Code du travail, R. 3243-1, 12°", R3243_1),
            Self::Exonerations => (
                "Code du travail, R. 3243-1, 13° ; arrêté du 25/02/2016, art. 4",
                R3243_1,
            ),
            Self::TotalVerseEmployeur => ("Code du travail, R. 3243-1, 14°", R3243_1),
            Self::ServicePublic => ("Code du travail, R. 3243-1, 15°", R3243_1),
            Self::Conservation => ("Code du travail, R. 3243-5", "LEGIARTI000018533798"),
            Self::NetImposable => ("Arrêté du 25/02/2016, art. 1er I, III et V", ARRETE_1),
            Self::HeuresExonerees => ("Arrêté du 25/02/2016, art. 1er I, IV et V", ARRETE_1),
        };
        Source {
            texte,
            legi,
            consulte_le: CONSULTE,
        }
    }
}
