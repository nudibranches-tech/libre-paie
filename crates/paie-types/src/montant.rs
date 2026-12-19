use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::ErreurTypes;

/// Mode d'arrondi, toujours choisi explicitement : il n'existe pas de valeur par défaut.
///
/// Le texte qui impose l'arrondi (article, BOSS) décide du mode ; le code le nomme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModeArrondi {
    /// Au centime le plus proche ; au milieu exact, on s'éloigne de zéro.
    PlusProcheDemiHorsZero,
    /// Vers zéro (troncature).
    VersZero,
    /// Vers moins l'infini.
    VersMoinsInfini,
    /// Vers plus l'infini.
    VersPlusInfini,
}

/// Division entière arrondie selon `mode`. Le dénominateur est strictement positif.
fn diviser_arrondi(n: i128, d: i128, mode: ModeArrondi) -> Result<i128, ErreurTypes> {
    if d <= 0 {
        return Err(ErreurTypes::DenominateurInvalide);
    }
    let plancher = n
        .checked_div_euclid(d)
        .ok_or(ErreurTypes::DepassementMontant)?;
    let reste = n
        .checked_rem_euclid(d)
        .ok_or(ErreurTypes::DepassementMontant)?;
    if reste == 0 {
        return Ok(plancher);
    }
    let plafond = plancher
        .checked_add(1)
        .ok_or(ErreurTypes::DepassementMontant)?;
    let double = reste
        .checked_mul(2)
        .ok_or(ErreurTypes::DepassementMontant)?;
    Ok(match mode {
        ModeArrondi::VersMoinsInfini => plancher,
        ModeArrondi::VersPlusInfini => plafond,
        ModeArrondi::VersZero => {
            if n < 0 {
                plafond
            } else {
                plancher
            }
        }
        ModeArrondi::PlusProcheDemiHorsZero => match double.cmp(&d) {
            std::cmp::Ordering::Greater => plafond,
            std::cmp::Ordering::Less => plancher,
            std::cmp::Ordering::Equal => {
                if n < 0 {
                    plancher
                } else {
                    plafond
                }
            }
        },
    })
}

/// Montant en euros, exact, stocké en centimes dans un entier signé.
///
/// Aucun flottant. Toute opération est vérifiée : un dépassement est une erreur.
/// La multiplication par un taux et l'arrondi ne font pas partie de ce type : ils
/// appartiennent au moteur, où chaque arrondi est nommé et sourcé.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Montant(i64);

impl Montant {
    /// Le montant nul.
    pub const ZERO: Self = Self(0);

    /// Construit un montant à partir d'un nombre de centimes.
    #[must_use]
    pub const fn depuis_centimes(centimes: i64) -> Self {
        Self(centimes)
    }

    /// Convertit un nombre entier de centimes en précision large (par exemple l'argent
    /// de Catala, entier en précision arbitraire).
    ///
    /// # Errors
    /// Retourne [`ErreurTypes::DepassementMontant`] si la valeur ne tient pas dans un `i64`.
    pub fn depuis_centimes_larges(centimes: i128) -> Result<Self, ErreurTypes> {
        i64::try_from(centimes)
            .map(Self)
            .map_err(|_| ErreurTypes::DepassementMontant)
    }

    /// Convertit une valeur rationnelle en euros (`numerateur / denominateur`) en refusant
    /// toute fraction de centime : aucun arrondi n'est fait en silence.
    ///
    /// # Errors
    /// [`ErreurTypes::FractionDeCentime`] s'il reste une fraction de centime,
    /// [`ErreurTypes::DenominateurInvalide`] si le dénominateur n'est pas strictement positif,
    /// [`ErreurTypes::DepassementMontant`] en cas de dépassement.
    pub fn depuis_rationnel_exact(
        numerateur: i128,
        denominateur: i128,
    ) -> Result<Self, ErreurTypes> {
        let centimes = numerateur
            .checked_mul(100)
            .ok_or(ErreurTypes::DepassementMontant)?;
        if denominateur <= 0 {
            return Err(ErreurTypes::DenominateurInvalide);
        }
        if centimes.checked_rem_euclid(denominateur) != Some(0) {
            return Err(ErreurTypes::FractionDeCentime);
        }
        Self::depuis_centimes_larges(diviser_arrondi(
            centimes,
            denominateur,
            ModeArrondi::VersZero,
        )?)
    }

