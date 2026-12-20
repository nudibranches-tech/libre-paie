//! Entrées du calcul d'un bulletin (hors référentiel, qui arrive par un [`Instantane`]).
//!
//! Les entrées ne contiennent **aucun paramètre réglementaire** : taux, plafonds et seuils viennent
//! de l'instantané. Elles décrivent des faits (contrat, absences, heures, primes, cumuls) et les
//! options de l'employeur. Aucune donnée nominative : ni nom, ni NIR, ni IBAN.
//!
//! [`Instantane`]: paie_referentiel::Instantane

use paie_referentiel::time::Date;
use paie_types::{Montant, Periode};
use serde::{Deserialize, Serialize};

use crate::nombre::{Nombre, date_iso, date_iso_opt, euros, euros_opt};

/// Tout ce qu'il faut, avec l'instantané du référentiel, pour calculer un bulletin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntreesBulletin {
    /// Mois de paie.
    pub periode: Periode,
    /// Date du fait générateur : date d'effet à laquelle l'instantané doit avoir été résolu.
    #[serde(with = "date_iso")]
    pub date_fait_generateur: Date,
    /// Dossier employeur.
    pub dossier: Dossier,
    /// Établissement d'affectation.
    pub etablissement: Etablissement,
    /// Salarié (sans donnée nominative).
    pub salarie: Salarie,
    /// Contrat de travail.
    pub contrat: Contrat,
    /// Variables du mois.
    pub variables: Variables,
    /// Cumuls de l'année civile arrêtés à la fin du mois précédent.
    pub cumuls: Cumuls,
}

/// Dossier employeur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dossier {
    /// Convention collective appliquée (`"1486"` pour Syntec), ou absente.
    pub idcc: Option<String>,
    /// Catégorie d'effectif pour le FNAL et la RGDU (clé `categorie_effectif` du référentiel :
    /// `moins_de_50` ou `50_et_plus`). L'effectif (L. 130-1 CSS) est calculé hors du moteur.
    pub categorie_effectif: CategorieEffectif,
    /// Catégorie d'effectif pour la déduction forfaitaire patronale des heures supplémentaires
    /// (clé du référentiel : `moins_de_20` ou `20_et_plus`).
    pub categorie_effectif_heures_supplementaires: CategorieEffectifHs,
    /// Régularisation de la RGDU (D. 241-9 CSS) : choix de l'employeur.
    pub regularisation_rgdu: Regularisation,
    /// Employeur d'au moins onze salariés, redevable du forfait social sur ses contributions de
    /// prévoyance complémentaire (CSS L. 137-15). L'effectif (L. 130-1 CSS) est calculé hors du
    /// moteur.
    pub assujetti_forfait_social: bool,
}

/// Catégorie d'effectif FNAL et RGDU.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CategorieEffectif {
    /// Moins de 50 salariés.
    #[serde(rename = "moins_de_50")]
    MoinsDe50,
    /// 50 salariés et plus.
    #[serde(rename = "50_et_plus")]
    CinquanteEtPlus,
}

impl CategorieEffectif {
    /// Valeur de la dimension `categorie_effectif` du référentiel.
    #[must_use]
    pub fn cle(self) -> &'static str {
        match self {
            Self::MoinsDe50 => "moins_de_50",
            Self::CinquanteEtPlus => "50_et_plus",
        }
    }
}

/// Catégorie d'effectif de la déduction forfaitaire patronale des heures supplémentaires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CategorieEffectifHs {
    /// Moins de 20 salariés.
    #[serde(rename = "moins_de_20")]
    MoinsDe20,
    /// 20 salariés et plus.
    #[serde(rename = "20_et_plus")]
    VingtEtPlus,
}

impl CategorieEffectifHs {
    /// Valeur de la dimension `categorie_effectif` du référentiel.
    #[must_use]
    pub fn cle(self) -> &'static str {
        match self {
            Self::MoinsDe20 => "moins_de_20",
            Self::VingtEtPlus => "20_et_plus",
        }
    }
}

/// Mode de régularisation de la RGDU.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Regularisation {
    /// Régularisation progressive, à chaque paie, sur les cumuls.
    Progressive,
    /// Calcul au mois, régularisation au dernier mois de l'année ou du contrat.
    Annuelle,
}

