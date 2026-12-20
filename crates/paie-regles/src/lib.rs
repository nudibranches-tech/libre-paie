//! Règles de droit compilées depuis Catala (backend `catala-rust/`, ADR-0003).
//!
//! Les modules de cette crate sont **engendrés** depuis `regles/` par `just regles-gen`
//! (`scripts/regles-rust.sh`, fichiers de `src/gen/`) et ne se modifient pas à la main :
//! `just regles-derive` régénère et compare au code commité. Un module Catala `M` devient le
//! module Rust `m`, avec une fonction par champ d'application (`fn(MIn) -> Result<M>`). Le code
//! engendré attend ses modules à la racine de la crate (`crate::<module>`).
//!
//! Seuls deux lints du workspace sont levés sur chaque module : `missing_docs` et
//! `missing_debug_implementations`, qui portent sur la forme du code produit. Tous les autres
//! s'appliquent, dont l'interdiction de `unwrap`, `expect`, `panic` et de l'indexation : une
//! régression du backend qui en produirait serait refusée par clippy.

#![forbid(unsafe_code)]

pub use catala_runtime as runtime;
pub use catala_stdlib as stdlib;

macro_rules! module_engendre {
    ($nom:ident, $chemin:literal) => {
        #[doc = concat!("Module engendré depuis `regles/` : `", $chemin, "`.")]
        #[allow(missing_docs, missing_debug_implementations)]
        #[path = $chemin]
        pub mod $nom;
    };
}

module_engendre!(arrondis, "gen/arrondis.rs");
module_engendre!(assiettes, "gen/assiettes.rs");
module_engendre!(cotisations, "gen/cotisations.rs");
module_engendre!(nets, "gen/nets.rs");
module_engendre!(rgdu, "gen/rgdu.rs");
module_engendre!(pas, "gen/pas.rs");
module_engendre!(heures_supplementaires, "gen/heures_supplementaires.rs");
module_engendre!(syntec_minima, "gen/syntec_minima.rs");
module_engendre!(syntec_modalites, "gen/syntec_modalites.rs");
module_engendre!(syntec_prime_vacances, "gen/syntec_prime_vacances.rs");
module_engendre!(syntec_maintien_maladie, "gen/syntec_maintien_maladie.rs");
module_engendre!(conges_payes, "gen/conges_payes.rs");
module_engendre!(protection_sociale, "gen/protection_sociale.rs");
module_engendre!(versement_sante, "gen/versement_sante.rs");

/// Texte du code engendré, par module (chemin relatif à `src/`) : sert à l'empreinte de la
/// version du moteur inscrite dans chaque bulletin (ADR-0005).
pub const SOURCES_ENGENDREES: &[(&str, &str)] = &[
    ("gen/arrondis.rs", include_str!("gen/arrondis.rs")),
    ("gen/assiettes.rs", include_str!("gen/assiettes.rs")),
    ("gen/cotisations.rs", include_str!("gen/cotisations.rs")),
    ("gen/nets.rs", include_str!("gen/nets.rs")),
    ("gen/rgdu.rs", include_str!("gen/rgdu.rs")),
    ("gen/pas.rs", include_str!("gen/pas.rs")),
    (
        "gen/heures_supplementaires.rs",
        include_str!("gen/heures_supplementaires.rs"),
    ),
    ("gen/syntec_minima.rs", include_str!("gen/syntec_minima.rs")),
    (
        "gen/syntec_modalites.rs",
        include_str!("gen/syntec_modalites.rs"),
    ),
    (
        "gen/syntec_prime_vacances.rs",
        include_str!("gen/syntec_prime_vacances.rs"),
    ),
    (
        "gen/syntec_maintien_maladie.rs",
        include_str!("gen/syntec_maintien_maladie.rs"),
    ),
    ("gen/conges_payes.rs", include_str!("gen/conges_payes.rs")),
    (
        "gen/protection_sociale.rs",
        include_str!("gen/protection_sociale.rs"),
    ),
    (
        "gen/versement_sante.rs",
        include_str!("gen/versement_sante.rs"),
    ),
];
