//! Dates et durées, traduction de la bibliothèque `dates_calc` de Catala.
//!
//! Les règles d'arrondi des mois ambigus (31 janvier + 1 mois) sont celles de
//! `runtimes/ocaml/dates_calc/dates_calc.ml` : arrondi vers le bas (dernier
//! jour du mois), vers le haut (premier jour du mois suivant) ou erreur.

use std::cmp::Ordering;
use std::fmt;

use crate::error::{Error, ErrorKind, Result};
use crate::position::SourcePosition;

/// Date valide du calendrier grégorien.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i64,
    month: i64,
    day: i64,
}

/// Durée : un nombre quelconque d'années, de mois et de jours, non normalisé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Duration {
    /// Années.
    pub years: i64,
    /// Mois.
    pub months: i64,
    /// Jours.
    pub days: i64,
}

/// Mode d'arrondi d'une addition entre une date et une durée en mois.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateRounding {
    /// Premier jour du mois suivant.
    RoundUp,
    /// Dernier jour du mois.
    RoundDown,
    /// Erreur si le résultat est ambigu.
    AbortOnRound,
}

/// Erreurs internes du calcul de dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DateCalcError {
    InvalidDate,
    Ambiguous,
    Overflow,
}

type DResult<T> = std::result::Result<T, DateCalcError>;

/// Teste si une année est bissextile.
pub fn is_leap_year(year: i64) -> bool {
    year % 400 == 0 || (year % 4 == 0 && year % 100 != 0)
}

fn days_in_month(month: i64, leap: bool) -> DResult<i64> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Ok(31),
        4 | 6 | 9 | 11 => Ok(30),
        2 => Ok(if leap { 29 } else { 28 }),
        _ => Err(DateCalcError::InvalidDate),
    }
}

fn dim(year: i64, month: i64) -> DResult<i64> {
    days_in_month(month, is_leap_year(year))
}

fn is_valid(year: i64, month: i64, day: i64) -> bool {
    match dim(year, month) {
        Ok(n) => day >= 1 && day <= n,
        Err(_) => false,
    }
}

fn add_months_to_first_of_month(year: i64, month: i64, months: i64) -> DResult<(i64, i64)> {
    let total = month
        .checked_sub(1)
        .and_then(|m| m.checked_add(months))
        .ok_or(DateCalcError::Overflow)?;
    let y = year
        .checked_add(total.div_euclid(12))
        .ok_or(DateCalcError::Overflow)?;
    Ok((y, total.rem_euclid(12) + 1))
}

impl Date {
    /// Construit une date, ou `None` si elle n'existe pas.
    pub fn from_ymd(year: i64, month: i64, day: i64) -> Option<Date> {
        if is_valid(year, month, day) {
            Some(Date { year, month, day })
        } else {
            None
        }
    }

    /// Construit une date littérale déjà validée par le compilateur Catala.
    ///
    /// Une date invalide donne une erreur `DateError` à la position fournie.
    pub fn literal(year: i64, month: i64, day: i64, pos: SourcePosition) -> Result<Date> {
        Date::from_ymd(year, month, day).ok_or_else(|| {
            Error::new(
                ErrorKind::DateError("invalid date".to_owned()),
                vec![pos],
                None,
            )
        })
    }

    /// Année.
    pub fn year(&self) -> i64 {
        self.year
    }

    /// Mois (1 à 12).
    pub fn month(&self) -> i64 {
        self.month
    }

    /// Jour du mois (1 à 31).
    pub fn day(&self) -> i64 {
        self.day
    }

    /// Premier jour du mois de la date.
    pub fn first_day_of_month(&self) -> Date {
        Date { day: 1, ..*self }
    }

    /// Dernier jour du mois de la date.
    pub fn last_day_of_month(&self) -> Date {
        let day = dim(self.year, self.month).unwrap_or(self.day);
        Date { day, ..*self }
    }

