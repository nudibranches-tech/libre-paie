//! Contrats de protection sociale complémentaire du dossier (prévoyance, frais de santé).
//!
//! Les taux et montants d'un contrat souscrit par l'employeur ne sont pas des faits du mois : ce
//! sont des **paramètres datés du dossier**, de portée `tenant` dans le référentiel
//! (`referentiel/prevoyance-sante/psc-*.toml`, sans valeur nationale). [`ContratsPsc`] les décrit
//! et les fournit au résolveur comme des surcharges ([`Surcharges`]) : chaque valeur a sa date
//! d'effet, son instant de saisie et sa source (la référence du contrat). Le stockage en base
//! (`paie-stockage`) fournit les mêmes entrées pour un dossier réel ; ce type sert aux bulletins de
//! référence et à la démonstration. Aucune valeur par défaut : un paramètre que le contrat ne
//! donne pas reste absent, et le calcul échoue fermé.

use num_bigint::BigInt;
use num_rational::BigRational;
use paie_referentiel::time::{Date, OffsetDateTime};
use paie_referentiel::{
    Cle, Contenu, Entree, ErreurSurcharges, Portee, Source, Surcharges, Valeur, instant_exact,
};
use paie_types::Montant;
use serde::{Deserialize, Serialize};

use crate::nombre::{Nombre, date_iso, euros};
use crate::parametres::ids;

/// Catégorie objective de la prévoyance (ANI du 17/11/2017, articles 2.1 et 2.2 ; pour Syntec,
/// accord du 24/10/2023 sur les catégories de bénéficiaires).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CategoriePrevoyance {
    /// Cadre (article 2.1 de l'ANI) ou assimilé (article 2.2) : pour Syntec, ingénieurs et cadres
    /// et ETAM des positions 3.2 et 3.3.
    Cadre,
    /// Ni cadre ni assimilé.
    NonCadre,
}

impl CategoriePrevoyance {
    /// Valeur de la dimension `categorie` des paramètres `psc-*`.
    #[must_use]
    pub fn cle(self) -> &'static str {
        match self {
            Self::Cadre => "cadre",
            Self::NonCadre => "non_cadre",
        }
    }
}

/// Garanties d'une catégorie : taux de prévoyance par tranche et forfait mensuel de frais de
/// santé, part salariale et part patronale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GarantiesCategorie {
    /// Taux salarial de prévoyance sur la tranche 1.
    pub prevoyance_salarial_t1: Nombre,
    /// Taux patronal de prévoyance sur la tranche 1.
    pub prevoyance_patronal_t1: Nombre,
    /// Taux salarial de prévoyance sur la tranche 2.
    pub prevoyance_salarial_t2: Nombre,
    /// Taux patronal de prévoyance sur la tranche 2.
    pub prevoyance_patronal_t2: Nombre,
    /// Cotisation mensuelle de frais de santé, part salariale.
    #[serde(with = "euros")]
    pub sante_salariale: Montant,
    /// Cotisation mensuelle de frais de santé, part patronale.
    #[serde(with = "euros")]
    pub sante_patronale: Montant,
}

/// Contrats de prévoyance et de frais de santé du dossier, à partir d'une date d'effet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContratsPsc {
    /// Référence des contrats (organisme, numéro, avenant) : la source des valeurs.
    pub reference: String,
    /// Premier jour d'effet des taux et montants.
    #[serde(with = "date_iso")]
    pub effet_debut: Date,
    /// Instant de saisie (RFC 3339), antérieur à tout instant de connaissance qui les lit.
    pub saisi_le: String,
    /// Garanties des cadres et assimilés, si le contrat les couvre.
    #[serde(default)]
    pub cadre: Option<GarantiesCategorie>,
    /// Garanties des non-cadres, si le contrat les couvre.
    #[serde(default)]
    pub non_cadre: Option<GarantiesCategorie>,
}

fn euros_rationnels(m: Montant) -> BigRational {
    BigRational::new(BigInt::from(m.centimes()), BigInt::from(100))
}

impl ContratsPsc {
    fn garanties(&self, categorie: CategoriePrevoyance) -> Option<&GarantiesCategorie> {
        match categorie {
            CategoriePrevoyance::Cadre => self.cadre.as_ref(),
            CategoriePrevoyance::NonCadre => self.non_cadre.as_ref(),
        }
    }

