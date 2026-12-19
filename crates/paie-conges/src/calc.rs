//! Arithmétique exacte vérifiée sur les rationnels et les dates (aucun flottant, aucune panique).

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{CheckedAdd, CheckedDiv, CheckedMul, CheckedSub, Zero};
use paie_referentiel::time::{Date, Duration, Month};

use crate::erreur::{CalculSnafu, Resultat};

pub(crate) fn entier(n: i64) -> BigRational {
    BigRational::from_integer(BigInt::from(n))
}

pub(crate) fn zero() -> BigRational {
    BigRational::zero()
}

fn echec(op: &str) -> crate::erreur::ErreurConges {
    CalculSnafu {
        raison: format!("opération rationnelle impossible ({op})"),
    }
    .build()
}

pub(crate) fn add(a: &BigRational, b: &BigRational) -> Resultat<BigRational> {
    a.checked_add(b).ok_or_else(|| echec("addition"))
}

pub(crate) fn sub(a: &BigRational, b: &BigRational) -> Resultat<BigRational> {
    a.checked_sub(b).ok_or_else(|| echec("soustraction"))
}

pub(crate) fn mul(a: &BigRational, b: &BigRational) -> Resultat<BigRational> {
    a.checked_mul(b).ok_or_else(|| echec("multiplication"))
}

pub(crate) fn div(a: &BigRational, b: &BigRational) -> Resultat<BigRational> {
    a.checked_div(b)
        .ok_or_else(|| echec("division (diviseur nul)"))
}

pub(crate) fn oppose(a: &BigRational) -> Resultat<BigRational> {
    sub(&zero(), a)
}

pub(crate) fn somme<'a>(
    termes: impl IntoIterator<Item = &'a BigRational>,
) -> Resultat<BigRational> {
    termes.into_iter().try_fold(zero(), |acc, t| add(&acc, t))
}

pub(crate) fn date(annee: i32, mois: u8, jour: u8) -> Resultat<Date> {
    let m = Month::try_from(mois).map_err(|_| {
        CalculSnafu {
            raison: format!("mois {mois} hors de 1 à 12"),
        }
        .build()
    })?;
    Date::from_calendar_date(annee, m, jour).map_err(|e| {
        CalculSnafu {
            raison: format!("date inexistante {annee}-{mois}-{jour} : {e}"),
        }
        .build()
    })
}

pub(crate) fn jour_suivant(d: Date) -> Resultat<Date> {
    d.next_day().ok_or_else(|| {
        CalculSnafu {
            raison: "jour suivant hors du calendrier".to_owned(),
        }
        .build()
    })
}

pub(crate) fn veille(d: Date) -> Resultat<Date> {
    d.checked_sub(Duration::days(1)).ok_or_else(|| {
        CalculSnafu {
            raison: "veille hors du calendrier".to_owned(),
        }
        .build()
    })
}
