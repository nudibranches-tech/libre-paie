//! Arbre d'un message DSN : instances de blocs, leurs rubriques et leurs blocs enfants, construit
//! à partir des enregistrements et du catalogue ([`Norme`]).
//!
//! Règles de structure tirées du catalogue (`blocs.toml`) : chaque bloc a un parent et une
//! cardinalité ; les blocs enfants d'un même parent apparaissent dans l'ordre croissant de leur
//! identifiant (arborescence du cahier, §8) ; les rubriques d'un bloc dans l'ordre croissant de
//! leur numéro. Une rubrique dont le numéro n'est pas supérieur à la précédente du même bloc ouvre
//! une nouvelle occurrence du bloc.

use crate::norme::{Norme, RACINE};
use crate::physique::Ligne;
use crate::rapport::{Anomalie, Origine};

/// Occurrence d'un bloc dans le message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Noeud {
    /// Identifiant du bloc (`S21.G00.30`).
    pub bloc: String,
    /// Rubriques de cette occurrence, dans l'ordre du fichier.
    pub rubriques: Vec<Ligne>,
    /// Occurrences des blocs enfants, dans l'ordre du fichier.
    pub enfants: Vec<Noeud>,
}

impl Noeud {
    /// Nouveau nœud vide.
    #[must_use]
    pub fn nouveau(bloc: &str) -> Self {
        Self {
            bloc: bloc.to_owned(),
            rubriques: Vec::new(),
            enfants: Vec::new(),
        }
    }

    /// Valeur d'une rubrique, par numéro (`"001"`) ou identifiant complet.
    #[must_use]
    pub fn valeur(&self, rubrique: &str) -> Option<&str> {
        self.ligne(rubrique).map(|l| l.valeur.as_str())
    }

    /// Enregistrement d'une rubrique, par numéro (`"001"`) ou identifiant complet.
    #[must_use]
    pub fn ligne(&self, rubrique: &str) -> Option<&Ligne> {
        let numero = rubrique.rsplit('.').next().unwrap_or(rubrique);
        self.rubriques
            .iter()
            .find(|l| l.numero_rubrique() == numero)
    }

    /// Enfants d'un bloc donné.
    pub fn enfants_de<'a>(&'a self, bloc: &'a str) -> impl Iterator<Item = &'a Noeud> {
        self.enfants.iter().filter(move |n| n.bloc == bloc)
    }

    /// Premier numéro de ligne du nœud (0 si aucun).
    #[must_use]
    pub fn premiere_ligne(&self) -> usize {
        self.rubriques.first().map_or(0, |l| l.numero)
    }

    /// Parcours en profondeur, dans l'ordre du fichier.
    pub fn parcourir<'a>(&'a self, visite: &mut dyn FnMut(&'a Noeud)) {
        visite(self);
        for e in &self.enfants {
            e.parcourir(visite);
        }
    }

    fn aplatir(&self, sortie: &mut Vec<Ligne>) {
        sortie.extend(self.rubriques.iter().cloned());
        for e in &self.enfants {
            e.aplatir(sortie);
        }
    }
}

/// Message DSN structuré.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// Blocs de premier niveau (`S10.G00.00`, `S20.G00.05`…, `S90.G00.90`).
    pub racines: Vec<Noeud>,
}

impl Message {
    /// Enregistrements, dans l'ordre du message.
    #[must_use]
    pub fn lignes(&self) -> Vec<Ligne> {
        let mut v = Vec::new();
        for r in &self.racines {
            r.aplatir(&mut v);
        }
        v
    }

    /// Parcours en profondeur de tous les nœuds.
    pub fn parcourir<'a>(&'a self, visite: &mut dyn FnMut(&'a Noeud)) {
        for r in &self.racines {
            r.parcourir(visite);
        }
    }

    /// Toutes les occurrences d'un bloc.
    #[must_use]
    pub fn occurrences<'a>(&'a self, bloc: &str) -> Vec<&'a Noeud> {
        let mut v = Vec::new();
        self.parcourir(&mut |n| {
            if n.bloc == bloc {
                v.push(n);
            }
        });
        v
    }
}

fn structure(controle: &str, rubrique: Option<&str>, ligne: usize, detail: String) -> Anomalie {
    Anomalie {
        controle: controle.to_owned(),
        rubrique: rubrique.map(str::to_owned),
        ligne,
        bloquant: true,
        origine: Origine::Structure,
        detail,
    }
}

