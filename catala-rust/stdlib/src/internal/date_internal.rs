//! Implémentation Rust du module externe `Date_internal` (référence :
//! `runtime/ocaml/date_internal.ml` de Catala 1.3.2).

use catala_runtime::{
    integer_of_i64, integer_to_i64, o_add_dat_dur, Date, DateRounding, Duration, Error, ErrorKind,
    Integer, Result, SourcePosition,
};

/// Construit une date ; erreur `DateError` si elle n'existe pas.
pub fn of_ymd(pos: SourcePosition, y: Integer, m: Integer, d: Integer) -> Result<Date> {
    let (y, m, d) = (
        integer_to_i64(&y, pos)?,
        integer_to_i64(&m, pos)?,
        integer_to_i64(&d, pos)?,
    );
    Date::from_ymd(y, m, d).ok_or_else(|| {
        Error::new(
            ErrorKind::DateError(format!("|{y:04}-{m:02}-{d:02}| is not a valid date")),
            vec![pos],
            None,
        )
    })
}

/// Année, mois et jour d'une date.
pub fn to_ymd(d: Date) -> Result<(Integer, Integer, Integer)> {
    Ok((
        integer_of_i64(d.year()),
        integer_of_i64(d.month()),
        integer_of_i64(d.day()),
    ))
}

/// Dernier jour du mois.
pub fn last_day_of_month(d: Date) -> Result<Date> {
    Ok(d.last_day_of_month())
}

/// Date plus durée, mois ambigus arrondis vers le bas.
pub fn add_rounded_down(d: Date, dur: Duration) -> Result<Date> {
    o_add_dat_dur(DateRounding::RoundDown, SourcePosition::UNKNOWN, d, dur)
}

/// Date plus durée, mois ambigus arrondis vers le haut.
pub fn add_rounded_up(d: Date, dur: Duration) -> Result<Date> {
    o_add_dat_dur(DateRounding::RoundUp, SourcePosition::UNKNOWN, d, dur)
}
