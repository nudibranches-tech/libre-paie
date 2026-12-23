//! Congés : demandes, compteurs de congés payés, absences déclarées en DSN.
//!
//! Les règles d'acquisition, de report et d'indemnité viennent de Catala (`paie-regles`) et du
//! référentiel, jamais du code : ce crate les appelle. Il est **pur** : ni horloge, ni E/S ; la
//! date de calcul, les jours fériés, le solde et les autres demandes sont des paramètres.
//! La persistance viendra avec `paie-stockage`.
//!
//! - [`Journal`] : le compteur, un journal de mouvements datés et sourcés (acquisition, prise,
//!   report, perte, régularisation). Un solde se déduit, il ne se saisit jamais.
//! - [`demande`] : la machine à états d'une demande (salarié, manager, gestionnaire).
//! - [`variables_du_mois`] : variables de congés pour `paie-moteur`.
//! - [`absences_dsn`] : liste d'absences pour les blocs 60 et 65 de la DSN.

mod acquisition;
mod calc;
mod catala;
mod config;
mod decompte;
pub mod demande;
mod dsn;
mod erreur;
mod fractionnement;
mod journal;
mod parametres;
mod prise;
mod report;
mod sorties;
mod unite;

pub use acquisition::{
    MoisAcquisition, annees_revolues, droit_du_cumul, droit_du_cumul_avant_arrondi,
    jours_anciennete_syntec, mois_hors_contrat, part_mois_contrat,
};
pub use config::{ConfigConges, Exercice, JourMois, JourSemaine, PolitiqueSolde, UniteJours};
pub use decompte::{PeriodeConge, decompter, decompter_par_mois, jours_decomptes_du_mois};
pub use dsn::{Absence, AbsenceDsn, BlocDsn, MotifAbsence, absences_dsn};
pub use erreur::{ErreurConges, Resultat};
pub use journal::{
    Couverture, CumulMois, Declaration, Journal, Lot, Mouvement, Nature, NouveauMouvement,
    PartReprise, RepriseExercice, Source,
};
pub use parametres::{
    ParametresConges, ParametresEquivalence, ParametresIndemnite, besoins_conges,
    besoins_equivalence, besoins_indemnite, ids,
};
pub use prise::ResultatPrise;
pub use report::{EntreeReport, ResultatReport};
pub use sorties::{
    CongesLot, IndemniteMois, RemunerationsReference, VariablesCongesMois, indemnite,
    maintien_au_prorata, variables_du_mois, variables_du_mois_indemnite,
};