/// Chemin d'insertion : indices successifs depuis les racines.
type Chemin = Vec<usize>;

fn noeud_mut<'a>(racines: &'a mut [Noeud], chemin: &[usize]) -> Option<&'a mut Noeud> {
    let (premier, reste) = chemin.split_first()?;
    let mut n = racines.get_mut(*premier)?;
    for i in reste {
        n = n.enfants.get_mut(*i)?;
    }
    Some(n)
}

fn noeud<'a>(racines: &'a [Noeud], chemin: &[usize]) -> Option<&'a Noeud> {
    let (premier, reste) = chemin.split_first()?;
    let mut n = racines.get(*premier)?;
    for i in reste {
        n = n.enfants.get(*i)?;
    }
    Some(n)
}

/// Structure les enregistrements selon le catalogue. Les anomalies de structure (rubrique
/// inconnue, bloc hors de son parent, ordre, cardinalité) sont rendues avec l'arbre ; une ligne
/// mal placée est écartée de l'arbre (et signalée).
#[must_use]
pub fn structurer(norme: &Norme, lignes: &[Ligne]) -> (Message, Vec<Anomalie>) {
    let mut racines: Vec<Noeud> = Vec::new();
    let mut anomalies = Vec::new();
    let mut courant: Option<Chemin> = None;
    // Bloc dont l'occurrence a été écartée : ses rubriques suivantes le sont aussi.
    let mut ecarte: Option<String> = None;

    for l in lignes {
        let Some(rubrique) = norme.rubrique(&l.rubrique) else {
            anomalies.push(structure(
                "GEN-RUBRIQUE-INCONNUE",
                Some(&l.rubrique),
                l.numero,
                "rubrique absente du catalogue de la norme".to_owned(),
            ));
            continue;
        };
        let bloc = rubrique.bloc.as_str();
        if ecarte.as_deref() == Some(bloc) {
            continue;
        }
        ecarte = None;
        // Même occurrence ?
        if let Some(chemin) = &courant
            && let Some(n) = noeud_mut(&mut racines, chemin)
            && n.bloc == bloc
            && n.rubriques
                .last()
                .is_some_and(|p| p.numero_rubrique() < l.numero_rubrique())
        {
            n.rubriques.push(l.clone());
            continue;
        }
        // Nouvelle occurrence : chercher le parent en remontant le chemin courant.
        let Some(def) = norme.bloc(bloc) else {
            continue;
        };
        let mut chemin = courant.clone().unwrap_or_default();
        let place = loop {
            let parent_ok = if chemin.is_empty() {
                def.parent == RACINE
            } else {
                noeud(&racines, &chemin).is_some_and(|p| p.bloc == def.parent)
            };
            if parent_ok {
                break true;
            }
            if chemin.pop().is_none() {
                break false;
            }
        };
        if !place {
            anomalies.push(structure(
                "GEN-STRUCTURE-PARENT",
                Some(&l.rubrique),
                l.numero,
                format!("bloc {bloc} hors de son bloc parent {}", def.parent),
            ));
            ecarte = Some(bloc.to_owned());
            continue;
        }
        let freres: &[Noeud] = if chemin.is_empty() {
            &racines
        } else {
            noeud(&racines, &chemin).map_or(&[], |p| p.enfants.as_slice())
        };
        if let Some(dernier) = freres.last()
            && dernier.bloc.as_str() > bloc
        {
            anomalies.push(structure(
                "GEN-STRUCTURE-ORDRE",
                Some(&l.rubrique),
                l.numero,
                format!("bloc {bloc} placé après le bloc {}", dernier.bloc),
            ));
        }
        let mut nouveau = Noeud::nouveau(bloc);
        nouveau.rubriques.push(l.clone());
        let index;
        if chemin.is_empty() {
            index = racines.len();
            racines.push(nouveau);
        } else if let Some(p) = noeud_mut(&mut racines, &chemin) {
            index = p.enfants.len();
            p.enfants.push(nouveau);
        } else {
            continue;
        }
        chemin.push(index);
        courant = Some(chemin);
    }

    let message = Message { racines };
    verifier_cardinalites(norme, &message, &mut anomalies);
    (message, anomalies)
}

