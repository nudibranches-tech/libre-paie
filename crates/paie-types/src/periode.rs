use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::ErreurTypes;

const ANNEE_MIN: u16 = 1900;
const ANNEE_MAX: u16 = 9999;

/// Un mois de paie, par exemple janvier 2027.
///
/// Ordonnée chronologiquement. Écrite `AAAA-MM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Periode {
    annee: u16,
    mois: u8,
}

impl Periode {
    /// Construit une période.
    ///
    /// # Errors
    /// Refuse un mois hors de 1 à 12 ou une année hors de 1900 à 9999.
    pub fn new(annee: u16, mois: u8) -> Result<Self, ErreurTypes> {
        if !(ANNEE_MIN..=ANNEE_MAX).contains(&annee) {
            return Err(ErreurTypes::AnneeInvalide { annee });
        }
        if !(1..=12).contains(&mois) {
            return Err(ErreurTypes::MoisInvalide { mois });
        }
        Ok(Self { annee, mois })
    }

    /// L'année.
    #[must_use]
    pub const fn annee(self) -> u16 {
        self.annee
    }

    /// Le mois, de 1 à 12.
    #[must_use]
    pub const fn mois(self) -> u8 {
        self.mois
    }

    /// Le mois suivant.
    ///
    /// # Errors
    /// Refuse de sortir de la plage d'années acceptée.
    pub fn suivante(self) -> Result<Self, ErreurTypes> {
        if self.mois == 12 {
            Self::new(self.annee.saturating_add(1), 1)
        } else {
            Self::new(self.annee, self.mois.saturating_add(1))
        }
    }

    /// Le mois précédent.
    ///
    /// # Errors
    /// Refuse de sortir de la plage d'années acceptée.
    pub fn precedente(self) -> Result<Self, ErreurTypes> {
        if self.mois == 1 {
            Self::new(self.annee.saturating_sub(1), 12)
        } else {
            Self::new(self.annee, self.mois.saturating_sub(1))
        }
    }

    /// Le nombre de jours calendaires du mois.
    #[must_use]
    pub const fn nombre_de_jours(self) -> u8 {
        match self.mois {
            4 | 6 | 9 | 11 => 30,
            2 if est_bissextile(self.annee) => 29,
            2 => 28,
            _ => 31,
        }
    }
}

const fn est_bissextile(annee: u16) -> bool {
    (annee.is_multiple_of(4) && !annee.is_multiple_of(100)) || annee.is_multiple_of(400)
}

impl fmt::Display for Periode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.annee, self.mois)
    }
}

impl FromStr for Periode {
    type Err = ErreurTypes;

    fn from_str(texte: &str) -> Result<Self, Self::Err> {
        let invalide = || ErreurTypes::PeriodeInvalide {
            texte: texte.to_owned(),
        };
        let (annee, mois) = texte.split_once('-').ok_or_else(invalide)?;
        if annee.len() != 4 || mois.len() != 2 {
            return Err(invalide());
        }
        let chiffres = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        if !chiffres(annee) || !chiffres(mois) {
            return Err(invalide());
        }
        Self::new(
            annee.parse().map_err(|_| invalide())?,
            mois.parse().map_err(|_| invalide())?,
        )
    }
}

impl Serialize for Periode {
    fn serialize<S: serde::Serializer>(&self, serialiseur: S) -> Result<S::Ok, S::Error> {
        serialiseur.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Periode {
    fn deserialize<D: serde::Deserializer<'de>>(deserialiseur: D) -> Result<Self, D::Error> {
        let texte = String::deserialize(deserialiseur)?;
        texte.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn construction_valide_et_invalide() {
        assert!(Periode::new(2027, 1).is_ok());
        assert_eq!(
            Periode::new(2027, 0),
            Err(ErreurTypes::MoisInvalide { mois: 0 })
        );
        assert_eq!(
            Periode::new(2027, 13),
            Err(ErreurTypes::MoisInvalide { mois: 13 })
        );
        assert_eq!(
            Periode::new(1899, 1),
            Err(ErreurTypes::AnneeInvalide { annee: 1899 })
        );
    }

    #[test]
    fn passage_d_annee() {
        let decembre = Periode::new(2026, 12).expect("période");
        let janvier = Periode::new(2027, 1).expect("période");
        assert_eq!(decembre.suivante(), Ok(janvier));
        assert_eq!(janvier.precedente(), Ok(decembre));
    }

    #[test]
    fn bornes_de_plage_refusees() {
        assert!(Periode::new(9999, 12).expect("période").suivante().is_err());
        assert!(
            Periode::new(1900, 1)
                .expect("période")
                .precedente()
                .is_err()
        );
    }

    #[test]
    fn nombre_de_jours_connu() {
        let jours = |a, m| Periode::new(a, m).expect("période").nombre_de_jours();
        assert_eq!(jours(2027, 1), 31);
        assert_eq!(jours(2027, 2), 28);
        assert_eq!(jours(2028, 2), 29);
        assert_eq!(jours(2100, 2), 28);
        assert_eq!(jours(2000, 2), 29);
        assert_eq!(jours(2027, 4), 30);
    }

    #[test]
    fn ecriture_et_json() {
        let p = Periode::new(2027, 1).expect("période");
        assert_eq!(p.to_string(), "2027-01");
        assert_eq!(serde_json::to_string(&p).expect("json"), "\"2027-01\"");
        assert_eq!(
            serde_json::from_str::<Periode>("\"2027-01\"").expect("json"),
            p
        );
        assert!(serde_json::from_str::<Periode>("\"2027-13\"").is_err());
    }

    #[test]
    fn lecture_refuse_le_non_conforme() {
        for texte in [
            "",
            "2027",
            "2027-1",
            "27-01",
            "2027/01",
            "2027-01-01",
            "abcd-ef",
            "+027-01",
        ] {
            assert!(
                texte.parse::<Periode>().is_err(),
                "{texte:?} aurait dû être refusé"
            );
        }
    }

    proptest! {
        #[test]
        fn aller_retour_texte(annee in 1900u16..=9999, mois in 1u8..=12) {
            let p = Periode::new(annee, mois).expect("période");
            prop_assert_eq!(p.to_string().parse::<Periode>(), Ok(p));
        }

        #[test]
        fn suivante_puis_precedente(annee in 1901u16..=9998, mois in 1u8..=12) {
            let p = Periode::new(annee, mois).expect("période");
            prop_assert_eq!(p.suivante().and_then(Periode::precedente), Ok(p));
        }

        #[test]
        fn suivante_est_strictement_posterieure(annee in 1900u16..=9998, mois in 1u8..=12) {
            let p = Periode::new(annee, mois).expect("période");
            prop_assert!(p.suivante().expect("suivante") > p);
        }

        #[test]
        fn jamais_de_panique_sur_texte_quelconque(texte in ".{0,20}") {
            let _ = texte.parse::<Periode>();
        }
    }
}
