//! Exposant de 10 borné, commun aux arrondis à n décimales.

use catala_runtime::{integer_to_i64, Error, ErrorKind, Integer, Result, SourcePosition};

/// Plus grand exposant accepté : au-delà, `10^n` coûterait des mégaoctets
/// et des secondes de calcul pour un arrondi qui n'a pas de sens en paie.
pub(crate) const EXPOSANT_MAX: u32 = 100_000;

/// `10^e`, ou une erreur `Overflow` si `e` dépasse [`EXPOSANT_MAX`].
pub(crate) fn puissance_de_10(e: &Integer) -> Result<Integer> {
    let e = integer_to_i64(e, SourcePosition::UNKNOWN)?;
    match u32::try_from(e) {
        Ok(e) if e <= EXPOSANT_MAX => Ok(Integer::from(10).pow(e)),
        _ => Err(Error::new(
            ErrorKind::Overflow,
            vec![SourcePosition::UNKNOWN],
            Some("rounding exponent too large".to_owned()),
        )),
    }
}
