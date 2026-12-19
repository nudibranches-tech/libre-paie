//! Registre append-only chaîné par dossier.
//!
//! Chaque entrée porte `prev_hash` (l'empreinte de la précédente, 32 octets nuls pour
//! la première) et `hash`, l'empreinte SHA-256 de l'encodage v1 ci-dessous. Le même
//! calcul est fait en SQL (`registre_empreinte`), qui refuse à l'insertion une
//! entrée mal chaînée ; [`verifier_chaine`] le refait à la lecture et localise une
//! altération.
//!
//! Encodage v1 (entiers en gros-boutiste) :
//! `"libre-paie/registre/v1" | dossier (16 o) | sequence (i64) | len(nature) (i32)
//! | nature | enregistre_le en µs Unix (i64) | len(contenu) (i32) | contenu chiffré
//! | prev_hash (32 o)`.
//!
//! Limite : la chaîne ne détecte pas la suppression des dernières entrées. Il faut
//! ancrer la tête hors de la base (non fait, voir le README).

use paie_types::DossierId;
use sha2::{Digest, Sha256};
use snafu::{OptionExt, ensure};

use crate::erreur::{HorsBornesSnafu, Resultat, RuptureChaineSnafu};

/// Empreinte précédant la première entrée.
pub const EMPREINTE_INITIALE: [u8; 32] = [0; 32];

/// Empreinte v1 d'une entrée.
///
/// # Errors
/// Une longueur dépasse `i32::MAX`.
pub fn empreinte(
    dossier: DossierId,
    sequence: i64,
    nature: &str,
    enregistre_le_us: i64,
    contenu: &[u8],
    prev_hash: &[u8; 32],
) -> Resultat<[u8; 32]> {
    let len_nature = i32::try_from(nature.len())
        .ok()
        .context(HorsBornesSnafu { quoi: "nature" })?;
    let len_contenu = i32::try_from(contenu.len())
        .ok()
        .context(HorsBornesSnafu { quoi: "contenu" })?;
    let mut h = Sha256::new();
    h.update(b"libre-paie/registre/v1");
    h.update(dossier.octets());
    h.update(sequence.to_be_bytes());
    h.update(len_nature.to_be_bytes());
    h.update(nature.as_bytes());
    h.update(enregistre_le_us.to_be_bytes());
    h.update(len_contenu.to_be_bytes());
    h.update(contenu);
    h.update(prev_hash);
    Ok(h.finalize().into())
}

/// Une entrée telle que stockée (contenu chiffré).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntreeStockee {
    /// Rang dans la chaîne du dossier, à partir de 1.
    pub sequence: i64,
    /// Nature de l'entrée (`bulletin`, `dsn`, `levee_blocage`…).
    pub nature: String,
    /// Horodatage d'enregistrement, en microsecondes Unix.
    pub enregistre_le_us: i64,
    /// Contenu chiffré par la clé du dossier.
    pub contenu_chiffre: Vec<u8>,
    /// Empreinte de l'entrée précédente.
    pub prev_hash: Vec<u8>,
    /// Empreinte de cette entrée.
    pub hash: Vec<u8>,
}

/// Résultat d'une vérification réussie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChaineVerifiee {
    /// Nombre d'entrées.
    pub longueur: i64,
    /// Empreinte de la dernière entrée (à ancrer hors de la base).
    pub tete: [u8; 32],
}

/// Vérifie une chaîne complète, triée par séquence croissante. Fonction pure.
///
/// # Errors
/// [`crate::ErreurStockage::RuptureChaine`] avec la première entrée fautive : trou de
/// séquence, `prev_hash` qui ne suit pas, ou `hash` qui ne correspond pas au contenu.
pub fn verifier_chaine(dossier: DossierId, entrees: &[EntreeStockee]) -> Resultat<ChaineVerifiee> {
    let mut precedent = EMPREINTE_INITIALE;
    let mut attendue: i64 = 1;
    for e in entrees {
        ensure!(
            e.sequence == attendue,
            RuptureChaineSnafu { sequence: attendue }
        );
        ensure!(
            e.prev_hash == precedent,
            RuptureChaineSnafu {
                sequence: e.sequence
            }
        );
        let calcule = empreinte(
            dossier,
            e.sequence,
            &e.nature,
            e.enregistre_le_us,
            &e.contenu_chiffre,
            &precedent,
        )?;
        ensure!(
            e.hash == calcule,
            RuptureChaineSnafu {
                sequence: e.sequence
            }
        );
        precedent = calcule;
        attendue = attendue
            .checked_add(1)
            .context(HorsBornesSnafu { quoi: "séquence" })?;
    }
    Ok(ChaineVerifiee {
        longueur: attendue.saturating_sub(1),
        tete: precedent,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chaine(n: i64) -> Vec<EntreeStockee> {
        let d = DossierId::depuis_octets([1; 16]);
        let mut prev = EMPREINTE_INITIALE;
        (1..=n)
            .map(|s| {
                let contenu = vec![u8::try_from(s).unwrap(); 4];
                let us = s.checked_mul(1_000).unwrap();
                let hash = empreinte(d, s, "bulletin", us, &contenu, &prev).unwrap();
                let e = EntreeStockee {
                    sequence: s,
                    nature: "bulletin".into(),
                    enregistre_le_us: us,
                    contenu_chiffre: contenu,
                    prev_hash: prev.to_vec(),
                    hash: hash.to_vec(),
                };
                prev = hash;
                e
            })
            .collect()
    }

    #[test]
    fn chaine_intacte() {
        let d = DossierId::depuis_octets([1; 16]);
        let v = verifier_chaine(d, &chaine(3)).unwrap();
        assert_eq!(v.longueur, 3);
        assert_eq!(verifier_chaine(d, &[]).unwrap().longueur, 0);
    }

    #[test]
    fn alterations_localisees() {
        let d = DossierId::depuis_octets([1; 16]);
        let rupture = |c: &[EntreeStockee]| match verifier_chaine(d, c) {
            Err(crate::ErreurStockage::RuptureChaine { sequence }) => sequence,
            autre => panic!("rupture attendue : {autre:?}"),
        };
        let mut c = chaine(3);
        c[1].contenu_chiffre[0] ^= 1;
        assert_eq!(rupture(&c), 2);

        let mut c = chaine(3);
        c.remove(1);
        assert_eq!(rupture(&c), 2);

        // Entrée 2 réécrite avec une empreinte recalculée : la 3 ne suit plus.
        let mut c = chaine(3);
        c[1].contenu_chiffre[0] ^= 1;
        let prev: [u8; 32] = c[1].prev_hash.clone().try_into().unwrap();
        c[1].hash = empreinte(d, 2, "bulletin", 2_000, &c[1].contenu_chiffre, &prev)
            .unwrap()
            .to_vec();
        assert_eq!(rupture(&c), 3);

        // Même chaîne, autre dossier : tout est faux dès la première entrée.
        let autre = DossierId::depuis_octets([2; 16]);
        assert!(verifier_chaine(autre, &chaine(1)).is_err());
    }
}
