//! Conversions vers le runtime Catala : dates, durées, montants. Aucun arrondi implicite.

use num_traits::ToPrimitive;
use paie_referentiel::time::Date;
use paie_regles::runtime::{self as rt, Money};
use paie_types::Montant;

use crate::calc::date;
use crate::erreur::{CalculSnafu, ErreurConges, RegleSnafu, Resultat};
use snafu::ResultExt;

pub(crate) fn date_catala(d: Date) -> Resultat<rt::Date> {
    rt::Date::from_ymd(
        i64::from(d.year()),
        i64::from(u8::from(d.month())),
        i64::from(d.day()),
    )
    .ok_or_else(|| {
        CalculSnafu {
            raison: format!("date hors du calendrier Catala : {d}"),
        }
        .build()
    })
}

pub(crate) fn date_depuis_catala(d: &rt::Date) -> Resultat<Date> {
    let annee = i32::try_from(d.year()).map_err(|_| erreur_date())?;
    let mois = u8::try_from(d.month()).map_err(|_| erreur_date())?;
    let jour = u8::try_from(d.day()).map_err(|_| erreur_date())?;
    date(annee, mois, jour)
}

fn erreur_date() -> ErreurConges {
    CalculSnafu {
        raison: "date Catala hors de l'intervalle accepté".to_owned(),
    }
    .build()
}

pub(crate) fn duree_en_mois(mois: i64) -> rt::Duration {
    rt::Duration {
        years: 0,
        months: mois,
        days: 0,
    }
}

pub(crate) fn vers_catala(m: Montant) -> Money {
    rt::money_of_cents_i64(m.centimes())
}

pub(crate) fn depuis_catala(m: &Money, contexte: &'static str) -> Resultat<Montant> {
    let centimes = m.cents().to_i128().ok_or_else(|| {
        CalculSnafu {
            raison: format!("montant {contexte} hors de l'intervalle accepté"),
        }
        .build()
    })?;
    Montant::depuis_centimes_larges(centimes).map_err(|e| {
        CalculSnafu {
            raison: format!("montant {contexte} : {e}"),
        }
        .build()
    })
}

/// Appelle un champ d'application engendré et rattache l'erreur Catala à son nom.
pub(crate) fn appeler<I, O>(
    scope: &'static str,
    f: fn(I) -> rt::Result<O>,
    entree: I,
) -> Resultat<O> {
    f(entree).context(RegleSnafu { scope })
}