fn compter(norme: &Norme, parent: &str, enfants: &[Noeud], ligne: usize, out: &mut Vec<Anomalie>) {
    for def in norme.enfants(parent) {
        let n = enfants.iter().filter(|e| e.bloc == def.id).count();
        if u32::try_from(n).is_ok_and(|n| n < def.min) {
            out.push(structure(
                "CST-03",
                None,
                ligne,
                format!(
                    "bloc {} absent de {parent} (au moins {} attendu)",
                    def.id, def.min
                ),
            ));
        }
        if def.max.depasse(n) {
            out.push(structure(
                "GEN-CARDINALITE-MAX",
                None,
                ligne,
                format!("bloc {} répété {n} fois dans {parent}", def.id),
            ));
        }
    }
}

fn verifier_cardinalites(norme: &Norme, m: &Message, out: &mut Vec<Anomalie>) {
    compter(norme, RACINE, &m.racines, 0, out);
    m.parcourir(&mut |n| compter(norme, &n.bloc, &n.enfants, n.premiere_ligne(), out));
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::physique::lire;

    const FIXTURE: &[u8] =
        include_bytes!("../../../fixtures/dsn/synthetique/dsn_mensuelle_syntec_minimale.dsn");

    #[test]
    fn dsn_structure_fixture_valide() {
        let n = Norme::p27v01().unwrap();
        let lignes = lire(FIXTURE).unwrap();
        let (m, a) = structurer(&n, &lignes);
        assert!(a.is_empty(), "{a:?}");
        assert_eq!(m.lignes(), lignes, "aller-retour de l'arbre");
        assert_eq!(m.occurrences("S21.G00.30").len(), 2);
        assert_eq!(m.occurrences("S21.G00.78").len(), 8);
        let individu = m.occurrences("S21.G00.30")[0];
        let versement = individu.enfants_de("S21.G00.50").next().unwrap();
        assert_eq!(versement.enfants_de("S21.G00.51").count(), 4);
    }

    #[test]
    fn dsn_validation_structure_bloc_obligatoire_absent_cst03() {
        let n = Norme::p27v01().unwrap();
        let lignes: Vec<_> = lire(FIXTURE)
            .unwrap()
            .into_iter()
            .filter(|l| l.bloc() != "S10.G00.02")
            .collect();
        let (_, a) = structurer(&n, &lignes);
        assert!(a.iter().any(|x| x.controle == "CST-03"), "{a:?}");
    }

    #[test]
    fn dsn_validation_structure_ordre_et_parent() {
        let n = Norme::p27v01().unwrap();
        let mut lignes = lire(FIXTURE).unwrap();
        // Bloc Contact (S10.G00.02) placé avant l'Émetteur (S10.G00.01) : ordre.
        let contact: Vec<_> = lignes
            .iter()
            .filter(|l| l.bloc() == "S10.G00.02")
            .cloned()
            .collect();
        lignes.retain(|l| l.bloc() != "S10.G00.02");
        let pos = lignes
            .iter()
            .position(|l| l.bloc() == "S10.G00.01")
            .unwrap();
        for (i, c) in contact.into_iter().enumerate() {
            lignes.insert(pos + i, c);
        }
        let (_, a) = structurer(&n, &lignes);
        assert!(
            a.iter().any(|x| x.controle == "GEN-STRUCTURE-ORDRE"),
            "{a:?}"
        );
        // Un bloc Individu en tête de fichier n'a pas de parent : écarté et signalé.
        let mut l2 = lire(FIXTURE).unwrap();
        let individu = l2
            .iter()
            .position(|l| l.rubrique == "S21.G00.30.002")
            .unwrap();
        let ligne = l2.remove(individu);
        l2.insert(0, ligne);
        let (_, a) = structurer(&n, &l2);
        assert!(
            a.iter().any(|x| x.controle == "GEN-STRUCTURE-PARENT"),
            "{a:?}"
        );
    }

    #[test]
    fn dsn_validation_structure_cardinalite_max() {
        let n = Norme::p27v01().unwrap();
        let mut lignes = lire(FIXTURE).unwrap();
        // Deuxième bloc Envoi (cardinalité 1).
        let envoi: Vec<_> = lignes
            .iter()
            .filter(|l| l.bloc() == "S10.G00.00")
            .cloned()
            .collect();
        let pos = lignes
            .iter()
            .position(|l| l.bloc() == "S10.G00.01")
            .unwrap();
        for (i, c) in envoi.into_iter().enumerate() {
            lignes.insert(pos + i, c);
        }
        let (_, a) = structurer(&n, &lignes);
        assert!(
            a.iter().any(|x| x.controle == "GEN-CARDINALITE-MAX"),
            "{a:?}"
        );
    }
}
