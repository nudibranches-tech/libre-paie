//! Outils de lecture des valeurs pour les contrôles (dates, montants, clés de contrôle).

use paie_referentiel::time::{Date, Month};

/// Lit une date `JJMMAAAA` (calendrier vérifié).
#[must_use]
pub(crate) fn date(v: &str) -> Option<Date> {
    if v.len() != 8 || !v.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let j: u8 = v.get(0..2)?.parse().ok()?;
    let m: u8 = v.get(2..4)?.parse().ok()?;
    let a: i32 = v.get(4..8)?.parse().ok()?;
    Date::from_calendar_date(a, Month::try_from(m).ok()?, j).ok()
}

/// Écrit une date `JJMMAAAA`.
#[must_use]
pub(crate) fn ecrire_date(d: Date) -> String {
    format!("{:02}{:02}{:04}", d.day(), u8::from(d.month()), d.year())
}

/// Vrai si `v` est un nombre décimal `-?chiffres(.chiffres)?`.
#[must_use]
pub(crate) fn numerique(v: &str) -> bool {
    let v = v.strip_prefix('-').unwrap_or(v);
    let (e, d) = v.split_once('.').unwrap_or((v, "0"));
    !e.is_empty()
        && !d.is_empty()
        && e.bytes().all(|b| b.is_ascii_digit())
        && d.bytes().all(|b| b.is_ascii_digit())
}

/// Montant en centimes d'une valeur `-?E.CC` (deux décimales exactement).
#[must_use]
pub(crate) fn centimes(v: &str) -> Option<i128> {
    let (neg, v) = match v.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, v),
    };
    let (e, d) = v.split_once('.')?;
    if e.is_empty()
        || d.len() != 2
        || !e.bytes().all(|b| b.is_ascii_digit())
        || !d.bytes().all(|b| b.is_ascii_digit())
        || e.len() > 30
    {
        return None;
    }
    let e: i128 = e.parse().ok()?;
    let d: i128 = d.parse().ok()?;
    let c = e.checked_mul(100)?.checked_add(d)?;
    if neg { c.checked_neg() } else { Some(c) }
}

/// Clé de Luhn (SIREN sur 9 chiffres, SIRET sur 14 chiffres).
#[must_use]
pub(crate) fn luhn(v: &str) -> bool {
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let mut somme: u32 = 0;
    for (i, b) in v.bytes().rev().enumerate() {
        let mut c = u32::from(b.saturating_sub(b'0'));
        if i % 2 == 1 {
            c = c.saturating_mul(2);
            if c > 9 {
                c = c.saturating_sub(9);
            }
        }
        somme = somme.saturating_add(c);
    }
    somme.is_multiple_of(10)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn dsn_outils_luhn() {
        assert!(luhn("999999980"));
        assert!(!luhn("999999981"));
        assert!(luhn("99999998000017"));
        assert!(!luhn("99999998000018"));
        assert!(!luhn(""));
        assert!(!luhn("12a"));
    }

    #[test]
    fn dsn_outils_dates_et_montants() {
        assert!(date("29022028").is_some());
        assert!(date("29022027").is_none());
        assert_eq!(ecrire_date(date("01012027").unwrap()), "01012027");
        assert_eq!(centimes("3700.00"), Some(370_000));
        assert_eq!(centimes("-0.05"), Some(-5));
        assert_eq!(centimes("3700.0"), None);
        assert_eq!(centimes("37a0.00"), None);
        assert!(numerique("18.17"));
        assert!(!numerique("18."));
    }
}
