//! Production du bulletin de paie clarifié à partir du résultat du moteur.
//!
//! Le bulletin est une **projection** de la sortie de `paie-moteur` vers le modèle de l'article 1er
//! de l'arrêté du 25/02/2016 modifié (regroupements, libellés, ordre) : il ne recalcule aucun
//! montant, il recoupe les totaux et refuse un écart.
//!
//! - [`produire`] : sortie du moteur + [`Mentions`] (identité, paiement, heures, congés) →
//!   [`BulletinClarifie`].
//! - [`BulletinClarifie::html`] : rendu HTML sobre, sans JavaScript, avec la justification
//!   dépliable (`<details>`) jusqu'à l'article.
//! - [`BulletinClarifie::pdf`] : rendu PDF déterministe en pur Rust (mêmes entrées, mêmes octets).
//! - [`BulletinClarifie::lignes_explicables`] : les lignes telles qu'imprimées, avec leurs
//!   sources, matière de l'explication du bulletin (sans aucune donnée d'identité).
//! - **Échec fermé** : un bulletin que le moteur déclare non émissible (ou dont une ligne du modèle
//!   ne peut pas être produite) porte, dans **tous** ses rendus, le filigrane
//!   « NON ÉMISSIBLE — pour contrôle » et la liste des motifs. Aucune fonction ne rend sans lui.

mod document;
mod erreur;
mod explicable;
mod format;
mod html;
mod libelles;
mod mentions;
mod modele;
mod pdf;
mod projection;
mod sources;
#[cfg(test)]
mod tests;
#[cfg(test)]
extern crate self as paie_bulletin;

pub use document::MENTIONS_FINALES;
pub use erreur::{ErreurBulletin, Resultat};
pub use explicable::{LigneExplicable, ValeurAffichee};
pub use libelles::LIBELLES_IMPOSES;
pub use mentions::{
    Classification, ConventionCollective, Employeur, EtablissementMentions, IdentiteSalarie,
    Mentions, PeriodeConge,
};
pub use modele::{
    BulletinClarifie, Composant, Conge, Convention, Emissibilite, Entete, Forfait,
    GroupeCotisations, LigneCotisation, LigneDiverse, LigneHeures, LigneRemuneration,
    MontantEtCumul, PrelevementSource, Totaux, Tracabilite,
};
pub use projection::produire;
pub use sources::{Mention, Source};

/// Texte du filigrane des bulletins non émissibles.
pub const FILIGRANE: &str = "NON ÉMISSIBLE — pour contrôle";

impl BulletinClarifie {
    /// Rendu HTML (sans JavaScript, justification dépliable). Un bulletin non émissible porte le
    /// filigrane et la liste des motifs : il n'existe pas de rendu sans eux.
    ///
    /// # Errors
    /// [`ErreurBulletin`] si le contenu ne peut pas être écrit.
    pub fn html(&self) -> Resultat<String> {
        Ok(html::rendre(&document::construire(self)?))
    }

    /// Rendu PDF déterministe (mêmes entrées, mêmes octets). Un bulletin non émissible porte le
    /// filigrane sur chaque page et la liste des motifs en tête de la première.
    ///
    /// # Errors
    /// [`ErreurBulletin::CaractereNonPrisEnCharge`] si un texte sort du jeu WinAnsi des polices
    /// standard du PDF.
    pub fn pdf(&self) -> Resultat<Vec<u8>> {
        pdf::rendre(&document::construire(self)?)
    }
}
