//! Lignes qui peuvent entrer dans un prompt : liste blanche fermée (ADR-0011 §7 ; ADR-0024).
//!
//! Une ligne n'entre dans un prompt que si **toutes** ses rubriques du moteur figurent dans
//! `donnees/lignes-non-sensibles.txt` (ou, sans rubrique, sa clé). Toute autre ligne, et toute
//! rubrique inconnue, est tenue pour sensible : elle n'a que l'explication déterministe.

use std::sync::OnceLock;

use crate::entree::Ligne;

const DONNEES: &str = include_str!("../donnees/lignes-non-sensibles.txt");

#[derive(Debug, Default)]
struct Liste {
    rubriques: Vec<String>,
    cles: Vec<String>,
}

fn liste() -> &'static Liste {
    static L: OnceLock<Liste> = OnceLock::new();
    L.get_or_init(|| {
        let mut l = Liste::default();
        let mut section = "";
        for x in DONNEES.lines().map(str::trim) {
            if x.is_empty() || x.starts_with('#') {
                continue;
            }
            match x {
                "[rubriques]" | "[cles]" => section = x,
                _ if section == "[rubriques]" => l.rubriques.push(x.to_owned()),
                _ if section == "[cles]" => l.cles.push(x.to_owned()),
                _ => {}
            }
        }
        l
    })
}

fn rubrique_admise(r: &str) -> bool {
    liste().rubriques.iter().any(|a| match a.strip_suffix('*') {
        Some(prefixe) => r.starts_with(prefixe) && r.len() > prefixe.len(),
        None => a == r,
    })
}

/// La ligne est-elle sensible (jamais transmise au modèle) ?
#[must_use]
pub fn est_sensible(l: &Ligne) -> bool {
    if l.rubriques.is_empty() {
        !liste().cles.contains(&l.cle)
    } else {
        !l.rubriques.iter().all(|r| rubrique_admise(r))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ligne(cle: &str, rubriques: &[&str]) -> Ligne {
        Ligne {
            cle: cle.to_owned(),
            section: String::new(),
            libelle: String::new(),
            valeurs: vec![],
            note: None,
            sources: vec![],
            rubriques: rubriques.iter().map(|r| (*r).to_owned()).collect(),
        }
    }

    #[test]
    fn sec_ia_rubrique_sante_hors_prompt() {
        for r in ["absence_maladie", "maintien_maladie", "ijss", "inconnue"] {
            assert!(est_sensible(&ligne(r, &[r])), "{r}");
        }
        assert!(est_sensible(&ligne(
            "total",
            &["salaire_base", "maintien_maladie"]
        )));
        assert!(est_sensible(&ligne("sans_rubrique_inconnue", &[])));
        assert!(est_sensible(&ligne(
            "heures_supplementaires_",
            &["heures_supplementaires_"]
        )));
        // Contrôle positif.
        for r in ["salaire_base", "heures_supplementaires_1", "maladie", "pas"] {
            assert!(!est_sensible(&ligne(r, &[r])), "{r}");
        }
        assert!(!est_sensible(&ligne("montant_brut", &[])));
    }
}
