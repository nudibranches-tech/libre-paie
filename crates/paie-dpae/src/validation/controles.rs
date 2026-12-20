//! Contrôles explicites du cahier technique (CT2027.1.3) évalués sur le signalement DPAE. Chaque
//! fonction est une reformulation courte du contrôle, retrouvable par son identifiant ; aucun texte
//! du cahier n'est recopié. Un contrôle renvoie les lignes où il est levé.
//!
//! La liste [`registre`] doit coïncider exactement avec les contrôles marqués `evalue` dans
//! `donnees/traitement-controles-P27V01.toml` : le chargement du catalogue le vérifie.

use paie_referentiel::time::Date;

use super::message::{Message, Occurrence};
use crate::catalogue::{Catalogue, Constantes};
use crate::outils;
use crate::rapport::{Anomalie, Origine};

/// Code de la nature de déclaration « signalement DPAE » (`S20.G00.05.001`).
pub(crate) const NATURE_DPAE: &str = "10";

/// Contexte d'évaluation.
pub(crate) struct Contexte<'m, 'a> {
    pub(crate) m: &'m Message<'a>,
    pub(crate) k: &'m Constantes,
}

impl<'a> Contexte<'_, 'a> {
    fn v(&self, rubrique: &str) -> Option<&'a str> {
        self.m.valeur(rubrique)
    }

    fn ligne(&self, rubrique: &str) -> usize {
        self.m.ligne_de(rubrique)
    }

    fn nature(&self) -> Option<&'a str> {
        self.v("S20.G00.05.001")
    }

    fn individus(&self) -> impl Iterator<Item = &Occurrence<'a>> {
        self.m.occurrences("S21.G00.30")
    }

    fn contrats(&self) -> impl Iterator<Item = &Occurrence<'a>> {
        self.m.occurrences("S21.G00.40")
    }

    /// Individu du signalement (le modèle DPAE en a un seul ; le contrat le suit).
    fn individu(&self) -> Option<&Occurrence<'a>> {
        self.m.premier("S21.G00.30")
    }
}

/// Un contrôle explicite.
pub(crate) struct ControleExplicite {
    pub(crate) id: &'static str,
    pub(crate) verifier: fn(&Contexte<'_, '_>) -> Vec<usize>,
}

fn dans(v: Option<&str>, ensemble: &[&str]) -> bool {
    v.is_some_and(|x| ensemble.contains(&x))
}

fn hors(v: Option<&str>, ensemble: &[&str]) -> bool {
    v.is_some_and(|x| !ensemble.contains(&x))
}

fn si(condition: bool, ligne: usize) -> Vec<usize> {
    if condition { vec![ligne] } else { Vec::new() }
}

/// Code postal présent si et seulement si ni code pays ni code de distribution à l'étranger.
fn adresse_exclusive(
    ctx: &Contexte<'_, '_>,
    bloc: &str,
    cp: &str,
    pays: &str,
    distrib: &str,
) -> Vec<usize> {
    ctx.m
        .occurrences(bloc)
        .filter(|o| {
            let etranger = o.valeur(pays).is_some() || o.valeur(distrib).is_some();
            o.valeur(cp).is_some() == etranger
        })
        .map(|o| o.ligne_de(cp))
        .collect()
}

/// Localité obligatoire si le code postal est renseigné.
fn localite_si_cp(ctx: &Contexte<'_, '_>, bloc: &str, cp: &str, localite: &str) -> Vec<usize> {
    ctx.m
        .occurrences(bloc)
        .filter(|o| o.valeur(cp).is_some() && o.valeur(localite).is_none())
        .map(|o| o.ligne_de(cp))
        .collect()
}

/// Clé de Luhn d'un SIRET formé d'un SIREN et d'un NIC.
fn siret_invalide(siren: Option<&str>, nic: Option<&str>) -> bool {
    match (siren, nic) {
        (Some(s), Some(n)) => !outils::luhn(&format!("{s}{n}")),
        _ => false,
    }
}

