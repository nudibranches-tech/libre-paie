//! Surcharges de paramètres de portée `tenant` (dossier) et `etablissement`, au format de
//! l'ADR-0009 (révision 2) : mêmes champs que les entrées `[[valeur]]`, même règle de lecture.
//!
//! La règle de lecture n'est écrite qu'une fois, dans `paie-referentiel`
//! (`Referentiel::resoudre`). Ce module charge les entrées du dossier dans un
//! [`SurchargesDossier`], qui implémente le trait `paie_referentiel::Surcharges`.
//! À l'écriture, il vérifie la déclaration du paramètre : portée autorisée
//! (`surchargeable_par`), dimensions de la clé, type et grammaire de la valeur, identifiant
//! sans conflit avec les fichiers du référentiel.

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use paie_referentiel::{
    BigInt, Cle, Contenu, Entree, ErreurSurcharges, Parametre, Portee, Referentiel, Surcharges,
    Tranche, TypeParametre, rationnel,
};
use paie_types::EtablissementId;
use serde::{Deserialize, Serialize};
use time::Date;

pub use paie_referentiel::{Avis, Source};

/// Portée d'une surcharge stockée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PorteeSurcharge {
    /// Tout le dossier employeur.
    Tenant,
    /// Un établissement du dossier.
    Etablissement(EtablissementId),
}

impl PorteeSurcharge {
    pub(crate) fn portee(self) -> Portee {
        match self {
            Self::Tenant => Portee::Tenant,
            Self::Etablissement(_) => Portee::Etablissement,
        }
    }
}

/// Une tranche de barème, telle qu'écrite (ADR-0009 r2 : bornes décimales, valeur décimale ou
/// fraction).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrancheEcrite {
    /// Borne inférieure, incluse.
    pub borne_inf: String,
    /// Borne supérieure, exclue ; absente pour la dernière tranche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub borne_sup: Option<String>,
    /// Valeur de la tranche.
    pub valeur: String,
}

/// Valeur d'une entrée, telle qu'écrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValeurSurcharge {
    /// `valeur = "..."` : nombre (décimal ou fraction) ou booléen (`vrai`, `faux`).
    Simple(String),
    /// `[[valeur.tranche]]`.
    Bareme(Vec<TrancheEcrite>),
}

/// Nouvelle entrée de valeur. `saisi_le` n'en fait pas partie : la base le fixe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NouvelleSurcharge {
    /// Identifiant unique de la valeur, jamais réutilisé, distinct de tout `id` des fichiers.
    pub id: String,
    /// Identifiant du paramètre (`kebab-case`), déclaré dans le référentiel.
    pub identifiant: String,
    /// Portée.
    pub portee: PorteeSurcharge,
    /// Clé de sélection (exactement les dimensions déclarées).
    pub cle: Cle,
    /// Début d'effet, inclus.
    pub effet_debut: Date,
    /// Fin d'effet, incluse ; `None` = sans fin.
    pub effet_fin: Option<Date>,
    /// Date de publication de la source.
    pub publie_le: Date,
    /// Auteur de la saisie.
    pub saisi_par: String,
    /// Valeur.
    pub valeur: ValeurSurcharge,
    /// Source.
    pub source: Source,
}

/// Annulation d'une entrée erronée (ADR-0009). `saisi_le` est fixé par la base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NouvelleAnnulation {
    /// Identifiant unique de l'annulation.
    pub id: String,
    /// Identifiant de l'entrée annulée.
    pub annule: String,
    /// Auteur.
    pub saisi_par: String,
    /// Motif.
    pub source: Source,
}

/// Nouvel avis de relecture (`[[validation]]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NouvelleValidation {
    /// Valeur relue.
    pub valeur_id: String,
    /// Relecteur.
    pub relu_par: String,
    /// Date de relecture.
    pub relu_le: Date,
    /// Relu sur la source officielle.
    pub primaire: bool,
    /// Avis.
    pub avis: Avis,
}

