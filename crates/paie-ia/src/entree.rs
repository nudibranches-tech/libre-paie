//! Entrée de l'explication : les lignes du bulletin **telles qu'imprimées**, pseudonymisées.
//!
//! Le type n'a aucun champ d'identité (nom, matricule, employeur, SIRET, adresse) : le binaire
//! n'y copie que les lignes du bulletin. La construction refuse en plus, par échec fermé, tout
//! texte qui ressemble à un NIR ou à un IBAN, et tout texte qui contient un nom fourni par
//! l'appelant (salarié, employeur).

use serde::Serialize;
use snafu::Snafu;

use crate::normaliser::{normaliser, sans_separateurs};

/// Une valeur imprimée sur une ligne.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Valeur {
    /// Clé stable du champ (`base`, `part_salariale_taux`, `montant`…).
    pub champ: String,
    /// Intitulé de la colonne.
    pub intitule: String,
    /// Texte imprimé (`3 200,00`, `6,90 %`).
    pub texte: String,
}

/// Une ligne du bulletin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ligne {
    /// Clé stable (code de rubrique ou libellé réduit), jamais un rang.
    pub cle: String,
    /// Section du bulletin.
    pub section: String,
    /// Libellé imprimé.
    pub libelle: String,
    /// Valeurs imprimées.
    pub valeurs: Vec<Valeur>,
    /// Note de calcul imprimée, s'il y en a une.
    pub note: Option<String>,
    /// Sources juridiques et justification du moteur. Affichées par le code, jamais transmises au
    /// modèle.
    #[serde(skip)]
    pub sources: Vec<String>,
    /// Codes des rubriques du moteur.
    pub rubriques: Vec<String>,
}

/// Refus de construire l'entrée : elle contiendrait une donnée personnelle directe.
#[derive(Debug, Clone, Snafu, PartialEq, Eq)]
pub enum ErreurEntree {
    /// Un texte ressemble à un NIR (treize chiffres ou plus à la suite).
    #[snafu(display(
        "entrée refusée : la ligne {cle} contient une suite de chiffres de la longueur d'un NIR"
    ))]
    Nir {
        /// Ligne en cause.
        cle: String,
    },
    /// Un texte ressemble à un IBAN.
    #[snafu(display("entrée refusée : la ligne {cle} contient un motif d'IBAN"))]
    Iban {
        /// Ligne en cause.
        cle: String,
    },
    /// Un texte contient un nom fourni par l'appelant.
    #[snafu(display("entrée refusée : la ligne {cle} contient un nom de personne ou d'employeur"))]
    Nom {
        /// Ligne en cause.
        cle: String,
    },
    /// Aucune ligne.
    #[snafu(display("entrée refusée : bulletin sans ligne"))]
    Vide,
    /// Entrée trop grande.
    #[snafu(display("entrée refusée : plus de {max} lignes"))]
    TropGrande {
        /// Borne.
        max: usize,
    },
}

/// Nombre maximal de lignes d'un bulletin expliqué.
pub const LIGNES_MAX: usize = 1 << 7;

/// Longueur minimale d'un nom recherché dans l'entrée (en caractères, après normalisation) : en
/// deçà, le motif refuserait n'importe quel texte.
const NOM_MIN: usize = 3;

/// Le bulletin pseudonymisé : lignes seulement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BulletinPseudonymise {
    lignes: Vec<Ligne>,
    #[serde(skip)]
    refus: Option<ErreurEntree>,
}

/// Textes d'une ligne qui entrent dans un prompt. Les sources n'y entrent pas : le code les
/// affiche lui-même sous chaque explication (et leurs identifiants LEGI ressembleraient à un NIR).
fn textes(l: &Ligne) -> impl Iterator<Item = &str> {
    [l.cle.as_str(), l.section.as_str(), l.libelle.as_str()]
        .into_iter()
        .chain(l.note.as_deref())
        .chain(l.rubriques.iter().map(String::as_str))
        .chain(
            l.valeurs
                .iter()
                .flat_map(|v| [v.champ.as_str(), v.intitule.as_str(), v.texte.as_str()]),
        )
}