/// Département de naissance interdit pour l'année de naissance.
fn departement_interdit(k: &Constantes, dep: &str, annee: i32) -> bool {
    match dep {
        "2A" | "2B" => annee < k.annee_departements_corse,
        "20" => annee >= k.annee_departements_corse,
        "96" => annee >= k.annee_fin_departement_96,
        _ => false,
    }
}

fn annee_de(o: &Occurrence<'_>) -> Option<i32> {
    outils::annee_naissance(o.valeur("006")?)
}

fn date_de(o: &Occurrence<'_>, numero: &str) -> Option<Date> {
    outils::date(o.valeur(numero)?)
}

/// Pour chaque contrat : `f(individu, contrat)` renvoie la ligne si le contrôle est levé.
fn par_contrat<F>(ctx: &Contexte<'_, '_>, f: F) -> Vec<usize>
where
    F: Fn(Option<&Occurrence<'_>>, &Occurrence<'_>) -> Option<usize>,
{
    let ind = ctx.individu();
    ctx.contrats().filter_map(|c| f(ind, c)).collect()
}

fn dispositif_nature(c: &Occurrence<'_>, dispositifs: &[&str], natures: &[&str]) -> Option<usize> {
    (dans(c.valeur("008"), dispositifs) && hors(c.valeur("007"), natures))
        .then(|| c.ligne_de("008"))
}

fn complement_pcs(c: &Occurrence<'_>, codes: &[&str], complements: &[&str]) -> Option<usize> {
    let concerne = dans(c.valeur("004"), codes);
    let complement = dans(c.valeur("005"), complements);
    (concerne != complement).then(|| c.ligne_de("005"))
}

/// Libellé d'emploi : début alphanumérique ; au plus deux caractères identiques consécutifs
/// (trois pour le « i », sans limite pour les chiffres).
fn libelle_valide(s: &str) -> bool {
    let mut precedent: Option<char> = None;
    let mut serie: u32 = 0;
    for (i, ch) in s.chars().enumerate() {
        if i == 0 && !ch.is_alphanumeric() {
            return false;
        }
        let cle = if ch == 'I' { 'i' } else { ch };
        if precedent == Some(cle) {
            serie = serie.saturating_add(1);
        } else {
            precedent = Some(cle);
            serie = 1;
        }
        let max = if ch.is_ascii_digit() {
            u32::MAX
        } else if cle == 'i' {
            3
        } else {
            2
        };
        if serie > max {
            return false;
        }
    }
    true
}

/// Contrôles évalués.
pub(crate) fn registre() -> &'static [ControleExplicite] {
    REGISTRE
}

