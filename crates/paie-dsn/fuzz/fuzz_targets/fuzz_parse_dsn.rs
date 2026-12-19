//! Fuzzing du parseur et du validateur DSN : aucune entrée ne doit provoquer de panique.
#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use paie_dsn::{Norme, physique, valider};

static NORME: OnceLock<Option<Norme>> = OnceLock::new();

fuzz_target!(|octets: &[u8]| {
    // Le format physique seul, puis la chaîne complète (structure et contrôles).
    let _ = physique::lire(octets);
    if let Some(norme) = NORME.get_or_init(|| Norme::p27v01().ok()) {
        let _ = valider(norme, octets);
    }
});
