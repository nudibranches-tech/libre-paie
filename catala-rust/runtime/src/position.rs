//! Positions dans le source Catala.

use std::fmt;

/// Position d'une expression dans un fichier source Catala.
///
/// Le code engendré construit ces positions en constantes : chaque valeur
/// calculée peut ainsi être rattachée à l'article de loi qui l'a produite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourcePosition {
    /// Fichier source.
    pub filename: &'static str,
    /// Ligne de début (à partir de 1).
    pub start_line: u32,
    /// Colonne de début (à partir de 1).
    pub start_column: u32,
    /// Ligne de fin.
    pub end_line: u32,
    /// Colonne de fin.
    pub end_column: u32,
    /// Titres des sections de loi englobantes, du plus général au plus précis.
    pub law_headings: &'static [&'static str],
}

impl SourcePosition {
    /// Position inconnue, pour les opérations qui ne peuvent pas échouer.
    pub const UNKNOWN: SourcePosition = SourcePosition {
        filename: "<unknown>",
        start_line: 0,
        start_column: 0,
        end_line: 0,
        end_column: 0,
        law_headings: &[],
    };

    /// Construit une position.
    pub const fn new(
        filename: &'static str,
        start_line: u32,
        start_column: u32,
        end_line: u32,
        end_column: u32,
        law_headings: &'static [&'static str],
    ) -> Self {
        SourcePosition {
            filename,
            start_line,
            start_column,
            end_line,
            end_column,
            law_headings,
        }
    }
}

impl fmt::Display for SourcePosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}.{}-{}.{}",
            self.filename, self.start_line, self.start_column, self.end_line, self.end_column
        )
    }
}
