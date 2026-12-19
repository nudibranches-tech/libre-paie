//! Le bulletin clarifié : projection de la sortie du moteur vers le modèle de l'article 1er de
//! l'arrêté du 25/02/2016 modifié. Rien n'est recalculé : les montants du moteur sont regroupés
//! (sommes exactes) et recoupés ; un écart entre les totaux est une erreur.

use paie_moteur::{Justification, Nombre};
use paie_referentiel::time::Date;
use paie_types::{Montant, Periode};

/// Un bulletin peut-il être émis ?
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Emissibilite {
    /// Aucun motif de refus.
    Emissible,
    /// Au moins un motif : le bulletin ne se rend qu'avec le filigrane « NON ÉMISSIBLE — pour
    /// contrôle » et la liste des motifs.
    NonEmissible(Vec<String>),
}

/// Ligne du moteur dont dépend une ligne du bulletin : de quoi la justifier jusqu'à l'article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composant {
    /// Code de la rubrique du moteur.
    pub rubrique: String,
    /// Libellé du moteur.
    pub libelle: String,
    /// Règle (fichier, ligne, article), paramètres et arrondi.
    pub justification: Justification,
}

/// Convention collective, ou renvoi au code du travail (R. 3243-1 3°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Convention {
    /// Convention de branche applicable.
    Branche {
        /// Intitulé.
        intitule: String,
        /// IDCC.
        idcc: String,
    },
    /// Aucune convention : renvoi au code du travail pour les congés payés et le préavis.
    CodeDuTravail,
}

/// En-tête : identité, période, paiement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entete {
    /// Nom de l'employeur.
    pub employeur_nom: String,
    /// Adresse de l'employeur.
    pub employeur_adresse: Vec<String>,
    /// Désignation de l'établissement.
    pub etablissement_designation: Option<String>,
    /// SIRET de l'établissement.
    pub siret: String,
    /// Code d'activité.
    pub code_activite: String,
    /// Convention collective.
    pub convention: Convention,
    /// Nom du salarié.
    pub salarie_nom: String,
    /// Matricule.
    pub matricule: Option<String>,
    /// Emploi.
    pub emploi: String,
    /// Position dans la classification.
    pub classification: Option<String>,
    /// Mois de paie.
    pub periode: Periode,
    /// Premier jour de la période.
    pub debut: Date,
    /// Dernier jour de la période.
    pub fin: Date,
    /// Date de paiement.
    pub date_paiement: Date,
}

/// Une ligne du bloc des heures (R. 3243-1 5°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneHeures {
    /// Libellé.
    pub libelle: String,
    /// Nombre d'heures.
    pub heures: Nombre,
    /// Majoration appliquée (fraction : `1/4`), s'il y en a une.
    pub majoration: Option<Nombre>,
    /// Taux horaire de base, pour les heures majorées.
    pub taux_horaire: Option<Montant>,
}

/// Forfait (R. 3243-1 5° a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forfait {
    /// Nature du forfait.
    pub nature: &'static str,
    /// Volume.
    pub volume: Nombre,
    /// Unité du volume (`jours par an`).
    pub unite: &'static str,
}

/// Une ligne de rémunération.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneRemuneration {
    /// Libellé.
    pub libelle: String,
    /// Quantité (heures) et taux horaire, quand ils sont connus.
    pub quantite: Option<Nombre>,
    /// Taux horaire de base.
    pub taux_horaire: Option<Montant>,
    /// Montant (négatif pour une absence).
    pub montant: Montant,
    /// Ligne du moteur.
    pub composant: Composant,
}

/// Une ligne du tableau des cotisations, au libellé du modèle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneCotisation {
    /// Libellé du modèle de l'arrêté.
    pub libelle: &'static str,
    /// Base (assiette salariale, à défaut patronale).
    pub base: Option<Montant>,
    /// Base patronale, quand elle diffère de la base affichée.
    pub base_employeur: Option<Montant>,
    /// Taux salarial.
    pub taux_salarie: Option<Nombre>,
    /// Montant salarial.
    pub montant_salarie: Option<Montant>,
    /// Taux patronal.
    pub taux_employeur: Option<Nombre>,
    /// Montant patronal.
    pub montant_employeur: Option<Montant>,
    /// Lignes du moteur regroupées ici.
    pub composants: Vec<Composant>,
}

/// Groupe du modèle (« Santé », « Retraite »…) ou ligne isolée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupeCotisations {
    /// Titre du groupe ; absent pour une ligne qui est son propre groupe.
    pub titre: Option<&'static str>,
    /// Lignes.
    pub lignes: Vec<LigneCotisation>,
}

