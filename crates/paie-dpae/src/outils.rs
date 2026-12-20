//! Outils purs : dates `JJMMAAAA`, clé de Luhn, ajout de mois calendaires.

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

/// Année d'une date de naissance `JJMMAAAA` dont le jour ou le mois peut valoir `00` ou `99`
/// (date partiellement inconnue, admise par le type de la rubrique).
#[must_use]
pub(crate) fn annee_naissance(v: &str) -> Option<i32> {
    if v.len() != 8 || !v.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    v.get(4..8)?.parse().ok()
}

/// Date de naissance complète, ou partiellement inconnue (jour ou mois `00` ou `99`) : vrai si la
/// valeur respecte le calendrier, aux exceptions près admises par le cahier sur le jour et le mois.
#[must_use]
pub(crate) fn date_naissance_admise(v: &str) -> bool {
    let (Some(j), Some(m), Some(a)) = (v.get(0..2), v.get(2..4), annee_naissance(v)) else {
        return false;
    };
    let inconnu = |x: &str| x == "00" || x == "99";
    match (inconnu(j), inconnu(m)) {
        (false, false) => date(v).is_some(),
        (_, true) => true,
        (true, false) => m
            .parse::<u8>()
            .ok()
            .and_then(|m| Month::try_from(m).ok())
            .is_some_and(|_| a > 0),
    }
}

/// Clé de Luhn (SIREN sur 9 chiffres, SIRET sur 14 chiffres).
#[must_use]
pub(crate) fn luhn(v: &str) -> bool {
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let mut somme: u32 = 0;
    for (i, b) in v.bytes().rev().enumerate() {
        let c = u32::from(b.saturating_sub(b'0'));
        let d = if !i.is_multiple_of(2) {
            let x = c.saturating_mul(2);
            if x > 9 { x.saturating_sub(9) } else { x }
        } else {
            c
        };
        somme = somme.saturating_add(d);
    }
    somme.is_multiple_of(10)
}

/// `d` plus `mois` mois calendaires ; si le jour n'existe pas dans le mois d'arrivée, dernier jour
/// de ce mois.
#[must_use]
pub(crate) fn plus_mois(d: Date, mois: u8) -> Option<Date> {
    let index = i32::from(u8::from(d.month()))
        .checked_sub(1)?
        .checked_add(i32::from(mois))?;
    let annee = d.year().checked_add(index.div_euclid(12))?;
    let m = Month::try_from(u8::try_from(index.rem_euclid(12).checked_add(1)?).ok()?).ok()?;
    let dernier = m.length(annee);
    Date::from_calendar_date(annee, m, d.day().min(dernier)).ok()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn dpae_outils_luhn() {
        assert!(luhn("999999980"));
        assert!(luhn("99999998000017"));
        assert!(!luhn("999999981"));
        assert!(!luhn("99999998000012"));
        assert!(!luhn(""));
        assert!(!luhn("12A"));
    }

    #[test]
    fn dpae_outils_dates() {
        assert!(date("29022028").is_some());
        assert!(date("29022027").is_none());
        assert!(date("2902202").is_none());
        assert_eq!(ecrire_date(date("05012027").unwrap()), "05012027");
        assert!(date_naissance_admise("00001985"));
        assert!(date_naissance_admise("99991985"));
        assert!(date_naissance_admise("00031985"));
        assert!(!date_naissance_admise("00131985"));
        assert!(!date_naissance_admise("31021985"));
        assert!(date_naissance_admise("28021985"));
    }

    #[test]
    fn dpae_outils_plus_mois() {
        let d = |s| date(s).unwrap();
        assert_eq!(plus_mois(d("31082027"), 6), Some(d("29022028")));
        assert_eq!(plus_mois(d("15012027"), 6), Some(d("15072027")));
        assert_eq!(plus_mois(d("15092027"), 6), Some(d("15032028")));
    }
}