    /// Convertit une valeur rationnelle en euros (`numerateur / denominateur`) en l'arrondissant
    /// au centime selon un mode explicite, nommé et sourcé par l'appelant.
    ///
    /// # Errors
    /// [`ErreurTypes::DenominateurInvalide`] si le dénominateur n'est pas strictement positif,
    /// [`ErreurTypes::DepassementMontant`] en cas de dépassement.
    pub fn depuis_rationnel_arrondi(
        numerateur: i128,
        denominateur: i128,
        mode: ModeArrondi,
    ) -> Result<Self, ErreurTypes> {
        let centimes = numerateur
            .checked_mul(100)
            .ok_or(ErreurTypes::DepassementMontant)?;
        Self::depuis_centimes_larges(diviser_arrondi(centimes, denominateur, mode)?)
    }

    /// Le montant en centimes.
    #[must_use]
    pub const fn centimes(self) -> i64 {
        self.0
    }

    /// Somme vérifiée.
    ///
    /// # Errors
    /// Retourne [`ErreurTypes::DepassementMontant`] en cas de dépassement.
    pub fn ajouter(self, autre: Self) -> Result<Self, ErreurTypes> {
        self.0
            .checked_add(autre.0)
            .map(Self)
            .ok_or(ErreurTypes::DepassementMontant)
    }

    /// Différence vérifiée.
    ///
    /// # Errors
    /// Retourne [`ErreurTypes::DepassementMontant`] en cas de dépassement.
    pub fn soustraire(self, autre: Self) -> Result<Self, ErreurTypes> {
        self.0
            .checked_sub(autre.0)
            .map(Self)
            .ok_or(ErreurTypes::DepassementMontant)
    }

    /// Opposé vérifié.
    ///
    /// # Errors
    /// Retourne [`ErreurTypes::DepassementMontant`] en cas de dépassement.
    pub fn oppose(self) -> Result<Self, ErreurTypes> {
        self.0
            .checked_neg()
            .map(Self)
            .ok_or(ErreurTypes::DepassementMontant)
    }

    /// Produit vérifié par un entier (par exemple un nombre de jours).
    ///
    /// # Errors
    /// Retourne [`ErreurTypes::DepassementMontant`] en cas de dépassement.
    pub fn multiplier_par_entier(self, facteur: i64) -> Result<Self, ErreurTypes> {
        self.0
            .checked_mul(facteur)
            .map(Self)
            .ok_or(ErreurTypes::DepassementMontant)
    }

    /// Somme vérifiée d'une suite de montants.
    ///
    /// # Errors
    /// Retourne [`ErreurTypes::DepassementMontant`] en cas de dépassement.
    pub fn somme<I: IntoIterator<Item = Self>>(montants: I) -> Result<Self, ErreurTypes> {
        montants.into_iter().try_fold(Self::ZERO, Self::ajouter)
    }
}

impl fmt::Display for Montant {
    /// Écrit le montant avec une virgule décimale, par exemple `-12,05`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let signe = if self.0 < 0 { "-" } else { "" };
        let absolu = self.0.unsigned_abs();
        write!(f, "{signe}{},{:02}", absolu / 100, absolu % 100)
    }
}

impl FromStr for Montant {
    type Err = ErreurTypes;

    /// Grammaire : `-? entier ( [,.] 1 à 2 chiffres )?`.
    ///
    /// L'entier est `0` ou ne commence pas par `0`. `12,`, `12.`, `007`, `+3`, `-0`
    /// et les espaces sont refusés. `-92233720368547758,08` (`i64::MIN`) est accepté.
    fn from_str(texte: &str) -> Result<Self, Self::Err> {
        let invalide = || ErreurTypes::MontantInvalide {
            texte: texte.to_owned(),
        };
        let (negatif, reste) = match texte.strip_prefix('-') {
            Some(reste) => (true, reste),
            None => (false, texte),
        };
        let (entier, decimales) = match reste.split_once([',', '.']) {
            Some((entier, decimales)) => {
                if decimales.is_empty() || decimales.len() > 2 {
                    return Err(invalide());
                }
                (entier, decimales)
            }
            None => (reste, ""),
        };
        let chiffres = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        let zero_de_tete = entier.len() > 1 && entier.starts_with('0');
        if entier.is_empty() || !chiffres(entier) || !chiffres(decimales) || zero_de_tete {
            return Err(invalide());
        }
        let euros: i128 = entier.parse().map_err(|_| invalide())?;
        let centimes: i128 = format!("{decimales:0<2}").parse().map_err(|_| invalide())?;
        let valeur = euros
            .checked_mul(100)
            .and_then(|e| e.checked_add(centimes))
            .ok_or_else(invalide)?;
        if negatif && valeur == 0 {
            return Err(invalide());
        }
        let signee = if negatif {
            valeur.checked_neg().ok_or_else(invalide)?
        } else {
            valeur
        };
        i64::try_from(signee).map(Self).map_err(|_| invalide())
    }
}

