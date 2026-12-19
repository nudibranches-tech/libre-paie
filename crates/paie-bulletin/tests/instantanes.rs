//! Instantanés HTML de deux bulletins de référence, relus par un humain (voir
//! `tests/instantanes/RELECTURE.md`). Toute différence fait échouer le test : un changement de
//! présentation se relit et se valide. Régénérer : `REGENERER_INSTANTANES=1 cargo test -p
//! paie-bulletin --test instantanes`, puis relire le diff.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::bulletin_du_cas;

/// Préfixes des empreintes du pied de traçabilité : code engendré des règles, entrées, référentiel.
const EMPREINTES: [&str; 3] = ["regles sha256:", "· entrées ", "· référentiel "];

/// Remplace chaque empreinte (64 chiffres hexadécimaux) par un jeton stable : elles changent à
/// chaque régénération de `paie-regles` ou de `referentiel/`, sans rapport avec la présentation.
/// Les montants, libellés, mentions et la position des règles citées restent comparés ; les
/// empreintes sont contrôlées à part (`empreintes_presentes_et_bien_formees`).
fn avec_jetons(html: &str) -> String {
    let mut sortie = html.to_owned();
    for debut in EMPREINTES {
        if let Some(i) = sortie.find(debut) {
            let apres = i + debut.len();
            let fin = sortie[apres..]
                .find(|c: char| !c.is_ascii_hexdigit())
                .map_or(sortie.len(), |k| apres + k);
            if fin - apres == 64 {
                sortie = format!("{}{debut}<empreinte>{}", &sortie[..i], &sortie[fin..]);
            }
        }
    }
    sortie
}

const CAS: [&str; 2] = ["06-heures-supplementaires", "07-conges-dixieme"];

#[test]
fn instantanes_html_des_bulletins_de_reference() {
    let dossier = commun::racine().join("crates/paie-bulletin/tests/instantanes");
    for nom in CAS {
        let (_, _, b) = bulletin_du_cas(nom);
        let html = b.html().unwrap();
        let chemin = dossier.join(format!("{nom}.html"));
        if std::env::var_os("REGENERER_INSTANTANES").is_some() {
            std::fs::write(&chemin, &html).unwrap();
        }
        let attendu = std::fs::read_to_string(&chemin)
            .unwrap_or_else(|e| panic!("{nom} : instantané absent ({e})"));
        assert!(
            avec_jetons(&attendu) == avec_jetons(&html),
            "{nom} : l'instantané HTML a changé ; relire puis régénérer"
        );
    }
}

#[test]
fn empreintes_presentes_et_bien_formees() {
    for nom in CAS {
        let (_, scelle, b) = bulletin_du_cas(nom);
        let html = b.html().unwrap();
        // Le pied de traçabilité reprend les empreintes du calcul, tout en hexadécimal sur 64 chiffres.
        let r = &scelle.bulletin().rejeu;
        for e in [&r.empreinte_entrees, &r.empreinte_instantane] {
            assert_eq!(e.len(), 64, "{nom}");
            assert!(e.chars().all(|c| c.is_ascii_hexdigit()), "{nom}");
            assert!(
                html.contains(e.as_str()),
                "{nom} : empreinte absente du pied"
            );
        }
        assert!(r.version_moteur.contains("sha256:"), "{nom}");
        // Le masquage ne cache rien d'autre : sans jeton, aucune empreinte ne subsiste.
        let masque = avec_jetons(&html);
        assert_eq!(masque.matches("<empreinte>").count(), 3, "{nom}");
        assert!(!masque.contains(r.empreinte_entrees.as_str()));
    }
}
