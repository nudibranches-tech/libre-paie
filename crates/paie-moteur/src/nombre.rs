//! Nombres, montants et dates des entrées et sorties : écritures textuelles exactes.
//!
//! Aucun flottant : un nombre est un rationnel exact écrit en décimal (`151.67`) ou en fraction
//! (`2/3`), selon la grammaire du référentiel (ADR-0009, révision 2) ; un montant est un
//! [`Montant`] écrit en euros (`1823.03` ou `1823,03`) ; une date s'écrit `AAAA-MM-JJ`.

use std::fmt;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, Zero};
use paie_referentiel::rationnel;
use paie_referentiel::time::{Date, Month, OffsetDateTime, UtcOffset};
use paie_types::Montant;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Rationnel exact, sérialisé sous sa forme canonique (`p` ou `p/q` irréductible).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Nombre(pub BigRational);

impl Nombre {
    /// Zéro.
    #[must_use]
    pub fn zero() -> Self {
        Self(BigRational::zero())
    }

    /// Valeur rationnelle.
    #[must_use]
    pub fn valeur(&self) -> &BigRational {
        &self.0
    }

    /// Forme canonique : fraction irréductible, `p` seul si le dénominateur vaut 1.
    #[must_use]
    pub fn canonique(&self) -> String {
        canonique(&self.0)
    }

    /// Vrai si le nombre est strictement négatif.
    #[must_use]
    pub fn est_negatif(&self) -> bool {
        self.0.is_negative()
    }
}

/// Forme canonique d'un rationnel (fraction irréductible, dénominateur positif).
#[must_use]
pub fn canonique(r: &BigRational) -> String {
    if r.denom() == &BigInt::from(1) {
        r.numer().to_string()
    } else {
        format!("{}/{}", r.numer(), r.denom())
    }
}

impl fmt::Display for Nombre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.canonique())
    }
}

impl Serialize for Nombre {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.canonique())
    }
}

impl<'de> Deserialize<'de> for Nombre {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let texte = String::deserialize(d)?;
        rationnel(&texte).map(Nombre).ok_or_else(|| {
            serde::de::Error::custom(format!(
                "nombre exact attendu (décimal ou fraction p/q), reçu {texte:?}"
            ))
        })
    }
}

/// Sérialisation d'un [`Montant`] en euros (`"1823.03"` en sortie ; virgule ou point en entrée).
pub mod euros {
    use super::{Deserialize, Deserializer, Montant, Serializer};

    /// Écrit le montant en euros, avec un point décimal.
    ///
    /// # Errors
    /// Erreur du sérialiseur.
    pub fn serialize<S: Serializer>(m: &Montant, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&m.to_string().replace(',', "."))
    }

    /// Lit un montant en euros (grammaire stricte de [`Montant`]).
    ///
    /// # Errors
    /// Montant illisible : refusé, jamais ignoré.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Montant, D::Error> {
        let texte = String::deserialize(d)?;
        texte.parse::<Montant>().map_err(|_| {
            serde::de::Error::custom(format!("montant en euros attendu, reçu {texte:?}"))
        })
    }
}

/// Sérialisation d'un `Option<Montant>` en euros.
pub mod euros_opt {
    use super::{Deserialize, Deserializer, Montant, Serializer};

    /// Écrit le montant s'il est présent.
    ///
    /// # Errors
    /// Erreur du sérialiseur.
    pub fn serialize<S: Serializer>(m: &Option<Montant>, s: S) -> Result<S::Ok, S::Error> {
        match m {
            Some(m) => s.serialize_some(&m.to_string().replace(',', ".")),
            None => s.serialize_none(),
        }
    }

    /// Lit un montant optionnel.
    ///
    /// # Errors
    /// Montant illisible.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Montant>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|texte| {
                texte.parse::<Montant>().map_err(|_| {
                    serde::de::Error::custom(format!("montant en euros attendu, reçu {texte:?}"))
                })
            })
            .transpose()
    }
}

/// Lit une date `AAAA-MM-JJ` stricte.
#[must_use]
pub fn lire_date(texte: &str) -> Option<Date> {
    let mut parties = texte.split('-');
    let (a, m, j) = (parties.next()?, parties.next()?, parties.next()?);
    if parties.next().is_some() || a.len() != 4 || m.len() != 2 || j.len() != 2 {
        return None;
    }
    if !(a.bytes().chain(m.bytes()).chain(j.bytes())).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mois = Month::try_from(m.parse::<u8>().ok()?).ok()?;
    Date::from_calendar_date(a.parse().ok()?, mois, j.parse().ok()?).ok()
}

/// Écrit une date `AAAA-MM-JJ`.
#[must_use]
pub fn ecrire_date(d: Date) -> String {
    format!("{:04}-{:02}-{:02}", d.year(), u8::from(d.month()), d.day())
}

/// Écrit un instant `AAAA-MM-JJTHH:MM:SSZ` en UTC (forme canonique de l'ADR-0009, révision 2).
#[must_use]
pub fn ecrire_instant(t: OffsetDateTime) -> String {
    let t = t.to_offset(UtcOffset::UTC);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        ecrire_date(t.date()),
        t.hour(),
        t.minute(),
        t.second()
    )
}

/// Sérialisation d'une date `AAAA-MM-JJ`.
pub mod date_iso {
    use super::{Date, Deserialize, Deserializer, Serializer, ecrire_date, lire_date};

    /// Écrit la date.
    ///
    /// # Errors
    /// Erreur du sérialiseur.
    pub fn serialize<S: Serializer>(d: &Date, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&ecrire_date(*d))
    }

    /// Lit une date stricte.
    ///
    /// # Errors
    /// Date illisible.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Date, D::Error> {
        let texte = String::deserialize(d)?;
        lire_date(&texte).ok_or_else(|| {
            serde::de::Error::custom(format!("date AAAA-MM-JJ attendue, reçu {texte:?}"))
        })
    }
}

/// Sérialisation d'une date optionnelle.
pub mod date_iso_opt {
    use super::{Date, Deserialize, Deserializer, Serializer, ecrire_date, lire_date};

    /// Écrit la date si elle est présente.
    ///
    /// # Errors
    /// Erreur du sérialiseur.
    pub fn serialize<S: Serializer>(d: &Option<Date>, s: S) -> Result<S::Ok, S::Error> {
        match d {
            Some(d) => s.serialize_some(&ecrire_date(*d)),
            None => s.serialize_none(),
        }
    }

    /// Lit une date optionnelle.
    ///
    /// # Errors
    /// Date illisible.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Date>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|texte| {
                lire_date(&texte).ok_or_else(|| {
                    serde::de::Error::custom(format!("date AAAA-MM-JJ attendue, reçu {texte:?}"))
                })
            })
            .transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_strictes() {
        assert!(lire_date("2026-12-31").is_some());
        assert!(lire_date("2026-02-30").is_none());
        assert!(lire_date("2026-1-31").is_none());
        assert!(lire_date("2026-12-31\n").is_none());
        assert!(lire_date("+026-12-31").is_none());
    }

    #[test]
    fn nombre_canonique() {
        let n: Nombre = serde_json::from_str("\"151.670\"").unwrap();
        assert_eq!(n.canonique(), "15167/100");
        assert!(serde_json::from_str::<Nombre>("\"1e3\"").is_err());
        assert!(serde_json::from_str::<Nombre>("1.5").is_err());
    }
}
