//! Workflow d'une demande de congé : une machine à états **pure**.
//!
//! Le salarié demande ; le manager valide ou refuse ; le gestionnaire valide ou refuse ; le
//! salarié (ou le gestionnaire) peut annuler. Aucune horloge, aucun effet : la date du jour, le
//! solde disponible et les autres demandes du salarié arrivent dans le [`Contexte`], et les
//! effets à exécuter (inscrire la prise au journal, notifier) sortent sous forme de liste.
//! Chevauchement : refusé. Solde insuffisant : signalé ou bloquant, au choix du dossier.
//!
//! ```text
//!   soumettre ─► EnAttenteManager ─ValiderManager─► EnAttenteGestionnaire ─ValiderGestionnaire─► Validee
//!                   │  └ RefuserManager ─► Refusee            │  └ RefuserGestionnaire ─► Refusee   │
//!                   └──────── Annuler ─► Annulee ◄────────────┘                 Annuler (avant le début) ─┘
//! ```

use num_rational::BigRational;
use num_traits::Signed;
use paie_moteur::Nombre;
use paie_referentiel::time::Date;

use crate::calc::sub;
use crate::config::PolitiqueSolde;
use crate::decompte::PeriodeConge;
use crate::erreur::{
    ChevauchementSnafu, ErreurConges, Resultat, SoldeInsuffisantSnafu, TransitionSnafu,
};

/// Rôle de l'acteur d'une transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Le salarié.
    Salarie,
    /// Le manager de l'équipe.
    Manager,
    /// Le gestionnaire de paie du cabinet.
    Gestionnaire,
}

/// Type de congé demandé (maquette 08).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeConge {
    /// Congés payés : décomptés du compteur.
    CongesPayes,
    /// Congé sans solde : sans effet sur le compteur.
    CongeSansSolde,
    /// Absence pour événement familial : sans effet sur le compteur.
    EvenementFamilial,
}

/// État d'une demande.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Etat {
    /// Envoyée, en attente de la décision du manager.
    EnAttenteManager,
    /// Validée par le manager, en attente du gestionnaire.
    EnAttenteGestionnaire,
    /// Validée par le gestionnaire : la paie la reprend.
    Validee,
    /// Refusée, avec le motif.
    Refusee {
        /// Qui a refusé.
        par: Role,
        /// Motif (jamais vide).
        motif: String,
    },
    /// Annulée.
    Annulee {
        /// Qui a annulé.
        par: Role,
    },
}

impl Etat {
    /// Vrai si la demande est dans un état final.
    #[must_use]
    pub fn est_final(&self) -> bool {
        matches!(self, Self::Refusee { .. } | Self::Annulee { .. })
    }

    /// Vrai si la demande compte pour le chevauchement (en attente ou validée).
    #[must_use]
    pub fn est_active(&self) -> bool {
        matches!(
            self,
            Self::EnAttenteManager | Self::EnAttenteGestionnaire | Self::Validee
        )
    }
}

/// Demande de congé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Demande {
    /// Identifiant.
    pub id: u64,
    /// Type de congé.
    pub type_conge: TypeConge,
    /// Période demandée.
    pub periode: PeriodeConge,
    /// Jours décomptés à la soumission (voir [`decompter`](crate::decompter)).
    pub jours: BigRational,
    /// État courant.
    pub etat: Etat,
}

/// Événement du workflow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evenement {
    /// Le manager valide.
    ValiderManager,
    /// Le manager refuse (motif obligatoire).
    RefuserManager {
        /// Motif.
        motif: String,
    },
    /// Le gestionnaire valide.
    ValiderGestionnaire,
    /// Le gestionnaire refuse (motif obligatoire).
    RefuserGestionnaire {
        /// Motif.
        motif: String,
    },
    /// Annulation par le salarié ou le gestionnaire.
    Annuler,
}

