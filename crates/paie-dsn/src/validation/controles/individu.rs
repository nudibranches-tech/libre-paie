//! Contrôles des blocs individu (S21.G00.30) et ancienneté (S21.G00.86).

use std::collections::BTreeMap;

use super::{Contexte, ControleNatif, ligne_de};
use crate::message::Noeud;

/// Contrôles implémentés.
pub(super) const CONTROLES: &[ControleNatif] = &[
    ControleNatif {
        id: "S21.G00.30.001/CCH-11",
        verifier: nir_departement,
    },
    ControleNatif {
        id: "S21.G00.30.001/CCH-13",
        verifier: nir_valeurs_interdites,
    },
    ControleNatif {
        id: "S21.G00.30.001/CCH-14",
        verifier: nir_unique,
    },
    ControleNatif {
        id: "S21.G00.30.001/CCH-16",
        verifier: nir_neuf_final,
    },
    ControleNatif {
        id: "S21.G00.30.006/CCH-11",
        verifier: annee_nir_naissance,
    },
    ControleNatif {
        id: "S21.G00.30.014/CCH-11",
        verifier: departement_naissance,
    },
    ControleNatif {
        id: "S21.G00.30.006/CSL-11",
        verifier: calendrier_naissance,
    },
    ControleNatif {
        id: "S21.G00.30.007/CCH-11",
        verifier: lieu_naissance_obligatoire,
    },
    ControleNatif {
        id: "S21.G00.30.009/CCH-12",
        verifier: adresse_exclusive,
    },
    ControleNatif {
        id: "S21.G00.30.010/CCH-11",
        verifier: localite_obligatoire,
    },
    ControleNatif {
        id: "S21.G00.30.020/CCH-12",
        verifier: numero_temporaire_sans_nir,
    },
    ControleNatif {
        id: "S21.G00.30.020/CCH-13",
        verifier: numero_temporaire_siren,
    },
    ControleNatif {
        id: "S21.G00.30.020/CSL-11",
        verifier: numero_temporaire_initiale,
    },
    ControleNatif {
        id: "S21.G00.30.020/CSL-12",
        verifier: numero_temporaire_sans_espace,
    },
    ControleNatif {
        id: "S21.G00.86.001/CCH-12",
        verifier: anciennete_prevoyance,
    },
    ControleNatif {
        id: "S21.G00.86.001/CCH-13",
        verifier: anciennete_type_unique,
    },
    ControleNatif {
        id: "S21.G00.86.001/CCH-14",
        verifier: anciennete_entreprise_mensuelle,
    },
    ControleNatif {
        id: "S21.G00.86.003/CCH-11",
        verifier: anciennete_borne,
    },
    ControleNatif {
        id: "S21.G00.86.003/CCH-12",
        verifier: anciennete_non_nulle,
    },
    ControleNatif {
        id: "S21.G00.86.005/CCH-11",
        verifier: anciennete_contrat,
    },
];

/// Année de naissance lue dans `S21.G00.30.006` (`JJMMAAAA`, jour et mois éventuellement `99`).
fn annee_naissance(n: &Noeud) -> Option<i32> {
    n.valeur("006")?.get(4..8)?.parse().ok()
}

/// Département de naissance interdit pour l'année : 2A et 2B avant la bascule de la Corse, 20 à
/// partir de celle-ci, 96 à partir de sa fin (S21.G00.30.001/CCH-11 et S21.G00.30.014/CCH-11 ;
/// années dans les constantes de la norme).
fn departement_interdit(ctx: &Contexte<'_>, dep: &str, annee: i32) -> bool {
    let k = ctx.norme.constantes();
    match dep {
        "2A" | "2B" => annee < k.annee_departements_corse,
        "20" => annee >= k.annee_departements_corse,
        "96" => annee >= k.annee_fin_departement_96,
        _ => false,
    }
}

fn nir_departement(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| {
            let (Some(nir), Some(annee)) = (n.valeur("001"), annee_naissance(n)) else {
                return false;
            };
            nir.len() == 13
                && nir
                    .get(5..7)
                    .is_some_and(|d| departement_interdit(ctx, d, annee))
        })
        .map(|n| ligne_de(n, "001"))
        .collect()
}

fn nir_valeurs_interdites(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| matches!(n.valeur("001"), Some("1999999999999" | "2999999999999")))
        .map(|n| ligne_de(n, "001"))
        .collect()
}

