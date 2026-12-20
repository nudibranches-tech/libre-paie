//! Garde de `CONFORMITE.md` (ADR-0021) : la section « Règles prouvées » ne peut pas dire plus que
//! ce que les tests, `regles/README.md` et le référentiel établissent.
//!
//! La vérification est une fonction pure, [`ecarts`], rejouée ici sur les fichiers du dépôt
//! (contrôle positif) puis sur des textes mutés : chaque règle de la garde a son refus.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects
)]

mod commun;

use std::collections::{BTreeMap, BTreeSet};

use paie_moteur::EtatRegle;
use paie_referentiel::{Entree, Referentiel, Statut};

const PHRASE_ARRONDI: &str = "L'arrondi au centime d'une ligne est hors de la preuve";

fn mot(c: char) -> bool {
    !(c.is_ascii_alphanumeric() || c == '_')
}

fn entre_accents(cellule: &str) -> Vec<&str> {
    cellule.split('`').skip(1).step_by(2).collect()
}

fn section<'a>(texte: &'a str, titre: &str) -> Option<&'a str> {
    let debut = texte.find(titre)? + titre.len();
    let reste = &texte[debut..];
    Some(&reste[..reste.find("\n## ").unwrap_or(reste.len())])
}

fn vide(cellule: &str) -> bool {
    let c = cellule.trim();
    c.is_empty() || c == "—" || c == "-" || c.eq_ignore_ascii_case("(aucune)")
}

fn date_iso(cellule: &str) -> bool {
    let c = cellule.as_bytes();
    c.len() == 10
        && c.iter().enumerate().all(|(i, o)| {
            if i == 4 || i == 7 {
                *o == b'-'
            } else {
                o.is_ascii_digit()
            }
        })
}

/// Tests `regle_*` d'un fichier de tests. Refuse un test ignoré, conditionnel ou sans `#[test]` :
/// un test cité doit s'exécuter.
fn tests_executes<'a>(fichier: &'a str, ecarts: &mut Vec<String>) -> Vec<&'a str> {
    if fichier.contains("#[ignore") {
        ecarts.push("test ignoré (#[ignore]) dans un fichier regles_prouvees.rs".to_owned());
    }
    if fichier.contains("#[cfg(") || fichier.contains("#[cfg_attr(") {
        ecarts.push("test conditionnel (#[cfg]) dans un fichier regles_prouvees.rs".to_owned());
    }
    let mut noms = Vec::new();
    let mut reste = fichier;
    while let Some(i) = reste.find("\nfn regle_") {
        let avant = reste[..i].lines().last().unwrap_or("").trim();
        let nom = reste[i + 4..].split('(').next().unwrap_or("");
        if avant != "#[test]" {
            ecarts.push(format!(
                "{nom} : fonction regle_* sans #[test], jamais exécutée"
            ));
        }
        noms.push(nom);
        reste = &reste[i + 4..];
    }
    noms
}

