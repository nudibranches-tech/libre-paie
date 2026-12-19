//! Statut des règles de `regles/` : une règle marquée **NV** (non validée) dans le tableau
//! « État des règles » de `regles/README.md` peut servir au calcul, mais le bulletin n'est pas
//! émissible (ADR-0007, appliqué aux règles comme aux paramètres).
//!
//! Le tableau est lu tel quel, inclus à la compilation : marquer une règle NV, ou la valider, dans
//! `regles/README.md` change l'émissibilité sans toucher au moteur.

use std::collections::{BTreeMap, BTreeSet};

/// Texte de `regles/README.md`.
const README: &str = include_str!("../../../regles/README.md");

/// Une ligne du tableau « État des règles ».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EtatRegle {
    /// Fichier (`legal/cotisations`…), repris de la ligne précédente quand la cellule est vide.
    pub fichier: String,
    /// Champ d'application (`Arrondis` pour le module d'arrondi), repris de la ligne précédente
    /// quand la cellule est vide.
    pub scope: String,
    /// Règle décrite.
    pub regle: String,
    /// Colonne « État ».
    pub etat: String,
    /// Points ouverts.
    pub points_ouverts: String,
}

impl EtatRegle {
    /// Vrai si l'état contient la marque `NV`.
    #[must_use]
    pub fn non_validee(&self) -> bool {
        self.etat
            .split(|c: char| !c.is_alphanumeric())
            .any(|m| m == "NV")
    }
}

fn cellule(c: &str) -> String {
    c.trim().trim_matches('`').trim().to_owned()
}

/// Lignes du tableau « État des règles » de `regles/README.md`, dans l'ordre.
#[must_use]
pub fn etats_des_regles() -> Vec<EtatRegle> {
    let mut sortie = Vec::new();
    let mut dans_tableau = false;
    let (mut fichier, mut scope) = (String::new(), String::new());
    for ligne in README.lines() {
        if ligne.starts_with("| Fichier | Champ d'application | Règle |") {
            dans_tableau = true;
            continue;
        }
        if !dans_tableau {
            continue;
        }
        if !ligne.starts_with('|') {
            break;
        }
        let c: Vec<String> = ligne.split('|').map(cellule).collect();
        let (Some(f), Some(s), Some(r), Some(e), Some(p)) =
            (c.get(1), c.get(2), c.get(3), c.get(5), c.get(6))
        else {
            continue;
        };
        if f.starts_with("---") {
            continue;
        }
        if !f.is_empty() {
            fichier.clone_from(f);
            scope.clear();
        }
        if s == "—" {
            scope = "Arrondis".to_owned();
        } else if !s.is_empty() {
            scope.clone_from(s);
        }
        sortie.push(EtatRegle {
            fichier: fichier.clone(),
            scope: scope.clone(),
            regle: r.clone(),
            etat: e.clone(),
            points_ouverts: p.clone(),
        });
    }
    sortie
}

fn ident_avant(texte: &str, fin: usize) -> &str {
    let debut = texte
        .get(..fin)
        .unwrap_or("")
        .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .map_or(0, |i| i.saturating_add(1));
    texte.get(debut..fin).unwrap_or("")
}

fn ident_apres(texte: &str) -> &str {
    let fin = texte
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(texte.len());
    texte.get(..fin).unwrap_or("")
}

