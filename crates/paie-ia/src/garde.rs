//! Garde-fou déterministe du texte généré (ADR-0011, barrière B7 ; ADR-0024).
//!
//! Le modèle n'écrit **aucune** quantité : une valeur de la ligne s'écrit par un jeton
//! `{{champ}}`, que le code remplace par le texte imprimé sur le bulletin. Un texte est refusé :
//! 1. s'il dépasse [`TEXTE_MAX`] caractères ;
//! 2. si un jeton est mal formé ou ne désigne pas un champ de **la ligne expliquée** ;
//! 3. si, hors jetons et hors mots du libellé de la ligne, il contient un chiffre (toutes
//!    catégories Unicode `N*`), un nombre en lettres, « un » ou « une » suivi d'une unité, un
//!    ordinal, un nom de mois ou de jour, une fraction ou un collectif, un symbole ou un nom de
//!    monnaie ou de pourcentage, ou un mot des sujets interdits (santé, évaluation de la personne) ;
//! 4. si, une fois les jetons remplacés, un nombre du texte n'est pas imprimé tel quel sur la
//!    ligne ([`verifier_nombres`]) : seconde barrière, indépendante de la première.
//!
//! Les listes de mots sont des données versionnées (`donnees/garde-texte.txt`).

use std::collections::BTreeSet;
use std::sync::OnceLock;

use crate::entree::Ligne;
use crate::normaliser::{est_separateur, normaliser};

/// Longueur maximale du texte d'une ligne, en caractères.
pub const TEXTE_MAX: usize = 1 << 10;
/// Longueur maximale d'un nom de champ dans un jeton.
const JETON_MAX: usize = 1 << 6;
/// Pseudo-champ : le libellé de la ligne.
pub(crate) const JETON_LIBELLE: &str = "libelle";

/// Motif de rejet d'un texte : liste fermée, codes stables pour le journal (jamais de contenu).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rejet {
    /// Texte vide ou trop long.
    Longueur,
    /// Jeton mal formé (accolade isolée, nom invalide).
    JetonMalForme,
    /// Jeton qui ne désigne pas un champ de la ligne expliquée.
    JetonInconnu,
    /// Chiffre hors jeton.
    Chiffre,
    /// Nombre en lettres.
    NombreEnLettres,
    /// « un » ou « une » suivi d'une unité.
    UnSuiviDUnite,
    /// Ordinal.
    Ordinal,
    /// Nom de mois ou de jour.
    Calendrier,
    /// Fraction, multiplicateur ou collectif.
    Fraction,
    /// Monnaie ou pourcentage, en lettres ou en symbole.
    Monnaie,
    /// Sujet interdit : santé ou évaluation de la personne.
    Sujet,
    /// Nombre du texte final absent de la ligne du bulletin.
    NombreAbsentDuBulletin,
}

impl Rejet {
    /// Code stable.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Longueur => "longueur",
            Self::JetonMalForme => "jeton_mal_forme",
            Self::JetonInconnu => "jeton_inconnu",
            Self::Chiffre => "chiffre",
            Self::NombreEnLettres => "nombre_en_lettres",
            Self::UnSuiviDUnite => "un_suivi_d_unite",
            Self::Ordinal => "ordinal",
            Self::Calendrier => "calendrier",
            Self::Fraction => "fraction",
            Self::Monnaie => "monnaie",
            Self::Sujet => "sujet_interdit",
            Self::NombreAbsentDuBulletin => "nombre_absent_du_bulletin",
        }
    }
}

#[derive(Debug, Default)]
struct Listes {
    nombres: BTreeSet<String>,
    unites: BTreeSet<String>,
    ordinaux: BTreeSet<String>,
    calendrier: BTreeSet<String>,
    fractions: BTreeSet<String>,
    monetaires: BTreeSet<String>,
    sujets: BTreeSet<String>,
}

const DONNEES: &str = include_str!("../donnees/garde-texte.txt");

