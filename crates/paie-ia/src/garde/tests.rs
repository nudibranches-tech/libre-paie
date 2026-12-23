//! Tests du garde-fou : chaque barrière refuse son cas et admet son contrôle positif. Les tests
//! « mutation » prouvent que chacune des deux barrières (prose, nombres) arrête seule un nombre
//! inventé.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::collections::BTreeSet;

use proptest::prelude::*;

use super::*;
use crate::tests::{ligne_maladie, ligne_retraite, ligne_salaire};

fn ok(texte: &str) -> String {
    verifier_et_rendre(texte, &ligne_maladie()).unwrap_or_else(|r| panic!("{texte} : {r:?}"))
}

fn refus(texte: &str) -> Rejet {
    match verifier_et_rendre(texte, &ligne_maladie()) {
        Ok(t) => panic!("accepté à tort : {texte} → {t}"),
        Err(r) => r,
    }
}

const BON: &str = "Cette ligne finance l'assurance maladie de la Sécurité sociale. L'employeur paie {{part_employeur_montant}}, soit {{part_employeur_taux}} appliqué à {{base}}.";

#[test]
fn controle_positif_texte_a_jetons_accepte_et_rendu_avec_libelle() {
    let t = ok(BON);
    assert!(t.contains("224,00 (part employeur, montant)"), "{t}");
    assert!(t.contains("7,00\u{a0}% (part employeur, taux)"), "{t}");
    assert!(t.contains("3\u{a0}200,00 (base)"), "{t}");
    assert!(!t.contains("{{"));
}

#[test]
fn sec_ia_jeton_rendu_avec_libelle() {
    assert_eq!(
        ok("La ligne {{libelle}} est une cotisation."),
        "La ligne « Sécurité Sociale Maladie Maternité Invalidité Décès » est une cotisation."
    );
}

#[test]
fn sec_ia_texte_avec_chiffre_rejete() {
    // Un nombre imprimé sur le bulletin, mais écrit par le modèle hors jeton : refusé.
    assert_eq!(refus("L'employeur paie 224,00 ce mois-ci."), Rejet::Chiffre);
    assert_eq!(refus("Un montant de 3 euros."), Rejet::Chiffre);
    assert_eq!(refus("Le 3e trimestre."), Rejet::Chiffre);
    assert_eq!(refus("Chiffre pleine chasse : ３."), Rejet::Chiffre);
    assert_eq!(refus("Exposant : x²."), Rejet::Chiffre);
    assert_eq!(refus("Chiffre romain : Ⅻ."), Rejet::Chiffre);
    assert_eq!(refus("Chiffre arabe-indien : ٣."), Rejet::Chiffre);
    assert_eq!(refus("Fraction : ½."), Rejet::Chiffre);
}

#[test]
fn sec_ia_texte_nombre_en_lettres_rejete() {
    for t in [
        "Huit fois rien.",
        "Le taux vaut zéro.",
        "Vingt-deux.",
        "Deux cotisations.",
        "Cent.",
    ] {
        assert_eq!(refus(t), Rejet::NombreEnLettres, "{t}");
    }
}

#[test]
fn sec_ia_texte_un_suivi_d_unite_rejete() {
    for t in [
        "Pendant une heure.",
        "Depuis un mois.",
        "Sur une semaine.",
        "Après un an.",
        "Un point de plus.",
        "Un euro.",
    ] {
        assert!(
            matches!(refus(t), Rejet::UnSuiviDUnite | Rejet::Monnaie),
            "{t}"
        );
    }
    assert_eq!(refus("Pendant une heure."), Rejet::UnSuiviDUnite);
    // Contrôle positif : article devant un autre mot.
    ok("Une cotisation patronale, calculée sur un plafond.");
}

#[test]
fn sec_ia_texte_ordinal_rejete() {
    for t in [
        "Le premier versement.",
        "La deuxième ligne.",
        "La dernière fois.",
        "Le énième rappel.",
    ] {
        assert_eq!(refus(t), Rejet::Ordinal, "{t}");
    }
}

#[test]
fn sec_ia_texte_mois_ou_jour_rejete() {
    for t in [
        "Depuis mars.",
        "En janvier.",
        "Payé le lundi.",
        "Depuis août.",
    ] {
        assert_eq!(refus(t), Rejet::Calendrier, "{t}");
    }
}

