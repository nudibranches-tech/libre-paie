//! Bibliothèque standard de Catala 1.3.2, compilée en Rust.
//!
//! Les modules de `gen/` sont engendrés par `scripts/generer-stdlib.sh` ; les
//! modules externes (`*_internal`) sont écrits à la main dans `internal/`.
#![forbid(unsafe_code)]

extern crate self as catala_stdlib;

#[path = "internal/exposant.rs"]
mod exposant;

#[path = "internal/date_internal.rs"]
pub mod date_internal;
#[path = "internal/decimal_internal.rs"]
pub mod decimal_internal;
#[path = "internal/list_internal.rs"]
pub mod list_internal;
#[path = "internal/money_internal.rs"]
pub mod money_internal;
#[path = "internal/period_internal.rs"]
pub mod period_internal;

#[allow(missing_docs)]
#[path = "gen/date_en.rs"]
pub mod date_en;
#[allow(missing_docs)]
#[path = "gen/date_fr.rs"]
pub mod date_fr;
#[allow(missing_docs)]
#[path = "gen/decimal_en.rs"]
pub mod decimal_en;
#[allow(missing_docs)]
#[path = "gen/decimal_fr.rs"]
pub mod decimal_fr;
#[allow(missing_docs)]
#[path = "gen/duration_en.rs"]
pub mod duration_en;
#[allow(missing_docs)]
#[path = "gen/duration_fr.rs"]
pub mod duration_fr;
#[allow(missing_docs)]
#[path = "gen/integer_en.rs"]
pub mod integer_en;
#[allow(missing_docs)]
#[path = "gen/integer_fr.rs"]
pub mod integer_fr;
#[allow(missing_docs)]
#[path = "gen/list_en.rs"]
pub mod list_en;
#[allow(missing_docs)]
#[path = "gen/list_fr.rs"]
pub mod list_fr;
#[allow(missing_docs)]
#[path = "gen/money_en.rs"]
pub mod money_en;
#[allow(missing_docs)]
#[path = "gen/money_fr.rs"]
pub mod money_fr;
#[allow(missing_docs)]
#[path = "gen/monthyear_en.rs"]
pub mod monthyear_en;
#[allow(missing_docs)]
#[path = "gen/monthyear_fr.rs"]
pub mod monthyear_fr;
#[allow(missing_docs)]
#[path = "gen/period_en.rs"]
pub mod period_en;
#[allow(missing_docs)]
#[path = "gen/period_fr.rs"]
pub mod period_fr;
#[allow(missing_docs)]
#[path = "gen/stdlib_en.rs"]
pub mod stdlib_en;
#[allow(missing_docs)]
#[path = "gen/stdlib_fr.rs"]
pub mod stdlib_fr;
