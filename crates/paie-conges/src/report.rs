//! Report des congés pour maladie ou accident (L. 3141-19-1 à L. 3141-19-3).
//!
//! La règle est dans `Conges_payes.ReportMaladie` (Catala). Ce module l'appelle et inscrit le
//! résultat au journal : un mouvement de report, sans jours, qui repousse l'échéance de l'exercice.

use paie_referentiel::time::Date;
use paie_regles::conges_payes::{ReportMaladie, ReportMaladieIn};

use crate::calc::{oppose, zero};
use crate::catala::{appeler, date_catala, date_depuis_catala, duree_en_mois};
use crate::config::{ConfigConges, Exercice};
use crate::erreur::Resultat;
use crate::journal::{Journal, Nature, NouveauMouvement, Source};
use crate::parametres::ParametresConges;

/// Faits d'un report pour maladie, constatés hors du calcul.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntreeReport {
    /// Reprise du travail après l'arrêt.
    pub date_reprise: Date,
    /// Date à laquelle l'employeur a informé le salarié de ses jours et de leur échéance
    /// (L. 3141-19-3), par un moyen conférant date certaine.
    pub date_information: Date,
    /// Les congés ont été acquis pendant un arrêt du 5° ou du 7° de L. 3141-5 et le contrat était
    /// suspendu depuis au moins un an pour maladie ou accident à la fin de la période de référence
    /// (L. 3141-19-2).
    pub suspendu_depuis_un_an_a_la_fin_de_la_reference: bool,
}

/// Résultat du report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultatReport {
    /// Dernier jour de la période de report calculée par la règle.
    pub fin_periode_report: Date,
    /// Échéance retenue pour l'exercice (jamais antérieure à l'échéance qu'il avait déjà).
    pub echeance_retenue: Date,
    /// L'information a été donnée dans le délai (le mois qui suit la reprise).
    pub information_dans_le_delai: bool,
    /// L. 3141-19-2 : le report avait déjà expiré à la reprise, il n'est pas prolongé.
    pub report_expire_avant_la_reprise: bool,
    /// Identifiant du mouvement inscrit.
    pub mouvement: u64,
    /// Pertes constatées avant le report et restituées par lui (L. 3141-19-1).
    pub pertes_restituees: Vec<u64>,
}

impl Journal {
    /// Applique le report pour maladie à un exercice.
    ///
    /// # Errors
    /// Règle Catala en échec (information avant la reprise, par exemple), date hors du calendrier.
    pub fn reporter_maladie(
        &mut self,
        config: &ConfigConges,
        params: &ParametresConges,
        exercice: Exercice,
        entree: &EntreeReport,
    ) -> Resultat<ResultatReport> {
        let r: ReportMaladie = appeler(
            "ReportMaladie",
            paie_regles::conges_payes::report_maladie,
            ReportMaladieIn {
                date_reprise_in: date_catala(entree.date_reprise)?,
                date_information_in: date_catala(entree.date_information)?,
                duree_report_in: duree_en_mois(params.report_mois),
                delai_information_in: duree_en_mois(params.delai_information_mois),
                suspendu_depuis_un_an_a_la_fin_de_la_reference_in: entree
                    .suspendu_depuis_un_an_a_la_fin_de_la_reference,
                date_fin_periode_reference_in: date_catala(config.fin_exercice(exercice)?)?,
            },
        )?;
        let fin = date_depuis_catala(&r.fin_periode_report)?;
        let actuelle = self.echeance(config, exercice)?;
        let retenue = fin.max(actuelle);
        let mouvement = self.ajouter(NouveauMouvement {
            date: entree.date_information,
            exercice,
            nature: Nature::Report,
            jours: zero(),
            nouvelle_echeance: Some(retenue),
            source: Source::ReportMaladie {
                date_reprise: entree.date_reprise,
                date_information: entree.date_information,
            },
        })?;
        let a_restituer: Vec<(u64, num_rational::BigRational, Date)> = self
            .mouvements
            .iter()
            .filter(|m| m.exercice == exercice && m.nature == Nature::Perte)
            .filter(|m| m.date <= retenue)
            .filter(|m| {
                !self.mouvements.iter().any(
                    |r| matches!(r.source, Source::RestitutionPerte { perte } if perte == m.id),
                )
            })
            .map(|m| (m.id, m.jours.valeur().clone(), m.date))
            .collect();
        let mut pertes_restituees = Vec::new();
        for (perte, jours, _) in a_restituer {
            self.ajouter(NouveauMouvement {
                date: entree.date_information,
                exercice,
                nature: Nature::Regularisation,
                jours: oppose(&jours)?,
                nouvelle_echeance: None,
                source: Source::RestitutionPerte { perte },
            })?;
            pertes_restituees.push(perte);
        }
        Ok(ResultatReport {
            pertes_restituees,
            fin_periode_report: fin,
            echeance_retenue: retenue,
            information_dans_le_delai: r.information_dans_le_delai,
            report_expire_avant_la_reprise: r.report_expire_avant_la_reprise,
            mouvement,
        })
    }
}
