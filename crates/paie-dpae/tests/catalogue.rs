//! Catalogue du signalement DPAE : chargé, cohérent, et refusé dès qu'il est altéré.
#![allow(clippy::arithmetic_side_effects, clippy::unwrap_used, clippy::panic)]

use paie_dpae::catalogue::{Catalogue, Maximum, Usage, sources};

fn charger(blocs: &str, rubriques: &str, types: &str, controles: &str, traitement: &str) -> bool {
    Catalogue::charger(
        blocs,
        rubriques,
        types,
        controles,
        traitement,
        sources::CONSTANTES,
    )
    .is_ok()
}

#[test]
fn dpae_catalogue_charge() {
    let c = Catalogue::p27v01().unwrap();
    assert_eq!(c.blocs().len(), 10);
    assert_eq!(c.controles().len(), 141);
    assert_eq!(
        c.controles()
            .iter()
            .filter(|x| x.non_evalue.is_none())
            .count(),
        62
    );
    assert_eq!(c.bloc("S20.G00.07").unwrap().max, Maximum::Illimite);
    assert_eq!(c.bloc("S21.G00.30").unwrap().max, Maximum::Borne(1));
    assert_eq!(
        c.rubrique("S21.G00.40.083").unwrap().usage,
        Usage::Obligatoire
    );
    assert_eq!(c.rubrique("S20.G00.05.005").unwrap().usage, Usage::Interdit);
    assert_eq!(c.constantes().fraction_signalement, "11");
}

#[test]
fn dpae_catalogue_refuse_les_alterations() {
    use sources::*;
    assert!(charger(BLOCS, RUBRIQUES, TYPES, CONTROLES, TRAITEMENT));
    // Un contrôle sans traitement.
    let t = TRAITEMENT.replacen(
        "[[traitement]]\ncontrole = \"S10.G00.00.007/CCH-11\"",
        "[[traitement]]\ncontrole = \"X\"",
        1,
    );
    assert_ne!(t, TRAITEMENT);
    assert!(!charger(BLOCS, RUBRIQUES, TYPES, CONTROLES, &t));
    // Un contrôle déclaré évalué sans implémentation.
    let t = TRAITEMENT.replacen(
        "controle = \"S21.G00.40.009/CCH-13\"\nstatut = \"non_implemente\"",
        "controle = \"S21.G00.40.009/CCH-13\"\nstatut = \"evalue\"",
        1,
    );
    assert_ne!(t, TRAITEMENT);
    assert!(!charger(BLOCS, RUBRIQUES, TYPES, CONTROLES, &t));
    // Un contrôle implémenté déclaré non évalué.
    let t = TRAITEMENT.replacen(
        "controle = \"S21.G00.40.007/CCH-11\"\nstatut = \"evalue\"",
        "controle = \"S21.G00.40.007/CCH-11\"\nstatut = \"non_implemente\"",
        1,
    );
    assert_ne!(t, TRAITEMENT);
    assert!(!charger(BLOCS, RUBRIQUES, TYPES, CONTROLES, &t));
    // Un bloc répétable qui aurait des enfants : hors du modèle plat.
    let b = BLOCS.replacen(
        "id = \"S21.G00.30\"\nlibelle = \"Salarié\"\nparent = \"S21.G00.11\"\nmin = 1\nmax = \"1\"",
        "id = \"S21.G00.30\"\nlibelle = \"Salarié\"\nparent = \"S21.G00.11\"\nmin = 1\nmax = \"*\"",
        1,
    );
    assert_ne!(b, BLOCS);
    assert!(!charger(&b, RUBRIQUES, TYPES, CONTROLES, TRAITEMENT));
    // Un type inconnu.
    let r = RUBRIQUES.replacen("type = \"DSN_Sexe\"", "type = \"Inconnu\"", 1);
    assert_ne!(r, RUBRIQUES);
    assert!(!charger(BLOCS, &r, TYPES, CONTROLES, TRAITEMENT));
    // Un usage inconnu.
    let r = RUBRIQUES.replacen("usage_dpae = \"O\"", "usage_dpae = \"X\"", 1);
    assert!(!charger(BLOCS, &r, TYPES, CONTROLES, TRAITEMENT));
}