/// Ce que la machine à états sait au moment de la transition.
#[derive(Debug, Clone)]
pub struct Contexte<'a> {
    /// Date du jour (paramètre : le noyau n'a pas d'horloge).
    pub date_du_jour: Date,
    /// Choix du dossier pour un solde insuffisant.
    pub politique_solde: PolitiqueSolde,
    /// Solde disponible du salarié, tiré du journal ([`Journal::solde_disponible`](crate::Journal::solde_disponible)).
    pub solde_disponible: BigRational,
    /// Les autres demandes du même salarié (la demande en cours en est exclue par son identifiant).
    pub autres_demandes: &'a [Demande],
}

/// Effet à exécuter par la couche en bordure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effet {
    /// Prévenir le manager qu'une demande l'attend.
    NotifierManager {
        /// Demande.
        demande: u64,
    },
    /// Prévenir le gestionnaire qu'une demande l'attend.
    NotifierGestionnaire {
        /// Demande.
        demande: u64,
    },
    /// Prévenir le salarié de la décision.
    NotifierSalarie {
        /// Demande.
        demande: u64,
    },
    /// Inscrire la prise (journal pour des congés payés, absence pour les autres types).
    EnregistrerPrise {
        /// Demande.
        demande: u64,
        /// Type de congé.
        type_conge: TypeConge,
    },
    /// Annuler la prise précédemment inscrite.
    AnnulerPrise {
        /// Demande.
        demande: u64,
        /// Type de congé.
        type_conge: TypeConge,
    },
}

/// Avertissement non bloquant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Avertissement {
    /// La demande dépasse le solde disponible (politique « signaler »).
    SoldeInsuffisant {
        /// Jours manquants.
        manque: BigRational,
    },
}

/// Résultat d'une transition réussie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    /// La demande après transition.
    pub demande: Demande,
    /// Effets à exécuter, dans l'ordre.
    pub effets: Vec<Effet>,
    /// Avertissements pour le décideur.
    pub avertissements: Vec<Avertissement>,
}

fn refus(raison: impl Into<String>) -> ErreurConges {
    TransitionSnafu {
        raison: raison.into(),
    }
    .build()
}

fn se_chevauchent(a: &PeriodeConge, b: &PeriodeConge) -> bool {
    if a.debut > b.fin || b.debut > a.fin {
        return false;
    }
    // Deux demi-journées complémentaires le même jour (matin / après-midi) ne se chevauchent pas.
    let jointure_ab = a.fin == b.debut && a.demi_fin && b.demi_debut;
    let jointure_ba = b.fin == a.debut && b.demi_fin && a.demi_debut;
    !(jointure_ab || jointure_ba)
}

fn controler_chevauchement(id: u64, periode: &PeriodeConge, autres: &[Demande]) -> Resultat<()> {
    for autre in autres {
        if autre.id != id && autre.etat.est_active() && se_chevauchent(periode, &autre.periode) {
            return ChevauchementSnafu { avec: autre.id }.fail();
        }
    }
    Ok(())
}

fn controler_solde(
    type_conge: TypeConge,
    jours: &BigRational,
    ctx: &Contexte<'_>,
) -> Resultat<Vec<Avertissement>> {
    if type_conge != TypeConge::CongesPayes || *jours <= ctx.solde_disponible {
        return Ok(Vec::new());
    }
    let manque = sub(jours, &ctx.solde_disponible)?;
    match ctx.politique_solde {
        PolitiqueSolde::Bloquer => SoldeInsuffisantSnafu {
            manque: Nombre(manque).canonique(),
        }
        .fail(),
        PolitiqueSolde::Signaler => Ok(vec![Avertissement::SoldeInsuffisant { manque }]),
    }
}

