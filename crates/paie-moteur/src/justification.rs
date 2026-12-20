//! Justification d'une ligne : règle Catala (fichier, ligne, article), paramètres, arrondi.
//!
//! La position d'une règle est lue dans le **texte** des sources de `regles/`, inclus à la
//! compilation : la ligne de `définition <variable>` dans le bloc du champ d'application, et le
//! dernier titre (article cité) qui la précède. Une dérive entre le moteur et les règles (variable
//! renommée, déplacée) fait échouer le calcul plutôt que de citer une position fausse.

use serde::Serialize;

use crate::erreur::{JustificationSnafu, Resultat};
use crate::parametres::ParametreUtilise;

/// Sources Catala incluses à la compilation (chemin relatif au dépôt, texte).
const SOURCES: &[(&str, &str)] = &[
    (
        "regles/legal/assiettes.catala_fr",
        include_str!("../../../regles/legal/assiettes.catala_fr"),
    ),
    (
        "regles/legal/cotisations.catala_fr",
        include_str!("../../../regles/legal/cotisations.catala_fr"),
    ),
    (
        "regles/legal/rgdu.catala_fr",
        include_str!("../../../regles/legal/rgdu.catala_fr"),
    ),
    (
        "regles/legal/heures_supplementaires.catala_fr",
        include_str!("../../../regles/legal/heures_supplementaires.catala_fr"),
    ),
    (
        "regles/legal/nets.catala_fr",
        include_str!("../../../regles/legal/nets.catala_fr"),
    ),
    (
        "regles/legal/protection_sociale.catala_fr",
        include_str!("../../../regles/legal/protection_sociale.catala_fr"),
    ),
    (
        "regles/legal/pas.catala_fr",
        include_str!("../../../regles/legal/pas.catala_fr"),
    ),
    (
        "regles/syntec/syntec_maintien_maladie.catala_fr",
        include_str!("../../../regles/syntec/syntec_maintien_maladie.catala_fr"),
    ),
    (
        "regles/conges/conges_payes.catala_fr",
        include_str!("../../../regles/conges/conges_payes.catala_fr"),
    ),
];

/// Règle Catala qui a produit une valeur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RegleCatala {
    /// Champ d'application.
    pub scope: &'static str,
    /// Variable définie.
    pub variable: &'static str,
    /// Fichier source, relatif au dépôt.
    pub fichier: &'static str,
    /// Ligne de la définition (à partir de 1).
    pub ligne: usize,
    /// Article cité au-dessus de la définition (titre de la section).
    pub article: String,
}

/// Étape écrite en Rust dans le moteur (valorisation, somme, glue entre champs d'application).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EtapeMoteur {
    /// Fonction du moteur.
    pub fonction: &'static str,
    /// Méthode appliquée et sa justification.
    pub methode: &'static str,
}

/// Origine d'une ligne.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origine {
    /// Règle Catala de `regles/`.
    Regle(RegleCatala),
    /// Étape du moteur.
    Moteur(EtapeMoteur),
}

/// Justification complète d'une ligne de bulletin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Justification {
    /// Règle ou étape d'origine.
    pub origine: Origine,
    /// Paramètres du référentiel utilisés, avec l'`id` de leur valeur.
    pub parametres: Vec<ParametreUtilise>,
    /// Arrondi appliqué, nommé.
    pub arrondi: Option<&'static str>,
}

/// Arrondi des montants Catala (`Arrondis.montant_au_taux`, `Arrondis.arrondi_centime_plus_proche`).
pub(crate) const ARRONDI_CATALA: &str = "Arrondis.montant_au_taux : centime le plus proche, demi-centime s'éloignant de zéro (regles/legal/arrondis.catala_fr ; règle non sourcée, question juridique ouverte)";

/// Arrondi des étapes du moteur.
pub(crate) const ARRONDI_MOTEUR: &str = "ModeArrondi::PlusProcheDemiHorsZero : centime le plus proche, demi-centime s'éloignant de zéro, même convention que Arrondis.montant_au_taux (ADR-0008 ; règle non sourcée, question juridique ouverte)";

/// Localise `définition <variable>` dans le bloc `champ d'application <scope>` de `fichier`.
///
/// # Errors
/// [`ErreurCalcul::Justification`](crate::ErreurCalcul::Justification) si la définition est
/// introuvable : le moteur et les règles ont divergé.
pub fn regle(
    fichier: &'static str,
    scope: &'static str,
    variable: &'static str,
) -> Resultat<RegleCatala> {
    let echec = || {
        JustificationSnafu {
            scope,
            variable,
            fichier,
        }
        .build()
    };
    let texte = SOURCES
        .iter()
        .find(|(f, _)| *f == fichier)
        .map(|(_, t)| *t)
        .ok_or_else(echec)?;
    let entete = format!("champ d'application {scope}:");
    let (mut en_code, mut dans_scope) = (false, false);
    let mut article = String::new();
    for (i, ligne) in texte.lines().enumerate() {
        let l = ligne.trim_end();
        if l.starts_with("```") {
            en_code = !en_code;
            dans_scope = false;
            continue;
        }
        if !en_code {
            if l.starts_with('#') {
                article = l.trim_start_matches('#').trim().to_owned();
            }
            continue;
        }
        if l.starts_with("champ d'application ") {
            dans_scope = l == entete;
        } else if l.starts_with("déclaration ") {
            dans_scope = false;
        } else if dans_scope
            && let Some(reste) = l.trim_start().strip_prefix("définition ")
            && reste.split_whitespace().next() == Some(variable)
        {
            return Ok(RegleCatala {
                scope,
                variable,
                fichier,
                ligne: i.saturating_add(1),
                article,
            });
        }
    }
    Err(echec())
}
