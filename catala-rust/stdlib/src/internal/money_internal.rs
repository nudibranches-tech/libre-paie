//! Implémentation Rust du module externe `Money_internal` (référence :
//! `runtime/ocaml/money_internal.ml` de Catala 1.3.2).

use catala_runtime::{integer_to_i64, money_round, Integer, Money, Result, SourcePosition};

/// Arrondit un montant à `n` décimales (`n` ≥ 2 : inchangé).
pub fn round_to_decimal(m: Money, n: Integer) -> Result<Money> {
    let n = integer_to_i64(&n, SourcePosition::UNKNOWN)?;
    if n >= 2 {
        return Ok(m);
    }
    let ten = Integer::from(10);
    if n == 1 {
        let r = money_round(&Money(m.0 * &ten));
        return Ok(Money(r.0 / ten));
    }
    let pow_10 = crate::exposant::puissance_de_10(&(-Integer::from(n)))?;
    let r = money_round(&Money(m.0 / &pow_10));
    Ok(Money(r.0 * pow_10))
}