fn nir_unique(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut vus: BTreeMap<&str, usize> = BTreeMap::new();
    let mut out = Vec::new();
    for n in ctx.individus() {
        if let Some(nir) = n.valeur("001") {
            let c = vus.entry(nir).or_insert(0);
            *c = c.saturating_add(1);
            if *c > 1 {
                out.push(ligne_de(n, "001"));
            }
        }
    }
    out
}

/// Plus de cinq « 9 » consécutifs en fin de NIR.
fn nir_neuf_final(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| {
            n.valeur("001")
                .is_some_and(|v| v.bytes().rev().take_while(|b| *b == b'9').count() > 5)
        })
        .map(|n| ligne_de(n, "001"))
        .collect()
}

/// L'année du NIR (positions 2 et 3) égale les deux derniers chiffres de l'année de naissance.
fn annee_nir_naissance(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| {
            let (Some(nir), Some(ddn)) = (n.valeur("001"), n.valeur("006")) else {
                return false;
            };
            match (nir.get(1..3), ddn.get(6..8)) {
                (Some(a), Some(b)) => a != b,
                _ => false,
            }
        })
        .map(|n| ligne_de(n, "006"))
        .collect()
}

fn departement_naissance(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| match (n.valeur("014"), annee_naissance(n)) {
            (Some(d), Some(a)) => departement_interdit(ctx, d, a),
            _ => false,
        })
        .map(|n| ligne_de(n, "014"))
        .collect()
}

/// Le numéro de contrat d'une ancienneté est celui d'un contrat (S21.G00.40.009) de l'individu.
fn anciennete_contrat(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        let contrats: Vec<&str> = ind
            .enfants_de("S21.G00.40")
            .filter_map(|c| c.valeur("009"))
            .collect();
        for a in ind.enfants_de("S21.G00.86") {
            if let Some(num) = a.valeur("005")
                && !contrats.contains(&num)
            {
                out.push(ligne_de(a, "005"));
            }
        }
    }
    out
}

/// Date de naissance : jour et mois à `00` ou `99` admis, sinon calendrier respecté.
fn calendrier_naissance(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| {
            let Some(v) = n.valeur("006") else {
                return false;
            };
            if v.len() != 8 || !v.bytes().all(|b| b.is_ascii_digit()) {
                return false;
            }
            let (Some(j), Some(m)) = (v.get(0..2), v.get(2..4)) else {
                return false;
            };
            if matches!(m, "00" | "99") {
                return false;
            }
            if matches!(j, "00" | "99") {
                return !matches!(m.parse::<u8>(), Ok(1..=12));
            }
            crate::validation::outils::date(v).is_none()
        })
        .map(|n| ligne_de(n, "006"))
        .collect()
}

/// Commune de naissance obligatoire si le département de naissance n'est pas `99`.
fn lieu_naissance_obligatoire(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| n.valeur("014").is_some_and(|d| d != "99") && n.valeur("007").is_none())
        .map(|n| ligne_de(n, "014"))
        .collect()
}

/// Adresse française ou étrangère, jamais les deux.
fn adresse_exclusive(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| {
            n.valeur("009").is_some() && (n.valeur("011").is_some() || n.valeur("012").is_some())
        })
        .map(|n| ligne_de(n, "009"))
        .collect()
}

fn localite_obligatoire(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| n.valeur("009").is_some() && n.valeur("010").is_none())
        .map(|n| ligne_de(n, "009"))
        .collect()
}

/// Sans NIR, le numéro technique temporaire est obligatoire.
fn numero_temporaire_sans_nir(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| n.valeur("001").is_none() && n.valeur("020").is_none())
        .map(|n| ligne_de(n, "006"))
        .collect()
}

/// Les positions 2 à 10 du numéro technique temporaire reprennent le SIREN de l'entreprise.
fn numero_temporaire_siren(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ent in ctx.occurrences("S21.G00.06") {
        let Some(siren) = ent.valeur("001") else {
            continue;
        };
        let mut individus = Vec::new();
        ent.parcourir(&mut |x| {
            if x.bloc == "S21.G00.30" {
                individus.push(x);
            }
        });
        for n in individus {
            if n.valeur("020").is_some_and(|t| t.get(1..10) != Some(siren)) {
                out.push(ligne_de(n, "020"));
            }
        }
    }
    out
}

