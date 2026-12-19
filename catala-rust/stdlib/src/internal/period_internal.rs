//! Implémentation Rust du module externe `Period_internal` (référence :
//! `runtime/ocaml/period_internal.ml` de Catala 1.3.2).

use catala_runtime::{
    integer_to_i64, o_add_dat_dur, Array, Date, DateRounding, Duration, Error, ErrorKind, Integer,
    Result, SourcePosition,
};

/// Trie des couples (période, valeur) par date de début, de façon stable.
pub fn sort_<T: Clone>(arr: Array<((Date, Date), T)>) -> Result<Array<((Date, Date), T)>> {
    let mut v: Vec<((Date, Date), T)> = arr.iter().cloned().collect();
    v.sort_by_key(|((a, _), _)| *a);
    Ok(Array::new(v))
}

fn add(d: Date, p: Duration) -> Result<Date> {
    o_add_dat_dur(DateRounding::AbortOnRound, SourcePosition::UNKNOWN, d, p)
}

fn split(
    start: Date,
    stop: Date,
    next_of: impl Fn(Date) -> Result<Date>,
) -> Result<Array<(Date, Date)>> {
    let mut out = Vec::new();
    let mut start = start;
    loop {
        let next = next_of(start)?;
        let end_period = add(next, Duration::new(0, 0, -1))?;
        if next < stop {
            out.push((start, end_period));
            start = next;
        } else {
            if start < stop {
                out.push((start, stop));
            }
            return Ok(Array::new(out));
        }
    }
}

/// Découpe une période en mois civils.
pub fn split_by_month(p: (Date, Date)) -> Result<Array<(Date, Date)>> {
    split(p.0, p.1, |d| {
        add(d.first_day_of_month(), Duration::new(0, 1, 0))
    })
}

/// Découpe une période en années glissantes commençant au mois `start_month`.
pub fn split_by_year(start_month: Integer, p: (Date, Date)) -> Result<Array<(Date, Date)>> {
    let sm = integer_to_i64(&start_month, SourcePosition::UNKNOWN)?;
    if !(1..=12).contains(&sm) {
        return Err(Error::new(
            ErrorKind::Impossible,
            vec![SourcePosition::UNKNOWN],
            None,
        ));
    }
    split(p.0, p.1, move |d| {
        let year = if d.month() < sm {
            d.year().checked_sub(1).ok_or_else(|| {
                Error::new(ErrorKind::Overflow, vec![SourcePosition::UNKNOWN], None)
            })?
        } else {
            d.year()
        };
        let first = Date::from_ymd(year, sm, 1).ok_or_else(|| {
            Error::new(ErrorKind::Impossible, vec![SourcePosition::UNKNOWN], None)
        })?;
        add(first, Duration::new(1, 0, 0))
    })
}
