use std::fmt;

use zeroize::Zeroizing;

/// Donnée nominative en clair (NIR, IBAN, nom) : jamais affichée par `Debug`,
/// effacée de la mémoire à la libération.
#[derive(Clone, PartialEq, Eq)]
pub struct DonneeSensible(Zeroizing<String>);

impl DonneeSensible {
    /// Enveloppe une valeur en clair.
    #[must_use]
    pub fn new(valeur: impl Into<String>) -> Self {
        Self(Zeroizing::new(valeur.into()))
    }

    /// La valeur en clair. À n'utiliser qu'au point d'usage.
    #[must_use]
    pub fn exposer(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for DonneeSensible {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DonneeSensible(<masquée>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_ne_montre_rien() {
        let nir = DonneeSensible::new("199999999999999");
        let rendu = format!("{nir:?}");
        assert!(!rendu.contains("1999"));
        assert_eq!(nir.exposer(), "199999999999999");
    }
}