/// Total salarié et employeur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Totaux {
    /// Part salariale.
    pub salarie: Montant,
    /// Part employeur.
    pub employeur: Montant,
    /// Lignes du moteur additionnées.
    pub composants: Vec<Composant>,
}

/// Remboursement ou déduction diverse (R. 3243-1 8° b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneDiverse {
    /// Libellé.
    pub libelle: &'static str,
    /// Montant côté salarié (positif : remboursement ; négatif : retenue).
    pub montant: Montant,
}

/// Montant et cumul annuel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MontantEtCumul {
    /// Montant du mois.
    pub mois: Montant,
    /// Cumul annuel, ce mois compris.
    pub cumul: Montant,
}

/// Prélèvement à la source (R. 3243-1 9°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrelevementSource {
    /// `personnalisé` ou `non personnalisé`.
    pub type_taux: &'static str,
    /// Assiette.
    pub base: Montant,
    /// Taux.
    pub taux: Nombre,
    /// Montant retenu.
    pub montant: Montant,
    /// Cumul annuel, ce mois compris.
    pub cumul: Montant,
    /// Justification du moteur.
    pub justification: Justification,
}

/// Congé annuel du mois (R. 3243-1 12°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conge {
    /// Premier jour.
    pub du: Date,
    /// Dernier jour.
    pub au: Date,
    /// Indemnité de congés payés du mois.
    pub indemnite: Montant,
}

/// Le bulletin clarifié.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulletinClarifie {
    pub(crate) emissibilite: Emissibilite,
    /// En-tête.
    pub(crate) entete: Entete,
    /// Lignes d'heures (R. 3243-1 5°).
    pub(crate) heures: Vec<LigneHeures>,
    /// Forfait, s'il y en a un.
    pub(crate) forfait: Option<Forfait>,
    /// Lignes de rémunération.
    pub(crate) remuneration: Vec<LigneRemuneration>,
    /// Montant brut.
    pub(crate) brut: Montant,
    /// Cotisations et contributions sociales obligatoires, dans l'ordre du modèle.
    pub(crate) cotisations: Vec<GroupeCotisations>,
    /// Total des cotisations et contributions obligatoires.
    pub(crate) total_cotisations: Totaux,
    /// Exonérations et allègements de cotisations (valeurs positives).
    pub(crate) exonerations: Totaux,
    /// Montant net social.
    pub(crate) net_social: Montant,
    /// Remboursements et déductions diverses.
    pub(crate) divers: Vec<LigneDiverse>,
    /// Montant net à payer avant impôt sur le revenu.
    pub(crate) net_avant_impot: Montant,
    /// Montant net imposable (mois et cumul).
    pub(crate) net_imposable: MontantEtCumul,
    /// Montant net des heures complémentaires ou supplémentaires exonérées (mois et cumul).
    pub(crate) heures_exonerees: MontantEtCumul,
    /// Impôt sur le revenu prélevé à la source.
    pub(crate) pas: PrelevementSource,
    /// Somme qui aurait été versée en l'absence de retenue à la source (R. 3243-1 9°).
    pub(crate) somme_sans_retenue: Montant,
    /// Montant net à payer.
    pub(crate) net_a_payer: Montant,
    /// Total versé par l'employeur.
    pub(crate) total_verse_employeur: Montant,
    /// Congé annuel du mois.
    pub(crate) conge: Option<Conge>,
    /// Justification du calcul des nets.
    pub(crate) justification_nets: Justification,
    /// Version du moteur, empreintes et dates de rejeu (traçabilité hors impression).
    pub(crate) tracabilite: Tracabilite,
}

/// Ce qui permet de rejouer le calcul : repris tel quel de la sortie du moteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tracabilite {
    /// Version du moteur.
    pub version_moteur: String,
    /// Empreinte des entrées.
    pub empreinte_entrees: String,
    /// Empreinte de l'instantané du référentiel.
    pub empreinte_instantane: String,
    /// Date d'effet.
    pub date_effet: String,
    /// Instant de connaissance.
    pub connu_a: String,
}

