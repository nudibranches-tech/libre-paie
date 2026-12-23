//! Explication du bulletin par une IA locale, sous garde-fou déterministe (ADR-0006, ADR-0011,
//! ADR-0024).
//!
//! L'IA ne calcule jamais un montant et ne décide de rien. Elle **reformule** les lignes d'un
//! bulletin déjà calculé ; le code garantit le reste :
//!
//! - [`BulletinPseudonymise`] : l'entrée, les lignes imprimées seulement, sans identité ; refus
//!   d'un texte qui ressemble à un NIR, à un IBAN, ou qui contient un nom ;
//! - [`est_sensible`] : liste blanche fermée des lignes qui peuvent entrer dans un prompt ; une
//!   ligne qui révèle un état de santé, ou inconnue, n'a que l'explication déterministe ;
//! - [`garde`] : aucun nombre écrit par le modèle, jetons `{{champ}}` remplacés par le code,
//!   sujets interdits, puis contrôle que chaque nombre du texte final est imprimé sur la ligne ;
//! - [`sans_ia`] : l'explication déterministe (gabarit par ligne, avec ses sources), toujours
//!   disponible, et repli de toute réponse refusée ;
//! - [`Passerelle`] : la passerelle compatible OpenAI de la plateforme d'hébergement, désactivée
//!   par défaut, derrière le port [`LlmBackend`].

mod entree;
mod explication;
pub mod garde;
mod modele;
mod normaliser;
mod passerelle;
mod sensibilite;
#[cfg(test)]
mod tests;

pub use entree::{BulletinPseudonymise, ErreurEntree, LIGNES_MAX, Ligne, Valeur};
pub use explication::{
    Explication, ExplicationLigne, Issue, MENTION_IA, MENTION_SANS_IA, MotifRepli, gabarit, sans_ia,
};
pub use modele::{LlmBackend, ReponseChat, VERSION_GABARIT, expliquer};
pub use passerelle::{
    CleApi, ConfigIa, DELAI_MAX, DELAI_PAR_DEFAUT, Passerelle, TAILLE_MAX, VARIABLES, lire_config,
};
pub use sensibilite::est_sensible;

/// Fonctions d'IA du produit : liste fermée, une fiche de classification chacune
/// (`docs/ia/fiches/<nom>.md`).
pub const FONCTIONS: &[&str] = &["explication-bulletin"];
