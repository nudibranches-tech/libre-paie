//! Le validateur lit une entrée non fiable : aucune entrée ne le fait paniquer, et son rapport ne
//! recopie jamais une valeur lue.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    clippy::indexing_slicing
)]

mod commun;

use commun::*;
use paie_dpae::valider;
use proptest::prelude::*;

const CDI: &[u8] = include_bytes!("../../../fixtures/dpae/generees/dpae_cdi.dsn");

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn dpae_validation_octets_quelconques(octets in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let _ = valider(&catalogue(), &octets, Some(&parametres(8)));
    }

    #[test]
    fn dpae_validation_fixture_alteree(position in 0usize..CDI.len(), octet in any::<u8>(), coupe in 0usize..CDI.len()) {
        let mut o = CDI.to_vec();
        o[position] = octet;
        let r = valider(&catalogue(), &o, Some(&parametres(8)));
        let rendu = format!("{r:?}");
        prop_assert!(!rendu.contains(NIR) && !rendu.contains(NOM));
        let _ = valider(&catalogue(), &CDI[..coupe], None);
    }

    #[test]
    fn dpae_validation_lignes_permutees(i in 0usize..50, j in 0usize..50) {
        let texte = std::str::from_utf8(CDI).unwrap();
        let mut l: Vec<&str> = texte.lines().collect();
        let n = l.len();
        l.swap(i % n, j % n);
        let o = format!("{}\n", l.join("\n"));
        let r = valider(&catalogue(), o.as_bytes(), Some(&parametres(8)));
        prop_assert!(i % n == j % n || !r.anomalies.is_empty() || l[i % n] == l[j % n]);
    }
}
