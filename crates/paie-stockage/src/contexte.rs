//! Contexte de dossier signé, vérifié par la base (ADR-0024).
//!
//! L'application pose, dans chaque transaction, un seul paramètre `lp.contexte` : un jeton
//! signé en HMAC-SHA256 par la **clé de contexte**.
//!
//! ```text
//! v1:<utilisateur>:<dossier, ou vide>:<pid du processus serveur>:<expiration Unix>:<signature>
//! ```
//!
//! La base vérifie ce jeton dans `contexte_verifie()`, fonction `SECURITY DEFINER` : la clé y
//! est rangée dans une table que `lp_execution` ne peut pas lire. Une session `lp_execution`
//! compromise peut toujours poser `lp.contexte`, mais sans la clé elle ne fabrique aucun jeton
//! valide ; un jeton capturé ne sert que dans sa propre session serveur et jusqu'à son
//! expiration.
//!
//! La clé de contexte est distincte de la KEK. Elle est lue dans un fichier
//! (`LIBRE_PAIE_CLE_CONTEXTE_FILE`), aux mêmes règles que la KEK, et installée en base par le
//! rôle des migrations ([`installer_cle_contexte`]).

use std::fmt;
use std::path::Path;

use paie_types::DossierId;
use sha2::{Digest, Sha256};
use snafu::ResultExt;
use sqlx::{Connection, PgConnection};
use zeroize::Zeroizing;

use crate::chiffrement::{TAILLE_CLE, cle_depuis_hex, lire_cle_fichier};
use crate::erreur::{BaseSnafu, Resultat};
use crate::schema::NomSchema;
use crate::stockage::UtilisateurId;

/// Nom de la clé de contexte dans les messages d'erreur.
const QUOI: &str = "clé de contexte";

/// Taille d'un bloc de SHA-256 (RFC 2104 : la clé est complétée à cette taille).
const BLOC: usize = 64;

/// Durée de validité d'un jeton, en secondes (constante technique de sécurité, non réglementaire). La base la compare à l'heure de début de la
/// transaction : un jeton reste valable pendant toute la transaction qui l'a posé. Elle borne la
/// réutilisation d'un jeton capturé, et tolère un décalage d'horloge de même ampleur entre
/// l'application et la base.
pub const DUREE_JETON_SECONDES: i64 = 5 * 60;

/// Version du format de jeton.
const VERSION: &str = "v1";

/// Clé de contexte (256 bits). Jamais affichée ; effacée de la mémoire à la libération.
pub struct CleContexte {
    cle: Zeroizing<[u8; TAILLE_CLE]>,
}

impl fmt::Debug for CleContexte {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CleContexte(<masquée>)")
    }
}

impl CleContexte {
    /// Construit la clé à partir de ses 32 octets. L'appelant reste responsable d'effacer sa
    /// propre copie.
    #[must_use]
    pub fn depuis_octets(octets: &[u8; TAILLE_CLE]) -> Self {
        let mut cle = Zeroizing::new([0_u8; TAILLE_CLE]);
        cle.copy_from_slice(octets);
        Self { cle }
    }

    /// Lit la clé dans un fichier, aux règles de [`crate::Kek::depuis_fichier`] : 64 chiffres
    /// hexadécimaux, fichier ordinaire en mode `0400` ou `0600`, lecture bornée.
    ///
    /// # Errors
    /// Fichier illisible, trop ouvert ou mal formé.
    pub fn depuis_fichier(chemin: &Path) -> Resultat<Self> {
        Ok(Self {
            cle: lire_cle_fichier(chemin, QUOI)?,
        })
    }

    /// Lit la clé écrite en 64 chiffres hexadécimaux (au plus un saut de ligne final).
    ///
    /// # Errors
    /// [`crate::ErreurStockage::KekFormat`] si le texte n'a pas cette forme.
    pub fn depuis_hex(texte: &str) -> Resultat<Self> {
        Ok(Self {
            cle: cle_depuis_hex(texte, QUOI)?,
        })
    }

    /// Jeton de contexte signé : `utilisateur`, `dossier` (aucun pour un contexte d'utilisateur
    /// seul), `pid` du processus serveur PostgreSQL de la session, `expiration` en secondes
    /// Unix. Fonction pure.
    #[must_use]
    pub fn jeton(
        &self,
        utilisateur: UtilisateurId,
        dossier: Option<DossierId>,
        pid: i32,
        expiration: i64,
    ) -> String {
        let dossier = dossier
            .map(|d| uuid::Uuid::from_bytes(d.octets()).hyphenated().to_string())
            .unwrap_or_default();
        let corps = format!("{VERSION}:{utilisateur}:{dossier}:{pid}:{expiration}");
        let signature = hmac_sha256(&self.cle, corps.as_bytes());
        format!("{corps}:{}", hex_minuscule(&signature))
    }
}