/// Plus longue suite de chiffres, espaces et points ignorés entre deux chiffres.
fn plus_longue_suite_de_chiffres(t: &str) -> usize {
    let mut max = 0_usize;
    let mut courant = 0_usize;
    for c in sans_separateurs(t).chars() {
        if c.is_ascii_digit() {
            courant = courant.saturating_add(1);
            max = max.max(courant);
        } else if c != '.' && c != '-' {
            courant = 0;
        }
    }
    max
}

/// Motif d'IBAN : deux lettres majuscules, deux chiffres, puis au moins dix caractères
/// alphanumériques (espaces ignorés).
fn ressemble_a_un_iban(t: &str) -> bool {
    let c: Vec<char> = t.chars().filter(|c| !c.is_whitespace()).collect();
    c.windows(14).any(|w| {
        let (pays, reste) = w.split_at(2);
        let (cle, corps) = reste.split_at(2);
        pays.iter().all(char::is_ascii_uppercase)
            && cle.iter().all(char::is_ascii_digit)
            && corps.iter().all(char::is_ascii_alphanumeric)
            && corps.iter().any(char::is_ascii_digit)
    })
}

/// Longueur d'un NIR sans sa clé.
const LONGUEUR_NIR: usize = 13;

fn mots_normalises(n: &str) -> Vec<String> {
    n.split(|c: char| !c.is_alphanumeric())
        .filter(|m| m.chars().count() >= NOM_MIN)
        .map(str::to_owned)
        .collect()
}

/// Contrôle des textes destinés au prompt.
fn controler(
    lignes: &[Ligne],
    personnes: &[&str],
    organisations: &[&str],
) -> Result<(), ErreurEntree> {
    if lignes.is_empty() {
        return Err(ErreurEntree::Vide);
    }
    if lignes.len() > LIGNES_MAX {
        return Err(ErreurEntree::TropGrande { max: LIGNES_MAX });
    }
    // Noms complets (personnes et organisations), cherchés tels quels après normalisation.
    let complets: Vec<String> = personnes
        .iter()
        .chain(organisations)
        .map(|n| normaliser(n).trim().to_owned())
        .filter(|n| n.chars().count() >= NOM_MIN)
        .collect();
    // Mots du nom d'une personne : chacun suffit à refuser (« HEURES » refuse « Heures
    // supplémentaires » : l'IA est refusée pour ce bulletin, l'explication déterministe reste).
    let mots_personnes: Vec<String> = personnes
        .iter()
        .flat_map(|n| mots_normalises(&normaliser(n)))
        .collect();
    for l in lignes {
        for t in textes(l) {
            if plus_longue_suite_de_chiffres(t) >= LONGUEUR_NIR {
                return Err(ErreurEntree::Nir { cle: l.cle.clone() });
            }
            if ressemble_a_un_iban(t) {
                return Err(ErreurEntree::Iban { cle: l.cle.clone() });
            }
            let n = normaliser(t);
            let mots = mots_normalises(&n);
            if complets.iter().any(|c| n.contains(c.as_str()))
                || mots_personnes.iter().any(|m| mots.contains(m))
            {
                return Err(ErreurEntree::Nom { cle: l.cle.clone() });
            }
        }
    }
    Ok(())
}

impl BulletinPseudonymise {
    /// Construit l'entrée. `personnes` : noms des personnes (le salarié), cherchés en entier et
    /// mot par mot (mots d'au moins trois lettres) ; `organisations` : noms de l'employeur,
    /// cherchés en entier. Comparaison sans casse ni accents.
    ///
    /// L'entrée sert toujours à l'explication déterministe. Si un texte destiné au prompt
    /// ressemble à un NIR ou à un IBAN, contient un nom, ou si l'entrée est vide ou trop grande,
    /// elle porte un refus ([`Self::refus`]) : rien n'est alors transmis au modèle.
    #[must_use]
    pub fn nouveau(lignes: Vec<Ligne>, personnes: &[&str], organisations: &[&str]) -> Self {
        let refus = controler(&lignes, personnes, organisations).err();
        Self { lignes, refus }
    }

