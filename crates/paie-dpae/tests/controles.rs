//! Chaque contrôle explicite évalué par le validateur natif a au moins un cas où il est levé et un
//! cas où il ne l'est pas (`tests/cas-controles.toml`) ; recoupement avec l'oracle DSN-Val sur les
//! fixtures invalides (`fixtures/dpae/synthetique/attendus.toml`) ; honnêteté du rapport.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod commun;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use commun::*;
use paie_dpae::{MotifNonEvalue, valider};
use serde::Deserialize;

fn racine() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dpae")
}

fn base(nom: &str) -> Vec<(String, String)> {
    let fichier = match nom {
        "cdi" => "dpae_cdi.dsn",
        "ntt" => "dpae_cdd_ntt_etranger.dsn",
        "mt" => "dpae_cdi_medecine_interne.dsn",
        _ => panic!("base inconnue {nom}"),
    };
    let octets = std::fs::read(racine().join("generees").join(fichier)).unwrap();
    let texte: String = octets.iter().map(|b| char::from(*b)).collect();
    texte
        .lines()
        .map(|l| {
            let (r, v) = l.split_once(",'").unwrap();
            (r.to_owned(), v.strip_suffix('\'').unwrap().to_owned())
        })
        .collect()
}

/// Position de la `n`-ième occurrence de la rubrique (`RUBRIQUE@n`, 1 par défaut).
fn position(l: &[(String, String)], cible: &str) -> usize {
    let (r, n) = match cible.split_once('@') {
        Some((r, n)) => (r, n.parse::<usize>().unwrap()),
        None => (cible, 1),
    };
    l.iter()
        .enumerate()
        .filter(|(_, x)| x.0 == r)
        .nth(n - 1)
        .unwrap_or_else(|| panic!("rubrique {cible} absente"))
        .0
}

fn appliquer(mut l: Vec<(String, String)>, ops: &[Vec<String>]) -> Vec<u8> {
    for op in ops {
        match op[0].as_str() {
            "remplacer" => {
                let i = position(&l, &op[1]);
                l[i].1 = op[2].clone();
            }
            "retirer" => {
                let i = position(&l, &op[1]);
                l.remove(i);
            }
            "retirer_bloc" => l.retain(|x| !x.0.starts_with(&op[1])),
            "inserer_apres" => {
                let i = position(&l, &op[1]);
                let (r, v) = op[2].split_once('=').unwrap();
                l.insert(i + 1, (r.to_owned(), v.to_owned()));
            }
            autre => panic!("opération inconnue {autre}"),
        }
    }
    let n = l.len();
    let i = position(&l, "S90.G00.90.001");
    l[i].1 = n.to_string();
    let mut out = Vec::new();
    for (r, v) in l {
        out.extend(format!("{r},'").bytes());
        out.extend(v.chars().map(|c| u8::try_from(u32::from(c)).unwrap()));
        out.extend(b"'\n");
    }
    out
}

#[derive(Deserialize)]
struct Cas {
    controle: String,
    base: String,
    leve: Vec<Vec<String>>,
    non_leve: Vec<Vec<String>>,
}

#[derive(Deserialize)]
struct FichierCas {
    cas: Vec<Cas>,
}

fn leves_sur(octets: &[u8]) -> BTreeSet<String> {
    valider(&catalogue(), octets, Some(&parametres(8)))
        .anomalies
        .into_iter()
        .map(|a| a.controle)
        .collect()
}