#[cfg(test)]
#[allow(clippy::arithmetic_side_effects)] // oracles de test sur des plages bornées
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn affichage_virgule_decimale() {
        assert_eq!(Montant::depuis_centimes(1205).to_string(), "12,05");
        assert_eq!(Montant::depuis_centimes(-5).to_string(), "-0,05");
        assert_eq!(Montant::ZERO.to_string(), "0,00");
    }

    #[test]
    fn lecture_formats_acceptes() {
        assert_eq!("12".parse(), Ok(Montant::depuis_centimes(1200)));
        assert_eq!("12,5".parse(), Ok(Montant::depuis_centimes(1250)));
        assert_eq!("12.05".parse(), Ok(Montant::depuis_centimes(1205)));
        assert_eq!("-0,05".parse(), Ok(Montant::depuis_centimes(-5)));
    }

    #[test]
    fn lecture_refuse_le_non_conforme() {
        for texte in [
            "", "-", ",5", "1,234", "1,2,3", "abc", "1 000", "+3", "--1", "12,", "12.", "007",
            "00", "-0", "-0,00", "0,", " 12", "12 ", "1e3", "٣",
        ] {
            assert!(
                texte.parse::<Montant>().is_err(),
                "{texte:?} aurait dû être refusé"
            );
        }
    }

    #[test]
    fn depassement_est_une_erreur() {
        let max = Montant::depuis_centimes(i64::MAX);
        assert_eq!(
            max.ajouter(Montant::depuis_centimes(1)),
            Err(ErreurTypes::DepassementMontant)
        );
        assert_eq!(
            Montant::depuis_centimes(i64::MIN).oppose(),
            Err(ErreurTypes::DepassementMontant)
        );
        assert_eq!(
            max.multiplier_par_entier(2),
            Err(ErreurTypes::DepassementMontant)
        );
        assert!("92233720368547758,08".parse::<Montant>().is_err());
        assert!("-92233720368547758,09".parse::<Montant>().is_err());
    }

    #[test]
    fn grammaire_zero_et_zeros_de_tete() {
        assert_eq!("0".parse(), Ok(Montant::ZERO));
        assert_eq!("0,5".parse(), Ok(Montant::depuis_centimes(50)));
        assert_eq!("10".parse(), Ok(Montant::depuis_centimes(1000)));
        assert!("012".parse::<Montant>().is_err());
        assert!("12,".parse::<Montant>().is_err());
        assert!("12.".parse::<Montant>().is_err());
    }

    #[test]
    fn i64_min_fait_l_aller_retour() {
        let min = Montant::depuis_centimes(i64::MIN);
        assert_eq!(min.to_string(), "-92233720368547758,08");
        assert_eq!(min.to_string().parse(), Ok(min));
        let max = Montant::depuis_centimes(i64::MAX);
        assert_eq!(max.to_string().parse(), Ok(max));
    }

    #[test]
    fn conversion_large_verifiee() {
        assert_eq!(
            Montant::depuis_centimes_larges(1205),
            Ok(Montant::depuis_centimes(1205))
        );
        assert_eq!(
            Montant::depuis_centimes_larges(i128::from(i64::MAX) + 1),
            Err(ErreurTypes::DepassementMontant)
        );
    }

    #[test]
    fn rationnel_exact_refuse_les_fractions_de_centime() {
        // 3/4 € = 0,75 € : exact.
        assert_eq!(
            Montant::depuis_rationnel_exact(3, 4),
            Ok(Montant::depuis_centimes(75))
        );
        // 1/3 € = 33,33… centimes : refusé.
        assert_eq!(
            Montant::depuis_rationnel_exact(1, 3),
            Err(ErreurTypes::FractionDeCentime)
        );
        assert_eq!(
            Montant::depuis_rationnel_exact(1, 0),
            Err(ErreurTypes::DenominateurInvalide)
        );
        assert_eq!(
            Montant::depuis_rationnel_exact(1, -2),
            Err(ErreurTypes::DenominateurInvalide)
        );
        assert_eq!(
            Montant::depuis_rationnel_exact(i128::MAX, 1),
            Err(ErreurTypes::DepassementMontant)
        );
    }

    #[test]
    fn arrondi_cas_calcules_a_la_main() {
        use ModeArrondi::{PlusProcheDemiHorsZero, VersMoinsInfini, VersPlusInfini, VersZero};
        let a = |n, d, m| Montant::depuis_rationnel_arrondi(n, d, m).map(Montant::centimes);
        // 1/3 € = 33,333 c ; 2/3 € = 66,667 c ; 1/8 € = 12,5 c ; -1/8 € = -12,5 c.
        assert_eq!(a(1, 3, PlusProcheDemiHorsZero), Ok(33));
        assert_eq!(a(2, 3, PlusProcheDemiHorsZero), Ok(67));
        assert_eq!(a(1, 8, PlusProcheDemiHorsZero), Ok(13));
        assert_eq!(a(-1, 8, PlusProcheDemiHorsZero), Ok(-13));
        assert_eq!(a(1, 8, VersZero), Ok(12));
        assert_eq!(a(-1, 8, VersZero), Ok(-12));
        assert_eq!(a(1, 8, VersMoinsInfini), Ok(12));
        assert_eq!(a(-1, 8, VersMoinsInfini), Ok(-13));
        assert_eq!(a(1, 8, VersPlusInfini), Ok(13));
        assert_eq!(a(-1, 8, VersPlusInfini), Ok(-12));
        assert_eq!(a(1, 0, VersZero), Err(ErreurTypes::DenominateurInvalide));
    }

    #[test]
    fn somme_de_cas_calcule_a_la_main() {
        // 1 234,56 + 0,44 - 35,00 = 1 200,00
        let total = Montant::somme([
            Montant::depuis_centimes(123_456),
            Montant::depuis_centimes(44),
            Montant::depuis_centimes(-3_500),
        ]);
        assert_eq!(total, Ok(Montant::depuis_centimes(120_000)));
    }

    #[test]
    fn serialisation_json_en_centimes() {
        let json = serde_json::to_string(&Montant::depuis_centimes(1205)).expect("sérialisation");
        assert_eq!(json, "1205");
    }

    proptest! {
        #[test]
        fn aller_retour_texte(c in any::<i64>()) {
            let m = Montant::depuis_centimes(c);
            let relu: Montant = m.to_string().parse().expect("relecture");
            prop_assert_eq!(m, relu);
        }

        #[test]
        fn addition_commutative(a in -1_000_000_000_000i64..1_000_000_000_000,
                                b in -1_000_000_000_000i64..1_000_000_000_000) {
            let (a, b) = (Montant::depuis_centimes(a), Montant::depuis_centimes(b));
            prop_assert_eq!(a.ajouter(b), b.ajouter(a));
        }

        #[test]
        fn soustraire_annule_ajouter(a in -1_000_000_000_000i64..1_000_000_000_000,
                                     b in -1_000_000_000_000i64..1_000_000_000_000) {
            let (a, b) = (Montant::depuis_centimes(a), Montant::depuis_centimes(b));
            let somme = a.ajouter(b).expect("pas de dépassement");
            prop_assert_eq!(somme.soustraire(b), Ok(a));
        }

        #[test]
        fn somme_egale_au_repli_de_ajouter(v in proptest::collection::vec(any::<i64>(), 0..8)) {
            let montants: Vec<Montant> = v.iter().copied().map(Montant::depuis_centimes).collect();
            let repli = montants.iter().try_fold(Montant::ZERO, |acc, m| acc.ajouter(*m));
            prop_assert_eq!(Montant::somme(montants), repli.clone());
            let mut cumul = 0i128;
            let mut deborde = false;
            for c in &v {
                cumul += i128::from(*c);
                deborde |= i64::try_from(cumul).is_err();
            }
            prop_assert_eq!(repli.is_err(), deborde);
        }

        #[test]
        fn arrondi_entre_plancher_et_plafond(n in -1_000_000i64..1_000_000, d in 1i64..1000) {
            let (n, d) = (i128::from(n), i128::from(d));
            let bas = Montant::depuis_rationnel_arrondi(n, d, ModeArrondi::VersMoinsInfini).expect("bas");
            let haut = Montant::depuis_rationnel_arrondi(n, d, ModeArrondi::VersPlusInfini).expect("haut");
            let proche = Montant::depuis_rationnel_arrondi(n, d, ModeArrondi::PlusProcheDemiHorsZero).expect("proche");
            prop_assert!(bas <= proche && proche <= haut);
            prop_assert!(haut.centimes() - bas.centimes() <= 1);
        }

        #[test]
        fn exact_accepte_si_et_seulement_si_sans_fraction(n in -100_000i64..100_000, d in 1i64..200) {
            let (n, d) = (i128::from(n), i128::from(d));
            let exact = Montant::depuis_rationnel_exact(n, d);
            prop_assert_eq!(exact.is_ok(), (n * 100) % d == 0);
        }

        #[test]
        fn jamais_de_panique_sur_texte_quelconque(texte in ".{0,40}") {
            let _ = texte.parse::<Montant>();
        }

        #[test]
        fn operations_jamais_de_panique(a in any::<i64>(), b in any::<i64>()) {
            let (x, y) = (Montant::depuis_centimes(a), Montant::depuis_centimes(b));
            let _ = x.ajouter(y);
            let _ = x.soustraire(y);
            let _ = x.oppose();
            let _ = x.multiplier_par_entier(b);
        }
    }
}
