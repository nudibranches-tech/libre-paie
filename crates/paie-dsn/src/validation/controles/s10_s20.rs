//! Contrôles des blocs S10 (envoi, émetteur, contact) et S20 (déclaration).

use super::{Contexte, ControleNatif, ligne_de};
use crate::message::Noeud;
use crate::validation::outils::luhn;

/// Contrôles implémentés.
pub(super) const CONTROLES: &[ControleNatif] = &[
    ControleNatif {
        id: "S10.G00.00.007/CCH-11",
        verifier: msa_interdit_signalement_embauche,
    },
    ControleNatif {
        id: "S10.G00.00.008/CCH-11",
        verifier: envoi_neant,
    },
    ControleNatif {
        id: "S10.G00.01.001/CSL-11",
        verifier: siren_emetteur,
    },
    ControleNatif {
        id: "S10.G00.01.002/CCH-11",
        verifier: siret_emetteur,
    },
    ControleNatif {
        id: "S10.G00.01.005/CCH-12",
        verifier: adresse_emetteur_exclusive,
    },
    ControleNatif {
        id: "S10.G00.01.006/CCH-11",
        verifier: localite_emetteur,
    },
    ControleNatif {
        id: "S20.G00.05.001/CCH-11",
        verifier: amorcage_un_individu,
    },
    ControleNatif {
        id: "S20.G00.05.001/CCH-12",
        verifier: amorcage_prevoyance_anciennete,
    },
    ControleNatif {
        id: "S20.G00.05.001/CCH-13",
        verifier: amorcage_adhesion_affiliee,
    },
    ControleNatif {
        id: "S20.G00.05.002/CCH-13",
        verifier: type_annule_nature,
    },
    ControleNatif {
        id: "S20.G00.05.002/CCH-14",
        verifier: type_sans_individu_nature,
    },
    ControleNatif {
        id: "S20.G00.05.002/CCH-15",
        verifier: type_remplace_integral_amorcage,
    },
    ControleNatif {
        id: "S20.G00.05.002/CCH-16",
        verifier: type_avec_individu,
    },
    ControleNatif {
        id: "S20.G00.05.003/CCH-11",
        verifier: fraction_signalement,
    },
    ControleNatif {
        id: "S20.G00.05.006/CCH-12",
        verifier: identifiant_annulee_interdit,
    },
    ControleNatif {
        id: "S20.G00.05.008/CCH-11",
        verifier: champ_partiel_agricole,
    },
    ControleNatif {
        id: "S20.G00.05.008/CCH-12",
        verifier: champ_partiel_general,
    },
    ControleNatif {
        id: "S20.G00.05.009/CCH-11",
        verifier: identifiant_metier_distinct_nir,
    },
    ControleNatif {
        id: "S20.G00.05.010/SIG-11",
        verifier: devise_franc_pacifique,
    },
    ControleNatif {
        id: "S20.G00.05.011/CCH-12",
        verifier: evenement_adhesion_obligatoire,
    },
    ControleNatif {
        id: "S20.G00.05.011/CCH-13",
        verifier: evenement_adhesion_interdite,
    },
    ControleNatif {
        id: "S20.G00.05.011/CCH-14",
        verifier: evenement_contrat_interdit,
    },
    ControleNatif {
        id: "S20.G00.05.012/CCH-11",
        verifier: dernier_siret_obligatoire,
    },
    ControleNatif {
        id: "S20.G00.05.012/CSL-12",
        verifier: dernier_siret_cle,
    },
];

/// Descendants d'un nœud pour un bloc donné (tous niveaux).
fn descendants<'a>(n: &'a Noeud, bloc: &str) -> Vec<&'a Noeud> {
    let mut v = Vec::new();
    n.parcourir(&mut |x| {
        if x.bloc == bloc {
            v.push(x);
        }
    });
    v
}

/// Nombre de blocs individu (salarié ou non salarié) d'une déclaration.
fn nombre_individus(decl: &Noeud) -> usize {
    descendants(decl, "S21.G00.30")
        .len()
        .saturating_add(descendants(decl, "S89.G00.91").len())
}

/// Vrai si un code postal est présent avec un code pays ou un code de distribution étranger.
pub(super) fn adresse_en_conflit(n: &Noeud, postal: &str, pays: &str, distrib: &str) -> bool {
    n.valeur(postal).is_some() && (n.valeur(pays).is_some() || n.valeur(distrib).is_some())
}

/// Les déclarations de la nature donnée parmi `natures`.
fn declarations_de<'a>(ctx: &Contexte<'a>, natures: &[&str]) -> Vec<&'a Noeud> {
    ctx.declarations()
        .into_iter()
        .filter(|d| d.valeur("001").is_some_and(|v| natures.contains(&v)))
        .collect()
}