#[test]
fn sec_ia_texte_fraction_rejetee() {
    for t in [
        "La moitié du salaire.",
        "Un quart.",
        "Le double.",
        "Le tiers payant.",
    ] {
        assert_eq!(refus(t), Rejet::Fraction, "{t}");
    }
}

#[test]
fn sec_ia_texte_collectif_rejete() {
    for t in ["Une quinzaine.", "Une douzaine de lignes.", "Une centaine."] {
        assert!(
            matches!(refus(t), Rejet::Fraction | Rejet::UnSuiviDUnite),
            "{t}"
        );
    }
    assert_eq!(refus("La douzaine."), Rejet::Fraction);
}

#[test]
fn sec_ia_texte_pourcentage_en_lettres_rejete() {
    assert_eq!(refus("Sept pour cent."), Rejet::NombreEnLettres);
    assert_eq!(refus("Un pourcentage du brut."), Rejet::Monnaie);
    assert_eq!(refus("Exprimé en pourcent."), Rejet::Monnaie);
}

#[test]
fn sec_ia_texte_unite_rejetee() {
    assert_eq!(refus("Montant en %."), Rejet::Monnaie);
    assert_eq!(refus("Montant en €."), Rejet::Monnaie);
    assert_eq!(refus("Montant en euros."), Rejet::Monnaie);
    assert_eq!(refus("Montant en ‰."), Rejet::Monnaie);
}

#[test]
fn sec_ia_sujet_interdit_rejete() {
    for t in [
        "Le salarié était malade.",
        "Une hospitalisation explique la ligne.",
        "Sa performance justifie la ligne.",
        "Son comportement explique la ligne.",
        "Son état de santé.",
        "Une grossesse explique la ligne.",
    ] {
        assert_eq!(refus(t), Rejet::Sujet, "{t}");
    }
    // Contrôle positif : un mot du libellé de la ligne désigne la cotisation, pas la personne.
    ok("Cotisation maladie, maternité, invalidité et décès de la Sécurité sociale.");
}

#[test]
fn sec_ia_jeton_inconnu_rejete() {
    assert_eq!(
        refus("Montant {{montant_inexistant}}."),
        Rejet::JetonInconnu
    );
}

#[test]
fn sec_ia_jeton_autre_ligne_rejete() {
    // `part_salariale_montant` existe sur la ligne de retraite, pas sur la ligne expliquée.
    assert!(verifier_et_rendre("Retenue {{part_salariale_montant}}.", &ligne_retraite()).is_ok());
    assert_eq!(
        refus("Retenue {{part_salariale_montant}}."),
        Rejet::JetonInconnu
    );
}

#[test]
fn sec_ia_jeton_mal_forme_rejete() {
    for t in [
        "{{Base}}",
        "{base}",
        "{{base",
        "base}}",
        "{{ base }}",
        "{{}}",
        "{{{base}}}",
    ] {
        assert_eq!(refus(t), Rejet::JetonMalForme, "{t}");
    }
}

#[test]
fn texte_vide_ou_trop_long_rejete() {
    assert_eq!(refus("  "), Rejet::Longueur);
    assert_eq!(refus(&"a".repeat(TEXTE_MAX + 1)), Rejet::Longueur);
    ok(&"a".repeat(TEXTE_MAX));
}

#[test]
fn chiffre_du_libelle_admis_seulement_sur_sa_ligne() {
    let l = ligne_retraite();
    assert!(verifier_et_rendre("Tranche T1 de la retraite complémentaire.", &l).is_ok());
    assert_eq!(
        verifier_et_rendre("Tranche T2 de la retraite complémentaire.", &l),
        Err(Rejet::Chiffre)
    );
    assert_eq!(refus("Tranche T1."), Rejet::Chiffre);
}

#[test]
fn sec_ia_nombre_invente_rejete_par_la_seconde_barriere() {
    let admis = nombres_de_la_ligne(&ligne_maladie());
    assert!(verifier_nombres("payé 224,00 sur 3\u{a0}200,00 à 7,00 %", &admis).is_ok());
    for invente in [
        "payé 225,00",
        "payé 1\u{a0}234,56",
        "taux 7,01 %",
        "base 3200",
    ] {
        assert_eq!(
            verifier_nombres(invente, &admis),
            Err(Rejet::NombreAbsentDuBulletin),
            "{invente}"
        );
    }
    // Un nombre d'une autre ligne du bulletin n'est pas admis sur celle-ci.
    assert_eq!(
        verifier_nombres("retenue 128,32", &admis),
        Err(Rejet::NombreAbsentDuBulletin)
    );
    assert_eq!(verifier_nombres("chiffre romain Ⅻ", &admis), Ok(()));
    assert_eq!(
        verifier_nombres("chiffre ٣", &admis),
        Err(Rejet::NombreAbsentDuBulletin)
    );
}

