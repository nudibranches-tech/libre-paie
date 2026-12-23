//! Lignes explicables : chaque valeur est une cellule imprimée telle quelle, chaque ligne a sa
//! source, et aucune donnée d'identité n'en sort.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use std::collections::BTreeSet;

use commun::bulletin_du_cas;

const CAS: [&str; 4] = [
    "02-etam-35h-au-smic",
    "05-arret-maladie-maintien-syntec",
    "06-heures-supplementaires",
    "10-cadre-au-dessus-de-4-plafonds",
];

#[test]
fn chaque_valeur_est_imprimee_telle_quelle_dans_le_bulletin() {
    for nom in CAS {
        let (_, _, b) = bulletin_du_cas(nom);
        let h = b.html().unwrap();
        let lignes = b.lignes_explicables().unwrap();
        assert!(lignes.len() > 10, "{nom} : {} lignes", lignes.len());
        for l in &lignes {
            assert!(
                h.contains(&maud::html! { (l.libelle) }.into_string()),
                "{nom} : libellé {}",
                l.libelle
            );
            for v in &l.valeurs {
                assert!(
                    h.contains(&format!(">{}<", v.texte))
                        || h.contains(&format!(">{} €<", v.texte)),
                    "{nom} : {} / {} = {:?} absent du HTML",
                    l.libelle,
                    v.champ,
                    v.texte
                );
            }
        }
    }
}

#[test]
fn chaque_ligne_cite_sa_mention_et_ses_regles() {
    let (_, _, b) = bulletin_du_cas("06-heures-supplementaires");
    let lignes = b.lignes_explicables().unwrap();
    for l in &lignes {
        assert!(
            l.sources.first().is_some_and(|s| s.contains("LEGIARTI")),
            "{} : {:?}",
            l.cle,
            l.sources
        );
    }
    let maladie = lignes.iter().find(|l| l.cle == "maladie").unwrap();
    assert_eq!(
        maladie.section,
        "Cotisations et contributions sociales obligatoires, en euros"
    );
    assert!(
        maladie
            .sources
            .iter()
            .any(|s| s.contains("regles/legal/cotisations.catala_fr"))
    );
    let champs: Vec<&str> = maladie.valeurs.iter().map(|v| v.champ.as_str()).collect();
    assert!(
        champs.contains(&"base") && champs.contains(&"part_employeur_taux"),
        "{champs:?}"
    );
    let pas = lignes
        .iter()
        .find(|l| l.libelle.contains("PRÉLEVÉ À LA SOURCE"))
        .unwrap();
    assert_eq!(pas.rubriques, ["pas"]);
    assert!(
        lignes
            .iter()
            .any(|l| l.cle == "montant_net_a_payer_en_euros")
    );
    assert!(lignes.iter().any(|l| l.cle == "salaire_base"));
}

#[test]
fn cles_uniques_et_stables() {
    for nom in CAS {
        let (_, _, b) = bulletin_du_cas(nom);
        let a = b.lignes_explicables().unwrap();
        let cles: BTreeSet<&str> = a.iter().map(|l| l.cle.as_str()).collect();
        assert_eq!(cles.len(), a.len(), "{nom} : clé en double");
        assert_eq!(a, b.lignes_explicables().unwrap(), "{nom} : déterministe");
    }
}

#[test]
fn aucune_donnee_d_identite() {
    for nom in CAS {
        let (cas, _, b) = bulletin_du_cas(nom);
        let e = b.entete();
        let mut interdits = vec![
            e.salarie_nom.clone(),
            e.employeur_nom.clone(),
            e.siret.clone(),
        ];
        interdits.extend(e.matricule.clone());
        interdits.extend(e.employeur_adresse.iter().cloned());
        let _ = cas;
        for l in b.lignes_explicables().unwrap() {
            let tout = format!("{l:?}");
            for x in &interdits {
                assert!(!tout.contains(x.as_str()), "{nom} : {x} dans {}", l.cle);
            }
        }
    }
}