/// Point de dépôt MSA refusé pour un signalement de déclaration préalable à l'embauche.
fn msa_interdit_signalement_embauche(ctx: &Contexte<'_>) -> Vec<usize> {
    if declarations_de(ctx, &["10"]).is_empty() {
        return Vec::new();
    }
    ctx.occurrences("S10.G00.00")
        .into_iter()
        .filter(|n| n.valeur("007") == Some("02"))
        .map(|n| ligne_de(n, "007"))
        .collect()
}

/// Type d'envoi « néant » si et seulement si toutes les déclarations sont des DSN mensuelles
/// sans individu.
fn envoi_neant(ctx: &Contexte<'_>) -> Vec<usize> {
    let decls = ctx.declarations();
    let neant = !decls.is_empty()
        && decls
            .iter()
            .all(|d| d.valeur("001") == Some("01") && matches!(d.valeur("002"), Some("02" | "05")));
    ctx.occurrences("S10.G00.00")
        .into_iter()
        .filter(|n| n.valeur("008").is_some_and(|v| (v == "02") != neant))
        .map(|n| ligne_de(n, "008"))
        .collect()
}

/// Clé de Luhn du SIREN de l'émetteur.
fn siren_emetteur(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S10.G00.01")
        .into_iter()
        .filter(|n| n.valeur("001").is_some_and(|v| !luhn(v)))
        .map(|n| ligne_de(n, "001"))
        .collect()
}

/// Clé de Luhn du SIRET de l'émetteur (SIREN suivi du NIC).
fn siret_emetteur(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S10.G00.01")
        .into_iter()
        .filter(|n| match (n.valeur("001"), n.valeur("002")) {
            (Some(s), Some(nic)) => !luhn(&format!("{s}{nic}")),
            _ => false,
        })
        .map(|n| ligne_de(n, "002"))
        .collect()
}

/// Adresse française ou étrangère de l'émetteur, jamais les deux.
fn adresse_emetteur_exclusive(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S10.G00.01")
        .into_iter()
        .filter(|n| adresse_en_conflit(n, "005", "007", "008"))
        .map(|n| ligne_de(n, "005"))
        .collect()
}

/// Localité obligatoire avec un code postal.
fn localite_emetteur(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S10.G00.01")
        .into_iter()
        .filter(|n| n.valeur("005").is_some() && n.valeur("006").is_none())
        .map(|n| ligne_de(n, "005"))
        .collect()
}

/// Signalement d'amorçage (08) : exactement un individu.
fn amorcage_un_individu(ctx: &Contexte<'_>) -> Vec<usize> {
    declarations_de(ctx, &["08"])
        .into_iter()
        .filter(|d| nombre_individus(d) != 1)
        .map(|d| ligne_de(d, "001"))
        .collect()
}

/// Signalement d'amorçage (08) avec adhésion prévoyance : au moins une ancienneté.
fn amorcage_prevoyance_anciennete(ctx: &Contexte<'_>) -> Vec<usize> {
    declarations_de(ctx, &["08"])
        .into_iter()
        .filter(|d| {
            !descendants(d, "S21.G00.15").is_empty() && descendants(d, "S21.G00.86").is_empty()
        })
        .map(|d| ligne_de(d, "001"))
        .collect()
}

/// Signalement d'amorçage (08) : chaque adhésion est référencée par une affiliation.
fn amorcage_adhesion_affiliee(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for d in declarations_de(ctx, &["08"]) {
        let affiliees: Vec<&str> = descendants(d, "S21.G00.70")
            .into_iter()
            .filter_map(|a| a.valeur("013"))
            .collect();
        for adh in descendants(d, "S21.G00.15") {
            if adh.valeur("005").is_some_and(|id| !affiliees.contains(&id)) {
                out.push(ligne_de(adh, "005"));
            }
        }
    }
    out
}

/// Le type « annule » n'est admis que pour les natures 07, 08 et 09.
fn type_annule_nature(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| {
            d.valeur("002") == Some("04")
                && d.valeur("001")
                    .is_some_and(|n| !matches!(n, "07" | "08" | "09"))
        })
        .map(|d| ligne_de(d, "002"))
        .collect()
}

/// Les types « sans individu » (02, 05) ne s'appliquent qu'à la DSN mensuelle.
fn type_sans_individu_nature(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| {
            matches!(d.valeur("002"), Some("02" | "05"))
                && d.valeur("001").is_some_and(|n| n != "01")
        })
        .map(|d| ligne_de(d, "002"))
        .collect()
}

/// Le type « annule et remplace intégral » (03) est interdit pour un amorçage (08).
fn type_remplace_integral_amorcage(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| d.valeur("002") == Some("03") && d.valeur("001") == Some("08"))
        .map(|d| ligne_de(d, "002"))
        .collect()
}