#[test]
fn nombres_extraits_avec_separateurs() {
    assert_eq!(
        nombres("a 3\u{a0}200,00 b 7,00 % c -12.5 d 1 2").unwrap(),
        ["3200,00", "7,00", "12.5", "12"]
    );
    assert_eq!(nombres("１２").unwrap(), ["12"]);
}

/// Mutation de la première barrière : sans elle (seconde barrière seule), un nombre inventé est
/// quand même refusé. Mutation de la seconde : sans elle (première seule), aussi.
#[test]
fn sec_ia_chaque_barriere_arrete_seule_un_nombre_invente() {
    let l = ligne_maladie();
    let admis = nombres_de_la_ligne(&l);
    let invente = "L'employeur paie 999,99.";
    assert!(
        verifier_nombres(invente, &admis).is_err(),
        "seconde barrière seule"
    );
    assert_eq!(
        verifier_prose(invente, &mots(&l.libelle).into_iter().collect()),
        Err(Rejet::Chiffre),
        "première barrière seule"
    );
}

#[test]
fn ligne_salaire_jeton_montant() {
    let t = verifier_et_rendre(
        "Le salaire de base du contrat : {{montant}}.",
        &ligne_salaire(),
    )
    .unwrap();
    assert_eq!(
        t,
        "Le salaire de base du contrat : 3\u{a0}200,00 (montant)."
    );
}

fn alphabet() -> impl Strategy<Value = String> {
    let morceaux = prop::sample::select(vec![
        "Le ",
        "salaire ",
        "{{base}}",
        "{{part_employeur_taux}}",
        "{{montant}}",
        "{{",
        "}}",
        "1",
        "224,00",
        "deux ",
        "une ",
        "heure ",
        "mars ",
        "maladie ",
        "malade ",
        "%",
        "€",
        " ",
        ", ",
        ".",
        "x",
        "３",
        "Ⅻ",
        "T1 ",
        "premier ",
        "{{libelle}}",
    ]);
    prop::collection::vec(morceaux, 0..24).prop_map(|v| v.concat())
}

proptest! {
    /// Aucun texte accepté ne contient, hors jetons, un caractère `N*` ou un mot des listes ; et
    /// chaque nombre du texte rendu est imprimé sur la ligne.
    #[test]
    fn sec_ia_propriete_texte_accepte(t in alphabet()) {
        let l = ligne_maladie();
        if let Ok(rendu) = verifier_et_rendre(&t, &l) {
            let mut prose = String::new();
            for s in segments(&t).unwrap() {
                if let Segment::Prose(p) = s { prose.push_str(p); prose.push(' '); }
            }
            prop_assert!(!prose.chars().any(char::is_numeric), "{t}");
            let listes = listes();
            for m in mots(&prose) {
                prop_assert!(!listes.nombres.contains(&m) && !listes.calendrier.contains(&m), "{t}");
            }
            let admis: BTreeSet<String> = nombres_de_la_ligne(&l);
            for n in nombres(&rendu).unwrap() {
                prop_assert!(admis.contains(&n), "{rendu}");
            }
        }
    }
}

/// Sur le chemin complet, la seconde barrière arrête seule un nombre recomposé à partir des
/// chiffres admis du libellé (« 1,5 » imprimé, « 5,1 » écrit) : la prose passe, pas le texte rendu.
#[test]
fn sec_ia_seconde_barriere_seule_sur_le_chemin_complet() {
    let mut l = ligne_maladie();
    l.libelle = "Taux réduit 1,5".to_owned();
    assert!(verifier_et_rendre("Le taux réduit 1,5 s'applique.", &l).is_ok());
    assert_eq!(
        verifier_et_rendre("Le taux réduit 5,1 s'applique.", &l),
        Err(Rejet::NombreAbsentDuBulletin)
    );
}