/// Écarts entre `CONFORMITE.md` et ce qui l'établit ; vide si tout concorde.
///
/// - `etats` : tableau « État des règles » de `regles/README.md` ;
/// - `fichiers` : texte des fichiers `regles_prouvees.rs` ;
/// - `parametres` : pour chaque paramètre du référentiel, vrai si toutes ses valeurs sont
///   `validee`.
fn ecarts(
    conformite: &str,
    etats: &[EtatRegle],
    fichiers: &[&str],
    parametres: &BTreeMap<String, bool>,
) -> Vec<String> {
    let mut e = Vec::new();
    let nv = |scope: &str| etats.iter().any(|x| x.scope == scope && x.non_validee());
    let connu = |scope: &str| etats.iter().any(|x| x.scope == scope);
    let marque_nv = |cellule: &str| cellule.split(mot).any(|m| m == "NV");

    let Some(prouvees) = section(conformite, "## Règles prouvées") else {
        return vec!["section « Règles prouvées » absente".to_owned()];
    };
    let existants: BTreeSet<&str> = fichiers
        .iter()
        .flat_map(|f| tests_executes(f, &mut e))
        .collect();
    if existants.is_empty() {
        e.push("aucun test regle_* dans les fichiers regles_prouvees.rs".to_owned());
    }
    if nv("Arrondis") && !prouvees.contains(PHRASE_ARRONDI) {
        e.push("tant que `Arrondis` est NV, « Règles prouvées » doit dire que l'arrondi au centime est hors de la preuve".to_owned());
    }

    let lignes: Vec<Vec<&str>> = prouvees
        .lines()
        .filter(|l| {
            l.starts_with("| ")
                && !l.starts_with("| Règle prouvée | Source primaire |")
                && !l.starts_with("|---")
        })
        .map(|l| l.split('|').map(str::trim).collect())
        .collect();
    if lignes.is_empty() {
        e.push("« Règles prouvées » sans ligne".to_owned());
    }
    let mut cites: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &lignes {
        if c.len() == 10 {
            for t in entre_accents(c[4])
                .into_iter()
                .filter(|t| t.starts_with("regle_"))
            {
                *cites.entry(t).or_default() += 1;
            }
        }
    }
    for c in &lignes {
        let nom = c
            .get(1)
            .copied()
            .unwrap_or("")
            .chars()
            .take(40)
            .collect::<String>();
        if c.len() != 10 {
            e.push(format!("{nom} : huit colonnes attendues"));
            continue;
        }
        for (i, quoi) in [
            (1, "énoncé"),
            (2, "source primaire"),
            (7, "ce qui est hors de la preuve"),
            (8, "recalcul et revue"),
        ] {
            if vide(c[i]) {
                e.push(format!("{nom} : {quoi} manquant"));
            }
        }
        if !date_iso(c[3]) {
            e.push(format!(
                "{nom} : date de consultation absente ou mal formée (AAAA-MM-JJ)"
            ));
        }
        let tests: Vec<&str> = entre_accents(c[4])
            .into_iter()
            .filter(|t| t.starts_with("regle_"))
            .collect();
        if tests.is_empty() {
            e.push(format!("{nom} : ligne sans test"));
        }
        for t in &tests {
            if !existants.contains(t) {
                e.push(format!(
                    "{nom} : test cité introuvable ou non exécuté : {t}"
                ));
            }
        }
        if !tests.is_empty() && tests.iter().all(|t| cites.get(t).copied().unwrap_or(0) > 1) {
            e.push(format!(
                "{nom} : aucun test propre (tous ses tests portent déjà une autre ligne)"
            ));
        }
        let cles = entre_accents(c[5]);
        let cles: Vec<&str> = cles.into_iter().filter(|p| *p != "validee").collect();
        if cles.is_empty() {
            e.push(format!("{nom} : aucun paramètre du référentiel cité"));
        }
        for p in cles {
            match parametres.get(p) {
                None => e.push(format!("{nom} : paramètre inconnu du référentiel : {p}")),
                Some(false) => e.push(format!("{nom} : paramètre non `validee` : {p}")),
                Some(true) => {}
            }
        }
        let scopes = entre_accents(c[6]);
        for s in &scopes {
            if !connu(s) {
                e.push(format!(
                    "{nom} : champ d'application inconnu de regles/README.md : {s}"
                ));
            }
        }
        if marque_nv(c[6]) != scopes.iter().any(|s| nv(s)) {
            e.push(format!(
                "{nom} : statut NV contradictoire avec regles/README.md"
            ));
        }
    }
    for t in &existants {
        if !cites.contains_key(t) {
            e.push(format!("test regle_* cité par aucune ligne : {t}"));
        }
    }

    match section(conformite, "## Règles vérifiées sur des cas, non validées") {
        None => e.push("section « Règles vérifiées sur des cas » absente".to_owned()),
        Some(verifiees) => {
            let mut n = 0;
            for l in verifiees
                .lines()
                .filter(|l| l.starts_with("| ") && !l.starts_with("| Règle | "))
            {
                let c: Vec<&str> = l.split('|').map(str::trim).collect();
                let scopes = entre_accents(c.get(2).copied().unwrap_or(""));
                if scopes.is_empty() {
                    e.push(format!("ligne vérifiée sans champ d'application : {l}"));
                }
                if marque_nv(c.get(3).copied().unwrap_or("")) != scopes.iter().any(|s| nv(s)) {
                    e.push(format!("statut contradictoire avec regles/README.md : {l}"));
                }
                n += 1;
            }
            if n == 0 {
                e.push("« Règles vérifiées sur des cas » sans ligne".to_owned());
            }
        }
    }
    e
}

const MOTEUR: &str = include_str!("regles_prouvees.rs");
const REFERENTIEL: &str = include_str!("../../paie-referentiel/tests/regles_prouvees.rs");

fn conformite() -> String {
    std::fs::read_to_string(commun::racine().join("CONFORMITE.md")).unwrap()
}

