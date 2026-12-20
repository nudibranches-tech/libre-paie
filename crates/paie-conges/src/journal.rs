//! Le compteur de congés : un journal de mouvements datés et sourcés.
//!
//! Un solde n'est **jamais saisi** : il se déduit du journal. Le journal n'a pas de suppression
//! ni de modification : une erreur se corrige par un mouvement de régularisation, motivé et
//! attribué. Chaque mouvement porte l'exercice (période de référence) dont il consomme ou
//! alimente le lot, et sa source.

use std::collections::{BTreeMap, BTreeSet};

use num_rational::BigRational;
use num_traits::Signed;
use paie_moteur::Nombre;
use paie_moteur::nombre::date_iso;
use paie_referentiel::time::Date;
use paie_types::Periode;
use serde::{Deserialize, Serialize};

use crate::calc::{add, somme, zero};
use crate::config::{ConfigConges, Exercice, UniteJours};
use crate::erreur::{MouvementSnafu, Resultat};

/// Nature d'un mouvement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nature {
    /// Jours acquis (positif ou nul).
    Acquisition,
    /// Jours pris (négatif).
    Prise,
    /// Report : change l'échéance d'un exercice, sans changer le nombre de jours (nul).
    Report,
    /// Jours perdus à l'échéance (négatif).
    Perte,
    /// Correction motivée (non nulle).
    Regularisation,
}

/// Mois de travail et d'arrêt cumulés sur l'exercice, au fil des acquisitions mensuelles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CumulMois {
    /// Mois de travail effectif et assimilés (accidents du travail et maladies professionnelles
    /// compris).
    pub travail_effectif: Nombre,
    /// Mois d'arrêt non professionnel.
    pub arret_non_professionnel: Nombre,
    /// Parmi eux, les mois avec maintien de salaire conventionnel.
    pub arret_avec_maintien: Nombre,
}

impl CumulMois {
    /// Cumul nul.
    #[must_use]
    pub fn nul() -> Self {
        Self {
            travail_effectif: Nombre::zero(),
            arret_non_professionnel: Nombre::zero(),
            arret_avec_maintien: Nombre::zero(),
        }
    }
}

/// D'où vient un mouvement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Source {
    /// Acquisition mensuelle calculée par `Conges_payes.AcquisitionConges` (L. 3141-3,
    /// L. 3141-5, L. 3141-5-1, L. 3141-7, CCN Syntec 5.5) sur le cumul de l'exercice.
    Acquisition {
        /// Mois de paie.
        mois: Periode,
        /// Cumul de l'exercice après ce mois.
        cumul: CumulMois,
    },
    /// Jours supplémentaires de fractionnement (C. trav. L. 3141-23), cumul accordé à l'exercice.
    Fractionnement {
        /// Jours pris hors de la période de prise, comptés en jours ouvrables.
        jours_hors_periode: Nombre,
        /// Total des jours supplémentaires dus à ce stade, dans l'unité du journal.
        total_du: Nombre,
    },
    /// Prise de congé pour une demande validée.
    Demande {
        /// Identifiant de la demande.
        demande: u64,
    },
    /// Annulation d'une prise : contre-passation du mouvement `mouvement`.
    AnnulationDemande {
        /// Identifiant de la demande annulée.
        demande: u64,
        /// Mouvement de prise contre-passé.
        mouvement: u64,
    },
    /// Restitution d'une perte constatée avant un report pour maladie : contre-passation du
    /// mouvement de perte `perte` (L. 3141-19-1).
    RestitutionPerte {
        /// Mouvement de perte contre-passé.
        perte: u64,
    },
    /// Perte constatée à l'échéance de l'exercice.
    Echeance {
        /// Dernier jour de validité des jours perdus.
        #[serde(with = "date_iso")]
        echeance: Date,
    },
    /// Report pour maladie ou accident (L. 3141-19-1 à L. 3141-19-3), calculé par
    /// `Conges_payes.ReportMaladie`.
    ReportMaladie {
        /// Reprise du travail.
        #[serde(with = "date_iso")]
        date_reprise: Date,
        /// Date à laquelle le salarié a reçu l'information (L. 3141-19-3).
        #[serde(with = "date_iso")]
        date_information: Date,
    },
    /// Régularisation manuelle, motivée et attribuée.
    Saisie {
        /// Motif (obligatoire).
        motif: String,
        /// Auteur (obligatoire, non nominatif : identifiant d'utilisateur).
        auteur: String,
    },
}

/// Mouvement avant son inscription au journal (l'identifiant est attribué par le journal).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NouveauMouvement {
    /// Date d'effet.
    pub date: Date,
    /// Exercice dont le lot est touché.
    pub exercice: Exercice,
    /// Nature.
    pub nature: Nature,
    /// Jours, dans l'unité du journal ; signe imposé par la nature.
    pub jours: BigRational,
    /// Nouvelle échéance de l'exercice (report seulement).
    pub nouvelle_echeance: Option<Date>,
    /// Source.
    pub source: Source,
}

