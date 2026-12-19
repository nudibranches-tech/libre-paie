//! Jours supplémentaires de fractionnement (C. trav. L. 3141-13 et L. 3141-23 ; CCN Syntec
//! 5.1, 3.).
//!
//! La règle est dans `regles/conges/conges_payes.catala_fr` (`PeriodePrise`, `Fractionnement`,
//! ADR-0003), dont l'exception de la convention Syntec : ce module les appelle et inscrit le
//! résultat au journal. Seuils, jours accordés, plafond et période de prise viennent du
//! référentiel, tous `non_validee`. Refusé : la stipulation d'une convention ou d'un accord
//! d'entreprise (L. 3141-22). Non traité : la fraction continue de douze jours.

use num_rational::BigRational;
use paie_moteur::Nombre;
use paie_referentiel::time::Date;
use paie_regles::conges_payes::{Fractionnement, FractionnementIn, PeriodePrise, PeriodePriseIn};

use crate::acquisition::dans_l_unite;
use crate::calc::{add, div, mul, sub, zero};
use crate::catala::{appeler, date_catala};
use crate::config::{ConfigConges, Exercice};
use crate::erreur::{NonPrisEnChargeSnafu, Resultat};
use crate::journal::{Journal, Nature, NouveauMouvement, Source};
use crate::parametres::ParametresConges;
use crate::unite::{rapport_syntec, rapport_unite};

fn hors_periode(
    config: &ConfigConges,
    params: &ParametresConges,
    exercice: Exercice,
    d: Date,
) -> Resultat<bool> {
    let r: PeriodePrise = appeler(
        "PeriodePrise",
        paie_regles::conges_payes::periode_prise,
        PeriodePriseIn {
            date_prise_in: date_catala(d)?,
            date_fin_exercice_in: date_catala(config.fin_exercice(exercice)?)?,
            mois_debut_in: params.prise_mois_debut.clone(),
            mois_fin_in: params.prise_mois_fin.clone(),
        },
    )?;
    Ok(r.hors_periode)
}

impl Journal {
    /// Jours nets pris sur un exercice hors de sa période de prise, dans l'unité du journal :
    /// prises dont la date est hors période (règle `PeriodePrise`), moins les prises annulées.
    ///
    /// # Errors
    /// Règle Catala en échec, dépassement de calcul.
    pub fn jours_pris_hors_periode(
        &self,
        config: &ConfigConges,
        params: &ParametresConges,
        e: Exercice,
    ) -> Resultat<BigRational> {
        let mut total = zero();
        for m in self.mouvements.iter().filter(|m| m.exercice == e) {
            match &m.source {
                Source::Demande { .. }
                    if m.nature == Nature::Prise && hors_periode(config, params, e, m.date)? =>
                {
                    total = sub(&total, m.jours.valeur())?;
                }
                Source::AnnulationDemande { mouvement, .. } => {
                    let origine = self.mouvements.iter().find(|o| o.id == *mouvement);
                    if let Some(o) = origine
                        && hors_periode(config, params, e, o.date)?
                    {
                        total = sub(&total, m.jours.valeur())?;
                    }
                }
                _ => {}
            }
        }
        Ok(total)
    }

    /// Jours de congé principal dus pour l'exercice, dans l'unité du journal, hors supplément de
    /// fractionnement : acquisitions mensuelles (déjà calculées par la règle d'acquisition) et
    /// régularisations saisies.
    ///
    /// # Errors
    /// Dépassement de calcul.
    pub fn principal_du(&self, e: Exercice) -> Resultat<BigRational> {
        let mut dus = zero();
        for m in self.mouvements.iter().filter(|m| m.exercice == e) {
            let compte = matches!(
                (&m.nature, &m.source),
                (Nature::Acquisition, Source::Acquisition { .. })
                    | (Nature::Regularisation, Source::Saisie { .. })
            );
            if compte {
                dus = add(&dus, m.jours.valeur())?;
            }
        }
        Ok(dus)
    }

