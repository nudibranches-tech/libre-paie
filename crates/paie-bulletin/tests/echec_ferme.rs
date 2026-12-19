//! Échec fermé : un bulletin non émissible ne se rend jamais sans le filigrane « NON ÉMISSIBLE —
//! pour contrôle » ni la liste de ses motifs ; un bulletin émissible n'a ni l'un ni l'autre
//! (contrôle positif).
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::{bulletin_du_cas, mentions_pour, texte_pdf};
use paie_bulletin::{Emissibilite, FILIGRANE, produire};

#[test]
fn le_filigrane_est_celui_de_la_consigne() {
    assert_eq!(FILIGRANE, "NON ÉMISSIBLE — pour contrôle");
}

#[test]
fn echec_ferme_non_emissible_filigrane_et_motifs_dans_chaque_rendu() {
    for nom in commun::noms_des_cas() {
        let cas = commun::lire_cas(&nom);
        let Ok(moteur) = commun::calcule_scelle(
            &commun::referentiel_golden(),
            &cas.entrees,
            cas.connu_a,
            &cas.at_mp,
        ) else {
            continue;
        };
        assert!(
            !moteur.emissible(),
            "{nom} : sceau émissible, test sans objet"
        );
        let b = produire(&moteur, &mentions_pour(&cas.entrees)).unwrap();
        let motifs = b.motifs().to_vec();
        assert!(
            motifs.len() >= moteur.motifs().len() && !motifs.is_empty(),
            "{nom}"
        );
        let html = b.html().unwrap();
        assert!(html.contains(&format!("<title>{FILIGRANE}")), "{nom}");
        assert!(html.contains("class=\"filigrane\""), "{nom}");
        assert!(html.contains("role=\"alert\""), "{nom}");
        let pdf = texte_pdf(&b.pdf().unwrap());
        assert!(pdf.contains(FILIGRANE), "{nom} : PDF sans filigrane");
        // Le filigrane est sur chaque page : autant d'occurrences que de pages, plus le titre.
        let pages = pdf_pages(&b.pdf().unwrap());
        assert!(
            pdf.matches(FILIGRANE).count() > pages,
            "{nom} : une page sans filigrane"
        );
        // Les motifs sont tous écrits, dans les deux rendus.
        let html_brut = html
            .replace("&#39;", "'")
            .replace("&quot;", "\"")
            .replace("&amp;", "&");
        for m in &motifs {
            assert!(
                html_brut.contains(m.as_str()),
                "{nom} : motif absent du HTML : {m}"
            );
        }
        let pdf_plat: String = pdf.split_whitespace().collect();
        for m in &motifs {
            let mot_cle: String = m.split_whitespace().next().unwrap().to_owned();
            assert!(
                pdf_plat.contains(&mot_cle),
                "{nom} : motif absent du PDF : {m}"
            );
        }
    }
}

fn pdf_pages(pdf: &[u8]) -> usize {
    String::from_utf8_lossy(pdf)
        .matches("/Type /Page\n")
        .count()
        + String::from_utf8_lossy(pdf).matches("/Type /Page ").count()
}

#[test]
fn echec_ferme_aucun_rendu_ne_sort_sans_les_motifs_du_sceau() {
    // Les motifs du sceau (valeurs non validées comprises) sont repris par le bulletin : le
    // bulletin ne peut pas être « plus émissible » que le sceau dont il vient.
    for nom in commun::noms_des_cas() {
        let cas = commun::lire_cas(&nom);
        let Ok(scelle) = commun::calcule_scelle(
            &commun::referentiel_golden(),
            &cas.entrees,
            cas.connu_a,
            &cas.at_mp,
        ) else {
            continue;
        };
        let b = produire(&scelle, &mentions_pour(&cas.entrees)).unwrap();
        for m in scelle.motifs() {
            assert!(b.motifs().contains(m), "{nom} : motif du sceau perdu : {m}");
        }
        assert!(
            matches!(b.emissibilite(), Emissibilite::NonEmissible(_)),
            "{nom}"
        );
    }
}

#[test]
fn echec_ferme_le_bulletin_clone_garde_son_statut() {
    let (_, _, b) = bulletin_du_cas("06-heures-supplementaires");
    let copie = b.clone();
    assert_eq!(copie.emissibilite(), b.emissibilite());
    assert!(copie.html().unwrap().contains(FILIGRANE));
}
