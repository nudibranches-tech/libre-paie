//! Écriture à la française des montants, taux, quantités, dates et périodes. Affichage seulement :
//! aucun montant n'est calculé ici, et aucun flottant n'est utilisé.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{CheckedMul, Signed, Zero};
use paie_moteur::Nombre;
use paie_referentiel::time::Date;
use paie_types::{Montant, Periode};

/// Espace insécable : séparateur des milliers et espace avant `%` ou `€`.
pub(crate) const NBSP: char = '\u{a0}';

/// Montant en euros : `1 234,56`, `−12,05` (vrai signe moins).
pub(crate) fn montant(m: Montant) -> String {
    let texte = m.to_string();
    let (signe, reste) = texte
        .strip_prefix('-')
        .map_or(("", texte.as_str()), |r| ("\u{2212}", r));
    let (entier, centimes) = reste.split_once(',').unwrap_or((reste, "00"));
    format!("{signe}{},{centimes}", milliers(entier))
}

/// Montant suivi de l'unité : `1 234,56 €`.
pub(crate) fn euros(m: Montant) -> String {
    format!("{}{NBSP}€", montant(m))
}

/// Montant optionnel : vide si absent.
pub(crate) fn montant_opt(m: Option<Montant>) -> String {
    m.map(montant).unwrap_or_default()
}

fn milliers(entier: &str) -> String {
    let chiffres: Vec<char> = entier.chars().collect();
    let mut groupes = String::new();
    for (i, c) in chiffres.iter().enumerate() {
        let restant = chiffres.len().saturating_sub(i);
        if i > 0 && restant % 3 == 0 {
            groupes.push(NBSP);
        }
        groupes.push(*c);
    }
    groupes
}

/// Arrondi **d'affichage seulement**, jamais appliqué à un calcul : la valeur exacte est arrondie
/// à `decimales` chiffres, demi-unité s'éloignant de zéro, et préfixée de [`APPROCHE`] dès qu'elle
/// n'est pas représentable exactement (taux ou quantité au développement décimal infini ou trop
/// long). Le montant, lui, vient toujours du moteur, déjà arrondi par la règle nommée.
pub(crate) const ARRONDI_AFFICHAGE: &str = "arrondi d'affichage : demi-unité s'éloignant de zéro, marqué ≈ quand la valeur exacte a plus de décimales";

/// Préfixe d'une valeur affichée arrondie.
pub(crate) const APPROCHE: &str = "≈\u{a0}";

/// Rationnel écrit en décimal à `decimales` chiffres au plus, sans zéros finaux au-delà de
/// `minimum` décimales ([`ARRONDI_AFFICHAGE`]). `None` si l'écriture déborde.
fn decimal(r: &BigRational, decimales: u32, minimum: u32) -> Option<String> {
    let echelle = BigInt::from(10_u32).pow(decimales);
    let mis = r.checked_mul(&BigRational::from_integer(echelle))?;
    let approche = if mis.is_integer() { "" } else { APPROCHE };
    let entier = mis.round().to_integer();
    let negatif = entier.is_negative() && !entier.is_zero();
    let chiffres = entier.abs().to_string();
    let largeur = usize::try_from(decimales).ok()?;
    let manque = largeur.saturating_add(1).saturating_sub(chiffres.len());
    let chiffres = format!("{}{chiffres}", "0".repeat(manque));
    let coupe = chiffres.len().saturating_sub(largeur);
    let (partie_entiere, fraction) = chiffres.split_at(coupe);
    let mini = usize::try_from(minimum).ok()?;
    let mut fraction = fraction.to_owned();
    while fraction.len() > mini && fraction.ends_with('0') {
        fraction.pop();
    }
    let signe = if negatif { "\u{2212}" } else { "" };
    let entier = milliers(partie_entiere);
    Some(if fraction.is_empty() {
        format!("{approche}{signe}{entier}")
    } else {
        format!("{approche}{signe}{entier},{fraction}")
    })
}

/// Quantité (heures, jours) : `151,67`.
pub(crate) fn quantite(n: &Nombre) -> String {
    decimal(n.valeur(), 4, 0).unwrap_or_else(|| n.canonique())
}