/// Établissement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Etablissement {
    /// Code INSEE de la commune (clé du versement mobilité).
    pub commune: String,
    /// Territoire (clé du PAS : `metropole`…).
    pub territoire: String,
    /// Établissement assujetti au versement mobilité (11 salariés et plus, hors du moteur).
    pub assujetti_versement_mobilite: bool,
    /// Horaire collectif mensuel de l'établissement, ou durée conventionnelle, s'il en existe un
    /// (temps plein du plafond, R. 242-2 I ; L. 3123-1 1° C. trav.). Absent : durée légale.
    #[serde(default)]
    pub horaire_collectif_mensuel: Option<Nombre>,
}

/// Salarié, sans donnée nominative.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Salarie {
    /// Ancienneté en années révolues au premier jour de l'arrêt (maintien de salaire).
    pub anciennete_annees: u32,
    /// Taux personnalisé du PAS transmis par l'administration (CRM), s'il est applicable.
    pub taux_pas: Option<Nombre>,
    /// Option du salarié pour le taux non personnalisé (CGI 204 H IV).
    #[serde(default)]
    pub option_taux_non_personnalise: bool,
}

/// Statut conventionnel Syntec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Statut {
    /// Employés, techniciens et agents de maîtrise.
    Etam,
    /// Ingénieurs et cadres.
    IngenieurCadre,
}

/// Temps de travail contractuel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum TempsTravail {
    /// Durée en heures par mois.
    Heures {
        /// Heures mensuelles inscrites au contrat.
        heures_mensuelles: Nombre,
        /// Temps partiel (durée inférieure à la durée légale ou conventionnelle).
        temps_partiel: bool,
        /// Option de l'employeur : proratiser le plafond pour le temps partiel (R. 242-2 CSS).
        #[serde(default)]
        proratiser_plafond: bool,
    },
    /// Forfait annuel en jours.
    ForfaitJours {
        /// Jours prévus par la convention de forfait.
        jours_annuels: Nombre,
    },
}

/// Nature du contrat de travail, pour la durée du contrat (CSS L. 911-7-1 III, D. 911-7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NatureContrat {
    /// Contrat à durée indéterminée : il n'a pas de durée, même s'il prend fin dans le mois.
    Cdi,
    /// Contrat à durée déterminée : sa durée va de `date_debut` à `date_fin` ; sans `date_fin`, le
    /// contrat est sans terme précis (C. trav. L. 1242-7) et sa durée est inconnue.
    Cdd,
}

/// Contrat de travail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contrat {
    /// Statut conventionnel.
    pub statut: Statut,
    /// Catégorie objective de la prévoyance et des frais de santé : cadre ou assimilé (ANI du
    /// 17/11/2017, art. 2.1 et 2.2), ou non-cadre. Un ingénieur ou cadre Syntec est cadre.
    pub categorie_prevoyance: crate::protection_sociale::CategoriePrevoyance,
    /// Modalité Syntec du temps de travail (1, 2 ou 3), informative pour le calcul.
    pub modalite: u8,
    /// Premier jour du contrat.
    #[serde(with = "date_iso")]
    pub date_debut: Date,
    /// Dernier jour du contrat, s'il est connu.
    #[serde(default, with = "date_iso_opt")]
    pub date_fin: Option<Date>,
    /// Nature du contrat. Absente : le moteur refuse le calcul, faute de savoir si le salarié
    /// peut relever du versement santé (CSS L. 911-7-1 III, D. 911-7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nature: Option<NatureContrat>,
    /// Salaire de base mensuel brut pour un mois complet.
    #[serde(with = "euros")]
    pub salaire_base_mensuel: Montant,
    /// Temps de travail.
    pub temps_travail: TempsTravail,
    /// Durée hebdomadaire du travail prévue au contrat, en heures, pour un contrat en heures.
    /// Exigée pour un temps partiel (CSS D. 911-7 : seuil en heures par semaine) ; sans objet pour un
    /// forfait en jours.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heures_hebdomadaires: Option<Nombre>,
    /// Soumis à l'assurance chômage (et donc éligible à la RGDU, L. 241-13 II CSS).
    pub assujetti_assurance_chomage: bool,
    /// Contrat de deux mois au plus, dans ses deux premiers mois (CGI 204 H III 1 d).
    #[serde(default)]
    pub contrat_court_premiers_mois: bool,
    /// Apprenti : non pris en charge par le moteur (refusé).
    #[serde(default)]
    pub apprenti: bool,
}