/// Types normal (01) et annule et remplace intégral (03) : au moins un individu.
fn type_avec_individu(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| matches!(d.valeur("002"), Some("01" | "03")) && nombre_individus(d) == 0)
        .map(|d| ligne_de(d, "002"))
        .collect()
}

/// Un signalement a un numéro de fraction à la valeur « 11 » (fraction interdite).
fn fraction_signalement(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| {
            matches!(d.valeur("001"), Some("04" | "05" | "07" | "08" | "10"))
                && d.valeur("003").is_some_and(|f| f != "11")
        })
        .map(|d| ligne_de(d, "003"))
        .collect()
}

/// L'identifiant de la déclaration annulée n'est admis que pour les types 03 et 04.
fn identifiant_annulee_interdit(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| {
            d.valeur("006").is_some() && d.valeur("002").is_some_and(|t| !matches!(t, "03" | "04"))
        })
        .map(|d| ligne_de(d, "006"))
        .collect()
}

/// Point de dépôt de l'envoi (S10.G00.00.007), tel que déclaré.
fn point_depot(ctx: &Contexte<'_>) -> Option<String> {
    ctx.occurrences("S10.G00.00")
        .first()
        .and_then(|n| n.valeur("007"))
        .map(str::to_owned)
}

/// Champ « partiel agricole » (02) interdit au point de dépôt Net-entreprises (01).
fn champ_partiel_agricole(ctx: &Contexte<'_>) -> Vec<usize> {
    if point_depot(ctx).as_deref() != Some("01") {
        return Vec::new();
    }
    ctx.declarations()
        .into_iter()
        .filter(|d| d.valeur("008") == Some("02"))
        .map(|d| ligne_de(d, "008"))
        .collect()
}

/// Champ « partiel régime général » (03) interdit au point de dépôt MSA (02).
fn champ_partiel_general(ctx: &Contexte<'_>) -> Vec<usize> {
    if point_depot(ctx).as_deref() != Some("02") {
        return Vec::new();
    }
    ctx.declarations()
        .into_iter()
        .filter(|d| d.valeur("008") == Some("03"))
        .map(|d| ligne_de(d, "008"))
        .collect()
}

/// L'identifiant métier diffère du NIR de chaque individu.
fn identifiant_metier_distinct_nir(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| {
            d.valeur("009").is_some_and(|id| {
                descendants(d, "S21.G00.30")
                    .iter()
                    .any(|i| i.valeur("001") == Some(id))
            })
        })
        .map(|d| ligne_de(d, "009"))
        .collect()
}

/// Devise franc Pacifique (02) : code postal de l'entreprise d'outre-mer (986, 987, 988).
fn devise_franc_pacifique(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| d.valeur("010") == Some("02"))
        .filter(|d| {
            let ok = descendants(d, "S21.G00.06").iter().any(|e| {
                e.valeur("005")
                    .and_then(|p| p.get(0..3))
                    .is_some_and(|p| matches!(p, "986" | "987" | "988"))
            });
            !ok
        })
        .map(|d| ligne_de(d, "010"))
        .collect()
}

/// Événements 03, 04 et 05 : au moins une adhésion prévoyance.
fn evenement_adhesion_obligatoire(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| {
            matches!(d.valeur("011"), Some("03" | "04" | "05"))
                && descendants(d, "S21.G00.15").is_empty()
        })
        .map(|d| ligne_de(d, "011"))
        .collect()
}

/// Événements 06 et 07 : ni adhésion prévoyance ni lieu de travail.
fn evenement_adhesion_interdite(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| {
            matches!(d.valeur("011"), Some("06" | "07"))
                && (!descendants(d, "S21.G00.15").is_empty()
                    || !descendants(d, "S21.G00.85").is_empty())
        })
        .map(|d| ligne_de(d, "011"))
        .collect()
}

/// Événement 07 : ni contrat ni ancienneté.
fn evenement_contrat_interdit(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| {
            d.valeur("011") == Some("07")
                && (!descendants(d, "S21.G00.40").is_empty()
                    || !descendants(d, "S21.G00.86").is_empty())
        })
        .map(|d| ligne_de(d, "011"))
        .collect()
}

/// Événements 02 et 07 : dernier SIRET connu obligatoire.
fn dernier_siret_obligatoire(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| matches!(d.valeur("011"), Some("02" | "07")) && d.valeur("012").is_none())
        .map(|d| ligne_de(d, "011"))
        .collect()
}

/// Clé de Luhn du dernier SIRET connu.
fn dernier_siret_cle(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.declarations()
        .into_iter()
        .filter(|d| d.valeur("012").is_some_and(|v| !luhn(v)))
        .map(|d| ligne_de(d, "012"))
        .collect()
}