    fn round(year: i64, month: i64, day: i64, rounding: DateRounding) -> DResult<Date> {
        if is_valid(year, month, day) {
            return Ok(Date { year, month, day });
        }
        match rounding {
            DateRounding::AbortOnRound => Err(DateCalcError::Ambiguous),
            DateRounding::RoundDown => Ok(Date {
                year,
                month,
                day: dim(year, month)?,
            }),
            DateRounding::RoundUp => {
                let (y, m) = add_months_to_first_of_month(year, month, 1)?;
                Ok(Date {
                    year: y,
                    month: m,
                    day: 1,
                })
            }
        }
    }

    /// Ajoute un nombre de jours, par le numéro de jour grégorien (calcul en
    /// `i128`, sans débordement possible) : c'est le même résultat que la
    /// marche mois par mois de `dates_calc`, en temps constant.
    pub(crate) fn add_days(self, days: i64) -> DResult<Date> {
        let n = days_from_civil(self.year, self.month, self.day) + i128::from(days);
        let (y, m, d) = civil_from_days(n);
        let year = i64::try_from(y).map_err(|_| DateCalcError::Overflow)?;
        Ok(Date {
            year,
            month: i64::from(m),
            day: i64::from(d),
        })
    }

    /// Ajoute une durée à une date : années, puis mois (avec un seul arrondi),
    /// puis jours.
    pub(crate) fn add_duration(self, p: Duration, rounding: DateRounding) -> DResult<Date> {
        let year = self
            .year
            .checked_add(p.years)
            .ok_or(DateCalcError::Overflow)?;
        let (y, m) = add_months_to_first_of_month(year, self.month, p.months)?;
        let d = Date::round(y, m, self.day, rounding)?;
        d.add_days(p.days)
    }

    /// Différence entre deux dates, exprimée en jours.
    pub(crate) fn diff(self, other: Date) -> DResult<Duration> {
        let n = days_from_civil(self.year, self.month, self.day)
            - days_from_civil(other.year, other.month, other.day);
        let days = i64::try_from(n).map_err(|_| DateCalcError::Overflow)?;
        Ok(Duration::new(0, 0, days))
    }
}

/// Numéro du jour (0 au 1970-01-01) d'une date grégorienne proleptique
/// (algorithme `days_from_civil` de H. Hinnant). En `i128`, aucune année `i64`
/// ne peut faire déborder le calcul.
fn days_from_civil(year: i64, month: i64, day: i64) -> i128 {
    let (y, m, d) = (i128::from(year), i128::from(month), i128::from(day));
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse de [`days_from_civil`] : (année, mois, jour), mois et jour bornés.
#[allow(clippy::cast_possible_truncation)]
fn civil_from_days(z: i128) -> (i128, u8, u8) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u8, d as u8)
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl Duration {
    /// Construit une durée.
    pub const fn new(years: i64, months: i64, days: i64) -> Duration {
        Duration {
            years,
            months,
            days,
        }
    }

    /// Opposé de la durée ; `None` en cas de débordement.
    pub fn checked_negate(self) -> Option<Duration> {
        Some(Duration::new(
            self.years.checked_neg()?,
            self.months.checked_neg()?,
            self.days.checked_neg()?,
        ))
    }

    /// Somme composante par composante ; `None` en cas de débordement.
    pub fn checked_add(self, o: Duration) -> Option<Duration> {
        Some(Duration::new(
            self.years.checked_add(o.years)?,
            self.months.checked_add(o.months)?,
            self.days.checked_add(o.days)?,
        ))
    }

    /// Différence composante par composante ; `None` en cas de débordement.
    pub fn checked_sub(self, o: Duration) -> Option<Duration> {
        Some(Duration::new(
            self.years.checked_sub(o.years)?,
            self.months.checked_sub(o.months)?,
            self.days.checked_sub(o.days)?,
        ))
    }

    /// Produit par un entier ; `None` en cas de débordement.
    pub fn checked_mul(self, k: i64) -> Option<Duration> {
        Some(Duration::new(
            self.years.checked_mul(k)?,
            self.months.checked_mul(k)?,
            self.days.checked_mul(k)?,
        ))
    }

    /// Nombre de jours, ou erreur si la durée contient des mois ou des années.
    pub(crate) fn to_days(self) -> DResult<i64> {
        if self.years != 0 || self.months != 0 {
            Err(DateCalcError::Ambiguous)
        } else {
            Ok(self.days)
        }
    }

    /// Comparaison de deux durées, comme `compare_periods` du runtime OCaml.
    pub fn compare(&self, other: &Duration, pos: SourcePosition) -> Result<Ordering> {
        if self.days == 0 && other.days == 0 {
            let mois = |d: &Duration| 12 * i128::from(d.years) + i128::from(d.months);
            Ok(mois(self).cmp(&mois(other)))
        } else if self.years == 0 && self.months == 0 && other.years == 0 && other.months == 0 {
            Ok(self.days.cmp(&other.days))
        } else {
            Err(Error::new(
                ErrorKind::DateError(
                    "ambiguous comparison between durations in different units (e.g. months vs. days)"
                        .to_owned(),
                ),
                vec![pos],
                None,
            ))
        }
    }

    /// Égalité de deux durées, comme `equal_periods` du runtime OCaml.
    pub fn equal(&self, other: &Duration, pos: SourcePosition) -> Result<bool> {
        if self == other {
            Ok(true)
        } else {
            Ok(self.compare(other, pos)? == Ordering::Equal)
        }
    }
}

