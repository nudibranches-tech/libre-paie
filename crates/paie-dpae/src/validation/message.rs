//! Lecture structurée d'un signalement DPAE : suite plate d'occurrences de blocs, vérifiée contre
//! l'arborescence du modèle (ordre et cardinalités). Le modèle DPAE s'y prête : chaque bloc a au
//! plus une occurrence dans son parent, sauf le contact chez le déclaré, qui n'a pas d'enfant (le
//! chargement du catalogue le vérifie).

use paie_dsn::physique::Ligne;

use crate::catalogue::Catalogue;
use crate::rapport::{Anomalie, Origine};

/// Une occurrence de bloc : ses enregistrements, dans l'ordre du fichier.
#[derive(Debug)]
pub(crate) struct Occurrence<'a> {
    pub(crate) bloc: &'a str,
    pub(crate) lignes: Vec<&'a Ligne>,
}

impl<'a> Occurrence<'a> {
    /// Valeur de la rubrique `numero` (`"001"`) dans cette occurrence.
    pub(crate) fn valeur(&self, numero: &str) -> Option<&'a str> {
        self.ligne(numero).map(|l| l.valeur.as_str())
    }

    /// Enregistrement de la rubrique `numero`.
    pub(crate) fn ligne(&self, numero: &str) -> Option<&'a Ligne> {
        self.lignes
            .iter()
            .copied()
            .find(|l| l.numero_rubrique() == numero)
    }

    /// Numéro de ligne de la rubrique, sinon de la première ligne de l'occurrence.
    pub(crate) fn ligne_de(&self, numero: &str) -> usize {
        self.ligne(numero)
            .or_else(|| self.lignes.first().copied())
            .map_or(0, |l| l.numero)
    }
}

/// Message structuré.
#[derive(Debug, Default)]
pub(crate) struct Message<'a> {
    pub(crate) occurrences: Vec<Occurrence<'a>>,
}

impl<'a> Message<'a> {
    /// Occurrences d'un bloc.
    pub(crate) fn occurrences(&self, bloc: &str) -> impl Iterator<Item = &Occurrence<'a>> {
        self.occurrences.iter().filter(move |o| o.bloc == bloc)
    }

    /// Première occurrence d'un bloc.
    pub(crate) fn premier(&self, bloc: &str) -> Option<&Occurrence<'a>> {
        self.occurrences(bloc).next()
    }

    /// Valeur d'une rubrique (identifiant complet) dans la première occurrence de son bloc.
    pub(crate) fn valeur(&self, rubrique: &str) -> Option<&'a str> {
        let (bloc, numero) = (rubrique.get(..10)?, rubrique.get(11..)?);
        self.premier(bloc)?.valeur(numero)
    }

    /// Ligne d'une rubrique (identifiant complet), sinon de la première ligne de son bloc.
    pub(crate) fn ligne_de(&self, rubrique: &str) -> usize {
        let (Some(bloc), Some(numero)) = (rubrique.get(..10), rubrique.get(11..)) else {
            return 0;
        };
        self.premier(bloc).map_or(0, |o| o.ligne_de(numero))
    }
}

fn structure(controle: String, rubrique: Option<String>, ligne: usize, detail: String) -> Anomalie {
    Anomalie {
        controle,
        rubrique,
        ligne,
        bloquant: true,
        origine: Origine::Structure,
        detail,
    }
}

/// Découpe les enregistrements en occurrences et vérifie l'ordre et les cardinalités.
pub(crate) fn structurer<'a>(
    catalogue: &'a Catalogue,
    lignes: &'a [Ligne],
) -> (Message<'a>, Vec<Anomalie>) {
    let mut anomalies = Vec::new();
    let mut message = Message::default();
    let position = |bloc: &str| catalogue.blocs().iter().position(|b| b.id == bloc);
    let mut dernier_rang = 0usize;
    for l in lignes {
        let Some(bloc) = catalogue.bloc(l.bloc()) else {
            anomalies.push(structure(
                format!("{}/GEN-BLOC-HORS-MODELE", l.bloc()),
                Some(l.rubrique.clone()),
                l.numero,
                "bloc absent du modèle du signalement DPAE".to_owned(),
            ));
            continue;
        };
        if catalogue.rubrique(&l.rubrique).is_none() {
            anomalies.push(structure(
                format!("{}/GEN-RUBRIQUE-INCONNUE", l.rubrique),
                Some(l.rubrique.clone()),
                l.numero,
                "rubrique inconnue de la norme dans ce bloc".to_owned(),
            ));
            continue;
        }
        let rang = position(&bloc.id).unwrap_or(0);
        let nouvelle = match message.occurrences.last() {
            Some(o) if o.bloc == bloc.id => o
                .lignes
                .last()
                .is_some_and(|d| d.numero_rubrique() >= l.numero_rubrique()),
            _ => true,
        };
        if nouvelle {
            if rang < dernier_rang {
                anomalies.push(structure(
                    format!("{}/GEN-ORDRE", bloc.id),
                    Some(l.rubrique.clone()),
                    l.numero,
                    "bloc placé après un bloc qui doit le suivre".to_owned(),
                ));
            }
            dernier_rang = dernier_rang.max(rang);
            message.occurrences.push(Occurrence {
                bloc: bloc.id.as_str(),
                lignes: Vec::new(),
            });
        }
        if let Some(o) = message.occurrences.last_mut() {
            o.lignes.push(l);
        }
    }
    for b in catalogue.blocs() {
        let n = message.occurrences(&b.id).count();
        if n < b.min || b.max.depasse(n) {
            let ligne = message
                .occurrences(&b.id)
                .nth(1)
                .and_then(|o| o.lignes.first())
                .map_or(0, |l| l.numero);
            anomalies.push(structure(
                format!("{}/GEN-CARDINALITE", b.id),
                None,
                ligne,
                format!("{n} occurrence(s) du bloc, hors de la cardinalité du modèle DPAE"),
            ));
        }
    }
    (message, anomalies)
}
