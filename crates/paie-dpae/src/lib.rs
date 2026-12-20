//! Déclaration préalable à l'embauche (DPAE) sous la forme du **signalement DPAE de la DSN**
//! (nature de déclaration 10, norme P27V01, cahier technique CT2027.1.3), en **essai** seulement
//! (ADR-0017).
//!
//! - [`Catalogue`] : blocs, rubriques, types et contrôles du signalement, embarqués et vérifiés ;
//! - [`entree`] : données d'embauche, avec un `Debug` masqué pour toute donnée personnelle ;
//! - [`generer`] : données d'embauche → fichier d'essai, pur, relu par le validateur, en échec
//!   fermé ;
//! - [`valider`] : validateur natif d'un fichier (entrée non fiable, fuzzée) ; le rapport liste les
//!   contrôles non évalués ;
//! - [`ParametresDpae`] : délai légal lu dans le référentiel daté.
//!
//! Aucune transmission, aucun appel réseau : l'envoi réel à net-entreprises est une action
//! humaine future.

pub mod catalogue;
pub mod entree;
pub mod generateur;
pub(crate) mod outils;
pub mod rapport;
pub mod validation;

pub use catalogue::{Catalogue, ErreurCatalogue};
pub use generateur::{DpaeEssai, ErreurGeneration, generer};
pub use rapport::{Anomalie, MotifNonEvalue, Origine, Rapport};
pub use validation::droit::{Delai, ErreurParametres, IDENTIFIANT_DELAI, ParametresDpae, delai};
pub use validation::{valider, valider_lignes};
