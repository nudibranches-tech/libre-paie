//! Libellés imposés par le modèle de l'article 1er I de l'arrêté du 25/02/2016 modifié
//! (LEGIARTI000049854119), **mot pour mot** (majuscules, accents et espaces du texte).
//! Un test confronte chacun d'eux à la capture de l'article.

pub(crate) const MONTANT_BRUT: &str = "MONTANT BRUT";
pub(crate) const COTISATIONS_OBLIGATOIRES: &str =
    "COTISATIONS ET CONTRIBUTIONS SOCIALES OBLIGATOIRES";
pub(crate) const TOTAL_COTISATIONS: &str = "TOTAL DES COTISATIONS ET CONTRIBUTIONS OBLIGATOIRES";
pub(crate) const EXONERATIONS: &str = "EXONÉRATIONS ET ALLÈGEMENTS DE COTISATIONS";
pub(crate) const NET_SOCIAL: &str = "MONTANT NET SOCIAL";
pub(crate) const REMBOURSEMENTS: &str = "REMBOURSEMENTS ET DÉDUCTIONS DIVERSES";
pub(crate) const AUTRES: &str = "Autres";
pub(crate) const NET_AVANT_IMPOT: &str = "MONTANT NET A PAYER AVANT IMPOT SUR LE REVENU";
pub(crate) const IMPOT: &str = "IMPOT SUR LE REVENU";
pub(crate) const NET_IMPOSABLE: &str = "Montant net imposable";
pub(crate) const HEURES_EXONEREES: &str = "Montant net des HC/ HS/ RTT exonérées";
pub(crate) const PAS: &str = "IMPÔT SUR LE REVENU PRÉLEVÉ À LA SOURCE";
pub(crate) const NET_A_PAYER: &str = "MONTANT NET A PAYER (en Euros)";
pub(crate) const TOTAL_VERSE: &str = "TOTAL VERSÉ PAR L'EMPLOYEUR";

/// Lignes du modèle que le moteur ne calcule pas : chacune a son motif de non-émissibilité.
pub(crate) const SANTE_COMPLEMENTAIRE: &str = "Complémentaire garanties frais de santé obligatoire";
pub(crate) const PREVOYANCE: &str = "Prévoyance, Incapacité, Invalidité, Décès, Autres";
pub(crate) const STATUTAIRES: &str =
    "Cotisations statutaires ou prévues par la convention collective";

/// Libellés imposés autres que ceux des lignes de cotisations (voir `Mention`/projection).
pub const LIBELLES_IMPOSES: &[&str] = &[
    MONTANT_BRUT,
    COTISATIONS_OBLIGATOIRES,
    TOTAL_COTISATIONS,
    EXONERATIONS,
    NET_SOCIAL,
    REMBOURSEMENTS,
    AUTRES,
    NET_AVANT_IMPOT,
    IMPOT,
    NET_IMPOSABLE,
    HEURES_EXONEREES,
    PAS,
    NET_A_PAYER,
    TOTAL_VERSE,
    SANTE_COMPLEMENTAIRE,
    PREVOYANCE,
    STATUTAIRES,
];