/// Le numéro technique temporaire commence par `1` ou `2`.
fn numero_temporaire_initiale(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| n.valeur("020").is_some_and(|t| !t.starts_with(['1', '2'])))
        .map(|n| ligne_de(n, "020"))
        .collect()
}

fn numero_temporaire_sans_espace(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.individus()
        .into_iter()
        .filter(|n| n.valeur("020").is_some_and(|t| t.contains(' ')))
        .map(|n| ligne_de(n, "020"))
        .collect()
}

/// Vrai si une ancienneté du type donné est rattachée au contrat (S21.G00.86.005 égal à
/// S21.G00.40.009). Un contrat sans numéro n'a aucune ancienneté rattachée : DSN-Val lève alors
/// aussi ces contrôles (`fixtures/dsn/synthetique/attendus.toml`).
fn a_anciennete(ind: &Noeud, contrat: &Noeud, types: &[&str]) -> bool {
    let Some(num) = contrat.valeur("009") else {
        return false;
    };
    ind.enfants_de("S21.G00.86").any(|a| {
        a.valeur("005") == Some(num) && a.valeur("001").is_some_and(|t| types.contains(&t))
    })
}

/// Contrat (autre qu'une mission) affilié à une prévoyance : ancienneté dans le groupe ou
/// l'entreprise rattachée au contrat (DSN mensuelle, fin de contrat unique et amorçage).
fn anciennete_prevoyance(ctx: &Contexte<'_>) -> Vec<usize> {
    if !matches!(ctx.nature_declaration(), Some("01" | "07" | "08")) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for ind in ctx.individus() {
        let affilie = ind
            .enfants_de("S21.G00.40")
            .any(|c| c.enfants_de("S21.G00.70").next().is_some());
        if !affilie {
            continue;
        }
        for c in ind.enfants_de("S21.G00.40") {
            if c.valeur("007").is_some_and(|n| n != "03") && !a_anciennete(ind, c, &["06", "07"]) {
                out.push(ligne_de(c, "001"));
            }
        }
    }
    out
}

/// Pour un même contrat, un type d'ancienneté n'est déclaré qu'une fois.
fn anciennete_type_unique(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        let mut vus = std::collections::BTreeSet::new();
        for a in ind.enfants_de("S21.G00.86") {
            if let Some(t) = a.valeur("001")
                && !vus.insert((a.valeur("005"), t))
            {
                out.push(ligne_de(a, "001"));
            }
        }
    }
    out
}

/// DSN mensuelle : chaque contrat de droit privé (natures 01, 02, 03, 07, 08, 82, 91, 92) a une
/// ancienneté dans l'entreprise rattachée.
fn anciennete_entreprise_mensuelle(ctx: &Contexte<'_>) -> Vec<usize> {
    if ctx.nature_declaration() != Some("01") {
        return Vec::new();
    }
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for c in ind.enfants_de("S21.G00.40") {
            let prive = matches!(
                c.valeur("007"),
                Some("01" | "02" | "03" | "07" | "08" | "82" | "91" | "92")
            );
            if prive && !a_anciennete(ind, c, &["07"]) {
                out.push(ligne_de(c, "001"));
            }
        }
    }
    out
}

/// La valeur d'ancienneté reste inférieure à 99 ans, 1188 mois ou 36234 jours.
fn anciennete_borne(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for a in ind.enfants_de("S21.G00.86") {
            let (Some(unite), Some(Ok(v))) =
                (a.valeur("002"), a.valeur("003").map(str::parse::<u32>))
            else {
                continue;
            };
            let k = ctx.norme.constantes();
            let borne: u32 = match unite {
                "03" => k.anciennete_max_annees,
                "02" => k.anciennete_max_mois,
                "01" => k.anciennete_max_jours,
                _ => continue,
            };
            if v >= borne {
                out.push(ligne_de(a, "003"));
            }
        }
    }
    out
}

/// Les types 02, 03, 04, 06 et 07 interdisent une valeur nulle.
fn anciennete_non_nulle(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for a in ind.enfants_de("S21.G00.86") {
            if matches!(a.valeur("001"), Some("02" | "03" | "04" | "06" | "07"))
                && a.valeur("003")
                    .is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b == b'0'))
            {
                out.push(ligne_de(a, "003"));
            }
        }
    }
    out
}
