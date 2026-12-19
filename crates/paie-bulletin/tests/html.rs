//! HTML : sans JavaScript, accessible (points de repère, légendes, en-têtes associés), justification
//! dépliable jusqu'à l'article.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::bulletin_du_cas;

#[test]
fn html_sans_javascript_et_structure_accessible() {
    let (_, _, b) = bulletin_du_cas("06-heures-supplementaires");
    let h = b.html().unwrap();
    assert!(h.starts_with("<!DOCTYPE html>"));
    assert!(h.contains("<html lang=\"fr\">"));
    assert!(h.contains("<title>"));
    assert!(h.contains("href=\"#contenu\"") && h.contains("<main id=\"contenu\">"));
    assert!(!h.contains("<script") && !h.contains(" onclick") && !h.contains("javascript:"));
    assert!(
        !h.contains("<link") && !h.contains("src="),
        "aucune ressource externe"
    );
    let tableaux = h.matches("<table>").count();
    assert!(tableaux >= 4);
    assert_eq!(
        h.matches("<caption>").count(),
        tableaux,
        "une légende par tableau"
    );
    assert!(h.matches("scope=\"col\"").count() >= tableaux);
    assert!(h.matches("scope=\"row\"").count() > 10);
    assert!(h.contains("aria-labelledby=\"titre\""));
    // Aucun montant n'est porté par la seule couleur : l'alerte a un texte et un rôle.
    assert!(h.contains("role=\"alert\""));
}

#[test]
fn html_justification_depliable_jusqu_a_l_article() {
    let (_, _, b) = bulletin_du_cas("06-heures-supplementaires");
    let h = b.html().unwrap();
    assert!(
        h.contains("<details class=\"justification\"><summary>Pourquoi ce montant ?</summary>")
    );
    // Ligne → règle Catala (fichier:ligne) → article → paramètres → arrondi.
    assert!(h.contains("Règle de calcul : CotisationsLegales"));
    assert!(h.contains("regles/legal/cotisations.catala_fr:"));
    assert!(h.contains("<summary>Article</summary>"));
    assert!(h.contains("Code de la sécurité sociale, article"));
    assert!(h.contains("Paramètres du référentiel"));
    assert!(h.contains("Arrondi :"));
    // Les justifications ne s'impriment pas.
    assert!(h.contains("@media print{.hors-impression,.justification"));
}
