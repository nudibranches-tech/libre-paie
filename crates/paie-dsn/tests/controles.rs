//! Chaque contrôle natif a un cas positif (non levé) et un cas négatif (levé), décrits par des
//! mutations de la fixture valide `fixtures/dsn/synthetique/dsn_mensuelle_syntec_minimale.dsn`
//! dans `tests/cas-controles/*.toml`. Les attendus viennent de la lecture du contrôle dans le
//! cahier CT2027.1.3 (consulté le 2026-12-19), pas du code.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use paie_dsn::physique::{Ligne, lire};
use paie_dsn::validation::controles::registre;
use paie_dsn::{Norme, valider_lignes};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fichier {
    cas: Vec<Cas>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cas {
    controle: String,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    positif: Vec<Mutation>,
    negatif: Vec<Mutation>,
}

#[derive(Deserialize, Clone)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Mutation {
    /// Remplace la valeur de la n-ième occurrence (à partir de 1) d'une rubrique.
    Remplacer {
        rubrique: String,
        #[serde(default = "un")]
        occurrence: usize,
        valeur: String,
    },
    /// Supprime la n-ième occurrence d'une rubrique.
    Supprimer {
        rubrique: String,
        #[serde(default = "un")]
        occurrence: usize,
    },
    /// Insère des enregistrements `RUBRIQUE,'valeur'` après la n-ième occurrence d'une rubrique.
    InsererApres {
        rubrique: String,
        #[serde(default = "un")]
        occurrence: usize,
        lignes: Vec<String>,
    },
}

fn un() -> usize {
    1
}

const FIXTURE: &[u8] =
    include_bytes!("../../../fixtures/dsn/synthetique/dsn_mensuelle_syntec_minimale.dsn");

fn position(l: &[Ligne], rubrique: &str, occurrence: usize) -> usize {
    l.iter()
        .enumerate()
        .filter(|(_, x)| x.rubrique == rubrique)
        .nth(occurrence - 1)
        .unwrap_or_else(|| panic!("{rubrique} n°{occurrence} absente"))
        .0
}

fn appliquer(l: &mut Vec<Ligne>, m: &Mutation) {
    match m {
        Mutation::Remplacer {
            rubrique,
            occurrence,
            valeur,
        } => {
            let i = position(l, rubrique, *occurrence);
            l[i].valeur = valeur.clone();
        }
        Mutation::Supprimer {
            rubrique,
            occurrence,
        } => {
            let i = position(l, rubrique, *occurrence);
            l.remove(i);
        }
        Mutation::InsererApres {
            rubrique,
            occurrence,
            lignes,
        } => {
            let mut i = position(l, rubrique, *occurrence);
            for brut in lignes {
                let (r, v) = brut.split_once(",'").expect("forme RUBRIQUE,'valeur'");
                i += 1;
                l.insert(
                    i,
                    Ligne {
                        numero: 0,
                        rubrique: r.to_owned(),
                        valeur: v.strip_suffix('\'').expect("apostrophe finale").to_owned(),
                    },
                );
            }
        }
    }
}

fn renumeroter(l: &mut [Ligne]) {
    for (i, x) in l.iter_mut().enumerate() {
        x.numero = i + 1;
    }
}

fn cas() -> Vec<(String, Cas)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cas-controles");
    let mut fichiers: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    fichiers.sort();
    let mut v = Vec::new();
    for f in fichiers {
        let t: Fichier = toml::from_str(&std::fs::read_to_string(&f).unwrap())
            .unwrap_or_else(|e| panic!("{f:?} : {e}"));
        let nom = f.file_name().unwrap().to_string_lossy().into_owned();
        v.extend(t.cas.into_iter().map(|c| (nom.clone(), c)));
    }
    v
}

#[test]
fn dsn_controles_chaque_controle_a_ses_cas_positif_et_negatif() {
    let norme = Norme::p27v01().unwrap();
    let base = lire(FIXTURE).unwrap();
    let implementes: BTreeSet<&str> = registre().iter().map(|c| c.id).collect();
    let mut couverts: BTreeMap<String, usize> = BTreeMap::new();
    let mut echecs = Vec::new();
    for (fichier, c) in cas() {
        assert!(
            implementes.contains(c.controle.as_str()),
            "{fichier} : {} n'est pas implémenté",
            c.controle
        );
        let _ = &c.note;
        *couverts.entry(c.controle.clone()).or_default() += 1;
        let mut positif = base.clone();
        for m in &c.positif {
            appliquer(&mut positif, m);
        }
        renumeroter(&mut positif);
        let leves = |l: &[Ligne]| -> BTreeSet<String> {
            valider_lignes(&norme, l)
                .anomalies
                .into_iter()
                .map(|a| a.controle)
                .collect()
        };
        if leves(&positif).contains(&c.controle) {
            echecs.push(format!(
                "{fichier} : {} levé sur le cas positif",
                c.controle
            ));
        }
        let mut negatif = positif.clone();
        for m in &c.negatif {
            appliquer(&mut negatif, m);
        }
        renumeroter(&mut negatif);
        if !leves(&negatif).contains(&c.controle) {
            echecs.push(format!(
                "{fichier} : {} non levé sur le cas négatif",
                c.controle
            ));
        }
    }
    for id in &implementes {
        if !couverts.contains_key(*id) {
            echecs.push(format!("{id} : aucun cas de test"));
        }
    }
    assert!(echecs.is_empty(), "{}", echecs.join("\n"));
}
