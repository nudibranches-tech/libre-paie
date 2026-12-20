//! Fuzzing du validateur du signalement DPAE : aucune entrée ne doit provoquer de panique.
#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use paie_dpae::{Catalogue, valider};

static CATALOGUE: OnceLock<Option<Catalogue>> = OnceLock::new();

fuzz_target!(|octets: &[u8]| {
    if let Some(catalogue) = CATALOGUE.get_or_init(|| Catalogue::p27v01().ok()) {
        let _ = valider(catalogue, octets, None);
    }
});
