//! Nom du schéma qui porte les tables de libre-paie.
//!
//! En production, `paie`. Les tests d'isolation créent un schéma par test (`lp_t_…`) dans la
//! base du conteneur de test. Le nom est validé une fois, puis inséré dans le SQL entre
//! guillemets doubles : il ne vient jamais d'un utilisateur final.

use std::fmt;

use snafu::ensure;

use crate::erreur::{IdentifiantInvalideSnafu, Resultat};

/// Nom de schéma validé : `[a-z_][a-z0-9_]*`, 40 caractères au plus (le journal des migrations
/// vit dans `<nom>_migrations`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NomSchema(String);

impl NomSchema {
    /// Le schéma de production.
    #[must_use]
    pub fn paie() -> Self {
        Self("paie".to_owned())
    }

    /// Valide un nom de schéma.
    ///
    /// # Errors
    /// Nom vide, trop long ou hors de `[a-z_][a-z0-9_]*`.
    pub fn new(nom: &str) -> Resultat<Self> {
        ensure!(
            !nom.is_empty()
                && nom.len() <= 40
                && nom
                    .bytes()
                    .next()
                    .is_some_and(|o| o.is_ascii_lowercase() || o == b'_')
                && nom
                    .bytes()
                    .all(|o| o.is_ascii_lowercase() || o.is_ascii_digit() || o == b'_')
                && !nom.starts_with("pg_"),
            IdentifiantInvalideSnafu {
                quoi: "nom de schéma"
            }
        );
        Ok(Self(nom.to_owned()))
    }

    /// Le nom, sans guillemets.
    #[must_use]
    pub fn nom(&self) -> &str {
        &self.0
    }

    /// Schéma du journal des migrations.
    #[must_use]
    pub fn journal(&self) -> String {
        format!("{}_migrations", self.0)
    }

    /// Chemin de recherche des sessions et des fonctions : le schéma d'abord, puis
    /// `pg_catalog`, puis `pg_temp` en dernier (un objet temporaire ne masque jamais une table).
    #[must_use]
    pub fn search_path(&self) -> String {
        format!("\"{}\", pg_catalog, pg_temp", self.0)
    }
}

impl fmt::Display for NomSchema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noms() {
        assert!(NomSchema::new("paie").is_ok());
        assert!(NomSchema::new("lp_t_ab12_3").is_ok());
        for mauvais in ["", "Paie", "1a", "a-b", "a\"b", "pg_x", &"a".repeat(41)] {
            assert!(NomSchema::new(mauvais).is_err(), "{mauvais}");
        }
        assert_eq!(
            NomSchema::paie().search_path(),
            "\"paie\", pg_catalog, pg_temp"
        );
    }
}