/// Variables du mois.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variables {
    /// Unités (heures, ou jours pour un forfait jours) qui auraient été rémunérées sur le mois
    /// complet : dénominateur de la valorisation des absences (méthode des unités réelles).
    pub unites_theoriques_mois: Nombre,
    /// Absences valorisées par retenue sur le salaire de base.
    #[serde(default)]
    pub absences: Vec<Absence>,
    /// Heures supplémentaires, par lot de même taux.
    #[serde(default)]
    pub heures_supplementaires: Vec<LotHeuresSupplementaires>,
    /// Primes soumises à cotisations.
    #[serde(default)]
    pub primes: Vec<Prime>,
    /// Congés payés pris dans le mois.
    pub conges_pris: Option<CongesPris>,
    /// Indemnité compensatrice de congés payés (rupture, L. 3141-28).
    pub indemnite_compensatrice: Option<IndemniteCompensatrice>,
    /// Arrêt de travail du mois (maintien de salaire).
    pub arret_maladie: Option<ArretMaladie>,
    /// Versements non soumis (remboursements de frais…).
    #[serde(default = "zero", with = "euros")]
    pub versements_non_soumis: Montant,
    /// Autres retenues sur le net (acomptes…).
    #[serde(default = "zero", with = "euros")]
    pub autres_retenues: Montant,
}

fn zero() -> Montant {
    Montant::ZERO
}

/// Nature d'une absence retenue sur le salaire de base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NatureAbsence {
    /// Absence non rémunérée (congé sans solde, absence injustifiée…).
    NonRemuneree,
    /// Unités hors de la période de contrat (entrée ou sortie en cours de mois).
    HorsContrat,
    /// Arrêt de travail ; le maintien éventuel vient de [`ArretMaladie`].
    Maladie,
}

/// Absence du mois.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Absence {
    /// Nature.
    pub nature: NatureAbsence,
    /// Unités d'absence (même unité que `unites_theoriques_mois`).
    pub unites: Nombre,
}

/// Lot d'heures supplémentaires de même taux.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LotHeuresSupplementaires {
    /// Nombre d'heures.
    pub heures: Nombre,
    /// Taux horaire de base.
    #[serde(with = "euros")]
    pub taux_horaire: Montant,
    /// Majoration appliquée (fraction : `1/4` pour 25 %), fixée par l'accord ou le contrat.
    pub majoration: Nombre,
    /// Majoration de l'accord, à défaut légale, qui borne l'exonération (L. 241-17 IV 1° CSS).
    pub majoration_limite: Nombre,
}

/// Prime soumise à cotisations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prime {
    /// Libellé (non nominatif).
    pub libelle: String,
    /// Montant brut.
    #[serde(with = "euros")]
    pub montant: Montant,
}

/// Congés payés pris dans le mois (L. 3141-24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CongesPris {
    /// Jours de congé pris et indemnisés ce mois.
    pub jours: Nombre,
    /// Jours de droit de la période de référence, hors jours supplémentaires de fractionnement
    /// (L. 3141-24 I, dernier alinéa : le dixième n'est pas dilué par le supplément).
    pub jours_droit: Nombre,
    /// Rémunération brute totale de la période de référence (L. 3141-24 I).
    #[serde(with = "euros")]
    pub remuneration_reference: Montant,
    /// Rémunération réputée perçue pendant les arrêts non professionnels (L. 3141-5 7°).
    #[serde(with = "euros")]
    pub remuneration_arrets_non_professionnels: Montant,
    /// Salaire qui aurait été perçu pendant le congé (L. 3141-24 II) ; c'est aussi la retenue
    /// « absence congés payés » sur le salaire de base.
    #[serde(with = "euros")]
    pub remuneration_maintien: Montant,
}

/// Indemnité compensatrice de congés payés à la rupture (L. 3141-28).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndemniteCompensatrice {
    /// Jours acquis non pris.
    pub jours: Nombre,
    /// Jours de droit de la période de référence, hors jours supplémentaires de fractionnement
    /// (L. 3141-24 I, dernier alinéa : le dixième n'est pas dilué par le supplément).
    pub jours_droit: Nombre,
    /// Rémunération brute totale de la période de référence.
    #[serde(with = "euros")]
    pub remuneration_reference: Montant,
    /// Rémunération réputée perçue pendant les arrêts non professionnels.
    #[serde(with = "euros")]
    pub remuneration_arrets_non_professionnels: Montant,
    /// Salaire qui aurait été perçu pendant ces jours de congé.
    #[serde(with = "euros")]
    pub remuneration_maintien: Montant,
}

/// Origine d'un arrêt de travail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrigineArret {
    /// Accident du travail ou maladie professionnelle.
    AccidentDuTravailOuMaladieProfessionnelle,
    /// Accident de trajet.
    AccidentDeTrajet,
    /// Maladie ou accident non professionnel.
    MaladieOuAccidentNonProfessionnel,
}

