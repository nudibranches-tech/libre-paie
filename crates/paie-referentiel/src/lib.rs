//! Chargement et interrogation du référentiel de paramètres réglementaires datés.
//!
//! Aucun taux ni plafond ne figure dans le code : ils viennent de ce référentiel
//! (`referentiel/`, format de l'ADR-0009).
//!
//! - [`Referentiel::charge`] lit et valide le référentiel (mêmes règles que
//!   `scripts/verifie-referentiel.py`) ;
//! - [`Referentiel::resoudre`] lit un paramètre « à la date D, tel que connu à l'instant C » ;
//! - [`Instantane`] fige un ensemble de valeurs résolues pour rejouer un bulletin.
//!
//! Le noyau (validation, résolution, empreinte) est pur : il ne lit ni fichier ni horloge.
//! Seule [`Referentiel::charge`] touche au système de fichiers.

mod chargement;
mod decimal;
mod erreur;
mod instantane;
mod modele;
mod resolution;
mod temps;

pub use decimal::{Rationnel, rationnel};
pub use erreur::{ErreurChargement, ErreurInstantane, ErreurResolution, ErreurSurcharges};
pub use instantane::{Empreinte, Instantane};
pub use modele::{
    Annulation, Avis, Cle, Contenu, Entree, Parametre, Portee, Source, Statut, Tranche,
    TypeParametre, Unite, Valeur, Validation,
};
/// Entier exact à précision arbitraire.
pub use num_bigint::BigInt;
pub use resolution::{Referentiel, SansSurcharges, Surcharges, ValeurResolue};
pub use temps::{ErreurInstant, instant_exact};
/// Dates et instants utilisés par l'API publique.
pub use time;