/// HMAC-SHA256 (RFC 2104) d'une clé de 32 octets : `H((K ⊕ opad) ‖ H((K ⊕ ipad) ‖ m))`, la clé
/// complétée par des zéros à 64 octets. La base fait le même calcul dans `contexte_verifie()`.
pub(crate) fn hmac_sha256(cle: &[u8; TAILLE_CLE], message: &[u8]) -> [u8; 32] {
    let mut interne = Zeroizing::new([0x36_u8; BLOC]);
    let mut externe = Zeroizing::new([0x5c_u8; BLOC]);
    for ((i, e), k) in interne.iter_mut().zip(externe.iter_mut()).zip(cle.iter()) {
        *i ^= k;
        *e ^= k;
    }
    let mut h = Sha256::new();
    h.update(interne.as_slice());
    h.update(message);
    let empreinte_interne = h.finalize();
    let mut h = Sha256::new();
    h.update(externe.as_slice());
    h.update(empreinte_interne);
    h.finalize().into()
}

fn hex_minuscule(octets: &[u8]) -> String {
    use fmt::Write as _;
    let mut s = String::with_capacity(octets.len().saturating_mul(2));
    for o in octets {
        let _ = write!(s, "{o:02x}");
    }
    s
}

/// Installe (ou remplace) la clé de contexte dans le schéma `schema`. Connecté en
/// `lp_migrations` seulement, après [`crate::appliquer_migrations`] : la fonction
/// `installer_cle_contexte` n'est exécutable par aucun autre rôle.
///
/// Après un remplacement, les jetons signés par l'ancienne clé sont refusés : les serveurs
/// doivent redémarrer avec la nouvelle.
///
/// # Errors
/// Rôle non conforme (autre que `lp_migrations`, superutilisateur ou `BYPASSRLS`), base.
pub async fn installer_cle_contexte(
    conn: &mut PgConnection,
    schema: &NomSchema,
    cle: &CleContexte,
) -> Resultat<()> {
    crate::migrations::verifier_role_migrations(conn).await?;
    let mut tx = conn.begin().await.context(BaseSnafu)?;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "SET LOCAL search_path = {}",
        schema.search_path()
    )))
    .execute(&mut *tx)
    .await
    .context(BaseSnafu)?;
    sqlx::query("SELECT installer_cle_contexte($1)")
        .bind(cle.cle.as_slice())
        .execute(&mut *tx)
        .await
        .context(BaseSnafu)?;
    tx.commit().await.context(BaseSnafu)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn octets_hex(texte: &str) -> Vec<u8> {
        texte
            .as_bytes()
            .chunks(2)
            .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
            .collect()
    }

    /// Vecteurs de la RFC 4231 dont la clé tient en 32 octets (cas 1, 2 et 3), la clé complétée
    /// par des zéros à 32 octets : HMAC complète déjà la clé par des zéros à 64 octets, donc le
    /// résultat est celui de la RFC.
    #[test]
    fn hmac_vecteurs_rfc_4231() {
        let cas: [(&[u8], Vec<u8>, &str); 3] = [
            (
                &[0x0b; 20],
                b"Hi There".to_vec(),
                "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
            ),
            (
                b"Jefe",
                b"what do ya want for nothing?".to_vec(),
                "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
            ),
            (
                &[0xaa; 20],
                vec![0xdd; 50],
                "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe",
            ),
        ];
        for (cle, message, attendu) in cas {
            let mut k = [0_u8; 32];
            k[..cle.len()].copy_from_slice(cle);
            assert_eq!(hmac_sha256(&k, &message).to_vec(), octets_hex(attendu));
        }
    }

    #[test]
    fn jeton_forme_et_signature() {
        let cle = CleContexte::depuis_octets(&[7; 32]);
        let u = UtilisateurId::depuis_octets([1; 16]);
        let d = DossierId::depuis_octets([2; 16]);
        let jeton = cle.jeton(u, Some(d), 4242, 1_800_000_000);
        let (corps, signature) = jeton.rsplit_once(':').unwrap();
        assert_eq!(
            corps,
            "v1:01010101-0101-0101-0101-010101010101:02020202-0202-0202-0202-020202020202:4242:1800000000"
        );
        assert_eq!(
            signature,
            hex_minuscule(&hmac_sha256(&[7; 32], corps.as_bytes()))
        );
        assert_eq!(signature.len(), 64);
        let seul = cle.jeton(u, None, 4242, 1_800_000_000);
        assert!(seul.starts_with("v1:01010101-0101-0101-0101-010101010101::4242:"));
        assert_ne!(
            CleContexte::depuis_octets(&[8; 32]).jeton(u, Some(d), 4242, 1_800_000_000),
            jeton
        );
    }

    #[test]
    fn cle_jamais_affichee_et_format() {
        let cle = CleContexte::depuis_hex(&"ab".repeat(32)).unwrap();
        assert_eq!(format!("{cle:?}"), "CleContexte(<masquée>)");
        assert!(matches!(
            CleContexte::depuis_hex("ab"),
            Err(crate::ErreurStockage::KekFormat { quoi: QUOI })
        ));
        assert_eq!(
            CleContexte::depuis_hex("zz").unwrap_err().to_string(),
            "clé de contexte mal formée : 64 chiffres hexadécimaux attendus"
        );
    }
}