/// Taux (fraction : `0.069`) écrit en pourcentage : `6,90 %`.
pub(crate) fn pourcentage(n: &Nombre) -> String {
    let cent = BigRational::from_integer(BigInt::from(CENT));
    n.valeur()
        .checked_mul(&cent)
        .and_then(|p| decimal(&p, 4, 2))
        .map_or_else(|| n.canonique(), |t| format!("{t}{NBSP}%"))
}

/// Facteur d'un pourcentage (affichage d'une fraction en « pour cent »).
const CENT: u32 = 100;

/// Valeur canonique du référentiel (`69/1000`, `4005`) écrite en décimal si c'est un nombre.
pub(crate) fn valeur_canonique(texte: &str) -> String {
    let r = match texte.split_once('/') {
        Some((n, d)) => match (n.parse::<BigInt>(), d.parse::<BigInt>()) {
            (Ok(n), Ok(d)) if !d.is_zero() => Some(BigRational::new(n, d)),
            _ => None,
        },
        None => texte.parse::<BigInt>().ok().map(BigRational::from_integer),
    };
    r.and_then(|r| decimal(&r, 6, 0))
        .unwrap_or_else(|| texte.to_owned())
}

/// Date `JJ/MM/AAAA`.
pub(crate) fn date(d: Date) -> String {
    format!("{:02}/{:02}/{:04}", d.day(), u8::from(d.month()), d.year())
}

/// Nom du mois.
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
        12 => "décembre",
        _ => "mois inconnu",
    }
}

/// Période en lettres : `décembre 2026`.
pub(crate) fn periode(p: Periode) -> String {
    format!("{} {}", nom_du_mois(p.mois()), p.annee())
}

/// SIREN `999 999 980` ou SIRET `999 999 980 00017`.
pub(crate) fn siren_siret(texte: &str) -> String {
    let c: Vec<char> = texte.chars().collect();
    let mut s = String::new();
    for (i, x) in c.iter().enumerate() {
        if i > 0 && (i == 3 || i == 6 || i == 9) {
            s.push(NBSP);
        }
        s.push(*x);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nb(n: i64, d: i64) -> Nombre {
        Nombre(BigRational::new(BigInt::from(n), BigInt::from(d)))
    }

    #[test]
    fn montants_a_la_francaise() {
        assert_eq!(montant(Montant::depuis_centimes(123_456)), "1\u{a0}234,56");
        assert_eq!(montant(Montant::depuis_centimes(-1205)), "\u{2212}12,05");
        assert_eq!(montant(Montant::depuis_centimes(0)), "0,00");
    }

    #[test]
    fn taux_en_pourcentage() {
        assert_eq!(pourcentage(&nb(69, 1000)), "6,90\u{a0}%");
        assert_eq!(pourcentage(&nb(16, 100_000)), "0,016\u{a0}%");
        assert_eq!(quantite(&nb(15_167, 100)), "151,67");
        assert_eq!(valeur_canonique("69/1000"), "0,069");
        assert_eq!(valeur_canonique("4005"), "4\u{a0}005");
        assert_eq!(valeur_canonique("bareme"), "bareme");
    }

    #[test]
    fn arrondi_d_affichage_marque_l_approximation() {
        assert_eq!(pourcentage(&nb(1, 3)), "≈\u{a0}33,3333\u{a0}%");
        assert_eq!(quantite(&nb(1820, 12)), "≈\u{a0}151,6667");
        assert_eq!(valeur_canonique("1/3"), "≈\u{a0}0,333333");
        assert_eq!(
            pourcentage(&nb(1, 8)),
            "12,50\u{a0}%",
            "valeur exacte : pas de ≈"
        );
    }

    #[test]
    fn identifiants_groupes() {
        assert_eq!(siren_siret("999999980"), "999\u{a0}999\u{a0}980");
        assert_eq!(
            siren_siret("99999998000017"),
            "999\u{a0}999\u{a0}980\u{a0}00017"
        );
    }
}