#[test]
fn dpae_controles_cas_positifs_et_negatifs() {
    let texte = include_str!("cas-controles.toml");
    let f: FichierCas = toml::from_str(texte).unwrap();
    let mut couverts: BTreeMap<String, (bool, bool)> = BTreeMap::new();
    for c in &f.cas {
        let leve = leves_sur(&appliquer(base(&c.base), &c.leve));
        assert!(
            leve.contains(&c.controle),
            "{} : non levé sur son cas positif",
            c.controle
        );
        let non = leves_sur(&appliquer(base(&c.base), &c.non_leve));
        assert!(
            !non.contains(&c.controle),
            "{} : levé sur son cas négatif : {non:?}",
            c.controle
        );
        let e = couverts.entry(c.controle.clone()).or_default();
        e.0 = true;
        e.1 = true;
    }
    let cat = catalogue();
    let evalues: BTreeSet<String> = cat
        .controles()
        .iter()
        .filter(|c| c.non_evalue.is_none())
        .map(|c| c.id.clone())
        .collect();
    let testes: BTreeSet<String> = couverts.keys().cloned().collect();
    assert_eq!(
        evalues, testes,
        "chaque contrôle évalué a ses cas, et seulement eux"
    );
}

#[test]
fn dpae_fixtures_generees_sans_anomalie() {
    for nom in ["cdi", "ntt", "mt"] {
        let octets = appliquer(base(nom), &[]);
        let r = valider(&catalogue(), &octets, Some(&parametres(8)));
        assert!(r.anomalies.is_empty(), "{nom} : {:?}", r.anomalies);
    }
}

#[derive(Deserialize)]
struct CasDsnVal {
    fichier: String,
    dsn_val: Vec<String>,
    #[serde(default)]
    ecarts: Vec<String>,
    #[serde(default)]
    natif_seul: Vec<String>,
}

#[derive(Deserialize)]
struct Attendus {
    cas: Vec<CasDsnVal>,
}

/// Le validateur natif lève chaque contrôle bloquant relevé par DSN-Val sur les fixtures
/// invalides, sauf les écarts listés, qui doivent alors être des contrôles non évalués.
#[test]
fn dpae_differentiel_dsn_val() {
    let a: Attendus = toml::from_str(
        &std::fs::read_to_string(racine().join("synthetique/attendus.toml")).unwrap(),
    )
    .unwrap();
    let cat = catalogue();
    let mut fichiers: BTreeSet<String> = std::fs::read_dir(racine().join("synthetique"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".dsn"))
        .collect();
    for c in &a.cas {
        assert!(
            fichiers.remove(&c.fichier),
            "{} absent ou en double",
            c.fichier
        );
        let octets = std::fs::read(racine().join("synthetique").join(&c.fichier)).unwrap();
        let r = valider(&cat, &octets, Some(&parametres(8)));
        let leves = r.controles_leves();
        let bloquants: BTreeSet<&str> = r.bloquantes().map(|a| a.controle.as_str()).collect();
        let attendus_natifs: BTreeSet<&str> = c.natif_seul.iter().map(String::as_str).collect();
        if c.dsn_val.is_empty() {
            assert_eq!(
                bloquants, attendus_natifs,
                "{} : accepté par DSN-Val, bloqué par le natif",
                c.fichier
            );
        } else {
            assert!(!r.sans_anomalie_bloquante(), "{} accepté", c.fichier);
        }
        for code in &c.natif_seul {
            assert!(
                leves.contains(code.as_str()),
                "{} : {code} non levé",
                c.fichier
            );
        }
        for code in &c.dsn_val {
            if c.ecarts.contains(code) {
                assert!(
                    r.non_evalues.iter().any(|(id, _)| id == code),
                    "{code} : écart non déclaré non évalué"
                );
                continue;
            }
            assert!(
                leves.contains(code.as_str()),
                "{} : {code} non levé ({leves:?})",
                c.fichier
            );
        }
    }
    assert!(
        fichiers.is_empty(),
        "fixtures sans relevé DSN-Val : {fichiers:?}"
    );
}

#[test]
fn dpae_rapport_honnete() {
    let cat = catalogue();
    let octets = appliquer(base("cdi"), &[]);
    let r = valider(&cat, &octets, Some(&parametres(8)));
    assert_eq!(r.evalues.len() + r.non_evalues.len(), cat.controles().len());
    assert!(
        r.non_evalues
            .iter()
            .any(|(_, m)| *m == MotifNonEvalue::TableExterne)
    );
    // Fichier illisible : rien n'est évalué.
    let r = valider(&cat, b"pas un signalement\n", Some(&parametres(8)));
    assert!(!r.sans_anomalie_bloquante());
    assert!(r.evalues.is_empty());
    assert_eq!(r.non_evalues.len(), cat.controles().len());
}