const REGISTRE: &[ControleExplicite] = &[
    // Envoi et émetteur.
    ControleExplicite {
        id: "S10.G00.00.007/CCH-11",
        verifier: |ctx| {
            si(
                ctx.nature() == Some(NATURE_DPAE) && ctx.v("S10.G00.00.007") == Some("02"),
                ctx.ligne("S10.G00.00.007"),
            )
        },
    },
    ControleExplicite {
        id: "S10.G00.00.008/CCH-11",
        verifier: |ctx| {
            let neant = ctx.m.occurrences("S20.G00.05").count() > 0
                && ctx
                    .m
                    .occurrences("S20.G00.05")
                    .all(|d| d.valeur("001") == Some("01") && dans(d.valeur("002"), &["02", "05"]));
            si(
                ctx.v("S10.G00.00.008")
                    .is_some_and(|v| (v == "02") != neant),
                ctx.ligne("S10.G00.00.008"),
            )
        },
    },
    ControleExplicite {
        id: "S10.G00.01.001/CSL-11",
        verifier: |ctx| {
            si(
                ctx.v("S10.G00.01.001").is_some_and(|v| !outils::luhn(v)),
                ctx.ligne("S10.G00.01.001"),
            )
        },
    },
    ControleExplicite {
        id: "S10.G00.01.002/CCH-11",
        verifier: |ctx| {
            si(
                siret_invalide(ctx.v("S10.G00.01.001"), ctx.v("S10.G00.01.002")),
                ctx.ligne("S10.G00.01.002"),
            )
        },
    },
    ControleExplicite {
        id: "S10.G00.01.005/CCH-12",
        verifier: |ctx| adresse_exclusive(ctx, "S10.G00.01", "005", "007", "008"),
    },
    ControleExplicite {
        id: "S10.G00.01.006/CCH-11",
        verifier: |ctx| localite_si_cp(ctx, "S10.G00.01", "005", "006"),
    },
    // Déclaration.
    ControleExplicite {
        id: "S20.G00.05.001/CST-11",
        verifier: |ctx| {
            ctx.m
                .occurrences("S20.G00.05")
                .skip(1)
                .map(|d| d.ligne_de("001"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S20.G00.05.002/CCH-13",
        verifier: |ctx| {
            si(
                ctx.v("S20.G00.05.002") == Some("04") && hors(ctx.nature(), &["07", "08", "09"]),
                ctx.ligne("S20.G00.05.002"),
            )
        },
    },
    ControleExplicite {
        id: "S20.G00.05.002/CCH-14",
        verifier: |ctx| {
            si(
                dans(ctx.v("S20.G00.05.002"), &["02", "05"]) && hors(ctx.nature(), &["01"]),
                ctx.ligne("S20.G00.05.002"),
            )
        },
    },
    ControleExplicite {
        id: "S20.G00.05.002/CCH-16",
        verifier: |ctx| {
            si(
                dans(ctx.v("S20.G00.05.002"), &["01", "03"]) && ctx.individu().is_none(),
                ctx.ligne("S20.G00.05.002"),
            )
        },
    },
    ControleExplicite {
        id: "S20.G00.05.003/CCH-11",
        verifier: |ctx| {
            si(
                dans(ctx.nature(), &["04", "05", "07", "08", NATURE_DPAE])
                    && ctx.v("S20.G00.05.003") != Some(ctx.k.fraction_signalement.as_str()),
                ctx.ligne("S20.G00.05.003"),
            )
        },
    },
    ControleExplicite {
        id: "S20.G00.05.006/CCH-12",
        verifier: |ctx| {
            si(
                ctx.v("S20.G00.05.006").is_some() && hors(ctx.v("S20.G00.05.002"), &["03", "04"]),
                ctx.ligne("S20.G00.05.006"),
            )
        },
    },
    ControleExplicite {
        id: "S20.G00.05.009/CCH-11",
        verifier: |ctx| {
            let nir = ctx.individu().and_then(|i| i.valeur("001"));
            si(
                ctx.v("S20.G00.05.009").is_some() && ctx.v("S20.G00.05.009") == nir,
                ctx.ligne("S20.G00.05.009"),
            )
        },
    },
    ControleExplicite {
        id: "S20.G00.05.012/CSL-12",
        verifier: |ctx| {
            si(
                ctx.v("S20.G00.05.012").is_some_and(|v| !outils::luhn(v)),
                ctx.ligne("S20.G00.05.012"),
            )
        },
    },
    ControleExplicite {
        id: "S20.G00.07.004/CCH-11",
        verifier: |ctx| {
            let medecine_interne = ctx.v("S21.G00.11.025") == Some("MT01")
                || ctx.individus().any(|i| i.valeur("030") == Some("MT01"));
            let contact_17 = ctx
                .m
                .occurrences("S20.G00.07")
                .any(|c| c.valeur("004") == Some("17"));
            si(medecine_interne != contact_17, ctx.ligne("S20.G00.07.004"))
        },
    },
    // Entreprise et établissement.
    ControleExplicite {
        id: "S21.G00.06.001/CSL-11",
        verifier: |ctx| {
            si(
                ctx.v("S21.G00.06.001").is_some_and(|v| !outils::luhn(v)),
                ctx.ligne("S21.G00.06.001"),
            )
        },
    },
    ControleExplicite {
        id: "S21.G00.06.002/CSL-11",
        verifier: |ctx| {
            si(
                siret_invalide(ctx.v("S21.G00.06.001"), ctx.v("S21.G00.06.002")),
                ctx.ligne("S21.G00.06.002"),
            )
        },
    },
    ControleExplicite {
        id: "S21.G00.06.005/CCH-11",
        verifier: |ctx| adresse_exclusive(ctx, "S21.G00.06", "005", "010", "011"),
    },
    ControleExplicite {
        id: "S21.G00.06.006/CCH-11",
        verifier: |ctx| localite_si_cp(ctx, "S21.G00.06", "005", "006"),
    },
    ControleExplicite {
        id: "S21.G00.11.001/CSL-12",
        verifier: |ctx| {
            si(
                siret_invalide(ctx.v("S21.G00.06.001"), ctx.v("S21.G00.11.001")),
                ctx.ligne("S21.G00.11.001"),
            )
        },
    },
    ControleExplicite {
        id: "S21.G00.11.004/CCH-11",
        verifier: |ctx| adresse_exclusive(ctx, "S21.G00.11", "004", "015", "016"),
    },
    ControleExplicite {
        id: "S21.G00.11.005/CCH-11",
        verifier: |ctx| localite_si_cp(ctx, "S21.G00.11", "004", "005"),
    },
    // Individu.
    ControleExplicite {
        id: "S21.G00.30.001/CCH-11",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| match (i.valeur("001"), annee_de(i)) {
                    (Some(nir), Some(a)) => nir
                        .get(5..7)
                        .is_some_and(|d| departement_interdit(ctx.k, d, a)),
                    _ => false,
                })
                .map(|i| i.ligne_de("001"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.001/CCH-13",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| dans(i.valeur("001"), &["1999999999999", "2999999999999"]))
                .map(|i| i.ligne_de("001"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.001/CCH-16",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| {
                    i.valeur("001")
                        .is_some_and(|v| v.bytes().rev().take_while(|b| *b == b'9').count() > 5)
                })
                .map(|i| i.ligne_de("001"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.006/CCH-11",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| match (i.valeur("001"), i.valeur("006")) {
                    (Some(nir), Some(ddn)) => match (nir.get(1..3), ddn.get(6..8)) {
                        (Some(a), Some(b)) => a != b,
                        _ => false,
                    },
                    _ => false,
                })
                .map(|i| i.ligne_de("006"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.006/CCH-12",
        verifier: |ctx| {
            // « Année en cours » : celle de la date de constitution du fichier (le validateur est
            // pur et ne lit pas l'horloge).
            let Some(courante) = ctx
                .v("S20.G00.05.007")
                .and_then(outils::date)
                .map(|d| d.year())
            else {
                return Vec::new();
            };
            let plancher = courante.saturating_sub(ctx.k.age_max_annees);
            ctx.individus()
                .filter(|i| annee_de(i).is_some_and(|a| a > courante || a <= plancher))
                .map(|i| i.ligne_de("006"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.006/CSL-11",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| {
                    i.valeur("006").is_some_and(|v| {
                        v.len() == 8
                            && v.bytes().all(|b| b.is_ascii_digit())
                            && !outils::date_naissance_admise(v)
                    })
                })
                .map(|i| i.ligne_de("006"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.007/CCH-11",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| hors(i.valeur("014"), &["99"]) && i.valeur("007").is_none())
                .map(|i| i.ligne_de("014"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.009/CCH-12",
        verifier: |ctx| adresse_exclusive(ctx, "S21.G00.30", "009", "011", "012"),
    },
    ControleExplicite {
        id: "S21.G00.30.010/CCH-11",
        verifier: |ctx| localite_si_cp(ctx, "S21.G00.30", "009", "010"),
    },
    ControleExplicite {
        id: "S21.G00.30.014/CCH-11",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| match (i.valeur("014"), annee_de(i)) {
                    (Some(d), Some(a)) => departement_interdit(ctx.k, d, a),
                    _ => false,
                })
                .map(|i| i.ligne_de("014"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.020/CCH-12",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| i.valeur("001").is_none() && i.valeur("020").is_none())
                .map(|i| i.ligne_de("006"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.020/CCH-13",
        verifier: |ctx| {
            let siren = ctx.v("S21.G00.06.001");
            ctx.individus()
                .filter(|i| i.valeur("020").is_some_and(|t| t.get(1..10) != siren))
                .map(|i| i.ligne_de("020"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.020/CSL-11",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| i.valeur("020").is_some_and(|t| !t.starts_with(['1', '2'])))
                .map(|i| i.ligne_de("020"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.020/CSL-12",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| i.valeur("020").is_some_and(|t| t.contains(' ')))
                .map(|i| i.ligne_de("020"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.025/CCH-11",
        verifier: |ctx| {
            let apprentissage = ctx
                .contrats()
                .any(|c| dans(c.valeur("008"), &["64", "65", "81"]));
            ctx.individus()
                .filter(|i| apprentissage && i.valeur("025").is_none())
                .map(|i| i.ligne_de("025"))
                .collect()
        },
    },
    ControleExplicite {
        id: "S21.G00.30.029/CCH-11",
        verifier: |ctx| {
            ctx.individus()
                .filter(|i| {
                    i.valeur("014") == Some("99")
                        && i.valeur("007").is_none()
                        && i.valeur("029").is_none()
                })
                .map(|i| i.ligne_de("014"))
                .collect()
        },
    },
    // Contrat.
    ControleExplicite {
        id: "S21.G00.40.001/CCH-15",
        verifier: |ctx| {
            par_contrat(ctx, |ind, c| {
                let (d, n) = (date_de(c, "001")?, date_de(ind?, "006")?);
                (d <= n).then(|| c.ligne_de("001"))
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.003/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                (c.valeur("003") == Some("01") && hors(c.valeur("002"), &["03", "04", "08"]))
                    .then(|| c.ligne_de("003"))
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.003/SIG-15",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                (c.valeur("003") == Some("02") && c.valeur("002") != Some("05"))
                    .then(|| c.ligne_de("003"))
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.004/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                complement_pcs(c, &["389b"], &["T389N", "T389M", "C389N", "C389M"])
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.004/CCH-12",
        verifier: |ctx| par_contrat(ctx, |_, c| complement_pcs(c, &["352a"], &["NP352", "P352"])),
    },
    ControleExplicite {
        id: "S21.G00.40.004/CCH-13",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                complement_pcs(
                    c,
                    &["463a", "463b", "463c", "463d", "463e"],
                    &["06", "07", "08", "09"],
                )
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.004/CCH-14",
        verifier: |ctx| par_contrat(ctx, |_, c| complement_pcs(c, &["643a"], &["C643", "L643"])),
    },
    ControleExplicite {
        id: "S21.G00.40.004/SIG-16",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                complement_pcs(c, &["546d"], &["546dN", "546dM"])
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.005/CCH-19",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                (c.valeur("005") == Some("S001") && c.valeur("004") != Some("424a"))
                    .then(|| c.ligne_de("005"))
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.005/CCH-21",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                (c.valeur("005") == Some("999999")).then(|| c.ligne_de("005"))
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.006/CSL-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                c.valeur("006")
                    .is_some_and(|v| !libelle_valide(v))
                    .then(|| c.ligne_de("006"))
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.007/CCH-11",
        verifier: |ctx| {
            let dpae = ctx.nature() == Some(NATURE_DPAE);
            par_contrat(ctx, |_, c| {
                (dpae && hors(c.valeur("007"), &["01", "02", "09", "10"]))
                    .then(|| c.ligne_de("007"))
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.008/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, c| dispositif_nature(c, &["81"], &["02", "92"])),
    },
    ControleExplicite {
        id: "S21.G00.40.008/CCH-12",
        verifier: |ctx| par_contrat(ctx, |_, c| dispositif_nature(c, &["70"], &["02", "92"])),
    },
    ControleExplicite {
        id: "S21.G00.40.008/CCH-13",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                dispositif_nature(c, &["80"], &["01", "82", "91"])
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.008/CCH-14",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                dispositif_nature(c, &["64", "65"], &["01", "02", "03", "08", "91", "92"])
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.008/CCH-15",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                dispositif_nature(
                    c,
                    &["21", "41", "42", "61"],
                    &["01", "02", "03", "08", "82", "91", "92"],
                )
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.008/CCH-16",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                dispositif_nature(c, &["71"], &["02", "03", "92"])
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.008/CCH-17",
        verifier: |ctx| {
            let dpae = ctx.nature() == Some(NATURE_DPAE);
            par_contrat(ctx, |_, c| {
                (dpae && dans(c.valeur("008"), &["66", "92", "93", "99"]))
                    .then(|| c.ligne_de("008"))
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.008/CCH-18",
        verifier: |ctx| par_contrat(ctx, |_, c| dispositif_nature(c, &["83"], &["01"])),
    },
    ControleExplicite {
        id: "S21.G00.40.010/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                let (debut, fin) = (date_de(c, "001")?, date_de(c, "010")?);
                (fin < debut).then(|| c.ligne_de("010"))
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.010/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, c| {
                (dans(c.valeur("007"), &["02", "03", "10", "29", "70", "92"])
                    && c.valeur("010").is_none())
                .then(|| c.ligne_de("010"))
            })
        },
    },
    ControleExplicite {
        id: "S21.G00.40.082/CCH-11",
        verifier: |ctx| {
            let dpae = ctx.nature() == Some(NATURE_DPAE);
            par_contrat(ctx, |_, c| {
                (dpae && dans(c.valeur("007"), &["01", "09"]) && c.valeur("082").is_none())
                    .then(|| c.ligne_de("082"))
            })
        },
    },
    // Borne en attente de la question « DPAE : décompte des six mois du R. 1221-1, 4° et du
    // contrôle S21.G00.40.082/CCH-12 » : période d'essai exigée dès que la fin atteint le début
    // augmenté de six mois (date de fin comprise). Plus stricte que DSN-Val 2027.1.0.6, qui
    // accepte par exemple 11/01 → 11, 12 ou 13/07 ; elle refuse tout ce que DSN-Val refuse sur les
    // séries relevées (échec fermé).
    ControleExplicite {
        id: "S21.G00.40.082/CCH-12",
        verifier: |ctx| {
            let mois = ctx.k.essai_cdd_duree_mois;
            par_contrat(ctx, |_, c| {
                let (debut, fin) = (date_de(c, "001")?, date_de(c, "010")?);
                let limite = outils::plus_mois(debut, mois)?;
                (dans(c.valeur("007"), &["02", "10"]) && fin >= limite && c.valeur("082").is_none())
                    .then(|| c.ligne_de("082"))
            })
        },
    },
];

/// Évalue tous les contrôles explicites.
pub(crate) fn evaluer(catalogue: &Catalogue, m: &Message<'_>) -> Vec<Anomalie> {
    let ctx = Contexte {
        m,
        k: catalogue.constantes(),
    };
    let mut out = Vec::new();
    for c in registre() {
        let bloquant = catalogue
            .controles()
            .iter()
            .find(|x| x.id == c.id)
            .is_none_or(|x| x.bloquant);
        for ligne in (c.verifier)(&ctx) {
            out.push(Anomalie {
                controle: c.id.to_owned(),
                rubrique: c.id.get(..14).map(str::to_owned),
                ligne,
                bloquant,
                origine: Origine::Catalogue,
                detail: "contrôle du cahier technique levé (voir son identifiant)".to_owned(),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::libelle_valide;

    #[test]
    fn dpae_libelle_emploi() {
        assert!(libelle_valide("Ingenieur logiciel"));
        assert!(libelle_valide("Assistant de direction 2"));
        assert!(!libelle_valide("-Ingenieur"));
        assert!(!libelle_valide("Ingenieuuur"));
        assert!(libelle_valide("Hawaiiien"));
        assert!(!libelle_valide("Hawaiiiien"));
    }
}
