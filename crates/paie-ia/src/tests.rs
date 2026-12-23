//! Jeu synthétique partagé par les tests : un bulletin fictif (aucune donnée réelle), avec une
//! ligne de santé qui ne doit jamais entrer dans un prompt.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use crate::entree::{BulletinPseudonymise, Ligne, Valeur};

fn v(champ: &str, intitule: &str, texte: &str) -> Valeur {
    Valeur {
        champ: champ.to_owned(),
        intitule: intitule.to_owned(),
        texte: texte.to_owned(),
    }
}

/// Ligne de cotisation « maladie ».
pub(crate) fn ligne_maladie() -> Ligne {
    Ligne {
        cle: "maladie".to_owned(),
        section: "Cotisations et contributions sociales obligatoires, en euros".to_owned(),
        libelle: "Sécurité Sociale Maladie Maternité Invalidité Décès".to_owned(),
        valeurs: vec![
            v("base", "Base", "3\u{a0}200,00"),
            v("part_employeur_taux", "Part employeur, taux", "7,00\u{a0}%"),
            v(
                "part_employeur_montant",
                "Part employeur, montant",
                "224,00",
            ),
        ],
        note: None,
        sources: vec![
            "Code du travail, R. 3243-1, 8° a (LEGIARTI000048841718, lu le 2026-12-19)".to_owned(),
        ],
        rubriques: vec!["maladie".to_owned()],
    }
}

/// Ligne de rémunération « salaire de base ».
pub(crate) fn ligne_salaire() -> Ligne {
    Ligne {
        cle: "salaire_base".to_owned(),
        section: "Rémunération du mois, en euros".to_owned(),
        libelle: "Salaire de base".to_owned(),
        valeurs: vec![v("montant", "Montant", "3\u{a0}200,00")],
        note: None,
        sources: vec!["Code du travail, R. 3243-1, 6°".to_owned()],
        rubriques: vec!["salaire_base".to_owned()],
    }
}

/// Ligne de retraite, avec un chiffre dans son libellé.
pub(crate) fn ligne_retraite() -> Ligne {
    Ligne {
        cle: "retraite_complementaire_ceg_et_cet_t1".to_owned(),
        section: "Cotisations et contributions sociales obligatoires, en euros".to_owned(),
        libelle: "Retraite complémentaire, CEG et CET T1".to_owned(),
        valeurs: vec![
            v("base", "Base", "3\u{a0}200,00"),
            v("part_salariale_taux", "Part salariale, taux", "4,01\u{a0}%"),
            v(
                "part_salariale_montant",
                "Part salariale, montant",
                "128,32",
            ),
        ],
        note: None,
        sources: vec!["Code du travail, R. 3243-1, 8° a".to_owned()],
        rubriques: vec!["retraite_t1".to_owned(), "ceg_t1".to_owned()],
    }
}

/// Ligne sensible : absence pour maladie du salarié.
pub(crate) fn ligne_absence_maladie() -> Ligne {
    Ligne {
        cle: "absence_maladie".to_owned(),
        section: "Rémunération du mois, en euros".to_owned(),
        libelle: "Absence maladie".to_owned(),
        valeurs: vec![v("montant", "Montant", "-412,37")],
        note: None,
        sources: vec!["Code du travail, R. 3243-1, 6°".to_owned()],
        rubriques: vec!["absence_maladie".to_owned()],
    }
}

/// Le bulletin synthétique.
pub(crate) fn bulletin() -> BulletinPseudonymise {
    BulletinPseudonymise::nouveau(
        vec![
            ligne_salaire(),
            ligne_absence_maladie(),
            ligne_maladie(),
            ligne_retraite(),
        ],
        &["EXEMPLE Zoé (fictive)"],
        &["Société Fictive Oméga SAS"],
    )
}

#[test]
fn gabarit_cite_chaque_valeur_et_garde_les_sources() {
    let b = bulletin();
    let e = crate::sans_ia(&b, crate::Issue::SansIa);
    assert_eq!(e.lignes.len(), b.lignes().len());
    assert!(!e.contient_texte_genere());
    for (l, x) in b.lignes().iter().zip(&e.lignes) {
        assert_eq!(l.cle, x.cle);
        assert!(x.texte.contains(&l.libelle));
        for v in &l.valeurs {
            assert!(x.texte.contains(&v.texte), "{} : {}", l.cle, x.texte);
        }
        assert_eq!(x.sources, l.sources);
    }
    // La ligne de santé a son explication déterministe : le produit l'explique sans IA.
    assert!(e.lignes[1].texte.contains("Absence maladie"));
}

/// Chaque fonction d'IA a sa fiche de classification AI Act, et chaque fiche une fonction.
#[test]
fn sec_ia_fiche_par_fonction() {
    let dossier = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/ia/fiches");
    let mut fiches: Vec<String> = std::fs::read_dir(dossier)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    fiches.sort();
    let mut attendues: Vec<String> = crate::FONCTIONS.iter().map(|f| format!("{f}.md")).collect();
    attendues.sort();
    assert_eq!(fiches, attendues);
}