impl fmt::Display for Duration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{} years, {} months, {} days]",
            self.years, self.months, self.days
        )
    }
}

pub(crate) fn date_error(e: DateCalcError, msg: &str, pos: SourcePosition) -> Error {
    let msg = match e {
        DateCalcError::Overflow => {
            return Error::new(
                ErrorKind::Overflow,
                vec![pos],
                Some("date computation overflow".to_owned()),
            )
        }
        DateCalcError::InvalidDate => "invalid date".to_owned(),
        DateCalcError::Ambiguous => msg.to_owned(),
    };
    Error::new(ErrorKind::DateError(msg), vec![pos], None)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;
    use proptest::strategy::Just;

    fn d(y: i64, m: i64, j: i64) -> Date {
        Date {
            year: y,
            month: m,
            day: j,
        }
    }

    #[test]
    fn ajout_mois_arrondi() {
        let p = Duration::new(0, 1, 0);
        assert_eq!(
            d(2024, 1, 31).add_duration(p, DateRounding::RoundDown),
            Ok(d(2024, 2, 29))
        );
        assert_eq!(
            d(2024, 1, 31).add_duration(p, DateRounding::RoundUp),
            Ok(d(2024, 3, 1))
        );
        assert_eq!(
            d(2024, 1, 31).add_duration(p, DateRounding::AbortOnRound),
            Err(DateCalcError::Ambiguous)
        );
        assert_eq!(
            d(2024, 1, 15).add_duration(Duration::new(1, -13, 0), DateRounding::AbortOnRound),
            Ok(d(2023, 12, 15))
        );
    }

    #[test]
    fn ajout_jours() {
        assert_eq!(d(2024, 12, 31).add_days(1), Ok(d(2025, 1, 1)));
        assert_eq!(d(2024, 3, 1).add_days(-1), Ok(d(2024, 2, 29)));
        assert_eq!(d(2024, 1, 1).add_days(366), Ok(d(2025, 1, 1)));
        assert_eq!(d(2024, 1, 1).add_days(-365), Ok(d(2023, 1, 1)));
    }

    #[test]
    fn difference() {
        assert_eq!(
            d(2025, 1, 1).diff(d(2024, 1, 1)),
            Ok(Duration::new(0, 0, 366))
        );
        assert_eq!(
            d(2024, 1, 1).diff(d(2025, 1, 1)),
            Ok(Duration::new(0, 0, -366))
        );
        assert_eq!(
            d(2024, 2, 10).diff(d(2024, 2, 3)),
            Ok(Duration::new(0, 0, 7))
        );
    }

    /// Algorithme de référence de `dates_calc` (marche mois par mois).
    fn add_days_reference(d0: Date, days: i64) -> Date {
        let mut d = d0;
        let mut days = days;
        loop {
            let n = dim(d.year, d.month).expect("mois valide");
            let new_day = d.day + days;
            if 1 <= new_day && new_day <= n {
                return Date { day: new_day, ..d };
            } else if new_day >= n {
                let (y, m) = add_months_to_first_of_month(d.year, d.month, 1).expect("mois");
                days = days - (n - d.day) - 1;
                d = Date {
                    year: y,
                    month: m,
                    day: 1,
                };
            } else {
                let (y, m) = add_months_to_first_of_month(d.year, d.month, -1).expect("mois");
                days += d.day;
                d = Date {
                    year: y,
                    month: m,
                    day: dim(y, m).expect("mois"),
                };
            }
        }
    }

    #[test]
    fn limites_sans_panique() {
        let max = d(i64::MAX, 12, 31);
        let min = d(i64::MIN, 1, 1);
        assert_eq!(max.add_days(1), Err(DateCalcError::Overflow));
        assert_eq!(min.add_days(-1), Err(DateCalcError::Overflow));
        assert_eq!(max.add_days(i64::MAX), Err(DateCalcError::Overflow));
        assert_eq!(max.diff(min), Err(DateCalcError::Overflow));
        assert_eq!(
            max.add_duration(Duration::new(0, 1, 0), DateRounding::RoundUp),
            Err(DateCalcError::Overflow)
        );
        assert_eq!(
            min.add_duration(Duration::new(-1, 0, 0), DateRounding::RoundUp),
            Err(DateCalcError::Overflow)
        );
        assert_eq!(
            d(2024, 1, 1)
                .add_duration(Duration::new(i64::MAX - 2024, 12, 0), DateRounding::RoundUp),
            Err(DateCalcError::Overflow)
        );
        assert_eq!(Duration::new(i64::MIN, 0, 0).checked_negate(), None);
        assert_eq!(
            Duration::new(0, 0, i64::MAX).checked_add(Duration::new(0, 0, 1)),
            None
        );
        assert_eq!(
            Duration::new(0, 0, i64::MIN).checked_sub(Duration::new(0, 0, 1)),
            None
        );
        assert_eq!(Duration::new(0, i64::MAX, 0).checked_mul(2), None);
        let p = SourcePosition::UNKNOWN;
        let a = Duration::new(i64::MAX, i64::MAX, 0);
        let b = Duration::new(i64::MIN, i64::MIN, 0);
        assert_eq!(a.compare(&b, p), Ok(Ordering::Greater));
    }

    proptest::proptest! {
        #[test]
        fn ajout_jours_conforme_a_dates_calc(
            y in -3000i64..5000, m in 1i64..=12, j in 1i64..=31, n in -200_000i64..200_000
        ) {
            proptest::prop_assume!(is_valid(y, m, j));
            let d0 = d(y, m, j);
            let r = d0.add_days(n).expect("pas de débordement");
            proptest::prop_assert_eq!(r, add_days_reference(d0, n));
            proptest::prop_assert_eq!(r.diff(d0), Ok(Duration::new(0, 0, n)));
        }

        #[test]
        fn aucune_panique_aux_limites(
            y in proptest::prop_oneof![proptest::num::i64::ANY, Just(i64::MAX), Just(i64::MIN)],
            m in 1i64..=12, j in 1i64..=28,
            dy in proptest::num::i64::ANY, dm in proptest::num::i64::ANY, dd in proptest::num::i64::ANY,
            y2 in proptest::num::i64::ANY,
        ) {
            let d0 = d(y, m, j);
            let p = Duration::new(dy, dm, dd);
            for r in [DateRounding::RoundUp, DateRounding::RoundDown, DateRounding::AbortOnRound] {
                let _ = d0.add_duration(p, r);
            }
            let _ = d0.diff(d(y2, m, j));
            let _ = p.checked_negate();
            let _ = p.checked_add(p);
            let _ = p.checked_sub(p);
            let _ = p.checked_mul(dy);
            let _ = p.compare(&Duration::new(dd, dy, 0), SourcePosition::UNKNOWN);
            let _ = p.to_days();
        }
    }
}
