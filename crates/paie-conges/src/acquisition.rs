//! Acquisition mensuelle des congés payés, y compris pendant un arrêt maladie.
//!
//! La règle (L. 3141-3, L. 3141-5, L. 3141-5-1, L. 3141-7, CCN Syntec 5.5) est dans
//! `regles/conges/conges_payes.catala_fr`, compilée dans `paie-regles` : ce module l'appelle et ne
//! recode rien. Comme l'arrondi à l'entier supérieur et le plafond portent sur le **total** de la
//! période de référence, l'acquisition d'un mois est la différence entre le total de la règle
//! appliquée au cumul de l'exercice après ce mois et le total appliqué au cumul d'avant.
//!
//! Le décompte des mois de travail effectif et des mois d'arrêt (équivalence de L. 3141-4) est fait
//! hors de la règle : l'appelant fournit, pour le mois, la part de mois de chaque nature.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::Signed;
use paie_moteur::Nombre;
use paie_referentiel::time::Date;
use paie_regles::conges_payes::{
    AcquisitionConges, AcquisitionCongesIn, CongesAnciennete, CongesAncienneteIn, PalierAnciennete,
};
use paie_types::Periode;

use crate::calc::{add, date, entier, mul, somme, zero};
use crate::catala::appeler;
use crate::config::{ConfigConges, Exercice};
use crate::erreur::{
    EntreeInvalideSnafu, ErreurConges, MouvementSnafu, NonPrisEnChargeSnafu, Resultat,
};
use crate::journal::{CumulMois, Journal, Nature, NouveauMouvement, Source};
use crate::parametres::ParametresConges;
use crate::unite::rapport_unite;

/// Part de mois de chaque nature pour un mois de paie. Chaque valeur est dans [0, 1] ; les mois
/// d'arrêt pour accident du travail ou maladie professionnelle comptent dans
/// `travail_effectif` (L. 3141-5 5°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoisAcquisition {
    /// Mois de paie.
    pub periode: Periode,
    /// Part du mois en travail effectif ou assimilé.
    pub travail_effectif: Nombre,
    /// Part du mois en arrêt non professionnel (L. 3141-5 7°).
    pub arret_non_professionnel: Nombre,
    /// Parmi cette part, celle avec maintien de salaire conventionnel (CCN Syntec 5.5).
    pub arret_avec_maintien: Nombre,
    /// Ancienneté du salarié en années révolues (congés d'ancienneté Syntec 5.1, 2.).
    pub annees_anciennete: u32,
}

fn invalide(champ: &'static str, raison: impl Into<String>) -> ErreurConges {
    EntreeInvalideSnafu {
        champ,
        raison: raison.into(),
    }
    .build()
}

impl MoisAcquisition {
    fn controler(&self) -> Resultat<()> {
        let un = entier(1);
        for (champ, v) in [
            ("travail_effectif", &self.travail_effectif),
            ("arret_non_professionnel", &self.arret_non_professionnel),
            ("arret_avec_maintien", &self.arret_avec_maintien),
        ] {
            if v.valeur().is_negative() || *v.valeur() > un {
                return Err(invalide(
                    champ,
                    "une part de mois est comprise entre 0 et 1",
                ));
            }
        }
        if self.arret_avec_maintien.valeur() > self.arret_non_professionnel.valeur() {
            return Err(invalide(
                "arret_avec_maintien",
                "le maintien de salaire porte sur une part de l'arrêt non professionnel",
            ));
        }
        let total = add(
            self.travail_effectif.valeur(),
            self.arret_non_professionnel.valeur(),
        )?;
        if total > un {
            return Err(invalide(
                "travail_effectif",
                "travail et arrêt non professionnel dépassent un mois",
            ));
        }
        Ok(())
    }
}

/// Total de jours ouvrables acquis par l'exercice pour ce cumul, calculé par la règle Catala.
pub(crate) fn total_ouvrables(
    config: &ConfigConges,
    params: &ParametresConges,
    cumul: &CumulMois,
) -> Resultat<BigRational> {
    let r: AcquisitionConges = appeler(
        "AcquisitionConges",
        paie_regles::conges_payes::acquisition_conges,
        AcquisitionCongesIn {
            mois_travail_effectif_in: cumul.travail_effectif.valeur().clone(),
            mois_arret_non_professionnel_in: cumul.arret_non_professionnel.valeur().clone(),
            mois_arret_avec_maintien_conventionnel_in: cumul.arret_avec_maintien.valeur().clone(),
            convention_syntec_applicable_in: config.convention_syntec,
            jours_par_mois_in: params.jours_par_mois.clone(),
            jours_par_mois_arret_non_professionnel_in: params.jours_par_mois_arret.clone(),
            plafond_jours_arret_non_professionnel_in: params.plafond_arret.clone(),
            plafond_jours_total_in: params.plafond.clone(),
        },
    )?;
    Ok(r.jours_acquis)
}

/// Convertit des jours ouvrables dans l'unité du dossier.
pub(crate) fn dans_l_unite(
    config: &ConfigConges,
    params: &ParametresConges,
    ouvrables: &BigRational,
) -> Resultat<BigRational> {
    mul(ouvrables, &rapport_unite(config, params)?)
}