/// Pour chaque paramètre du dépôt : toutes ses valeurs sont-elles `validee` ?
fn parametres() -> BTreeMap<String, bool> {
    let r = Referentiel::charge(&commun::racine().join("referentiel")).unwrap();
    r.parametres()
        .map(|p| {
            let mut valeurs = p.entrees.iter().filter_map(|x| match x {
                Entree::Valeur(v) => Some(v),
                Entree::Annulation(_) => None,
            });
            let mut au_moins_une = false;
            let toutes = valeurs.all(|v| {
                au_moins_une = true;
                v.statut() == Statut::Validee
            });
            (p.identifiant.clone(), au_moins_une && toutes)
        })
        .collect()
}

fn verifie(texte: &str, fichiers: &[&str], parametres: &BTreeMap<String, bool>) -> Vec<String> {
    ecarts(
        texte,
        &paie_moteur::etats_des_regles(),
        fichiers,
        parametres,
    )
}

/// Contrôle positif : les fichiers du dépôt concordent.
#[test]
fn conformite_concorde_avec_le_statut_des_regles() {
    let e = verifie(&conformite(), &[MOTEUR, REFERENTIEL], &parametres());
    assert!(e.is_empty(), "{} écart(s)\n  {}", e.len(), e.join("\n  "));
}

/// Première ligne du tableau « Règles prouvées » et ses cellules.
fn premiere_ligne(texte: &str) -> (String, Vec<String>) {
    let l = section(texte, "## Règles prouvées")
        .unwrap()
        .lines()
        .find(|l| l.starts_with("| Plafond de la sécurité sociale"))
        .expect("ligne du plafond")
        .to_owned();
    let c = l.split(" | ").map(str::to_owned).collect();
    (l, c)
}

/// Le texte du dépôt avec la cellule `i` (comptée de 0) de la première ligne remplacée.
fn avec_cellule(i: usize, valeur: &str) -> String {
    let texte = conformite();
    let (ligne, mut c) = premiere_ligne(&texte);
    assert_eq!(c.len(), 8, "{ligne}");
    c[i] = if i == 0 {
        format!("| {valeur}")
    } else {
        valeur.to_owned()
    };
    if i == 7 {
        c[i].push_str(" |");
    }
    texte.replace(&ligne, &c.join(" | "))
}

fn refuse(e: &[String], extrait: &str) {
    assert!(
        e.iter().any(|x| x.contains(extrait)),
        "refus attendu ({extrait}), obtenu : {e:?}"
    );
}

/// Une ligne prouvée sans source, sans date ou sans revue est refusée, « (aucune) » compris.
#[test]
fn garde_refuse_une_ligne_sans_source_sans_date_ou_sans_revue() {
    let (f, p) = ([MOTEUR, REFERENTIEL], parametres());
    for source in ["", "(aucune)", "—"] {
        refuse(
            &verifie(&avec_cellule(1, source), &f, &p),
            "source primaire manquant",
        );
    }
    for date in ["", "(aucune)", "20/12/2026", "2026-12"] {
        refuse(
            &verifie(&avec_cellule(2, date), &f, &p),
            "date de consultation",
        );
    }
    for revue in ["", "(aucune)"] {
        refuse(
            &verifie(&avec_cellule(7, revue), &f, &p),
            "recalcul et revue manquant",
        );
    }
    refuse(
        &verifie(&avec_cellule(6, ""), &f, &p),
        "hors de la preuve manquant",
    );
    refuse(&verifie(&avec_cellule(0, ""), &f, &p), "énoncé manquant");
}

/// Une ligne sans test, qui cite un test inexistant, ou qui ne fait que réutiliser le test d'une
/// autre ligne est refusée ; un test `regle_*` que personne ne cite aussi.
#[test]
fn garde_refuse_une_ligne_sans_test_propre() {
    let (f, p) = ([MOTEUR, REFERENTIEL], parametres());
    refuse(&verifie(&avec_cellule(3, ""), &f, &p), "ligne sans test");
    refuse(
        &verifie(&avec_cellule(3, "`regle_qui_n_existe_pas`"), &f, &p),
        "test cité introuvable ou non exécuté : regle_qui_n_existe_pas",
    );
    let e = verifie(&avec_cellule(3, "`regle_qui_n_existe_pas`"), &f, &p);
    refuse(
        &e,
        "cité par aucune ligne : regle_plafond_mensuel_2026_mois_complet",
    );

    let texte = conformite();
    let (ligne, mut c) = premiere_ligne(&texte);
    c[0] = "| Règle ajoutée sans preuve".to_owned();
    c[1] = "(aucune)".to_owned();
    c[3] = "`regle_maladie_13_pour_cent_sur_la_totalite`".to_owned();
    let ajoutee = texte.replace(&ligne, &format!("{ligne}\n{}", c.join(" | ")));
    let e = verifie(&ajoutee, &f, &p);
    refuse(&e, "Règle ajoutée sans preuve : aucun test propre");
    refuse(&e, "Règle ajoutée sans preuve : source primaire manquant");
}

