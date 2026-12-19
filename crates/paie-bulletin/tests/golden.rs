//! Les bulletins de référence de `tests/golden/cas/` passent par le bulletin clarifié.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::{calcule_scelle, lire_cas, mentions_pour, noms_des_cas, referentiel_golden};
use paie_bulletin::{Emissibilite, produire};
use paie_types::Montant;

fn montant(cas: &commun::Cas, cle: &str) -> Montant {
    cas.attendu[cle].as_str().unwrap().parse().unwrap()
}

#[test]
fn regle_golden_tous_les_cas_passent_par_le_bulletin() {
    let referentiel = referentiel_golden();
    let noms = noms_des_cas();
    assert!(noms.len() >= 11, "cas trouvés : {noms:?}");
    let (mut bulletins, mut refus) = (0, 0);
    for nom in &noms {
        let cas = lire_cas(nom);
        let moteur = match calcule_scelle(&referentiel, &cas.entrees, cas.connu_a, &cas.at_mp) {
            Ok(b) => b,
            Err(_) => {
                // Échec fermé du moteur : le cas attend une erreur, il n'y a pas de bulletin.
                assert!(cas.attendu.contains_key("erreur"), "{nom}");
                refus += 1;
                continue;
            }
        };
        let b = produire(&moteur, &mentions_pour(&cas.entrees))
            .unwrap_or_else(|e| panic!("{nom} : {e}"));
        assert_eq!(b.brut(), montant(&cas, "brut"), "{nom} brut");
        assert_eq!(b.net_social(), montant(&cas, "montant_net_social"), "{nom}");
        assert_eq!(b.net_a_payer(), montant(&cas, "net_a_payer"), "{nom}");
        assert_eq!(
            b.net_imposable().mois,
            montant(&cas, "net_imposable"),
            "{nom}"
        );
        assert_eq!(b.pas().montant, montant(&cas, "pas"), "{nom}");
        assert_eq!(
            b.total_verse_employeur(),
            montant(&cas, "cout_employeur"),
            "{nom}"
        );
        let attendu_avant_impot = montant(&cas, "net_a_payer_avant_impot");
        assert_eq!(b.net_avant_impot(), attendu_avant_impot, "{nom}");
        // Tous les bulletins de référence sont non émissibles aujourd'hui (périmètre incomplet) :
        // le bulletin le dit, dans ses deux rendus.
        assert!(
            matches!(b.emissibilite(), Emissibilite::NonEmissible(_)),
            "{nom}"
        );
        assert!(
            b.html().unwrap().contains(paie_bulletin::FILIGRANE),
            "{nom}"
        );
        assert!(!b.pdf().unwrap().is_empty(), "{nom}");
        bulletins += 1;
    }
    assert!(
        bulletins >= 10 && refus >= 1,
        "{bulletins} bulletins, {refus} refus"
    );
}