/// Mouvement inscrit au journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mouvement {
    /// Numéro d'ordre dans le journal, à partir de 0.
    pub id: u64,
    /// Date d'effet.
    #[serde(with = "date_iso")]
    pub date: Date,
    /// Exercice dont le lot est touché.
    pub exercice: Exercice,
    /// Nature.
    pub nature: Nature,
    /// Jours, dans l'unité du journal.
    pub jours: Nombre,
    /// Nouvelle échéance de l'exercice (report seulement).
    #[serde(default, with = "paie_moteur::nombre::date_iso_opt")]
    pub nouvelle_echeance: Option<Date>,
    /// Source.
    pub source: Source,
}

/// Lot de jours d'un exercice, à une date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lot {
    /// Exercice.
    pub exercice: Exercice,
    /// Solde du lot (négatif si un dépassement a été toléré).
    pub solde: BigRational,
    /// Dernier jour où ces jours peuvent être pris.
    pub echeance: Date,
}

/// Journal des mouvements de congés d'un salarié.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journal {
    pub(crate) unite: UniteJours,
    pub(crate) mouvements: Vec<Mouvement>,
}

fn refus(raison: impl Into<String>) -> crate::erreur::ErreurConges {
    MouvementSnafu {
        raison: raison.into(),
    }
    .build()
}

fn controler(n: &NouveauMouvement) -> Resultat<()> {
    let signe_ok = match n.nature {
        Nature::Acquisition => !n.jours.is_negative(),
        Nature::Prise | Nature::Perte => n.jours.is_negative(),
        Nature::Report => n.jours == zero(),
        Nature::Regularisation => n.jours != zero(),
    };
    if !signe_ok {
        return Err(refus(format!(
            "le signe de {} jour(s) ne convient pas à {:?}",
            Nombre(n.jours.clone()).canonique(),
            n.nature
        )));
    }
    let source_ok = matches!(
        (&n.nature, &n.source),
        (
            Nature::Acquisition,
            Source::Acquisition { .. } | Source::Fractionnement { .. }
        ) | (Nature::Prise, Source::Demande { .. })
            | (Nature::Perte, Source::Echeance { .. })
            | (Nature::Report, Source::ReportMaladie { .. })
            | (
                Nature::Regularisation,
                Source::Saisie { .. }
                    | Source::AnnulationDemande { .. }
                    | Source::RestitutionPerte { .. }
                    | Source::Fractionnement { .. }
            )
    );
    if !source_ok {
        return Err(refus(format!(
            "la source {:?} ne peut pas justifier {:?}",
            n.source, n.nature
        )));
    }
    if (n.nature == Nature::Report) != n.nouvelle_echeance.is_some() {
        return Err(refus(
            "seul un report porte une nouvelle échéance, et il en porte toujours une",
        ));
    }
    if let Source::Saisie { motif, auteur } = &n.source
        && (motif.trim().is_empty() || auteur.trim().is_empty())
    {
        return Err(refus("une régularisation exige un motif et un auteur"));
    }
    Ok(())
}

impl Journal {
    /// Journal vide, dans l'unité choisie par le dossier.
    #[must_use]
    pub fn nouveau(unite: UniteJours) -> Self {
        Self {
            unite,
            mouvements: Vec::new(),
        }
    }

    /// Reconstitue un journal à partir de mouvements déjà inscrits, en les revérifiant tous
    /// (numéros consécutifs depuis 0, signes, sources).
    ///
    /// # Errors
    /// Un mouvement est incohérent : le journal entier est refusé.
    pub fn rejouer(unite: UniteJours, mouvements: Vec<Mouvement>) -> Resultat<Self> {
        let mut journal = Self::nouveau(unite);
        for m in mouvements {
            if m.id != u64::try_from(journal.mouvements.len()).unwrap_or(u64::MAX) {
                return Err(refus(format!("numéro {} hors séquence", m.id)));
            }
            journal.ajouter(NouveauMouvement {
                date: m.date,
                exercice: m.exercice,
                nature: m.nature,
                jours: m.jours.0,
                nouvelle_echeance: m.nouvelle_echeance,
                source: m.source,
            })?;
        }
        Ok(journal)
    }

    /// Unité du journal.
    #[must_use]
    pub fn unite(&self) -> UniteJours {
        self.unite
    }

    /// Mouvements, dans l'ordre d'inscription.
    #[must_use]
    pub fn mouvements(&self) -> &[Mouvement] {
        &self.mouvements
    }