/// Congés d'ancienneté Syntec (5.1, 2.) : calculés par `CongesAnciennete` ; non attribués par ce
/// module, donc **refusés** quand le salarié y a droit (jamais ignorés en silence).
fn refuser_si_anciennete(params: &ParametresConges, annees: u32) -> Resultat<()> {
    let paliers: Vec<PalierAnciennete> = params
        .syntec_paliers_anciennete
        .iter()
        .map(|(a, j)| PalierAnciennete {
            annees: a.clone(),
            jours: j.clone(),
        })
        .collect();
    let r: CongesAnciennete = appeler(
        "CongesAnciennete",
        paie_regles::conges_payes::conges_anciennete,
        CongesAncienneteIn {
            annees_anciennete_in: BigInt::from(annees),
            paliers_in: paie_regles::runtime::array(paliers),
        },
    )?;
    if r.jours_ouvres_supplementaires > zero() {
        return NonPrisEnChargeSnafu {
            quoi: format!(
                "congés d'ancienneté Syntec (5.1, 2.) : {} jour(s) ouvré(s) dus pour {annees} an(s) \
                 d'ancienneté, non attribués par ce module",
                Nombre(r.jours_ouvres_supplementaires).canonique()
            ),
        }
        .fail();
    }
    Ok(())
}

impl Journal {
    fn dernier_cumul(&self, e: Exercice) -> Option<CumulMois> {
        self.mouvements
            .iter()
            .rev()
            .filter(|m| m.exercice == e)
            .find_map(|m| match &m.source {
                Source::Acquisition { cumul, .. } if m.nature == Nature::Acquisition => {
                    Some(cumul.clone())
                }
                _ => None,
            })
    }

    /// Inscrit l'acquisition d'un mois de paie. Renvoie l'identifiant du mouvement et le nombre de
    /// jours acquis ce mois-ci (dans l'unité du journal, éventuellement nul).
    ///
    /// Un mois ne s'acquiert qu'une fois ; une correction passe par [`Journal::regulariser`].
    ///
    /// # Errors
    /// Parts de mois incohérentes, mois déjà acquis, unité du dossier différente de celle du
    /// journal, règle Catala en échec.
    pub fn acquerir_mois(
        &mut self,
        config: &ConfigConges,
        params: &ParametresConges,
        mois: &MoisAcquisition,
    ) -> Resultat<(u64, BigRational)> {
        if config.unite != self.unite {
            return Err(invalide(
                "unite",
                "l'unité du dossier n'est pas celle du journal",
            ));
        }
        mois.controler()?;
        if config.convention_syntec {
            refuser_si_anciennete(params, mois.annees_anciennete)?;
        }
        let premier = date(i32::from(mois.periode.annee()), mois.periode.mois(), 1)?;
        let dernier = date(
            i32::from(mois.periode.annee()),
            mois.periode.mois(),
            mois.periode.nombre_de_jours(),
        )?;
        let exercice = config.exercice_de(premier);
        if config.exercice_de(dernier) != exercice {
            return Err(invalide(
                "periode",
                "la période de référence ne commence pas au premier jour d'un mois : \
                 l'acquisition mensuelle n'est pas définie",
            ));
        }
        let deja = self.mouvements.iter().any(
            |m| matches!(&m.source, Source::Acquisition { mois: p, .. } if *p == mois.periode),
        );
        if deja {
            return Err(MouvementSnafu {
                raison: format!("le mois {} est déjà acquis", mois.periode),
            }
            .build());
        }
        let avant = self.dernier_cumul(exercice).unwrap_or_else(CumulMois::nul);
        let apres = CumulMois {
            travail_effectif: Nombre(add(
                avant.travail_effectif.valeur(),
                mois.travail_effectif.valeur(),
            )?),
            arret_non_professionnel: Nombre(add(
                avant.arret_non_professionnel.valeur(),
                mois.arret_non_professionnel.valeur(),
            )?),
            arret_avec_maintien: Nombre(add(
                avant.arret_avec_maintien.valeur(),
                mois.arret_avec_maintien.valeur(),
            )?),
        };
        let total_avant = total_ouvrables(config, params, &avant)?;
        let total_apres = total_ouvrables(config, params, &apres)?;
        let delta = crate::calc::sub(&total_apres, &total_avant)?;
        let jours = dans_l_unite(config, params, &delta)?;
        let id = self.ajouter(NouveauMouvement {
            date: dernier,
            exercice,
            nature: Nature::Acquisition,
            jours: jours.clone(),
            nouvelle_echeance: None,
            source: Source::Acquisition {
                mois: mois.periode,
                cumul: apres,
            },
        })?;
        Ok((id, jours))
    }

    /// Inscrit une régularisation motivée (reprise de compteur, correction). Ce n'est pas la
    /// saisie d'un solde : c'est un mouvement signé, attribué et daté.
    ///
    /// # Errors
    /// Jours nuls, motif ou auteur vide.
    pub fn regulariser(
        &mut self,
        date: Date,
        exercice: Exercice,
        jours: BigRational,
        motif: &str,
        auteur: &str,
    ) -> Resultat<u64> {
        self.ajouter(NouveauMouvement {
            date,
            exercice,
            nature: Nature::Regularisation,
            jours,
            nouvelle_echeance: None,
            source: Source::Saisie {
                motif: motif.to_owned(),
                auteur: auteur.to_owned(),
            },
        })
    }

    /// Total de jours acquis par les acquisitions mensuelles d'un exercice, dans l'unité du
    /// journal.
    ///
    /// # Errors
    /// Dépassement de calcul.
    pub fn acquis_mensuels(&self, e: Exercice) -> Resultat<BigRational> {
        somme(
            self.mouvements
                .iter()
                .filter(|m| m.exercice == e && matches!(m.source, Source::Acquisition { .. }))
                .map(|m| m.jours.valeur()),
        )
    }
}
