//! PDF : mêmes entrées, mêmes octets ; structure valide ; texte lisible.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::{bulletin_du_cas, noms_des_cas, texte_pdf};
use sha2::{Digest, Sha256};

#[test]
fn pdf_deterministe_memes_entrees_memes_octets() {
    for nom in [
        "06-heures-supplementaires",
        "10-cadre-au-dessus-de-4-plafonds",
    ] {
        let (_, _, a) = bulletin_du_cas(nom);
        let (_, _, b) = bulletin_du_cas(nom);
        let (pa, pb) = (a.pdf().unwrap(), b.pdf().unwrap());
        assert_eq!(Sha256::digest(&pa), Sha256::digest(&pb), "{nom}");
        assert_eq!(pa, pb, "{nom}");
        assert_eq!(pa, a.pdf().unwrap(), "{nom} : deux rendus du même objet");
        // Aucune date ni identifiant aléatoire.
        let t = String::from_utf8_lossy(&pa);
        assert!(
            !t.contains("CreationDate") && !t.contains("ModDate") && !t.contains("/ID"),
            "{nom}"
        );
    }
}

#[test]
fn pdf_deux_cas_differents_donnent_deux_pdf_differents() {
    let (_, _, a) = bulletin_du_cas("02-etam-35h-au-smic");
    let (_, _, b) = bulletin_du_cas("06-heures-supplementaires");
    assert_ne!(a.pdf().unwrap(), b.pdf().unwrap());
}

#[test]
fn pdf_structure_et_texte() {
    for nom in noms_des_cas() {
        let cas = commun::lire_cas(&nom);
        let Ok(m) = commun::calcule_scelle(
            &commun::referentiel_golden(),
            &cas.entrees,
            cas.connu_a,
            &cas.at_mp,
        ) else {
            continue;
        };
        let b = paie_bulletin::produire(&m, &commun::mentions_pour(&cas.entrees)).unwrap();
        let pdf = b.pdf().unwrap();
        assert!(pdf.starts_with(b"%PDF-1."), "{nom}");
        assert!(
            pdf.ends_with(b"%%EOF\n") || pdf.ends_with(b"%%EOF"),
            "{nom}"
        );
        let t = texte_pdf(&pdf);
        for attendu in [
            "MONTANT BRUT",
            "MONTANT NET SOCIAL",
            "MONTANT NET A PAYER (en Euros)",
            "sans limitation de durée",
        ] {
            assert!(t.contains(attendu), "{nom} : {attendu}");
        }
    }
}