/// Accesseurs en lecture : le bulletin n'a aucun champ public ni setter, il ne se modifie pas
/// après [`produire`](crate::produire).
///
/// ```compile_fail,E0616
/// // Le contenu et le statut d'émissibilité ne s'écrivent pas depuis l'extérieur.
/// fn f(b: &mut paie_bulletin::BulletinClarifie) {
///     b.net_a_payer = paie_types::Montant::ZERO;
/// }
/// ```
///
/// ```compile_fail,E0616
/// fn f(b: &mut paie_bulletin::BulletinClarifie) {
///     b.emissibilite = paie_bulletin::Emissibilite::Emissible;
/// }
/// ```
///
/// ```compile_fail,E0451
/// // Pas de construction directe d'un bulletin.
/// fn f(e: paie_bulletin::Entete) -> paie_bulletin::BulletinClarifie {
///     paie_bulletin::BulletinClarifie { emissibilite: paie_bulletin::Emissibilite::Emissible }
/// }
/// ```
///
/// ```compile_fail,E0308
/// // `produire` n'accepte que la sortie scellée du moteur, pas un `Bulletin` modifiable.
/// fn f(b: &paie_moteur::Bulletin, m: &paie_bulletin::Mentions) {
///     let _ = paie_bulletin::produire(b, m);
/// }
/// ```
impl BulletinClarifie {
    /// Le bulletin peut-il être émis ? Non : il porte le filigrane dans tous ses rendus.
    #[must_use]
    pub fn emissibilite(&self) -> &Emissibilite {
        &self.emissibilite
    }

    /// Motifs de non-émissibilité, vides si le bulletin est émissible.
    #[must_use]
    pub fn motifs(&self) -> &[String] {
        match &self.emissibilite {
            Emissibilite::Emissible => &[],
            Emissibilite::NonEmissible(motifs) => motifs,
        }
    }

    /// Champ `entete` du bulletin, en lecture seule.
    #[must_use]
    pub fn entete(&self) -> &Entete {
        &self.entete
    }

    /// Champ `heures` du bulletin, en lecture seule.
    #[must_use]
    pub fn heures(&self) -> &[LigneHeures] {
        &self.heures
    }

    /// Champ `forfait` du bulletin, en lecture seule.
    #[must_use]
    pub fn forfait(&self) -> Option<&Forfait> {
        self.forfait.as_ref()
    }

    /// Champ `remuneration` du bulletin, en lecture seule.
    #[must_use]
    pub fn remuneration(&self) -> &[LigneRemuneration] {
        &self.remuneration
    }

    /// Champ `cotisations` du bulletin, en lecture seule.
    #[must_use]
    pub fn cotisations(&self) -> &[GroupeCotisations] {
        &self.cotisations
    }

    /// Champ `total_cotisations` du bulletin, en lecture seule.
    #[must_use]
    pub fn total_cotisations(&self) -> &Totaux {
        &self.total_cotisations
    }

    /// Champ `exonerations` du bulletin, en lecture seule.
    #[must_use]
    pub fn exonerations(&self) -> &Totaux {
        &self.exonerations
    }

    /// Champ `divers` du bulletin, en lecture seule.
    #[must_use]
    pub fn divers(&self) -> &[LigneDiverse] {
        &self.divers
    }

    /// Champ `net_imposable` du bulletin, en lecture seule.
    #[must_use]
    pub fn net_imposable(&self) -> &MontantEtCumul {
        &self.net_imposable
    }

    /// Champ `heures_exonerees` du bulletin, en lecture seule.
    #[must_use]
    pub fn heures_exonerees(&self) -> &MontantEtCumul {
        &self.heures_exonerees
    }

    /// Champ `pas` du bulletin, en lecture seule.
    #[must_use]
    pub fn pas(&self) -> &PrelevementSource {
        &self.pas
    }

    /// Champ `conge` du bulletin, en lecture seule.
    #[must_use]
    pub fn conge(&self) -> Option<&Conge> {
        self.conge.as_ref()
    }

    /// Champ `tracabilite` du bulletin, en lecture seule.
    #[must_use]
    pub fn tracabilite(&self) -> &Tracabilite {
        &self.tracabilite
    }

    /// Champ `brut` du bulletin.
    #[must_use]
    pub fn brut(&self) -> Montant {
        self.brut
    }

    /// Champ `net_social` du bulletin.
    #[must_use]
    pub fn net_social(&self) -> Montant {
        self.net_social
    }

    /// Champ `net_avant_impot` du bulletin.
    #[must_use]
    pub fn net_avant_impot(&self) -> Montant {
        self.net_avant_impot
    }

    /// Champ `somme_sans_retenue` du bulletin.
    #[must_use]
    pub fn somme_sans_retenue(&self) -> Montant {
        self.somme_sans_retenue
    }

    /// Champ `net_a_payer` du bulletin.
    #[must_use]
    pub fn net_a_payer(&self) -> Montant {
        self.net_a_payer
    }

    /// Champ `total_verse_employeur` du bulletin.
    #[must_use]
    pub fn total_verse_employeur(&self) -> Montant {
        self.total_verse_employeur
    }
}
