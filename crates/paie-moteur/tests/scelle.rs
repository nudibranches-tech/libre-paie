//! Le bulletin scellé : statut recalculé, empreinte vérifiable, aucune écriture possible
//! (les contournements qui ne doivent pas compiler sont des `compile_fail` de `src/scelle.rs`).
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod commun;

use commun::{lire_cas, referentiel_golden};
use paie_moteur::{besoins, calculer, calculer_scelle, resoudre_instantane};

fn instantane(
    nom: &str,
) -> (
    paie_moteur::EntreesBulletin,
    paie_moteur::Bulletin,
    paie_moteur::BulletinScelle,
) {
    let cas = lire_cas(nom);
    let r = referentiel_golden();
    let inst = resoudre_instantane(
        &r,
        &besoins(&cas.entrees),
        cas.entrees.date_fait_generateur,
        cas.connu_a,
        &commun::SurchargeAtMp(cas.at_mp.clone()),
    )
    .unwrap();
    let b = calculer(&cas.entrees, &inst).unwrap();
    let s = calculer_scelle(&cas.entrees, &inst).unwrap();
    (cas.entrees, b, s)
}

#[test]
fn scelle_contient_exactement_le_calcul() {
    let (entrees, b, s) = instantane("06-heures-supplementaires");
    assert_eq!(s.bulletin(), &b);
    assert_eq!(s.entrees(), &entrees);
    assert!(s.verifier());
    assert_eq!(s.empreinte().len(), 64);
}

#[test]
fn scelle_non_emissible_a_des_motifs_et_inversement() {
    let (_, b, s) = instantane("06-heures-supplementaires");
    assert!(!s.emissible());
    assert!(!s.motifs().is_empty());
    assert!(s.motifs().len() >= b.motifs_non_emissible.len());
    // Valeurs du référentiel non validées : elles comptent dans les motifs du sceau.
    if !b.valeurs_non_validees.is_empty() {
        assert!(s.motifs().iter().any(|m| m.contains("non validée")));
    }
}

#[test]
fn scelle_deux_scelles_du_meme_calcul_ont_la_meme_empreinte_et_deux_calculs_non() {
    let (_, _, a) = instantane("06-heures-supplementaires");
    let (_, _, a2) = instantane("06-heures-supplementaires");
    let (_, _, b) = instantane("02-etam-35h-au-smic");
    assert_eq!(a.empreinte(), a2.empreinte());
    assert_ne!(a.empreinte(), b.empreinte());
}