pub(crate) fn texte_avis(a: Avis) -> &'static str {
    match a {
        Avis::Conforme => "conforme",
        Avis::NonConforme => "non_conforme",
    }
}

pub(crate) fn avis_depuis_texte(t: &str) -> Option<Avis> {
    match t {
        "conforme" => Some(Avis::Conforme),
        "non_conforme" => Some(Avis::NonConforme),
        _ => None,
    }
}

/// Décimal ADR-0009 : pas de fraction.
fn decimal_ecrit(s: &str) -> bool {
    !s.contains('/') && rationnel(s).is_some()
}

fn entier_ecrit(s: &str) -> Option<BigInt> {
    let chiffres = s.strip_prefix('-').unwrap_or(s);
    let canonique = chiffres == "0" || (!chiffres.starts_with('0') && !chiffres.is_empty());
    if s.len() > 64 || !canonique || !chiffres.bytes().all(|o| o.is_ascii_digit()) {
        return None;
    }
    BigInt::from_str(s).ok()
}

/// Contenu typé d'une valeur écrite, selon le type déclaré du paramètre. `None` si la valeur
/// ne respecte pas l'ADR-0009 (échec fermé). Fonction pure.
pub(crate) fn contenu(type_: TypeParametre, valeur: &ValeurSurcharge) -> Option<Contenu> {
    let c = match (type_, valeur) {
        (TypeParametre::Decimal, ValeurSurcharge::Simple(v)) => Contenu::Decimal(rationnel(v)?),
        (TypeParametre::Entier, ValeurSurcharge::Simple(v)) => Contenu::Entier(entier_ecrit(v)?),
        (TypeParametre::Booleen, ValeurSurcharge::Simple(v)) => match v.as_str() {
            "vrai" => Contenu::Booleen(true),
            "faux" => Contenu::Booleen(false),
            _ => return None,
        },
        (TypeParametre::Bareme, ValeurSurcharge::Bareme(t)) if !t.is_empty() => {
            let mut tranches = Vec::with_capacity(t.len());
            for e in t {
                if !decimal_ecrit(&e.borne_inf)
                    || e.borne_sup.as_deref().is_some_and(|b| !decimal_ecrit(b))
                {
                    return None;
                }
                tranches.push(Tranche {
                    borne_inf: rationnel(&e.borne_inf)?,
                    borne_sup: match &e.borne_sup {
                        Some(b) => Some(rationnel(b)?),
                        None => None,
                    },
                    valeur: rationnel(&e.valeur)?,
                });
            }
            Contenu::Bareme(tranches)
        }
        // `texte` n'est pas surchargeable en base ; tout autre couple est incohérent.
        _ => return None,
    };
    c.taille_valide().then_some(c)
}

/// Identifiants de valeurs et d'annulations des fichiers du référentiel.
pub(crate) fn ids_des_fichiers(referentiel: &Referentiel) -> BTreeSet<String> {
    referentiel
        .parametres()
        .flat_map(|p| p.entrees.iter())
        .map(|e| match e {
            Entree::Valeur(v) => v.id.clone(),
            Entree::Annulation(a) => a.id.clone(),
        })
        .collect()
}

/// Contrôle d'une nouvelle surcharge contre la déclaration de son paramètre. Fonction pure.
pub(crate) fn controler(
    parametre: &Parametre,
    ids_fichiers: &BTreeSet<String>,
    s: &NouvelleSurcharge,
) -> Result<(), &'static str> {
    if !parametre.surchargeable_par.contains(&s.portee.portee()) {
        return Err("portée non listée dans surchargeable_par");
    }
    let dims: BTreeSet<&str> = s.cle.couples().map(|(d, _)| d).collect();
    let attendues: BTreeSet<&str> = parametre.dimensions.iter().map(String::as_str).collect();
    if dims != attendues {
        return Err("la clé ne renseigne pas exactement les dimensions déclarées");
    }
    if contenu(parametre.type_, &s.valeur).is_none() {
        return Err("valeur hors du type ou de la grammaire de l'ADR-0009");
    }
    if ids_fichiers.contains(&s.id) {
        return Err("id déjà utilisé par les fichiers du référentiel");
    }
    if s.effet_fin.is_some_and(|f| f < s.effet_debut) {
        return Err("effet_fin antérieur à effet_debut");
    }
    Ok(())
}

