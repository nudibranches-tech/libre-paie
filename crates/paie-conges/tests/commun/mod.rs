//! Outils communs aux tests : référentiel réel du dépôt, dates, nombres.
#![allow(
    dead_code,
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::path::Path;

use num_bigint::BigInt;
use num_rational::BigRational;
use paie_conges::{
    ConfigConges, JourMois, ParametresConges, ParametresEquivalence, PolitiqueSolde,
    besoins_conges, besoins_equivalence,
};
use paie_moteur::resoudre_instantane;
use paie_referentiel::time::{Date, Month};
use paie_referentiel::{Referentiel, SansSurcharges, instant_exact};

pub(crate) fn d(a: i32, m: u8, j: u8) -> Date {
    Date::from_calendar_date(a, Month::try_from(m).unwrap(), j).unwrap()
}

/// Entier ou fraction `p/q`.
pub(crate) fn n(p: i64, q: i64) -> BigRational {
    BigRational::new(BigInt::from(p), BigInt::from(q))
}

/// Paramètres lus dans le référentiel réel du dépôt, au 15/01/2027, connus le 19/12/2026.
pub(crate) fn params() -> ParametresConges {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../referentiel");
    let referentiel = Referentiel::charge(&racine).unwrap();
    let instantane = resoudre_instantane(
        &referentiel,
        &besoins_conges(),
        d(2027, 1, 15),
        instant_exact("2026-12-19T23:00:00+01:00").unwrap(),
        &SansSurcharges,
    )
    .unwrap();
    ParametresConges::depuis_instantane(&instantane).unwrap()
}

/// Paramètres de l'équivalence de L. 3141-4, lus dans le référentiel réel du dépôt au 15/01/2027,
/// connus le 23/12/2026 (date de leur saisie).
pub(crate) fn params_equivalence() -> ParametresEquivalence {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../referentiel");
    let referentiel = Referentiel::charge(&racine).unwrap();
    let instantane = resoudre_instantane(
        &referentiel,
        &besoins_equivalence(),
        d(2027, 1, 15),
        instant_exact("2026-12-23T23:00:00+01:00").unwrap(),
        &SansSurcharges,
    )
    .unwrap();
    ParametresEquivalence::depuis_instantane(&instantane).unwrap()
}

pub(crate) fn juin() -> JourMois {
    JourMois::new(6, 1).unwrap()
}

pub(crate) fn config_ouvrables(syntec: bool) -> ConfigConges {
    ConfigConges::ouvrables(PolitiqueSolde::Signaler, juin(), syntec)
}

pub(crate) fn config_ouvres() -> ConfigConges {
    ConfigConges::ouvres(
        PolitiqueSolde::Signaler,
        juin(),
        false,
        paie_moteur::Nombre(n(5, 6)),
    )
}