    /// Refus de transmettre l'entrée au modèle, s'il y en a un.
    #[must_use]
    pub fn refus(&self) -> Option<&ErreurEntree> {
        self.refus.as_ref()
    }

    /// Les lignes.
    #[must_use]
    pub fn lignes(&self) -> &[Ligne] {
        &self.lignes
    }

    /// Une ligne par sa clé.
    #[must_use]
    pub fn ligne(&self, cle: &str) -> Option<&Ligne> {
        self.lignes.iter().find(|l| l.cle == cle)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn ligne(libelle: &str, texte: &str) -> Ligne {
        Ligne {
            cle: "salaire_base".to_owned(),
            section: "Rémunération".to_owned(),
            libelle: libelle.to_owned(),
            valeurs: vec![Valeur {
                champ: "montant".to_owned(),
                intitule: "Montant".to_owned(),
                texte: texte.to_owned(),
            }],
            note: None,
            sources: vec!["LEGIARTI000048841718".to_owned()],
            rubriques: vec!["salaire_base".to_owned()],
        }
    }

    fn refus(l: Vec<Ligne>, personnes: &[&str], organisations: &[&str]) -> Option<ErreurEntree> {
        BulletinPseudonymise::nouveau(l, personnes, organisations)
            .refus()
            .cloned()
    }

    #[test]
    fn sec_ia_nir_refuse_et_controle_positif() {
        assert_eq!(
            refus(vec![ligne("Salaire de base", "3\u{a0}200,00")], &[], &[]),
            None
        );
        for nir in ["1 84 12 75 123 456 78", "1841275123456"] {
            assert_eq!(
                refus(vec![ligne("Salaire de base", nir)], &[], &[]),
                Some(ErreurEntree::Nir {
                    cle: "salaire_base".to_owned()
                })
            );
        }
    }

    #[test]
    fn sec_ia_iban_refuse() {
        let r = refus(
            vec![ligne("FR76 3000 6000 0112 3456 7890 189", "1,00")],
            &[],
            &[],
        );
        assert!(matches!(
            r,
            Some(ErreurEntree::Iban { .. } | ErreurEntree::Nir { .. })
        ));
        let r = refus(vec![ligne("Virement FR76AB12CD34EF", "1,00")], &[], &[]);
        assert!(matches!(r, Some(ErreurEntree::Iban { .. })), "{r:?}");
    }

    #[test]
    fn sec_ia_nom_refuse_sans_casse_ni_accents() {
        let l = vec![ligne("Prime de Zoé EXEMPLE", "1,00")];
        assert!(matches!(
            refus(l.clone(), &["EXEMPLE Zoé"], &[]),
            Some(ErreurEntree::Nom { .. })
        ));
        assert!(matches!(
            refus(l.clone(), &["zoe"], &[]),
            Some(ErreurEntree::Nom { .. })
        ));
        assert!(matches!(
            refus(l.clone(), &[], &["de Zoe exemple"]),
            Some(ErreurEntree::Nom { .. })
        ));
        // Contrôle positif : une organisation n'est cherchée qu'en entier.
        assert_eq!(refus(l.clone(), &[], &["Exemple Conseil"]), None);
        assert_eq!(refus(l, &["Autre Personne"], &[]), None);
    }

    #[test]
    fn entree_refusee_reste_utilisable_sans_ia() {
        let b = BulletinPseudonymise::nouveau(
            vec![ligne("Heures supplémentaires", "1,00")],
            &["HEURES Karim"],
            &[],
        );
        assert!(matches!(b.refus(), Some(ErreurEntree::Nom { .. })));
        assert_eq!(b.lignes().len(), 1);
    }

    #[test]
    fn entree_vide_ou_trop_grande_refusee() {
        assert_eq!(refus(vec![], &[], &[]), Some(ErreurEntree::Vide));
        let trop = vec![ligne("x", "1,00"); LIGNES_MAX + 1];
        assert!(matches!(
            refus(trop, &[], &[]),
            Some(ErreurEntree::TropGrande { .. })
        ));
    }
}