fn majuscule(module: &str) -> String {
    let mut c = module.chars();
    c.next()
        .map(|p| p.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Champs d'application du code engendré (`paie-regles`) et ce que chacun appelle : autres champs
/// d'application (littéral `<Scope>In { … }`) et fonctions d'un autre module de règles (par
/// exemple `Arrondis`). Lu dans le texte du code engendré, jamais écrit à la main.
#[must_use]
pub fn regles_engendrees() -> BTreeMap<String, BTreeSet<String>> {
    let modules: BTreeSet<&str> = paie_regles::SOURCES_ENGENDREES
        .iter()
        .filter_map(|(f, _)| f.strip_prefix("gen/")?.strip_suffix(".rs"))
        .collect();
    // Fonctions de champ d'application (`pub fn f(f_in: FIn…`) : leurs appels sont vus par le
    // littéral `FIn { … }`, pas comme des fonctions de module.
    let fonctions_scope: BTreeSet<&str> = paie_regles::SOURCES_ENGENDREES
        .iter()
        .flat_map(|(_, t)| t.split("\npub fn ").skip(1))
        .filter(|f| f.split('{').next().is_some_and(|sig| sig.contains("_in: ")))
        .map(ident_apres)
        .collect();
    let mut table: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, texte) in paie_regles::SOURCES_ENGENDREES {
        let mut reste = *texte;
        while let Some(i) = reste.find("\npub fn ") {
            let apres = reste.get(i.saturating_add(8)..).unwrap_or("");
            let fin_corps = apres.find("\n}\n").unwrap_or(apres.len());
            let fonction = apres.get(..fin_corps).unwrap_or("");
            reste = apres.get(fin_corps..).unwrap_or("");
            let signature = fonction.split('{').next().unwrap_or("");
            let Some(p) = signature.find("_in: ") else {
                continue;
            };
            let type_in = ident_apres(signature.get(p.saturating_add(5)..).unwrap_or(""));
            let Some(scope) = type_in.strip_suffix("In") else {
                continue;
            };
            let corps = fonction.get(signature.len()..).unwrap_or("");
            let deps = table.entry(scope.to_owned()).or_default();
            let mut r = corps;
            while let Some(j) = r.find("In {") {
                let nom = ident_avant(r, j);
                if !nom.is_empty() && nom != scope {
                    deps.insert(nom.to_owned());
                }
                r = r.get(j.saturating_add(4)..).unwrap_or("");
            }
            let mut r = corps;
            while let Some(j) = r.find("::") {
                let module = ident_avant(r, j);
                let suite = r.get(j.saturating_add(2)..).unwrap_or("");
                let fonction = ident_apres(suite);
                let appel = suite
                    .get(fonction.len()..)
                    .is_some_and(|x| x.starts_with('('));
                if modules.contains(module)
                    && appel
                    && !fonctions_scope.contains(fonction)
                    && fonction.starts_with(|c: char| c.is_ascii_lowercase())
                {
                    deps.insert(majuscule(module));
                }
                r = suite;
            }
        }
    }
    table
}

/// Règles utilisées : les champs d'application appelés directement et tout ce qu'ils appellent,
/// transitivement, d'après le code engendré.
#[must_use]
pub fn fermeture(directs: &[&str]) -> Vec<String> {
    let table = regles_engendrees();
    let mut vus: BTreeSet<String> = BTreeSet::new();
    let mut a_voir: Vec<String> = directs.iter().map(|s| (*s).to_owned()).collect();
    while let Some(s) = a_voir.pop() {
        if vus.insert(s.clone())
            && let Some(deps) = table.get(&s)
        {
            a_voir.extend(deps.iter().cloned());
        }
    }
    vus.into_iter().collect()
}

/// Motifs de non-émissibilité des règles `utilisees`, en **échec fermé** : une règle marquée NV,
/// ou une règle qui n'a **aucune ligne** dans le tableau de `regles/README.md` (absente, renommée,
/// faute de frappe), rend le bulletin non émissible.
#[must_use]
pub fn motifs_regles_non_validees(utilisees: &[String]) -> Vec<String> {
    let etats = etats_des_regles();
    let mut motifs = Vec::new();
    for regle in utilisees {
        let lignes: Vec<&EtatRegle> = etats.iter().filter(|e| &e.scope == regle).collect();
        if lignes.is_empty() {
            motifs.push(format!(
                "règle sans statut déclaré dans regles/README.md : {regle} (réputée non validée)"
            ));
        }
        motifs.extend(lignes.into_iter().filter(|e| e.non_validee()).map(|e| {
            format!(
                "règle non validée (regles/README.md) : {} / {} : {} ({})",
                e.fichier, e.scope, e.regle, e.points_ouverts
            )
        }));
    }
    motifs
}

/// Motif permanent : le périmètre obligatoire n'est pas entièrement calculé.
pub const PERIMETRE_INCOMPLET: &[&str] = &[
    "protection sociale complémentaire obligatoire non calculée : frais de santé (CSS L. 911-7) et prévoyance (CCN Syntec, accord du 27/03/1997) ; leur part patronale manque à l'assiette CSG et, pour la santé, au net imposable",
    "contributions patronales non calculées : formation professionnelle, taxe d'apprentissage, forfait social (total versé par l'employeur, C. trav. R. 3243-1 14°)",
];