    /// Valeurs d'un paramètre `psc-*` : (clé, contenu), une par catégorie couverte.
    fn valeurs(&self, identifiant: &str) -> Vec<(Vec<(&'static str, &'static str)>, BigRational)> {
        let mut out = Vec::new();
        for categorie in [CategoriePrevoyance::Cadre, CategoriePrevoyance::NonCadre] {
            let Some(g) = self.garanties(categorie) else {
                continue;
            };
            let c = categorie.cle();
            match identifiant {
                ids::PSC_PREVOYANCE_TAUX_SALARIAL => {
                    out.push((
                        vec![("categorie", c), ("tranche", "t1")],
                        g.prevoyance_salarial_t1.valeur().clone(),
                    ));
                    out.push((
                        vec![("categorie", c), ("tranche", "t2")],
                        g.prevoyance_salarial_t2.valeur().clone(),
                    ));
                }
                ids::PSC_PREVOYANCE_TAUX_PATRONAL => {
                    out.push((
                        vec![("categorie", c), ("tranche", "t1")],
                        g.prevoyance_patronal_t1.valeur().clone(),
                    ));
                    out.push((
                        vec![("categorie", c), ("tranche", "t2")],
                        g.prevoyance_patronal_t2.valeur().clone(),
                    ));
                }
                ids::PSC_SANTE_COTISATION_SALARIALE => {
                    out.push((vec![("categorie", c)], euros_rationnels(g.sante_salariale)));
                }
                ids::PSC_SANTE_COTISATION_PATRONALE => {
                    out.push((vec![("categorie", c)], euros_rationnels(g.sante_patronale)));
                }
                _ => {}
            }
        }
        out
    }
}

impl Surcharges for ContratsPsc {
    fn entrees(&self, identifiant: &str, portee: Portee) -> Result<Vec<Entree>, ErreurSurcharges> {
        if portee != Portee::Tenant {
            return Ok(Vec::new());
        }
        let valeurs = self.valeurs(identifiant);
        if valeurs.is_empty() {
            return Ok(Vec::new());
        }
        let illisible = |quoi: &str| ErreurSurcharges {
            motif: format!("contrats de protection sociale du dossier : {quoi}"),
        };
        let saisi_le: OffsetDateTime =
            instant_exact(&self.saisi_le).map_err(|_| illisible("instant de saisie illisible"))?;
        if self.reference.trim().is_empty() {
            return Err(illisible("référence du contrat vide"));
        }
        let consulte_le = saisi_le.date();
        Ok(valeurs
            .into_iter()
            .enumerate()
            .map(|(i, (cle, valeur))| {
                Entree::Valeur(Valeur {
                    id: format!("dossier-{identifiant}-{:04}", i.saturating_add(1)),
                    cle: Cle::nouvelle(cle),
                    effet_debut: self.effet_debut,
                    effet_fin: None,
                    publie_le: self.effet_debut,
                    saisi_le,
                    saisi_par: "dossier:contrat".to_owned(),
                    contenu: Contenu::Decimal(valeur),
                    source: Source {
                        reference: self.reference.clone(),
                        url: "https://exemple.invalid/contrat-du-dossier".to_owned(),
                        consulte_le,
                    },
                    validations: Vec::new(),
                })
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

    use super::*;
    use crate::nombre::lire_date;

    fn contrats() -> ContratsPsc {
        let n = |s: &str| Nombre(paie_referentiel::rationnel(s).unwrap());
        let g = GarantiesCategorie {
            prevoyance_salarial_t1: n("0"),
            prevoyance_patronal_t1: n("0.015"),
            prevoyance_salarial_t2: n("0.005"),
            prevoyance_patronal_t2: n("0.006"),
            sante_salariale: "30.00".parse().unwrap(),
            sante_patronale: "45.50".parse().unwrap(),
        };
        ContratsPsc {
            reference: "contrat fictif".to_owned(),
            effet_debut: lire_date("2026-01-01").unwrap(),
            saisi_le: "2026-01-01T00:00:00Z".to_owned(),
            cadre: Some(g),
            non_cadre: None,
        }
    }

    #[test]
    fn surcharges_par_categorie_et_tranche() {
        let c = contrats();
        let e = c
            .entrees(ids::PSC_PREVOYANCE_TAUX_PATRONAL, Portee::Tenant)
            .unwrap();
        assert_eq!(e.len(), 2);
        let e = c
            .entrees(ids::PSC_SANTE_COTISATION_PATRONALE, Portee::Tenant)
            .unwrap();
        let Entree::Valeur(v) = &e[0] else {
            panic!("valeur attendue")
        };
        assert_eq!(v.cle, Cle::nouvelle([("categorie", "cadre")]));
        assert_eq!(
            v.contenu,
            Contenu::Decimal(paie_referentiel::rationnel("45.5").unwrap())
        );
    }

    #[test]
    fn rien_hors_portee_tenant_ni_pour_un_autre_parametre() {
        let c = contrats();
        assert!(
            c.entrees(ids::PSC_PREVOYANCE_TAUX_PATRONAL, Portee::Etablissement)
                .unwrap()
                .is_empty()
        );
        assert!(c.entrees("at-mp-taux", Portee::Tenant).unwrap().is_empty());
    }

    #[test]
    fn categorie_non_couverte_sans_valeur() {
        let c = contrats();
        let e = c
            .entrees(ids::PSC_SANTE_COTISATION_SALARIALE, Portee::Tenant)
            .unwrap();
        assert_eq!(e.len(), 1, "seuls les cadres sont couverts");
    }

    #[test]
    fn saisie_illisible_refusee() {
        let mut c = contrats();
        c.saisi_le = "hier".to_owned();
        assert!(
            c.entrees(ids::PSC_SANTE_COTISATION_SALARIALE, Portee::Tenant)
                .is_err()
        );
    }
}
