//! Résultat du calcul : les rubriques calculées par le moteur, leurs justifications et de quoi
//! rejouer le calcul. Ce n'est **pas** le bulletin clarifié de l'arrêté du 25/02/2016 : la
//! projection vers son modèle (regroupements, libellés, mentions de R. 3243-1) est faite par la
//! crate `paie-bulletin`.

use paie_types::{Montant, Periode};
use serde::Serialize;

use crate::entrees::Cumuls;
use crate::justification::Justification;
use crate::nombre::{Nombre, euros, euros_opt};

/// Nature d'une ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Nature {
    /// Élément du salaire brut (gain positif, absence négative).
    Remuneration,
    /// Cotisation ou contribution (CSG et CRDS comprises).
    Cotisation,
    /// Allègement (RGDU, réduction et déduction des heures supplémentaires).
    Allegement,
}

/// Une ligne du bulletin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ligne {
    /// Code stable de la rubrique (`salaire_base`, `vieillesse_plafonnee`, `rgdu_urssaf`…).
    pub rubrique: String,
    /// Libellé affiché.
    pub libelle: String,
    /// Nature.
    pub nature: Nature,
    /// Base (assiette salariale, ou base de l'élément de salaire).
    #[serde(with = "euros_opt")]
    pub base: Option<Montant>,
    /// Taux salarial.
    pub taux_salarial: Option<Nombre>,
    /// Gain (élément du brut ; négatif pour une absence).
    #[serde(with = "euros_opt")]
    pub gain: Option<Montant>,
    /// Retenue salariale (positive pour une cotisation, négative pour une réduction).
    #[serde(with = "euros_opt")]
    pub retenue_salariale: Option<Montant>,
    /// Base patronale.
    #[serde(with = "euros_opt")]
    pub base_patronale: Option<Montant>,
    /// Taux patronal.
    pub taux_patronal: Option<Nombre>,
    /// Part patronale (positive pour une cotisation, négative pour un allègement).
    #[serde(with = "euros_opt")]
    pub part_patronale: Option<Montant>,
    /// Justification : règle, paramètres, arrondi.
    pub justification: Justification,
}

/// Prélèvement à la source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pas {
    /// `personnalise` ou `non_personnalise`.
    pub type_taux: &'static str,
    /// Taux appliqué.
    pub taux: Nombre,
    /// Base (net imposable, après abattement éventuel).
    #[serde(with = "euros")]
    pub base: Montant,
    /// Montant retenu.
    #[serde(with = "euros")]
    pub montant: Montant,
    /// Justification.
    pub justification: Justification,
}

/// Réduction générale dégressive unique du mois.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rgdu {
    /// Coefficient appliqué (arrondi au dix-millième par la règle).
    pub coefficient: Nombre,
    /// SMIC de référence du mois.
    #[serde(with = "euros")]
    pub smic_mois: Montant,
    /// Réduction du mois (négative en cas de régularisation défavorable).
    #[serde(with = "euros")]
    pub montant: Montant,
}

/// Ce qui permet de rejouer exactement le calcul.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rejeu {
    /// Version du moteur : version de la crate et empreinte du code engendré des règles.
    pub version_moteur: String,
    /// SHA-256 (hexadécimal) de la forme JSON canonique des entrées.
    pub empreinte_entrees: String,
    /// SHA-256 de l'instantané du référentiel.
    pub empreinte_instantane: String,
    /// Date d'effet de l'instantané.
    pub date_effet: String,
    /// Instant exact de connaissance (UTC).
    pub connu_a: String,
}

/// Le bulletin calculé.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Bulletin {
    /// Mois de paie.
    pub periode: Periode,
    /// Lignes, dans l'ordre du bulletin.
    pub lignes: Vec<Ligne>,
    /// Salaire brut.
    #[serde(with = "euros")]
    pub brut: Montant,
    /// Plafond de sécurité sociale de la période.
    #[serde(with = "euros")]
    pub plafond_periode: Montant,
    /// Total des retenues salariales (cotisations, CSG, CRDS, moins la réduction HS).
    #[serde(with = "euros")]
    pub total_retenues_salariales: Montant,
    /// Total des parts patronales, allègements déduits.
    #[serde(with = "euros")]
    pub total_part_patronale: Montant,
    /// Coût employeur : brut + parts patronales.
    #[serde(with = "euros")]
    pub cout_employeur: Montant,
    /// Net à payer avant impôt.
    #[serde(with = "euros")]
    pub net_a_payer_avant_impot: Montant,
    /// Montant net social.
    #[serde(with = "euros")]
    pub montant_net_social: Montant,
    /// Net imposable.
    #[serde(with = "euros")]
    pub net_imposable: Montant,
    /// Prélèvement à la source.
    pub pas: Pas,
    /// Net à payer.
    #[serde(with = "euros")]
    pub net_a_payer: Montant,
    /// RGDU.
    pub rgdu: Rgdu,
    /// Justification des nets.
    pub justification_nets: Justification,
    /// Cumuls de l'année à la fin du mois.
    pub cumuls: Cumuls,
    /// Faux dès qu'un motif de [`motifs_non_emissible`](Self::motifs_non_emissible) existe : le
    /// bulletin est calculé mais ne peut pas être émis sans levée explicite et journalisée
    /// (ADR-0007).
    pub emissible: bool,
    /// Motifs : règle marquée NV dans `regles/README.md` et utilisée par le calcul, périmètre
    /// obligatoire non calculé, valeur du référentiel `non_validee`.
    pub motifs_non_emissible: Vec<String>,
    /// Règles Catala utilisées : champs d'application appelés par le calcul et, transitivement,
    /// ce qu'ils appellent dans le code engendré (modules de fonctions compris, `Arrondis`).
    pub regles_utilisees: Vec<String>,
    /// Identifiants des valeurs `non_validee` de l'instantané.
    pub valeurs_non_validees: Vec<String>,
    /// Rejouabilité.
    pub rejeu: Rejeu,
}
