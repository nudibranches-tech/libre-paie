//! Bulletin **scellé** : la sortie du moteur liée à ses entrées, avec son statut d'émissibilité.
//!
//! Seul ce module (donc seul `paie-moteur`) construit un [`BulletinScelle`] : les champs sont
//! privés, il n'a ni constructeur public, ni setter, ni `Deserialize`, ni `Default`. Un
//! consommateur (rendu du bulletin, DSN) ne reçoit que des références en lecture : il ne peut ni
//! passer pour émissible une paie qui ne l'est pas, ni greffer le contenu d'une paie sur les
//! entrées d'une autre.
//!
//! # Ce que le sceau garantit
//! - l'émissibilité est **recalculée à la construction** : émissible si et seulement si le calcul
//!   n'a donné aucun motif, qu'aucune valeur `non_validee` du référentiel n'a servi, et que
//!   l'empreinte des entrées du bulletin est celle des entrées scellées ;
//! - l'empreinte du sceau couvre les entrées, le bulletin, le statut et les motifs
//!   ([`BulletinScelle::verifier`]).
//!
//! # Ce qu'il ne garantit pas
//! Un code qui contrôle le processus (mémoire, `unsafe`, désérialisation maison) n'est pas arrêté :
//! le sceau protège contre l'API publique, pas contre un attaquant dans le processus.
//!
//! ```compile_fail,E0451
//! // Construction directe : les champs sont privés.
//! let _ = paie_moteur::BulletinScelle { emissible: true };
//! ```
//!
//! ```compile_fail,E0594
//! // Aucune écriture à travers l'accès en lecture.
//! fn f(s: &paie_moteur::BulletinScelle) {
//!     s.bulletin().emissible = true;
//! }
//! ```
//!
//! ```compile_fail,E0616
//! // Le statut d'émissibilité n'est pas un champ accessible.
//! fn f(s: &paie_moteur::BulletinScelle) -> bool {
//!     s.emissible
//! }
//! ```
//!
//! ```compile_fail,E0599
//! // Aucun setter.
//! fn f(s: &mut paie_moteur::BulletinScelle) {
//!     s.set_emissible(true);
//! }
//! ```

use paie_referentiel::Instantane;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::bulletin::Bulletin;
use crate::calcul::{calculer, empreinte_entrees};
use crate::entrees::EntreesBulletin;
use crate::erreur::Resultat;

/// Sortie du moteur scellée : entrées, bulletin, statut d'émissibilité et motifs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulletinScelle {
    entrees: EntreesBulletin,
    bulletin: Bulletin,
    emissible: bool,
    motifs: Vec<String>,
    empreinte: String,
}

#[derive(Serialize)]
struct Contenu<'a> {
    entrees: &'a EntreesBulletin,
    bulletin: &'a Bulletin,
    emissible: bool,
    motifs: &'a [String],
}

fn empreinte_du_contenu(c: &Contenu<'_>) -> String {
    // La sérialisation d'un contenu en mémoire n'échoue pas ; un échec donnerait une empreinte vide,
    // que `verifier` refuse.
    let octets = serde_json::to_vec(c).unwrap_or_default();
    if octets.is_empty() {
        return String::new();
    }
    Sha256::digest(&octets)
        .iter()
        .map(|o| format!("{o:02x}"))
        .collect()
}

impl BulletinScelle {
    fn sceller(entrees: EntreesBulletin, bulletin: Bulletin) -> Resultat<Self> {
        let mut motifs = bulletin.motifs_non_emissible.clone();
        if !bulletin.valeurs_non_validees.is_empty()
            && !motifs.iter().any(|m| m.contains("non validée(s)"))
        {
            motifs.push(format!(
                "{} valeur(s) du référentiel non validée(s) utilisée(s) (ADR-0007)",
                bulletin.valeurs_non_validees.len()
            ));
        }
        if bulletin.rejeu.empreinte_entrees != empreinte_entrees(&entrees)? {
            motifs.push(
                "l'empreinte des entrées du bulletin n'est pas celle des entrées scellées"
                    .to_owned(),
            );
        }
        if !bulletin.emissible && motifs.is_empty() {
            motifs.push(
                "le calcul a marqué le bulletin non émissible sans donner de motif".to_owned(),
            );
        }
        motifs.dedup();
        let emissible = motifs.is_empty();
        let empreinte = empreinte_du_contenu(&Contenu {
            entrees: &entrees,
            bulletin: &bulletin,
            emissible,
            motifs: &motifs,
        });
        Ok(Self {
            entrees,
            bulletin,
            emissible,
            motifs,
            empreinte,
        })
    }

    /// Entrées du calcul.
    #[must_use]
    pub fn entrees(&self) -> &EntreesBulletin {
        &self.entrees
    }

    /// Sortie du calcul, en lecture seule.
    #[must_use]
    pub fn bulletin(&self) -> &Bulletin {
        &self.bulletin
    }

    /// Le bulletin peut-il être émis ? Faux dès qu'un motif existe.
    #[must_use]
    pub fn emissible(&self) -> bool {
        self.emissible
    }

    /// Motifs de non-émissibilité (vide si émissible).
    #[must_use]
    pub fn motifs(&self) -> &[String] {
        &self.motifs
    }

    /// SHA-256 (hexadécimal) des entrées, du bulletin, du statut et des motifs.
    #[must_use]
    pub fn empreinte(&self) -> &str {
        &self.empreinte
    }

    /// Recalcule l'empreinte et la compare à celle du sceau.
    #[must_use]
    pub fn verifier(&self) -> bool {
        !self.empreinte.is_empty()
            && self.empreinte
                == empreinte_du_contenu(&Contenu {
                    entrees: &self.entrees,
                    bulletin: &self.bulletin,
                    emissible: self.emissible,
                    motifs: &self.motifs,
                })
    }
}

/// Comme [`calculer`], mais rend le bulletin scellé avec ses entrées.
///
/// # Errors
/// Mêmes erreurs que [`calculer`].
pub fn calculer_scelle(e: &EntreesBulletin, instantane: &Instantane) -> Resultat<BulletinScelle> {
    let bulletin = calculer(e, instantane)?;
    BulletinScelle::sceller(e.clone(), bulletin)
}
