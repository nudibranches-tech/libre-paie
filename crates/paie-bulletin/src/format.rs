//! Écriture des montants, taux, quantités et dates à la française (espace insécable entre les
//! milliers, virgule décimale). Aucun flottant : tout passe par des entiers exacts.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{CheckedMul, Signed, Zero};
use paie_moteur::Nombre;
use paie_referentiel::time::{Date, Month};
use paie_types::{Montant, Periode};

use crate::erreur::{ArithmetiqueSnafu, Resultat};

/// Espace insécable : séparateur des milliers et espace avant `%` ou `€`.
pub(crate) const NBSP: char = '\u{a0}';

/// Montant en euros : `1 234,56` (espace insécable des milliers), `-12,05`.
pub(crate) fn montant(m: Montant) -> String {
    let texte = m.to_string();
    let (signe, reste) = texte
        .strip_prefix('-')
        .map_or(("", texte.as_str()), |r| ("-", r));
    let (entier, centimes) = reste.split_once(',').unwrap_or((reste, "00"));
    let chiffres: Vec<char> = entier.chars().collect();
    let mut groupes = String::new();
    for (i, c) in chiffres.iter().enumerate() {
        let restant = chiffres.len().saturating_sub(i);
        if i > 0 && restant % 3 == 0 {
            groupes.push(NBSP);
        }
        groupes.push(*c);
    }
    format!("{signe}{groupes},{centimes}")
}

/// Nombre décimal arrondi à `decimales` chiffres (demi-unité en s'éloignant de zéro, affichage
/// seulement), les zéros finaux au-delà de `minimum` décimales étant retirés.
pub(crate) fn decimal(n: &Nombre, decimales: u32, minimum: u32) -> Resultat<String> {
    ecrire_decimal(n.valeur(), decimales, minimum)
}

fn ecrire_decimal(r: &BigRational, decimales: u32, minimum: u32) -> Resultat<String> {
    let echelle = BigInt::from(10_u32).pow(decimales);
    let mis_a_l_echelle = r
        .checked_mul(&BigRational::from_integer(echelle))
        .ok_or_else(|| {
            ArithmetiqueSnafu {
                operation: "mise à l'échelle",
            }
            .build()
        })?;
    let entier = mis_a_l_echelle.round().to_integer();
    let negatif = entier.is_negative();
    let chiffres = entier.abs().to_string();
    let largeur = usize::try_from(decimales).unwrap_or(usize::MAX);
    let remplissage = largeur.saturating_add(1);
    let manque = remplissage.saturating_sub(chiffres.len());
    let chiffres = format!("{}{chiffres}", "0".repeat(manque));
    let coupe = chiffres.len().saturating_sub(largeur);
    let (partie_entiere, mut fraction) = chiffres.split_at(coupe);
    let fraction_mini = usize::try_from(minimum).unwrap_or(usize::MAX);
    let mut fraction_texte = fraction.to_owned();
    while fraction_texte.len() > fraction_mini && fraction_texte.ends_with('0') {
        fraction_texte.pop();
    }
    fraction = &fraction_texte;
    let signe = if negatif && !entier.is_zero() {
        "-"
    } else {
        ""
    };
    if fraction.is_empty() {
        Ok(format!("{signe}{partie_entiere}"))
    } else {
        Ok(format!("{signe}{partie_entiere},{fraction}"))
    }
}

/// Taux (fraction : `0.069`) écrit en pourcentage : `6,90 %`.
pub(crate) fn pourcentage(n: &Nombre) -> Resultat<String> {
    let cent = n
        .valeur()
        .checked_mul(&BigRational::from_integer(BigInt::from(100_u32)))
        .ok_or_else(|| {
            ArithmetiqueSnafu {
                operation: "taux en pourcentage",
            }
            .build()
        })?;
    Ok(format!("{}{NBSP}%", ecrire_decimal(&cent, 4, 2)?))
}

/// Date `JJ/MM/AAAA`.
pub(crate) fn date(d: Date) -> String {
    format!("{:02}/{:02}/{:04}", d.day(), u8::from(d.month()), d.year())
}

/// Nom du mois en français.
pub(crate) fn nom_du_mois(mois: u8) -> &'static str {
    match mois {
        1 => "janvier",
        2 => "février",
        3 => "mars",
        4 => "avril",
        5 => "mai",
        6 => "juin",
        7 => "juillet",
        8 => "août",
        9 => "septembre",
        10 => "octobre",
        11 => "novembre",
        _ => "décembre",
    }
}

/// `décembre 2026`.
pub(crate) fn periode_en_lettres(p: Periode) -> String {
    format!("{} {}", nom_du_mois(p.mois()), p.annee())
}

/// Premier et dernier jour du mois de paie.
pub(crate) fn bornes(p: Periode) -> Option<(Date, Date)> {
    let mois = Month::try_from(p.mois()).ok()?;
    let debut = Date::from_calendar_date(i32::from(p.annee()), mois, 1).ok()?;
    let fin = Date::from_calendar_date(
        i32::from(p.annee()),
        mois,
        mois.length(i32::from(p.annee())),
    )
    .ok()?;
    Some((debut, fin))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> Nombre {
        Nombre(paie_referentiel::rationnel(s).unwrap())
    }

    #[test]
    fn montants() {
        assert_eq!(montant(Montant::depuis_centimes(123_456)), "1\u{a0}234,56");
        assert_eq!(montant(Montant::depuis_centimes(-1_205)), "-12,05");
        assert_eq!(montant(Montant::depuis_centimes(5)), "0,05");
        assert_eq!(
            montant(Montant::depuis_centimes(100_000_000)),
            "1\u{a0}000\u{a0}000,00"
        );
        assert_eq!(
            montant(Montant::depuis_centimes(-100_000)),
            "-1\u{a0}000,00"
        );
    }

    #[test]
    fn taux() {
        assert_eq!(pourcentage(&n("0.069")).unwrap(), "6,90\u{a0}%");
        assert_eq!(pourcentage(&n("0.00016")).unwrap(), "0,016\u{a0}%");
        assert_eq!(pourcentage(&n("1/3")).unwrap(), "33,3333\u{a0}%");
        assert_eq!(pourcentage(&n("0.25")).unwrap(), "25,00\u{a0}%");
    }

    #[test]
    fn quantites() {
        assert_eq!(decimal(&n("151.67"), 2, 0).unwrap(), "151,67");
        assert_eq!(decimal(&n("8"), 2, 0).unwrap(), "8");
        assert_eq!(decimal(&n("7.5"), 2, 0).unwrap(), "7,5");
        assert_eq!(decimal(&n("0.005"), 2, 0).unwrap(), "0,01");
    }
}
