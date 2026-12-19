//! Aléa et empreintes : identifiants de session, `state`, `nonce`, vérificateur PKCE, jeton CSRF.
//!
//! Tout l'aléa vient de `ring::rand::SystemRandom` (aléa du système). Les secrets ne sont jamais
//! comparés directement : on compare leurs empreintes SHA-256, en temps constant.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::digest::{SHA256, digest};
use ring::rand::{SecureRandom, SystemRandom};
use snafu::Snafu;

/// L'aléa du système est indisponible : on refuse (échec fermé).
#[derive(Debug, Snafu)]
#[snafu(display("aléa du système indisponible"))]
pub(crate) struct AleaIndisponible;

/// Empreinte SHA-256 d'une valeur secrète : clé des tables de sessions et de flux.
pub(crate) type Empreinte = [u8; 32];

/// Jeton aléatoire de 256 bits, encodé en base64url sans remplissage (43 caractères).
pub(crate) fn jeton() -> Result<String, AleaIndisponible> {
    let mut octets = [0_u8; 32];
    SystemRandom::new()
        .fill(&mut octets)
        .map_err(|_| AleaIndisponible)?;
    Ok(URL_SAFE_NO_PAD.encode(octets))
}

/// Empreinte SHA-256 de `valeur`.
pub(crate) fn empreinte(valeur: &str) -> Empreinte {
    let mut e = [0_u8; 32];
    e.copy_from_slice(digest(&SHA256, valeur.as_bytes()).as_ref());
    e
}

/// Défi PKCE `S256` : base64url(SHA-256(vérificateur)) (RFC 7636, § 4.2).
pub(crate) fn defi_pkce(verificateur: &str) -> String {
    URL_SAFE_NO_PAD.encode(empreinte(verificateur))
}

/// Égalité de deux secrets, en temps constant sur leurs empreintes.
pub(crate) fn egaux(a: &str, b: &str) -> bool {
    let (x, y) = (empreinte(a), empreinte(b));
    x.iter()
        .zip(y.iter())
        .fold(0_u8, |acc, (p, q)| acc | (p ^ q))
        == 0
}

/// Empreinte courte et publiable d'un identifiant (16 caractères hexadécimaux), pour le journal :
/// elle permet de rapprocher deux événements sans y écrire l'identifiant.
pub(crate) fn empreinte_courte(valeur: &str) -> String {
    empreinte(valeur)
        .iter()
        .take(8)
        .map(|o| format!("{o:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    /// Vecteur de l'annexe B de la RFC 7636.
    #[test]
    fn defi_pkce_vecteur_rfc7636() {
        assert_eq!(
            defi_pkce("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn jetons_distincts_et_longs() {
        let (a, b) = (jeton().unwrap(), jeton().unwrap());
        assert_ne!(a, b);
        assert_eq!(a.len(), 43);
        assert!(egaux(&a, &a.clone()));
        assert!(!egaux(&a, &b));
        assert_eq!(empreinte_courte("x").len(), 16);
    }
}
