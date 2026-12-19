//! Instant exact de lecture (ADR-0009, révision 2).

use snafu::Snafu;
use time::OffsetDateTime;
use time::UtcOffset;
use time::format_description::well_known::Rfc3339;

/// Le texte n'est pas un instant exact RFC 3339 (avec heure et fuseau).
#[derive(Debug, Snafu)]
#[snafu(display(
    "instant exact RFC 3339 attendu (ex. 2026-12-18T22:00:00Z), reçu {texte:?} : une date seule est refusée"
))]
pub struct ErreurInstant {
    /// Texte refusé.
    pub texte: String,
}

/// Forme canonique d'un instant de lecture : UTC, tronqué à la seconde (ADR-0009, révision 2).
pub(crate) fn normalise(t: OffsetDateTime) -> OffsetDateTime {
    t.to_offset(UtcOffset::UTC)
        .replace_nanosecond(0)
        .unwrap_or(t)
}

/// Lit un instant de connaissance exact : horodatage RFC 3339 avec fuseau, converti en UTC et tronqué à la seconde.
/// Une date seule est refusée : le calcul d'un bulletin enregistre l'instant exact qu'il a utilisé.
///
/// # Errors
/// [`ErreurInstant`] si `texte` n'est pas un horodatage RFC 3339 complet.
pub fn instant_exact(texte: &str) -> Result<OffsetDateTime, ErreurInstant> {
    OffsetDateTime::parse(texte, &Rfc3339)
        .map(normalise)
        .map_err(|_| ErreurInstant {
            texte: texte.to_owned(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instant_complet_accepte_et_normalise_en_utc() {
        let a = instant_exact("2026-12-18T22:00:00Z").unwrap();
        let b = instant_exact("2026-12-18T23:00:00+01:00").unwrap();
        assert_eq!(a, b);
        assert_eq!(b.offset(), UtcOffset::UTC);
    }

    #[test]
    fn fraction_de_seconde_tronquee() {
        let a = instant_exact("2026-12-18T22:00:00.1Z").unwrap();
        let b = instant_exact("2026-12-18T22:00:00.999999999Z").unwrap();
        assert_eq!(a, b);
        assert_eq!(a, instant_exact("2026-12-18T22:00:00Z").unwrap());
        assert_ne!(a, instant_exact("2026-12-18T22:00:01Z").unwrap());
    }

    #[test]
    fn date_seule_ou_sans_fuseau_refusee() {
        for t in ["2026-12-18", "2026-12-18T22:00:00", "", "hier"] {
            assert!(instant_exact(t).is_err(), "{t:?}");
        }
    }
}