    /// Jours de fractionnement accordés à l'exercice (acquisitions moins régularisations), dans
    /// l'unité du journal.
    ///
    /// # Errors
    /// Dépassement de calcul.
    pub fn jours_fractionnement(&self, e: Exercice) -> Resultat<BigRational> {
        let mut t = zero();
        for m in self
            .mouvements
            .iter()
            .filter(|m| m.exercice == e && matches!(m.source, Source::Fractionnement { .. }))
        {
            t = add(&t, m.jours.valeur())?;
        }
        Ok(t)
    }

    /// Met à jour les jours de fractionnement d'un exercice : inscrit la différence entre ce qui
    /// est dû à présent (règle `Fractionnement`) et ce qui a déjà été accordé (acquisition si
    /// positive, régularisation si négative). Idempotent : rejouer sans nouvelle prise
    /// n'inscrit rien. Renvoie l'identifiant du mouvement inscrit, s'il y en a un.
    ///
    /// # Errors
    /// Convention ou accord stipulant son propre fractionnement (non pris en charge), règle
    /// Catala en échec, dépassement de calcul.
    pub fn fractionner(
        &mut self,
        config: &ConfigConges,
        params: &ParametresConges,
        exercice: Exercice,
        date: Date,
        accord_individuel: bool,
    ) -> Resultat<Option<u64>> {
        if config.stipulation_fractionnement {
            return NonPrisEnChargeSnafu {
                quoi: "accord d'entreprise ou de convention qui adapte le fractionnement \
                       (L. 3141-22, CCN Syntec 5.1, 3.) : non formalisé"
                    .to_owned(),
            }
            .fail();
        }
        let rapport = rapport_unite(config, params)?;
        let hors_ouvrables = div(
            &self.jours_pris_hors_periode(config, params, exercice)?,
            &rapport,
        )?;
        let dus_ouvrables = div(&self.principal_du(exercice)?, &rapport)?;
        let ratio_convention = if config.convention_syntec {
            rapport_syntec(params)?
        } else {
            BigRational::from_integer(1.into())
        };
        let r: Fractionnement = appeler(
            "Fractionnement",
            paie_regles::conges_payes::fractionnement,
            FractionnementIn {
                jours_hors_periode_in: hors_ouvrables.clone(),
                jours_principal_dus_in: dus_ouvrables.clone(),
                jours_hors_periode_ouvres_in: mul(&hors_ouvrables, &ratio_convention)?,
                jours_principal_dus_ouvres_in: mul(&dus_ouvrables, &ratio_convention)?,
                accord_individuel_derogation_in: accord_individuel,
                convention_syntec_applicable_in: config.convention_syntec,
                plafond_principal_in: params.fractionnement_plafond_principal.clone(),
                seuil_un_jour_in: params.fractionnement_seuil_un.clone(),
                seuil_deux_jours_in: params.fractionnement_seuil_deux.clone(),
                jours_un_jour_in: params.fractionnement_jours_un.clone(),
                jours_deux_jours_in: params.fractionnement_jours_deux.clone(),
                syntec_plafond_principal_in: params.syntec_plafond_principal.clone(),
                syntec_seuil_un_jour_in: params.syntec_seuil_un.clone(),
                syntec_seuil_deux_jours_in: params.syntec_seuil_deux.clone(),
                syntec_jours_un_jour_in: params.syntec_jours_un.clone(),
                syntec_jours_deux_jours_in: params.syntec_jours_deux.clone(),
            },
        )?;
        let supplement_ouvrables = if r.en_jours_ouvres {
            div(&r.jours_supplementaires, &ratio_convention)?
        } else {
            r.jours_supplementaires
        };
        let du = dans_l_unite(config, params, &supplement_ouvrables)?;
        let delta = sub(&du, &self.jours_fractionnement(exercice)?)?;
        if delta == zero() {
            return Ok(None);
        }
        let nature = if delta > zero() {
            Nature::Acquisition
        } else {
            Nature::Regularisation
        };
        let id = self.ajouter(NouveauMouvement {
            date,
            exercice,
            nature,
            jours: delta,
            nouvelle_echeance: None,
            source: Source::Fractionnement {
                jours_hors_periode: Nombre(hors_ouvrables),
                total_du: Nombre(du),
            },
        })?;
        Ok(Some(id))
    }
}