/// Le salarié soumet une demande.
///
/// # Errors
/// Période sans jour décompté, chevauchement avec une demande active, solde insuffisant avec une
/// politique bloquante.
pub fn soumettre(
    id: u64,
    type_conge: TypeConge,
    periode: PeriodeConge,
    jours: BigRational,
    ctx: &Contexte<'_>,
) -> Resultat<Transition> {
    if !jours.is_positive() {
        return Err(refus("la demande ne contient aucun jour décompté"));
    }
    if periode.fin < periode.debut {
        return Err(refus("le dernier jour précède le premier"));
    }
    controler_chevauchement(id, &periode, ctx.autres_demandes)?;
    let avertissements = controler_solde(type_conge, &jours, ctx)?;
    Ok(Transition {
        demande: Demande {
            id,
            type_conge,
            periode,
            jours,
            etat: Etat::EnAttenteManager,
        },
        effets: vec![Effet::NotifierManager { demande: id }],
        avertissements,
    })
}

fn motif_valide(motif: &str) -> Resultat<String> {
    let m = motif.trim();
    if m.is_empty() {
        Err(refus("le motif d'un refus est obligatoire"))
    } else {
        Ok(m.to_owned())
    }
}

/// Applique un événement émis par un acteur.
///
/// Toute transition non prévue est une erreur et ne change rien : un rôle qui n'a pas la main, un
/// état final, une annulation après le début du congé, un refus sans motif.
///
/// # Errors
/// Transition interdite, chevauchement ou solde insuffisant (validation du gestionnaire).
pub fn transition(
    demande: &Demande,
    acteur: Role,
    evenement: &Evenement,
    ctx: &Contexte<'_>,
) -> Resultat<Transition> {
    let id = demande.id;
    let mut suivante = demande.clone();
    let mut effets = Vec::new();
    let mut avertissements = Vec::new();
    match (&demande.etat, evenement) {
        (Etat::EnAttenteManager, Evenement::ValiderManager) if acteur == Role::Manager => {
            suivante.etat = Etat::EnAttenteGestionnaire;
            effets.push(Effet::NotifierGestionnaire { demande: id });
        }
        (Etat::EnAttenteManager, Evenement::RefuserManager { motif })
            if acteur == Role::Manager =>
        {
            suivante.etat = Etat::Refusee {
                par: Role::Manager,
                motif: motif_valide(motif)?,
            };
            effets.push(Effet::NotifierSalarie { demande: id });
        }
        (Etat::EnAttenteGestionnaire, Evenement::ValiderGestionnaire)
            if acteur == Role::Gestionnaire =>
        {
            controler_chevauchement(id, &demande.periode, ctx.autres_demandes)?;
            avertissements = controler_solde(demande.type_conge, &demande.jours, ctx)?;
            suivante.etat = Etat::Validee;
            effets.push(Effet::EnregistrerPrise {
                demande: id,
                type_conge: demande.type_conge,
            });
            effets.push(Effet::NotifierSalarie { demande: id });
        }
        (Etat::EnAttenteGestionnaire, Evenement::RefuserGestionnaire { motif })
            if acteur == Role::Gestionnaire =>
        {
            suivante.etat = Etat::Refusee {
                par: Role::Gestionnaire,
                motif: motif_valide(motif)?,
            };
            effets.push(Effet::NotifierSalarie { demande: id });
        }
        (Etat::EnAttenteManager | Etat::EnAttenteGestionnaire, Evenement::Annuler)
            if matches!(acteur, Role::Salarie | Role::Gestionnaire) =>
        {
            suivante.etat = Etat::Annulee { par: acteur };
        }
        (Etat::Validee, Evenement::Annuler)
            if matches!(acteur, Role::Salarie | Role::Gestionnaire) =>
        {
            if demande.periode.debut <= ctx.date_du_jour {
                return Err(refus(
                    "le congé a commencé : on ne l'annule plus, on le régularise",
                ));
            }
            suivante.etat = Etat::Annulee { par: acteur };
            effets.push(Effet::AnnulerPrise {
                demande: id,
                type_conge: demande.type_conge,
            });
            effets.push(Effet::NotifierGestionnaire { demande: id });
        }
        (etat, evt) => {
            return Err(refus(format!(
                "{evt:?} par {acteur:?} n'est pas possible dans l'état {etat:?}"
            )));
        }
    }
    Ok(Transition {
        demande: suivante,
        effets,
        avertissements,
    })
}
