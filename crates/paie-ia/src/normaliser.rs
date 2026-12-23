//! Normalisation des textes comparés par le garde-fou : NFKC (chiffres pleine chasse, exposants
//! et ligatures ramenés à leur forme simple), minuscules, accents retirés.

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// NFKC, minuscules, puis décomposition et retrait des marques combinantes.
pub(crate) fn normaliser(t: &str) -> String {
    let nfkc: String = t.nfkc().collect();
    nfkc.to_lowercase()
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .collect()
}

/// Séparateurs de milliers admis dans un nombre écrit : espace, espace insécable, espace fine.
pub(crate) fn est_separateur(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}')
}

/// Le texte sans ses séparateurs de milliers.
pub(crate) fn sans_separateurs(t: &str) -> String {
    t.chars().filter(|c| !est_separateur(*c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalisation() {
        assert_eq!(normaliser("Zéro ÉTÉ ﬁn"), "zero ete fin");
        assert_eq!(normaliser("１２"), "12");
        assert_eq!(normaliser("x²"), "x2");
        assert_eq!(sans_separateurs("3\u{a0}200,00"), "3200,00");
    }
}
