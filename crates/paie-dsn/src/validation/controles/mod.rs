//! Contrôles explicites du catalogue (`controles.toml`, classement `deterministe`), implémentés
//! un par un. Chaque contrôle porte l'identifiant du cahier ; son caractère bloquant vient du
//! catalogue, jamais du code. Un contrôle du catalogue absent du [`registre`] est rapporté
//! **non évalué** ([`crate::rapport::MotifNonEvalue::NonImplemente`]).
//!
//! Les règles sont reformulées par libre-paie à partir du cahier technique CT2027.1.3
//! (consulté le 2026-12-19) : aucun texte du cahier n'est recopié. Chaque contrôle a un cas
//! positif et un cas négatif dans `tests/cas-controles/*.toml` (test `controles.rs`).

mod contrat;
mod cotisations;
mod etablissement;
mod individu;
mod s10_s20;
mod versement;

use std::collections::BTreeMap;

use paie_referentiel::time::{Date, Month};

use crate::message::{Message, Noeud};
use crate::norme::Norme;
use crate::rapport::{Anomalie, Origine};

use super::outils;

/// Un contrôle implémenté.
#[derive(Debug, Clone, Copy)]
pub struct ControleNatif {
    /// Identifiant du cahier (`S10.G00.01.001/CSL-11`).
    pub id: &'static str,
    /// Renvoie les numéros de ligne en anomalie (0 si la ligne est absente).
    pub(crate) verifier: fn(&Contexte<'_>) -> Vec<usize>,
}

/// Tous les contrôles implémentés.
#[must_use]
pub fn registre() -> Vec<ControleNatif> {
    let mut v = Vec::new();
    v.extend_from_slice(s10_s20::CONTROLES);
    v.extend_from_slice(etablissement::CONTROLES);
    v.extend_from_slice(individu::CONTROLES);
    v.extend_from_slice(contrat::CONTROLES);
    v.extend_from_slice(versement::CONTROLES);
    v.extend_from_slice(cotisations::CONTROLES);
    v
}

/// Ce que voit un contrôle : le message structuré et un index construit **une fois** (occurrences
/// par bloc, nature et mois de la déclaration), pour que la validation reste linéaire en la taille
/// du fichier (entrée non fiable).
#[derive(Debug, Clone)]
pub struct Contexte<'a> {
    /// Catalogue.
    pub norme: &'a Norme,
    /// Message.
    pub message: &'a Message,
    index: BTreeMap<&'a str, Vec<&'a Noeud>>,
    nature: Option<&'a str>,
    mois: Option<Date>,
    fin_mois: Option<Date>,
}

impl<'a> Contexte<'a> {
    /// Construit le contexte et son index en un parcours du message.
    #[must_use]
    pub fn nouveau(norme: &'a Norme, message: &'a Message) -> Self {
        let mut index: BTreeMap<&'a str, Vec<&'a Noeud>> = BTreeMap::new();
        message.parcourir(&mut |n| index.entry(n.bloc.as_str()).or_default().push(n));
        let premiere = index.get("S20.G00.05").and_then(|v| v.first().copied());
        let nature = premiere.and_then(|d| d.valeur("001"));
        let mois = premiere
            .and_then(|d| d.valeur("005"))
            .and_then(outils::date);
        let fin_mois = mois.and_then(|d| {
            let suivant = if d.month() == Month::December {
                Date::from_calendar_date(d.year().checked_add(1)?, Month::January, 1).ok()?
            } else {
                Date::from_calendar_date(d.year(), d.month().next(), 1).ok()?
            };
            suivant.previous_day()
        });
        Self {
            norme,
            message,
            index,
            nature,
            mois,
            fin_mois,
        }
    }

    /// Toutes les occurrences d'un bloc, dans l'ordre du fichier (lues dans l'index).
    #[must_use]
    pub fn occurrences(&self, bloc: &str) -> Vec<&'a Noeud> {
        self.index.get(bloc).cloned().unwrap_or_default()
    }

    /// Occurrences d'un bloc, sans copie.
    #[must_use]
    pub fn occurrences_ref(&self, bloc: &str) -> &[&'a Noeud] {
        self.index.get(bloc).map_or(&[], Vec::as_slice)
    }

    /// Déclarations (`S20.G00.05`).
    #[must_use]
    pub fn declarations(&self) -> Vec<&'a Noeud> {
        self.occurrences("S20.G00.05")
    }

    /// Nature de la première déclaration (`S20.G00.05.001`).
    #[must_use]
    pub fn nature_declaration(&self) -> Option<&'a str> {
        self.nature
    }

    /// Premier jour du mois principal déclaré (`S20.G00.05.005`).
    #[must_use]
    pub fn mois_principal(&self) -> Option<Date> {
        self.mois
    }

    /// Dernier jour du mois principal déclaré.
    #[must_use]
    pub fn fin_mois_principal(&self) -> Option<Date> {
        self.fin_mois
    }

    /// Individus (`S21.G00.30`).
    #[must_use]
    pub fn individus(&self) -> Vec<&'a Noeud> {
        self.occurrences("S21.G00.30")
    }
}

/// Ligne d'une rubrique dans un nœud (première ligne du nœud si absente).
#[must_use]
pub(crate) fn ligne_de(n: &Noeud, rubrique: &str) -> usize {
    n.ligne(rubrique).map_or(n.premiere_ligne(), |l| l.numero)
}

/// Date d'une rubrique d'un nœud.
#[must_use]
pub(crate) fn date_de(n: &Noeud, rubrique: &str) -> Option<Date> {
    n.valeur(rubrique).and_then(outils::date)
}

/// Évalue tous les contrôles implémentés.
#[must_use]
pub fn evaluer(norme: &Norme, message: &Message) -> Vec<Anomalie> {
    let ctx = Contexte::nouveau(norme, message);
    let mut out = Vec::new();
    for c in registre() {
        let Some(def) = norme.controle(c.id) else {
            continue;
        };
        for ligne in (c.verifier)(&ctx) {
            out.push(Anomalie {
                controle: c.id.to_owned(),
                rubrique: Some(def.rubrique.clone()),
                ligne,
                bloquant: def.bloquant,
                origine: Origine::Catalogue,
                detail: format!("contrôle {} du cahier", c.id),
            });
        }
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::norme::Classement;

    #[test]
    fn dsn_registre_identifiants_du_catalogue_deterministes_et_uniques() {
        let n = Norme::p27v01().unwrap();
        let mut vus = BTreeSet::new();
        for c in registre() {
            assert!(vus.insert(c.id), "{} enregistré deux fois", c.id);
            let def = n
                .controle(c.id)
                .unwrap_or_else(|| panic!("{} absent du catalogue", c.id));
            assert_eq!(
                def.classement,
                Classement::Deterministe,
                "{} n'est pas classé déterministe",
                c.id
            );
        }
    }
}