#[test]
fn dpae_validation_generique_et_structure() {
    let r = |rub: &str, v: &str| vec!["remplacer".to_owned(), rub.to_owned(), v.to_owned()];
    let l = leves_sur(&appliquer(base("cdi"), &[r("S10.G00.02.005", "0100")]));
    assert!(l.contains("S10.G00.02.005/GEN-LONGUEUR"), "{l:?}");
    let l = leves_sur(&appliquer(
        base("cdi"),
        &[r("S10.G00.02.005", "0100000000")],
    ));
    assert!(!l.contains("S10.G00.02.005/GEN-LONGUEUR"), "{l:?}");
    let l = leves_sur(&appliquer(
        base("cdi"),
        &[vec![
            "remplacer".into(),
            "S21.G00.30.005".into(),
            "03".into(),
        ]],
    ));
    assert!(l.contains("S21.G00.30.005/GEN-ENUMERATION"), "{l:?}");
    let l = leves_sur(&appliquer(
        base("cdi"),
        &[vec![
            "remplacer".into(),
            "S21.G00.40.001".into(),
            "31022027".into(),
        ]],
    ));
    assert!(l.contains("S21.G00.40.001/GEN-DATE"), "{l:?}");
    let l = leves_sur(&appliquer(
        base("cdi"),
        &[vec![
            "remplacer".into(),
            "S21.G00.40.083".into(),
            "2460".into(),
        ]],
    ));
    assert!(l.contains("S21.G00.40.083/GEN-FORMAT"), "{l:?}");
    let l = leves_sur(&appliquer(
        base("cdi"),
        &[vec![
            "remplacer".into(),
            "S21.G00.30.002".into(),
            "EXEMPLE ".into(),
        ]],
    ));
    assert!(l.contains("S21.G00.30.002/GEN-BLANCS"), "{l:?}");
    let l = leves_sur(&appliquer(
        base("cdi"),
        &[vec![
            "remplacer".into(),
            "S20.G00.05.001".into(),
            "01".into(),
        ]],
    ));
    assert!(l.contains("S20.G00.05.001/DPAE-NATURE"), "{l:?}");
    // Bloc hors du modèle DPAE.
    let l = leves_sur(&appliquer(
        base("cdi"),
        &[vec![
            "inserer_apres".into(),
            "S21.G00.40.083".into(),
            "S21.G00.50.001=31012027".into(),
        ]],
    ));
    assert!(l.contains("S21.G00.50/GEN-BLOC-HORS-MODELE"), "{l:?}");
    // Deux salariés : cardinalité du modèle.
    let l = leves_sur(&appliquer(
        base("cdi"),
        &[vec![
            "inserer_apres".into(),
            "S21.G00.40.083".into(),
            "S21.G00.30.002=AUTRE".into(),
        ]],
    ));
    assert!(l.contains("S21.G00.30/GEN-CARDINALITE"), "{l:?}");
    // Ordre : l'établissement après le salarié.
    let l = leves_sur(&appliquer(
        base("cdi"),
        &[
            vec!["retirer".into(), "S21.G00.11.005".into()],
            vec![
                "inserer_apres".into(),
                "S21.G00.40.083".into(),
                "S21.G00.11.005=PARIS".into(),
            ],
        ],
    ));
    assert!(l.contains("S21.G00.11/GEN-ORDRE"), "{l:?}");
    // Total des rubriques faux.
    let o = appliquer(base("cdi"), &[]);
    let t: String = o.iter().map(|b| char::from(*b)).collect();
    let n = t.lines().count();
    let faux = t.replace(
        &format!("S90.G00.90.001,'{n}'"),
        &format!("S90.G00.90.001,'{}'", n + 1),
    );
    assert_ne!(faux, t);
    assert!(leves_sur(faux.as_bytes()).contains("S90.G00.90.001/GEN-TOTAL"));
}