/// Arrêt de travail du mois : données du maintien de salaire (L. 1226-1 C. trav., CCN Syntec 9.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArretMaladie {
    /// Origine.
    pub origine: OrigineArret,
    /// Conditions de L. 1226-1 remplies (justification, prise en charge…).
    pub conditions_legales_remplies: bool,
    /// Jours **calendaires entiers** d'arrêt dans le mois de paie (au plus les jours d'emploi du
    /// mois) ; ils servent au maintien de salaire et à la réduction du plafond (R. 242-2 I).
    pub jours_arret_periode: u32,
    /// Jours du même arrêt avant la période.
    pub jours_meme_arret_anterieurs: u32,
    /// Jours déjà indemnisés dans les douze mois au titre de la loi.
    pub jours_indemnises_douze_mois_loi: u32,
    /// Jours déjà indemnisés dans les douze mois au titre de la convention.
    pub jours_indemnises_douze_mois_convention: u32,
    /// Salaire journalier de référence de la loi (D. 1226-1, primes comprises).
    #[serde(with = "euros")]
    pub salaire_journalier_reference_loi: Montant,
    /// Salaire journalier de référence de la convention (art. 9.2, hors primes).
    #[serde(with = "euros")]
    pub salaire_journalier_reference_convention: Montant,
    /// IJSS brutes des seuls jours indemnisés par la loi.
    #[serde(with = "euros")]
    pub ijss_brutes_jours_indemnises_loi: Montant,
    /// Prévoyance financée par l'employeur, mêmes jours.
    #[serde(with = "euros")]
    pub prevoyance_employeur_jours_indemnises_loi: Montant,
    /// IJSS brutes des seuls jours indemnisés par la convention.
    #[serde(with = "euros")]
    pub ijss_brutes_jours_indemnises_convention: Montant,
    /// Prévoyance, mêmes jours.
    #[serde(with = "euros")]
    pub prevoyance_jours_indemnises_convention: Montant,
    /// Plafond « net à net » de l'article 9.2, calculé hors du moteur.
    #[serde(with = "euros")]
    pub plafond_net_convention: Montant,
    /// Complément prévu par le contrat, s'il existe.
    #[serde(default, with = "euros_opt")]
    pub complement_contractuel: Option<Montant>,
    /// Subrogation : non prise en charge par le moteur (refusée).
    pub subrogation: bool,
    /// IJSS nettes de la période.
    #[serde(with = "euros")]
    pub ijss_nettes_periode: Montant,
}

/// Cumuls de l'année civile arrêtés à la fin du mois précédent (zéro au premier mois).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cumuls {
    /// Rémunération brute soumise.
    #[serde(with = "euros")]
    pub remuneration: Montant,
    /// Plafonds de sécurité sociale des périodes.
    #[serde(with = "euros")]
    pub plafond: Montant,
    /// Assiette de la tranche 1.
    #[serde(with = "euros")]
    pub tranche_1: Montant,
    /// Assiette de la tranche 2.
    #[serde(with = "euros")]
    pub tranche_2: Montant,
    /// Assiette chômage (quatre plafonds).
    #[serde(with = "euros")]
    pub chomage: Montant,
    /// Assiette APEC.
    #[serde(with = "euros")]
    pub apec: Montant,
    /// Assiette de la CET (tranches 1 et 2 retenues quand la rémunération cumulée dépasse le
    /// plafond cumulé ; ANI Agirc-Arrco, art. 32 et 37).
    #[serde(with = "euros")]
    pub cet: Montant,
    /// Revenus d'activité soumis à la CSG.
    #[serde(with = "euros")]
    pub revenus_csg: Montant,
    /// Part de ces revenus dans la limite de quatre plafonds (abattement pour frais
    /// professionnels, BOSS Assiette § 290).
    #[serde(with = "euros")]
    pub csg_dans_la_limite: Montant,
    /// SMIC de référence de la RGDU.
    #[serde(with = "euros")]
    pub smic_rgdu: Montant,
    /// RGDU déjà appliquée.
    #[serde(with = "euros")]
    pub reduction_rgdu: Montant,
    /// Rémunération des heures supplémentaires déjà exonérée d'impôt (CGI 81 quater).
    #[serde(with = "euros")]
    pub heures_supplementaires_exonerees: Montant,
    /// Net imposable.
    #[serde(with = "euros")]
    pub net_imposable: Montant,
    /// Prélèvement à la source.
    #[serde(with = "euros")]
    pub prelevement_source: Montant,
}
