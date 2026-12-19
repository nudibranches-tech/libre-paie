use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ErreurTypes;

macro_rules! identifiant {
    ($(#[$meta:meta])* $nom:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $nom(Uuid);

        impl $nom {
            /// Construit l'identifiant à partir de ses 16 octets.
            #[must_use]
            pub const fn depuis_octets(octets: [u8; 16]) -> Self {
                Self(Uuid::from_bytes(octets))
            }

            /// Les 16 octets de l'identifiant.
            #[must_use]
            pub const fn octets(&self) -> [u8; 16] {
                *self.0.as_bytes()
            }
        }

        impl fmt::Display for $nom {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0.hyphenated())
            }
        }

        impl FromStr for $nom {
            type Err = ErreurTypes;

            fn from_str(texte: &str) -> Result<Self, Self::Err> {
                Uuid::parse_str(texte)
                    .map(Self)
                    .map_err(|_| ErreurTypes::IdentifiantInvalide { texte: texte.to_owned() })
            }
        }
    };
}

identifiant!(
    /// Identifiant d'un cabinet (comptable ou de paie) : premier niveau de la hiérarchie.
    CabinetId
);
identifiant!(
    /// Identifiant d'un dossier employeur (SIREN) : frontière d'isolation des données.
    DossierId
);
identifiant!(
    /// Identifiant d'un établissement (SIRET) d'un dossier employeur.
    EtablissementId
);

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn memes_octets_meme_texte() {
        let octets = [7; 16];
        let cabinet = CabinetId::depuis_octets(octets);
        let dossier = DossierId::depuis_octets(octets);
        assert_eq!(cabinet.octets(), dossier.octets());
        assert_eq!(cabinet.to_string(), dossier.to_string());
    }

    #[test]
    fn texte_invalide_refuse() {
        assert!("pas-un-uuid".parse::<DossierId>().is_err());
        assert!("".parse::<CabinetId>().is_err());
    }

    #[test]
    fn serialisation_json_est_une_chaine() {
        let id = EtablissementId::depuis_octets([1; 16]);
        let json = serde_json::to_string(&id).expect("sérialisation");
        assert_eq!(json, "\"01010101-0101-0101-0101-010101010101\"");
    }

    proptest! {
        #[test]
        fn aller_retour_texte(octets in any::<[u8; 16]>()) {
            let id = DossierId::depuis_octets(octets);
            let relu: DossierId = id.to_string().parse().expect("relecture");
            prop_assert_eq!(id, relu);
        }
    }
}
