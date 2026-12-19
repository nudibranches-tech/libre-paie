//! DSN mensuelle P27V01 : catalogue de la norme, format physique, modèle typé, générateur pur et
//! validateur natif (ADR-0005, ADR-0010).
//!
//! - [`norme`] : catalogue chargé depuis `fixtures/dsn/P27V01/` et vérifié.
//! - [`physique`] : lecture (entrée non fiable, fuzzée) et écriture du format §3.4.
//! - [`message`] : arbre des blocs, structure et cardinalités.
//! - [`modele`] : modèle typé de la DSN mensuelle (cardinalités portées par les types).
//! - [`correspondance`] : table sourcée « lignes du bulletin → codes DSN ».
//! - [`generateur`] : bulletins du moteur → fichier DSN, pur et en échec fermé.
//! - [`validation`] : validateur natif ; le rapport liste les contrôles non évalués.
//!
//! Aucune transmission à un organisme : le dépôt est une action humaine (`docs/dsn/depot.md`).

pub mod correspondance;
pub mod generateur;
pub mod message;
pub(crate) mod modele;
pub mod norme;
pub mod physique;
pub mod rapport;
pub mod validation;

pub use correspondance::Correspondance;
pub use generateur::{DsnGeneree, DsnMensuelleEntree, ErreurGeneration, generer};
pub use norme::Norme;
pub use rapport::{Anomalie, Rapport};
pub use validation::{valider, valider_lignes};
