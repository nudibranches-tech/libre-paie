//! Version 1.2.3, taux 6.9 % et 0.069 en commentaire, "http://x" aussi.

/// Aucun littéral : un paramètre vient du référentiel.
pub fn double(x: i64) -> i64 {
    let _url = "http://exemple.fr/v1.2.3"; // 0.5 en fin de ligne
    x.saturating_mul(2)
}
