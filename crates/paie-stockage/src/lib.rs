//! Accès aux données : PostgreSQL, isolation par tenant, registre chaîné.
//!
//! Aucune donnée n'est accessible hors d'un contexte tenant : toute opération métier
//! passe par une [`TransactionDossier`], ouverte avec un [`ContexteDossier`]. Le
//! contexte est posé dans la transaction (`set_config(..., true)`, c'est-à-dire
//! `SET LOCAL`) sous la forme d'un jeton signé par la [`CleContexte`], que la base vérifie
//! (ADR-0024) ; la RLS PostgreSQL, forcée, filtre chaque table (ADR-0005).
//!
//! Le rôle de connexion est `lp_execution` : ni propriétaire, ni `BYPASSRLS`
//! ([`verifier_role_execution`]). Les migrations sont appliquées par `lp_migrations`
//! ([`appliquer_migrations`]). L'effacement d'un dossier (destruction de sa DEK) passe par
//! [`Administration`], connecté en `lp_administration`, jamais par l'application.

mod administration;
mod chiffrement;
mod contexte;
mod document;
mod erreur;
mod migrations;
mod registre;
mod roles;
mod saisie;
mod schema;
mod sensible;
mod stockage;
mod surcharges;

pub use administration::Administration;
pub use chiffrement::Kek;
pub use contexte::{CleContexte, DUREE_JETON_SECONDES, installer_cle_contexte};
pub use document::{DocumentLu, NatureDocument};
pub use erreur::{ErreurStockage, Resultat};
pub use migrations::{MIGRATIONS, Migration, appliquer_migrations};
pub use registre::{ChaineVerifiee, EMPREINTE_INITIALE, EntreeStockee, empreinte, verifier_chaine};
pub use roles::{
    DECLENCHEURS, DefautAcl, DroitsTable, EtatRole, LISTE_ADMINISTRATION, LISTE_EXECUTION,
    ListeBlanche, PARAMETRES_DEFAUT_ADMIS, POLITIQUES, PolitiqueRelevee, TABLES_AJOUT_SEUL,
    TABLES_METIER, analyser, collecter, verifier_role, verifier_role_administration,
    verifier_role_execution,
};
pub use saisie::{ParametresDossier, ParametresEtablissement};
pub use schema::NomSchema;
pub use sensible::DonneeSensible;
pub use stockage::{
    ContexteDossier, DossierLu, EntreeInscrite, EtablissementLu, NouveauSalarie, SalarieId,
    SalarieLu, Stockage, TransactionDossier, UtilisateurId,
};
pub use surcharges::{
    Avis, NouvelleAnnulation, NouvelleSurcharge, NouvelleValidation, PorteeSurcharge, Source,
    SurchargesDossier, TrancheEcrite, ValeurSurcharge,
};
