//! Types de base gelés du domaine de la paie : montants, identifiants de tenant, période.
//!
//! Contrat gelé : toute modification passe par une révision numérotée (voir ADR-0008).
//! Aucune opération ne panique et aucun flottant n'est utilisé : les dépassements
//! sont des erreurs.

//! # Les identifiants ne se confondent pas
//!
//! Un `CabinetId` ne peut pas servir de `DossierId` : le compilateur le refuse.
//!
//! ```compile_fail
//! use paie_types::{CabinetId, DossierId};
//! fn lire_dossier(_: DossierId) {}
//! lire_dossier(CabinetId::depuis_octets([0; 16]));
//! ```
//!
//! Cette protection ne vaut qu'en Rust. À la frontière JSON ou SQL, un UUID se lit
//! comme n'importe quel identifiant : l'étanchéité repose sur la RLS (ADR-0005).

mod erreur;
mod identifiants;
mod montant;
mod periode;

pub use erreur::ErreurTypes;
pub use identifiants::{CabinetId, DossierId, EtablissementId};
pub use montant::{ModeArrondi, Montant};
pub use periode::Periode;