/// Un test cité doit s'exécuter : ni `#[ignore]`, ni `#[cfg]`, ni fonction sans `#[test]`.
#[test]
fn garde_refuse_un_test_qui_ne_s_execute_pas() {
    let (texte, p) = (conformite(), parametres());
    let cible = "#[test]\nfn regle_maladie_13_pour_cent_sur_la_totalite()";
    assert!(MOTEUR.contains(cible));
    let ignore = MOTEUR.replace(cible, &cible.replace("#[test]", "#[test]\n#[ignore]"));
    refuse(&verifie(&texte, &[&ignore, REFERENTIEL], &p), "#[ignore]");
    let motif = MOTEUR.replace(
        cible,
        &cible.replace("#[test]", "#[test]\n#[ignore = \"plus tard\"]"),
    );
    refuse(&verifie(&texte, &[&motif, REFERENTIEL], &p), "#[ignore]");
    let conditionnel = MOTEUR.replace(
        cible,
        &cible.replace("#[test]", "#[cfg(feature = \"jamais\")]\n#[test]"),
    );
    refuse(
        &verifie(&texte, &[&conditionnel, REFERENTIEL], &p),
        "#[cfg]",
    );
    let sans_test = MOTEUR.replace(cible, &cible.replace("#[test]\n", ""));
    refuse(
        &verifie(&texte, &[&sans_test, REFERENTIEL], &p),
        "regle_maladie_13_pour_cent_sur_la_totalite : fonction regle_* sans #[test]",
    );
    let retire = MOTEUR.replace(
        "fn regle_maladie_13_pour_cent_sur_la_totalite()",
        "fn maladie()",
    );
    refuse(
        &verifie(&texte, &[&retire, REFERENTIEL], &p),
        "introuvable ou non exécuté",
    );
}

/// Une ligne prouvée nomme ses paramètres, et chacun est `validee` dans le référentiel.
#[test]
fn garde_refuse_un_parametre_non_valide() {
    let (texte, f, p) = (conformite(), [MOTEUR, REFERENTIEL], parametres());
    assert_eq!(p.get("pmss"), Some(&true));
    let mut requalifie = p.clone();
    requalifie.insert("pmss".to_owned(), false);
    refuse(
        &verifie(&texte, &f, &requalifie),
        "paramètre non `validee` : pmss",
    );
    refuse(
        &verifie(&avec_cellule(4, ""), &f, &p),
        "aucun paramètre du référentiel cité",
    );
    refuse(
        &verifie(&avec_cellule(4, "`parametre-inconnu`"), &f, &p),
        "paramètre inconnu du référentiel : parametre-inconnu",
    );
    for non_valide in [
        "ags-employeur",
        "apec-salarie",
        "rgdu-part-retraite-complementaire-imputable",
    ] {
        assert_eq!(p.get(non_valide), Some(&false), "{non_valide}");
        refuse(
            &verifie(&avec_cellule(4, &format!("`pmss`, `{non_valide}`")), &f, &p),
            &format!("paramètre non `validee` : {non_valide}"),
        );
    }
}

/// Statut des règles : phrase sur l'arrondi, marque NV, champ d'application connu.
#[test]
fn garde_refuse_un_statut_qui_contredit_les_regles() {
    let (texte, f, p) = (conformite(), [MOTEUR, REFERENTIEL], parametres());
    assert!(texte.contains(PHRASE_ARRONDI));
    refuse(
        &verifie(
            &texte.replace(PHRASE_ARRONDI, "L'arrondi est prouvé"),
            &f,
            &p,
        ),
        "l'arrondi au centime est hors de la preuve",
    );
    refuse(
        &verifie(&avec_cellule(5, "`PlafondPeriode`"), &f, &p),
        "statut NV contradictoire",
    );
    refuse(
        &verifie(&avec_cellule(5, "`ScopeInconnu`"), &f, &p),
        "champ d'application inconnu",
    );
    refuse(
        &verifie("# Conformité\n", &f, &p),
        "section « Règles prouvées » absente",
    );
    let (ligne, c) = premiere_ligne(&texte);
    refuse(
        &verifie(&texte.replace(&ligne, &c[..7].join(" | ")), &f, &p),
        "huit colonnes attendues",
    );
}