fn listes() -> &'static Listes {
    static L: OnceLock<Listes> = OnceLock::new();
    L.get_or_init(|| {
        let mut l = Listes::default();
        let mut section = "";
        for ligne in DONNEES.lines().map(str::trim) {
            if ligne.is_empty() || ligne.starts_with('#') {
                continue;
            }
            if let Some(s) = ligne.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
                section = match s {
                    "nombres" | "unites" | "ordinaux" | "calendrier" | "fractions"
                    | "unites_monetaires" | "sujets" => s,
                    _ => "",
                };
                continue;
            }
            let mot = normaliser(ligne);
            let cible = match section {
                "nombres" => &mut l.nombres,
                "unites" => &mut l.unites,
                "ordinaux" => &mut l.ordinaux,
                "calendrier" => &mut l.calendrier,
                "fractions" => &mut l.fractions,
                "unites_monetaires" => &mut l.monetaires,
                "sujets" => &mut l.sujets,
                _ => continue,
            };
            cible.insert(mot);
        }
        l
    })
}

/// Symboles de monnaie et de pourcentage.
const SYMBOLES: &[char] = &['%', '‰', '‱', '€', '$', '£', '¥', '¢'];

/// Un segment du texte : prose ou jeton.
enum Segment<'a> {
    Prose(&'a str),
    Jeton(&'a str),
}

fn segments(texte: &str) -> Result<Vec<Segment<'_>>, Rejet> {
    let mut v = Vec::new();
    let mut reste = texte;
    while let Some(debut) = reste.find("{{") {
        let (avant, apres) = reste.split_at(debut);
        let apres = apres.get(2..).ok_or(Rejet::JetonMalForme)?;
        let fin = apres.find("}}").ok_or(Rejet::JetonMalForme)?;
        let (nom, suite) = apres.split_at(fin);
        if nom.is_empty()
            || nom.len() > JETON_MAX
            || !nom
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(Rejet::JetonMalForme);
        }
        v.push(Segment::Prose(avant));
        v.push(Segment::Jeton(nom));
        reste = suite.get(2..).ok_or(Rejet::JetonMalForme)?;
    }
    v.push(Segment::Prose(reste));
    if v.iter()
        .any(|s| matches!(s, Segment::Prose(p) if p.contains('{') || p.contains('}')))
    {
        return Err(Rejet::JetonMalForme);
    }
    Ok(v)
}

