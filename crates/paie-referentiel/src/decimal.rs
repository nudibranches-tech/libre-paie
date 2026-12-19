//! Nombres du référentiel : rationnels exacts (ADR-0009, révision 2).
//!
//! Deux écritures admises, sous forme de chaîne : un décimal (`-?(0|[1-9][0-9]*)(\.[0-9]{1,12})?`)
//! ou une fraction (`-?(0|[1-9][0-9]*)/[1-9][0-9]*`). L'égalité est numérique et il n'y a pas de
//! limite de magnitude.

use num_bigint::BigInt;
use num_rational::BigRational;

/// Rationnel exact à précision arbitraire (même base que `catala-runtime`).
pub type Rationnel = BigRational;

/// Nombre maximal de décimales de l'écriture décimale.
const DECIMALES_MAX: usize = 12;

fn chiffres(t: &str) -> bool {
    !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit())
}

/// `0` ou une suite de chiffres qui ne commence pas par `0`.
fn naturel(t: &str) -> bool {
    chiffres(t) && (t == "0" || !t.starts_with('0'))
}

/// Taille maximale de la chaîne d'un nombre (ADR-0009, révision 2).
pub(crate) const TAILLE_MAX: usize = 64;

/// Formes admises pour une chaîne numérique.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Forme {
    /// `-?naturel` seulement.
    Entier,
    /// Décimal seulement (bornes de barème).
    Decimal,
    /// Décimal ou fraction `p/q` (valeur d'un paramètre `decimal`, valeur d'une tranche).
    Rationnel,
}

/// Vrai si `s` respecte la grammaire de `forme` et fait au plus 64 caractères.
pub(crate) fn grammaire_valide(s: &str, forme: Forme) -> bool {
    if s.len() > TAILLE_MAX {
        return false;
    }
    let entier = forme == Forme::Entier;
    let corps = s.strip_prefix('-').unwrap_or(s);
    if let Some((p, q)) = corps.split_once('/') {
        return forme == Forme::Rationnel && naturel(p) && naturel(q) && q != "0";
    }
    match corps.split_once('.') {
        None => naturel(corps),
        Some((e, d)) => !entier && naturel(e) && chiffres(d) && d.len() <= DECIMALES_MAX,
    }
}

/// Convertit une chaîne qui respecte la grammaire en rationnel exact ; `None` sinon.
pub(crate) fn vers_rationnel(s: &str, forme: Forme) -> Option<Rationnel> {
    if forme == Forme::Entier || !grammaire_valide(s, forme) {
        return None;
    }
    let (signe, corps) = s.strip_prefix('-').map_or(("", s), |c| ("-", c));
    if let Some((p, q)) = corps.split_once('/') {
        let numerateur: BigInt = format!("{signe}{p}").parse().ok()?;
        return Some(Rationnel::new(numerateur, q.parse().ok()?));
    }
    let (entiere, decimales) = corps.split_once('.').unwrap_or((corps, ""));
    let numerateur: BigInt = format!("{signe}{entiere}{decimales}").parse().ok()?;
    let denominateur = BigInt::from(10_u8).pow(u32::try_from(decimales.len()).ok()?);
    Some(Rationnel::new(numerateur, denominateur))
}

/// Convertit une chaîne qui respecte la grammaire entière en entier exact ; `None` sinon.
pub(crate) fn vers_entier(s: &str) -> Option<BigInt> {
    if !grammaire_valide(s, Forme::Entier) {
        return None;
    }
    s.parse().ok()
}

/// Écriture canonique : fraction irréductible `p/q`, ou `p` si `q` vaut 1 ; zéro s'écrit `0`.
pub(crate) fn canonique(r: &Rationnel) -> String {
    if r.denom() == &BigInt::from(1_u8) {
        r.numer().to_string()
    } else {
        format!("{}/{}", r.numer(), r.denom())
    }
}

/// Convertit une chaîne (décimal ou fraction) en rationnel exact ; `None` si elle ne respecte pas
/// la grammaire de l'ADR-0009.
#[must_use]
pub fn rationnel(s: &str) -> Option<Rationnel> {
    vers_rationnel(s, Forme::Rationnel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grammaire_positive() {
        for s in [
            "0",
            "4075.00",
            "4075",
            "-1.5",
            "0.069",
            "0.123456789012",
            "-0",
            "2/3",
            "-2/3",
            "8150/2",
            "0/5",
        ] {
            assert!(grammaire_valide(s, Forme::Rationnel), "{s}");
        }
        assert!(grammaire_valide("4", Forme::Entier));
    }

    #[test]
    fn grammaire_negative() {
        for s in [
            "01.5",
            ".5",
            "1.",
            "1,5",
            "0.1234567890123",
            "+1",
            "1e3",
            "",
            "-",
            "1\n",
            " 1",
            "1 ",
            "--1",
            "1.-2",
            "٣",
            "1/0",
            "1/",
            "/2",
            "01/2",
            "1/02",
            "1/2/3",
            "1.5/2",
            "1/2.5",
            "2 /3",
        ] {
            assert!(!grammaire_valide(s, Forme::Rationnel), "{s:?}");
        }
        assert!(!grammaire_valide("4.5", Forme::Entier));
        assert!(!grammaire_valide("1/2", Forme::Entier));
    }

    #[test]
    fn egalite_numerique_et_canonique() {
        for s in ["4075.00", "4075", "8150/2", "-0", "0"] {
            assert!(vers_rationnel(s, Forme::Rationnel).is_some());
        }
        assert_eq!(
            vers_rationnel("4075.00", Forme::Rationnel),
            vers_rationnel("8150/2", Forme::Rationnel)
        );
        assert_eq!(
            canonique(&vers_rationnel("8150/2", Forme::Rationnel).unwrap()),
            "4075"
        );
        assert_eq!(
            canonique(&vers_rationnel("-0.0", Forme::Rationnel).unwrap()),
            "0"
        );
        assert_eq!(
            canonique(&vers_rationnel("0.045", Forme::Rationnel).unwrap()),
            "9/200"
        );
        assert_eq!(
            canonique(&vers_rationnel("4/6", Forme::Rationnel).unwrap()),
            "2/3"
        );
        assert_eq!(
            canonique(&vers_rationnel("-4/6", Forme::Rationnel).unwrap()),
            "-2/3"
        );
    }

    #[test]
    fn taille_maximale_de_64_caracteres() {
        let a_64 = "9".repeat(64);
        let a_65 = "9".repeat(65);
        assert!(grammaire_valide(&a_64, Forme::Rationnel));
        assert!(grammaire_valide(&a_64, Forme::Entier));
        assert!(!grammaire_valide(&a_65, Forme::Rationnel));
        assert!(!grammaire_valide(&a_65, Forme::Entier));
        assert!(vers_entier(&a_65).is_none());
        let fraction_65 = format!("{}/{}", "9".repeat(32), "7".repeat(32));
        assert_eq!(fraction_65.len(), 65);
        assert!(!grammaire_valide(&fraction_65, Forme::Rationnel));
        assert_eq!(vers_entier(&a_64).unwrap().to_string(), a_64);
    }

    #[test]
    fn fraction_refusee_pour_les_bornes_decimales() {
        assert!(grammaire_valide("1000.5", Forme::Decimal));
        assert!(!grammaire_valide("1000/3", Forme::Decimal));
        assert!(vers_rationnel("1000/3", Forme::Decimal).is_none());
        assert!(vers_rationnel("1000/3", Forme::Rationnel).is_some());
    }
}