    /// Inscrit un mouvement après contrôle de sa nature, de son signe et de sa source.
    ///
    /// # Errors
    /// Mouvement incohérent.
    pub fn ajouter(&mut self, n: NouveauMouvement) -> Resultat<u64> {
        controler(&n)?;
        let id = u64::try_from(self.mouvements.len())
            .map_err(|_| refus("journal trop long".to_owned()))?;
        self.mouvements.push(Mouvement {
            id,
            date: n.date,
            exercice: n.exercice,
            nature: n.nature,
            jours: Nombre(n.jours),
            nouvelle_echeance: n.nouvelle_echeance,
            source: n.source,
        });
        Ok(id)
    }

    /// Exercices qui ont au moins un mouvement.
    #[must_use]
    pub fn exercices(&self) -> BTreeSet<Exercice> {
        self.mouvements.iter().map(|m| m.exercice).collect()
    }

    /// Solde d'un exercice : somme de ses mouvements.
    ///
    /// # Errors
    /// Dépassement de calcul.
    pub fn solde_exercice(&self, e: Exercice) -> Resultat<BigRational> {
        somme(
            self.mouvements
                .iter()
                .filter(|m| m.exercice == e)
                .map(|m| m.jours.valeur()),
        )
    }

    /// Jours de droit d'un exercice : acquisitions et régularisations, hors contre-passation
    /// d'une prise.
    ///
    /// # Errors
    /// Dépassement de calcul.
    pub fn droit_exercice(&self, e: Exercice) -> Resultat<BigRational> {
        somme(
            self.mouvements
                .iter()
                .filter(|m| m.exercice == e)
                .filter(|m| match m.nature {
                    Nature::Acquisition => true,
                    Nature::Regularisation => !matches!(
                        m.source,
                        Source::AnnulationDemande { .. } | Source::RestitutionPerte { .. }
                    ),
                    _ => false,
                })
                .map(|m| m.jours.valeur()),
        )
    }

    /// Jours pris sur un exercice, annulations déduites (nombre positif ou nul) : l'opposé de la
    /// somme de ses prises et des contre-passations de prises.
    ///
    /// # Errors
    /// Dépassement de calcul.
    pub fn pris_exercice(&self, e: Exercice) -> Resultat<BigRational> {
        let net = somme(
            self.mouvements
                .iter()
                .filter(|m| m.exercice == e)
                .filter(|m| {
                    matches!(
                        (&m.nature, &m.source),
                        (Nature::Prise, Source::Demande { .. })
                            | (Nature::Regularisation, Source::AnnulationDemande { .. })
                    )
                })
                .map(|m| m.jours.valeur()),
        )?;
        crate::calc::oppose(&net)
    }

    /// Échéance d'un exercice : celle du dernier report, sinon l'échéance ordinaire.
    ///
    /// # Errors
    /// Date hors du calendrier.
    pub fn echeance(&self, config: &ConfigConges, e: Exercice) -> Resultat<Date> {
        let report = self
            .mouvements
            .iter()
            .rev()
            .find(|m| m.exercice == e && m.nature == Nature::Report)
            .and_then(|m| m.nouvelle_echeance);
        match report {
            Some(d) => Ok(d),
            None => config.echeance_ordinaire(e),
        }
    }

    /// Lots encore valables à la date `a` (échéance non dépassée), du plus ancien au plus récent :
    /// c'est l'ordre « N-1 puis N » de la prise. Seuls les mouvements datés au plus tard de `a`
    /// comptent : des jours acquis plus tard ne sont pas disponibles.
    ///
    /// # Errors
    /// Date hors du calendrier ou dépassement de calcul.
    pub fn lots_valables(&self, config: &ConfigConges, a: Date) -> Resultat<Vec<Lot>> {
        let mut par_exercice: BTreeMap<Exercice, BigRational> = BTreeMap::new();
        for m in self.mouvements.iter().filter(|m| m.date <= a) {
            let courant = par_exercice.entry(m.exercice).or_insert_with(zero);
            *courant = add(courant, m.jours.valeur())?;
        }
        let mut lots = Vec::new();
        for (exercice, solde) in par_exercice {
            let echeance = self.echeance(config, exercice)?;
            if echeance >= a {
                lots.push(Lot {
                    exercice,
                    solde,
                    echeance,
                });
            }
        }
        Ok(lots)
    }

    /// Solde disponible à la date `a` : somme des lots encore valables.
    ///
    /// # Errors
    /// Date hors du calendrier ou dépassement de calcul.
    pub fn solde_disponible(&self, config: &ConfigConges, a: Date) -> Resultat<BigRational> {
        let lots = self.lots_valables(config, a)?;
        somme(lots.iter().map(|l| &l.solde))
    }
}
