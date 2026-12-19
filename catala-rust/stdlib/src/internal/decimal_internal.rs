//! Implémentation Rust du module externe `Decimal_internal` (référence :
//! `runtime/ocaml/decimal_internal.ml` de Catala 1.3.2).

use catala_runtime::{decimal_of_integer, round, Decimal, Integer, Result};
use num_traits::{Signed, Zero};

/// Arrondit un décimal à `n` décimales (`n` négatif : à la dizaine, centaine…).
pub fn round_to_decimal(m: Decimal, n: Integer) -> Result<Decimal> {
    if n.is_zero() {
        return Ok(decimal_of_integer(round(&m)));
    }
    let pow_10 = decimal_of_integer(crate::exposant::puissance_de_10(&n.abs())?);
    if n.is_positive() {
        Ok(decimal_of_integer(round(&(m * &pow_10))) / pow_10)
    } else {
        Ok(decimal_of_integer(round(&(m / &pow_10))) * pow_10)
    }
}
