//! Prise de congés : l'exercice le plus ancien d'abord (« N-1 puis N »), annulation, pertes.

use std::collections::BTreeSet;

use num_rational::BigRational;
use num_traits::Signed;
use paie_referentiel::time::Date;

use crate::calc::{add, jour_suivant, oppose, sub, zero};
use crate::config::ConfigConges;
use crate::config::PolitiqueSolde;
use crate::decompte::{PeriodeConge, decompter_par_mois};
use crate::erreur::{MouvementSnafu, Resultat, SoldeInsuffisantSnafu};
use crate::journal::{Journal, Mouvement, Nature, NouveauMouvement, Source};
use paie_moteur::Nombre;

/// Résultat d'une prise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultatPrise {
    /// Mouvements inscrits.
    pub mouvements: Vec<u64>,
    /// Jours qui dépassent le solde disponible, s'il y en a : signalé au gestionnaire. Le
    /// dépassement est imputé à l'exercice courant, dont le solde devient négatif.
    pub manque: Option<BigRational>,
}

impl Journal {
    /// Prend `jours` à la date `date`, sur les lots valables du plus ancien au plus récent.
    ///
    /// Solde insuffisant : selon le choix du dossier, la prise est refusée
    /// ([`PolitiqueSolde::Bloquer`]) ou acceptée et signalée ([`PolitiqueSolde::Signaler`]) ; le
    /// dépassement est alors imputé à l'exercice de la date.
    ///
    /// # Errors
    /// Jours non positifs, unité différente, solde insuffisant avec une politique bloquante.
    pub fn prendre(
        &mut self,
        config: &ConfigConges,
        date: Date,
        jours: &BigRational,
        demande: u64,
    ) -> Resultat<ResultatPrise> {
        if config.unite != self.unite {
            return Err(MouvementSnafu {
                raison: "l'unité du dossier n'est pas celle du journal".to_owned(),
            }
            .build());
        }
        if !jours.is_positive() {
            return Err(MouvementSnafu {
                raison: "une prise porte sur un nombre de jours strictement positif".to_owned(),
            }
            .build());
        }
        let net = self.solde_disponible(config, date)?;
        let mut reste = jours.clone();
        let mut affectations: Vec<(crate::config::Exercice, BigRational)> = Vec::new();
        for lot in self.lots_valables(config, date)? {
            if reste.is_positive() && lot.solde.is_positive() {
                let pris = if lot.solde < reste {
                    lot.solde.clone()
                } else {
                    reste.clone()
                };
                reste = sub(&reste, &pris)?;
                affectations.push((lot.exercice, pris));
            }
        }
        // Un lot négatif (dépassement toléré auparavant) réduit le solde net : la politique du
        // dossier s'applique au solde net, pas au seul reliquat des lots positifs.
        let disponible = if net.is_positive() { net } else { zero() };
        let manque_net = if *jours > disponible {
            Some(sub(jours, &disponible)?)
        } else {
            None
        };
        if let Some(m) = &manque_net
            && config.politique_solde == PolitiqueSolde::Bloquer
        {
            return Err(SoldeInsuffisantSnafu {
                manque: Nombre(m.clone()).canonique(),
            }
            .build());
        }
        if reste.is_positive() {
            affectations.push((config.exercice_de(date), reste.clone()));
        }
        let manque = manque_net;
        let mut ids = Vec::new();
        for (exercice, pris) in affectations {
            ids.push(self.ajouter(NouveauMouvement {
                date,
                exercice,
                nature: Nature::Prise,
                jours: oppose(&pris)?,
                nouvelle_echeance: None,
                source: Source::Demande { demande },
            })?);
        }
        Ok(ResultatPrise {
            mouvements: ids,
            manque,
        })
    }

    /// Prise d'une demande validée : décompte par mois puis une prise par mois (la paie reprend
    /// les jours du mois). Atomique : en cas d'échec, le journal n'est pas modifié.
    ///
    /// # Errors
    /// Période invalide, solde insuffisant avec une politique bloquante.
    pub fn prendre_periode(
        &mut self,
        config: &ConfigConges,
        demande: u64,
        periode: &PeriodeConge,
        non_decomptes: &BTreeSet<Date>,
    ) -> Resultat<ResultatPrise> {
        let mois = decompter_par_mois(config, periode, non_decomptes)?;
        let mut copie = self.clone();
        let mut mouvements = Vec::new();
        let mut manque: Option<BigRational> = None;
        for (date, jours) in mois {
            let r = copie.prendre(config, date, &jours, demande)?;
            mouvements.extend(r.mouvements);
            if let Some(m) = r.manque {
                manque = Some(match manque {
                    Some(deja) => add(&deja, &m)?,
                    None => m,
                });
            }
        }
        *self = copie;
        Ok(ResultatPrise { mouvements, manque })
    }

    /// Annule les prises d'une demande : contre-passe chaque prise non encore annulée.
    ///
    /// # Errors
    /// Aucune prise à annuler pour cette demande.
    pub fn annuler_prises(&mut self, date: Date, demande: u64) -> Resultat<Vec<u64>> {
        let deja: BTreeSet<u64> = self
            .mouvements
            .iter()
            .filter_map(|m| match &m.source {
                Source::AnnulationDemande { mouvement, .. } => Some(*mouvement),
                _ => None,
            })
            .collect();
        let a_annuler: Vec<Mouvement> = self
            .mouvements
            .iter()
            .filter(|m| {
                m.nature == Nature::Prise
                    && matches!(m.source, Source::Demande { demande: d } if d == demande)
                    && !deja.contains(&m.id)
            })
            .cloned()
            .collect();
        if a_annuler.is_empty() {
            return Err(MouvementSnafu {
                raison: format!("aucune prise à annuler pour la demande {demande}"),
            }
            .build());
        }
        let mut ids = Vec::new();
        for p in a_annuler {
            ids.push(self.ajouter(NouveauMouvement {
                date,
                exercice: p.exercice,
                nature: Nature::Regularisation,
                jours: oppose(p.jours.valeur())?,
                nouvelle_echeance: None,
                source: Source::AnnulationDemande {
                    demande,
                    mouvement: p.id,
                },
            })?);
        }
        Ok(ids)
    }

    /// Constate les pertes : pour chaque exercice dont l'échéance est strictement antérieure à
    /// `a` et dont le solde est positif, un mouvement de perte daté du lendemain de l'échéance.
    /// Rejouer le même appel ne fait rien de plus.
    ///
    /// # Errors
    /// Date hors du calendrier ou dépassement de calcul.
    pub fn constater_pertes(&mut self, config: &ConfigConges, a: Date) -> Resultat<Vec<u64>> {
        let mut ids = Vec::new();
        for exercice in self.exercices() {
            let echeance = self.echeance(config, exercice)?;
            if echeance >= a {
                continue;
            }
            let solde = self.solde_exercice(exercice)?;
            if solde > zero() {
                ids.push(self.ajouter(NouveauMouvement {
                    date: jour_suivant(echeance)?,
                    exercice,
                    nature: Nature::Perte,
                    jours: oppose(&solde)?,
                    nouvelle_echeance: None,
                    source: Source::Echeance { echeance },
                })?);
            }
        }
        Ok(ids)
    }
}
