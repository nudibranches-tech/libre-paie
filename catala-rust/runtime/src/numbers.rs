//! Entiers, décimaux et montants exacts.
//!
//! La sémantique suit `runtimes/ocaml/catala_runtime.ml` : les entiers sont
//! arbitraires, les décimaux sont des rationnels exacts et les montants sont
//! des nombres entiers de centimes. Tous les arrondis passent par [`round`] :
//! au plus proche, la moitié s'éloignant de zéro.

use num_bigint::BigInt;
use num_integer::Integer as _;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::error::{Error, ErrorKind, Result};
use crate::position::SourcePosition;

/// Entier relatif de précision arbitraire.
pub type Integer = BigInt;

/// Décimal exact, représenté par un rationnel de précision arbitraire.
pub type Decimal = BigRational;

/// Montant, en nombre entier de centimes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(pub BigInt);

impl Money {
    /// Nombre de centimes du montant.
    pub fn cents(&self) -> &BigInt {
        &self.0
    }
}

fn hundred() -> BigInt {
    BigInt::from(100)
}

/// Arrondit un rationnel à l'entier le plus proche ; la moitié s'éloigne de
/// zéro (`0,5` donne `1` et `-0,5` donne `-1`).
pub fn round(q: &Decimal) -> Integer {
    let abs = q.abs();
    let two = BigInt::from(2);
    let n = abs.numer();
    let d = abs.denom();
    let abs_round = (&two * n + d).div_floor(&(&two * d));
    if q.is_negative() {
        -abs_round
    } else {
        abs_round
    }
}

/// Construit un entier depuis un `i64`.
pub fn integer_of_i64(i: i64) -> Integer {
    BigInt::from(i)
}

/// Construit un entier depuis son écriture décimale.
pub fn integer_of_str(s: &str) -> Result<Integer> {
    s.parse::<BigInt>().map_err(|_| {
        Error::new(
            ErrorKind::Impossible,
            vec![SourcePosition::UNKNOWN],
            Some(format!("invalid integer literal {s}")),
        )
    })
}

/// Construit un décimal depuis un numérateur et un dénominateur écrits en
/// base 10.
pub fn decimal_of_str(num: &str, den: &str) -> Result<Decimal> {
    let n = integer_of_str(num)?;
    let d = integer_of_str(den)?;
    if d.is_zero() {
        return Err(Error::new(
            ErrorKind::DivisionByZero,
            vec![SourcePosition::UNKNOWN],
            None,
        ));
    }
    Ok(BigRational::new(n, d))
}

/// Construit un décimal depuis un entier.
pub fn decimal_of_integer(i: Integer) -> Decimal {
    BigRational::from_integer(i)
}

/// Construit un montant depuis un nombre de centimes.
pub fn money_of_cents_i64(cents: i64) -> Money {
    Money(BigInt::from(cents))
}

/// Construit un montant depuis un nombre de centimes écrit en base 10.
pub fn money_of_cents_str(cents: &str) -> Result<Money> {
    Ok(Money(integer_of_str(cents)?))
}

/// Construit un montant depuis un nombre entier de centimes.
pub fn money_of_cents_integer(cents: Integer) -> Money {
    Money(cents)
}

/// Convertit un décimal (en unités) en montant, arrondi au centime le plus
/// proche.
pub fn money_of_decimal(d: &Decimal) -> Money {
    Money(round(&(d * BigRational::from_integer(hundred()))))
}

/// Convertit un montant en décimal (en unités), sans perte.
pub fn decimal_of_money(m: &Money) -> Decimal {
    BigRational::new(m.0.clone(), hundred())
}

/// Arrondit un montant à l'unité monétaire la plus proche.
pub fn money_round(m: &Money) -> Money {
    Money(round(&decimal_of_money(m)) * hundred())
}

/// Arrondit un décimal à l'entier le plus proche.
pub fn decimal_round(q: &Decimal) -> Decimal {
    BigRational::from_integer(round(q))
}

/// Partie entière d'un décimal, tronquée vers zéro (comme `Q.to_bigint`).
pub fn integer_of_decimal(d: &Decimal) -> Integer {
    d.to_integer()
}

/// Montant converti en entier d'unités, arrondi au plus proche.
pub fn integer_of_money(m: &Money) -> Integer {
    round(&decimal_of_money(m))
}

/// Convertit un entier en `i64`, avec une erreur s'il est trop grand.
pub fn integer_to_i64(i: &Integer, pos: SourcePosition) -> Result<i64> {
    i.to_i64().ok_or_else(|| {
        Error::new(
            ErrorKind::Overflow,
            vec![pos],
            Some("integer too large".to_owned()),
        )
    })
}

/// Multiplie un montant par un décimal, arrondi au centime le plus proche.
pub fn mult_mon_rat(m: &Money, r: &Decimal) -> Money {
    Money(round(&(BigRational::from_integer(m.0.clone()) * r)))
}

/// Écriture d'un décimal en base 10, comme `decimal_to_string` du runtime
/// OCaml : au plus `max_prec_digits` chiffres significatifs après la virgule,
/// suivis de « … » si le développement est tronqué.
pub fn decimal_to_string(max_prec_digits: usize, q: &Decimal) -> String {
    let negative = q.is_negative();
    let n = q.numer().abs();
    let d = q.denom().abs();
    let (int_part, mut rem) = n.div_mod_floor(&d);
    let ten = BigInt::from(10);
    let mut digits: Vec<BigInt> = Vec::new();
    let significant = |digits: &[BigInt]| {
        let leading = digits.iter().take_while(|x| x.is_zero()).count();
        digits.len() - leading
    };
    while !rem.is_zero() && significant(&digits) < max_prec_digits {
        rem *= &ten;
        let (q, r) = rem.div_mod_floor(&d);
        digits.push(q);
        rem = r;
    }
    let truncated = significant(&digits) == max_prec_digits && max_prec_digits > 0;
    let digits: String = digits.iter().map(|x| x.to_string()).collect();
    format!(
        "{}{}.{}{}",
        if negative { "-" } else { "" },
        int_part,
        digits,
        if truncated { "…" } else { "" }
    )
}

/// Teste si un rationnel est nul.
pub(crate) fn is_zero_rat(q: &Decimal) -> bool {
    q.is_zero()
}

/// Inverse d'un rationnel non nul.
pub(crate) fn inv_rat(q: &Decimal) -> Decimal {
    BigRational::one() / q
}