/// Surcharges d'un dossier (et, le cas échéant, d'un établissement), chargées dans une
/// transaction de dossier. À passer à `Referentiel::resoudre`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SurchargesDossier {
    pub(crate) par_identifiant: BTreeMap<String, (Vec<Entree>, Vec<Entree>)>,
}

impl Surcharges for SurchargesDossier {
    fn entrees(&self, identifiant: &str, portee: Portee) -> Result<Vec<Entree>, ErreurSurcharges> {
        let Some((tenant, etablissement)) = self.par_identifiant.get(identifiant) else {
            return Err(ErreurSurcharges {
                motif: format!("surcharges de `{identifiant}` non chargées pour ce dossier"),
            });
        };
        match portee {
            Portee::Tenant => Ok(tenant.clone()),
            Portee::Etablissement => Ok(etablissement.clone()),
            autre => Err(ErreurSurcharges {
                motif: format!("portée `{}` non stockée en base", autre.nom()),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> ValeurSurcharge {
        ValeurSurcharge::Simple(v.into())
    }

    #[test]
    fn contenus_selon_le_type() {
        assert!(contenu(TypeParametre::Decimal, &s("0.0123")).is_some());
        assert!(contenu(TypeParametre::Decimal, &s("2/3")).is_some());
        assert!(contenu(TypeParametre::Decimal, &s("0,5")).is_none());
        assert!(contenu(TypeParametre::Decimal, &s("1e3")).is_none());
        assert!(contenu(TypeParametre::Decimal, &s(&"1".repeat(65))).is_none());
        assert!(contenu(TypeParametre::Entier, &s("42")).is_some());
        assert!(contenu(TypeParametre::Entier, &s("042")).is_none());
        assert!(contenu(TypeParametre::Entier, &s("4.2")).is_none());
        assert!(contenu(TypeParametre::Entier, &s("2/1")).is_none());
        assert!(contenu(TypeParametre::Booleen, &s("vrai")).is_some());
        assert!(contenu(TypeParametre::Booleen, &s("oui")).is_none());
        assert!(contenu(TypeParametre::Texte, &s("libre")).is_none());
        assert!(contenu(TypeParametre::Decimal, &ValeurSurcharge::Bareme(vec![])).is_none());
    }

    #[test]
    fn baremes() {
        let t = |bi: &str, bs: Option<&str>, v: &str| TrancheEcrite {
            borne_inf: bi.into(),
            borne_sup: bs.map(Into::into),
            valeur: v.into(),
        };
        let ok =
            ValeurSurcharge::Bareme(vec![t("0", Some("1000"), "1/3"), t("1000", None, "0.05")]);
        assert!(contenu(TypeParametre::Bareme, &ok).is_some());
        // Borne en fraction : refusée (ADR-0009 r2).
        let ko = ValeurSurcharge::Bareme(vec![t("0", Some("1/2"), "0.1")]);
        assert!(contenu(TypeParametre::Bareme, &ko).is_none());
        assert!(contenu(TypeParametre::Bareme, &ValeurSurcharge::Bareme(vec![])).is_none());
        assert!(contenu(TypeParametre::Bareme, &s("0.1")).is_none());
    }

    #[test]
    fn surcharges_non_chargees_echec_ferme() {
        let vide = SurchargesDossier::default();
        assert!(vide.entrees("x", Portee::Tenant).is_err());
        let mut m = SurchargesDossier::default();
        m.par_identifiant
            .insert("x".into(), (Vec::new(), Vec::new()));
        assert!(m.entrees("x", Portee::Tenant).unwrap().is_empty());
        assert!(m.entrees("x", Portee::National).is_err());
    }
}