fn mots(t: &str) -> Vec<String> {
    normaliser(t)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|m| !m.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Barrière B7 sur la prose (hors jetons). `admis` : mots du libellé de la ligne.
fn verifier_prose(prose: &str, admis: &BTreeSet<String>) -> Result<(), Rejet> {
    if prose.chars().any(|c| c.is_numeric() && !c.is_ascii_digit()) {
        return Err(Rejet::Chiffre);
    }
    let n = normaliser(prose);
    if n.chars().any(|c| SYMBOLES.contains(&c)) || prose.chars().any(|c| SYMBOLES.contains(&c)) {
        return Err(Rejet::Monnaie);
    }
    let l = listes();
    let mots = mots(prose);
    for (i, m) in mots.iter().enumerate() {
        if admis.contains(m) {
            continue;
        }
        if m.chars().any(char::is_numeric) {
            return Err(Rejet::Chiffre);
        }
        if l.nombres.contains(m) {
            return Err(Rejet::NombreEnLettres);
        }
        if l.ordinaux.contains(m) || m.ends_with("ieme") || m.ends_with("iemes") {
            return Err(Rejet::Ordinal);
        }
        if l.calendrier.contains(m) {
            return Err(Rejet::Calendrier);
        }
        if l.fractions.contains(m) {
            return Err(Rejet::Fraction);
        }
        if l.monetaires.contains(m) {
            return Err(Rejet::Monnaie);
        }
        if l.sujets.contains(m) {
            return Err(Rejet::Sujet);
        }
        if (m == "un" || m == "une")
            && mots
                .get(i.saturating_add(1))
                .is_some_and(|suivant| l.unites.contains(suivant))
        {
            return Err(Rejet::UnSuiviDUnite);
        }
    }
    Ok(())
}

/// Nombres écrits dans un texte (NFKC), séparateurs de milliers retirés, signe ignoré : `3200,00`,
/// `6,90`. `None` si le texte contient un chiffre non ASCII qui ne se ramène pas à un chiffre
/// ASCII (il ne peut pas figurer tel quel sur le bulletin).
pub(crate) fn nombres(texte: &str) -> Option<Vec<String>> {
    use unicode_normalization::UnicodeNormalization;
    if texte.chars().any(|c| c.is_numeric() && !c.is_ascii_digit()) {
        let n: String = texte.nfkc().collect();
        if n.chars().any(|c| c.is_numeric() && !c.is_ascii_digit()) {
            return None;
        }
    }
    let t: Vec<char> = texte.nfkc().collect();
    let mut v = Vec::new();
    let mut courant = String::new();
    for (i, c) in t.iter().enumerate() {
        let suivant_chiffre = t.get(i.saturating_add(1)).is_some_and(char::is_ascii_digit);
        let precedent_chiffre = courant.chars().last().is_some_and(|x| x.is_ascii_digit());
        let decimale = precedent_chiffre && suivant_chiffre && (*c == ',' || *c == '.');
        if c.is_ascii_digit() || decimale {
            courant.push(*c);
        } else if !(precedent_chiffre && suivant_chiffre && est_separateur(*c))
            && !courant.is_empty()
        {
            v.push(std::mem::take(&mut courant));
        }
    }
    if !courant.is_empty() {
        v.push(courant);
    }
    Some(v)
}

/// Nombres imprimés sur une ligne : ses valeurs, son libellé et les intitulés de ses colonnes.
pub(crate) fn nombres_de_la_ligne(l: &Ligne) -> BTreeSet<String> {
    let textes = [l.libelle.as_str(), l.section.as_str()].into_iter().chain(
        l.valeurs
            .iter()
            .flat_map(|v| [v.texte.as_str(), v.intitule.as_str()]),
    );
    textes.filter_map(nombres).flatten().collect()
}

/// Seconde barrière : chaque nombre de `texte` figure dans `admis`.
///
/// # Errors
/// [`Rejet::NombreAbsentDuBulletin`] sinon.
pub fn verifier_nombres(texte: &str, admis: &BTreeSet<String>) -> Result<(), Rejet> {
    let trouves = nombres(texte).ok_or(Rejet::NombreAbsentDuBulletin)?;
    if trouves.iter().all(|n| admis.contains(n)) {
        Ok(())
    } else {
        Err(Rejet::NombreAbsentDuBulletin)
    }
}

/// Rendu d'un jeton : la valeur imprimée, suivie de l'intitulé de sa colonne.
fn rendre_jeton(l: &Ligne, nom: &str) -> Result<String, Rejet> {
    if nom == JETON_LIBELLE {
        return Ok(format!("« {} »", l.libelle));
    }
    l.valeurs
        .iter()
        .find(|v| v.champ == nom)
        .map(|v| format!("{} ({})", v.texte, v.intitule.to_lowercase()))
        .ok_or(Rejet::JetonInconnu)
}

/// Vérifie le texte du modèle pour la ligne `l` et rend le texte final, jetons remplacés.
///
/// # Errors
/// [`Rejet`] au premier défaut trouvé.
pub fn verifier_et_rendre(texte: &str, l: &Ligne) -> Result<String, Rejet> {
    if texte.trim().is_empty() || texte.chars().count() > TEXTE_MAX {
        return Err(Rejet::Longueur);
    }
    let segs = segments(texte)?;
    let admis: BTreeSet<String> = mots(&l.libelle).into_iter().collect();
    let mut prose = String::new();
    let mut rendu = String::new();
    for s in &segs {
        match s {
            Segment::Prose(p) => {
                prose.push_str(p);
                rendu.push_str(p);
            }
            Segment::Jeton(nom) => {
                prose.push(' ');
                rendu.push_str(&rendre_jeton(l, nom)?);
            }
        }
    }
    verifier_prose(&prose, &admis)?;
    verifier_nombres(&rendu, &nombres_de_la_ligne(l))?;
    Ok(rendu)
}

#[cfg(test)]
mod tests;
