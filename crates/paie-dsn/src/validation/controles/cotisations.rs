//! Contrôles des bases assujetties (S21.G00.78), composants (79) et cotisations individuelles
//! (81).
//!
//! Non évalués : S21.G00.78.003/SIG-17 (exige le bloc « Fin du contrat », absent du catalogue).
//! L'ancien code caisse (S21.G00.41.023) n'est pas lu : le bloc S21.G00.41 est hors catalogue.

use paie_referentiel::time::{Date, Month};

use super::{Contexte, ControleNatif, date_de, ligne_de};
use crate::message::Noeud;
use crate::validation::outils::centimes;

const BASES_CIBTP: &[&str] = &["21", "34", "35", "36", "39", "40"];
const REDUCTIONS: &[&str] = &["018", "106"];
const COMPOSANTS_UNIQUES: &[&str] = &["10", "11", "12", "13", "14", "15", "16", "24"];
const COMPOSANTS_INTERDITS_BASE_31: &[&str] =
    &["01", "02", "03", "04", "05", "06", "22", "90", "91"];

/// Contrôles implémentés.
pub(super) const CONTROLES: &[ControleNatif] = &[
    ControleNatif {
        id: "S21.G00.78.001/CCH-11",
        verifier: bases_cibtp_caisse,
    },
    ControleNatif {
        id: "S21.G00.78.001/CCH-13",
        verifier: base_31_par_affiliation,
    },
    ControleNatif {
        id: "S21.G00.78.001/CCH-14",
        verifier: base_31_interdite_signalement,
    },
    ControleNatif {
        id: "S21.G00.78.001/CCH-24",
        verifier: base_20_caisse,
    },
    ControleNatif {
        id: "S21.G00.78.001/CCH-25",
        verifier: bases_cibtp_signalement,
    },
    ControleNatif {
        id: "S21.G00.78.001/CCH-26",
        verifier: base_20_signalement,
    },
    ControleNatif {
        id: "S21.G00.78.001/SIG-18",
        verifier: base_crpnpac,
    },
    ControleNatif {
        id: "S21.G00.78.001/SIG-19",
        verifier: bases_plafonnee_deplafonnee,
    },
    ControleNatif {
        id: "S21.G00.78.001/SIG-23",
        verifier: bases_31_doublon,
    },
    ControleNatif {
        id: "S21.G00.78.003/CCH-12",
        verifier: base_periode_ordonnee,
    },
    ControleNatif {
        id: "S21.G00.78.003/CCH-15",
        verifier: base_fin_dans_mois,
    },
    ControleNatif {
        id: "S21.G00.78.003/CCH-16",
        verifier: base_meme_annee,
    },
    ControleNatif {
        id: "S21.G00.78.003/SIG-11",
        verifier: base_31_meme_mois,
    },
    ControleNatif {
        id: "S21.G00.78.004/CCH-11",
        verifier: base_31_montant_nul,
    },
    ControleNatif {
        id: "S21.G00.78.005/CCH-12",
        verifier: base_31_affiliation_connue,
    },
    ControleNatif {
        id: "S21.G00.78.005/CCH-11",
        verifier: affiliation_ssi_base_31,
    },
    ControleNatif {
        id: "S21.G00.78.007/CCH-11",
        verifier: base_crm_regularisation,
    },
    ControleNatif {
        id: "S21.G00.79.001/CCH-11",
        verifier: base_31_composant_present,
    },
    ControleNatif {
        id: "S21.G00.79.001/CCH-12",
        verifier: base_31_composant_type,
    },
    ControleNatif {
        id: "S21.G00.79.001/CCH-13",
        verifier: composant_23_cotisation_nulle,
    },
    ControleNatif {
        id: "S21.G00.79.001/CCH-14",
        verifier: composant_smic_base,
    },
    ControleNatif {
        id: "S21.G00.79.001/CCH-16",
        verifier: composants_prevoyance_uniques,
    },
    ControleNatif {
        id: "S21.G00.79.001/CCH-17",
        verifier: composants_prevoyance_interdits,
    },
    ControleNatif {
        id: "S21.G00.79.001/SIG-18",
        verifier: composant_23_unique,
    },
    ControleNatif {
        id: "S21.G00.79.001/SIG-19",
        verifier: composant_23_montant_nul,
    },
    ControleNatif {
        id: "S21.G00.79.005/CCH-11",
        verifier: composant_crm_regularisation,
    },
    ControleNatif {
        id: "S21.G00.81.001/CCH-11",
        verifier: base_28_ircantec,
    },
    ControleNatif {
        id: "S21.G00.81.001/CCH-13",
        verifier: cotisation_059_base_31,
    },
    ControleNatif {
        id: "S21.G00.81.001/CCH-15",
        verifier: base_31_une_cotisation_059,
    },
    ControleNatif {
        id: "S21.G00.81.001/CCH-16",
        verifier: reduction_montants_presents,
    },
    ControleNatif {
        id: "S21.G00.81.001/CCH-17",
        verifier: reduction_smic_present,
    },
    ControleNatif {
        id: "S21.G00.81.001/SIG-18",
        verifier: agirc_arrco_142,
    },
    ControleNatif {
        id: "S21.G00.81.002/CCH-11",
        verifier: cotisation_059_sans_ops,
    },
    ControleNatif {
        id: "S21.G00.81.003/CCH-11",
        verifier: ircantec_assiette,
    },
    ControleNatif {
        id: "S21.G00.81.003/CCH-12",
        verifier: cotisation_059_sans_assiette,
    },
    ControleNatif {
        id: "S21.G00.81.004/CCH-11",
        verifier: cotisation_059_montant,
    },
    ControleNatif {
        id: "S21.G00.81.004/CCH-12",
        verifier: agirc_apec_montant,
    },
    ControleNatif {
        id: "S21.G00.81.004/CCH-13",
        verifier: ircantec_montant,
    },
    ControleNatif {
        id: "S21.G00.81.005/CCH-11",
        verifier: cotisation_059_sans_commune,
    },
    ControleNatif {
        id: "S21.G00.81.006/CCH-11",
        verifier: cotisation_crm_regularisation,
    },
];

/// Individu, versement, base assujettie.
type Base<'a> = (&'a Noeud, &'a Noeud, &'a Noeud);

fn bases<'a>(ctx: &Contexte<'a>) -> Vec<Base<'a>> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for v in ind.enfants_de("S21.G00.50") {
            for b in v.enfants_de("S21.G00.78") {
                out.push((ind, v, b));
            }
        }
    }
    out
}

/// Bases de code `code`.
fn bases_code<'a>(ctx: &Contexte<'a>, code: &'static str) -> Vec<Base<'a>> {
    bases(ctx)
        .into_iter()
        .filter(|(_, _, b)| b.valeur("001") == Some(code))
        .collect()
}

fn dans(liste: &[&str], v: Option<&str>) -> bool {
    v.is_some_and(|x| liste.contains(&x))
}

fn mensuelle(ctx: &Contexte<'_>) -> bool {
    ctx.nature_declaration() == Some("01")
}

fn signalement_fin(ctx: &Contexte<'_>) -> bool {
    ctx.nature_declaration() == Some("07")
}

fn dans_le_mois(ctx: &Contexte<'_>, d: Option<Date>) -> bool {
    match (d, ctx.mois_principal(), ctx.fin_mois_principal()) {
        (Some(d), Some(debut), Some(fin)) => d >= debut && d <= fin,
        _ => false,
    }
}

fn periode_dans_le_mois(ctx: &Contexte<'_>, b: &Noeud) -> bool {
    dans_le_mois(ctx, date_de(b, "002")) && dans_le_mois(ctx, date_de(b, "003"))
}

/// Le contrat a un code de caisse de congés payés compris entre 01 et 37.
fn caisse_valide(c: &Noeud) -> bool {
    c.valeur("022")
        .and_then(|v| v.parse::<u8>().ok())
        .is_some_and(|n| (1..=37).contains(&n))
}

fn individu_a_caisse_valide(ind: &Noeud) -> bool {
    ind.enfants_de("S21.G00.40").any(caisse_valide)
}

fn individu_a_caisse(ind: &Noeud) -> bool {
    ind.enfants_de("S21.G00.40")
        .any(|c| c.valeur("022").is_some())
}

/// Mois civil (année, mois) d'une date.
fn mois_de(d: Date) -> (i32, Month) {
    (d.year(), d.month())
}

fn cotisations(b: &Noeud) -> impl Iterator<Item = &Noeud> {
    b.enfants_de("S21.G00.81")
}

fn composants(b: &Noeud) -> impl Iterator<Item = &Noeud> {
    b.enfants_de("S21.G00.79")
}

/// Base et cotisation individuelle enfant.
fn toutes_cotisations<'a>(ctx: &Contexte<'a>) -> Vec<(&'a Noeud, &'a Noeud)> {
    let mut out = Vec::new();
    for (_, _, b) in bases(ctx) {
        for c in cotisations(b) {
            out.push((b, c));
        }
    }
    out
}

fn est_zero(v: Option<&str>) -> bool {
    v.and_then(centimes).is_some_and(|m| m == 0)
}

/// Base `31` : l'identifiant d'affiliation (78.005) existe en S21.G00.70.012 dans un contrat dont
/// le numéro figure dans une rémunération (51.010) du même versement.
fn base_31_affiliation_connue(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for v in ind.enfants_de("S21.G00.50") {
            let numeros: Vec<&str> = v
                .enfants_de("S21.G00.51")
                .filter_map(|r| r.valeur("010"))
                .collect();
            let affiliations: Vec<&str> = ind
                .enfants_de("S21.G00.40")
                .filter(|c| c.valeur("009").is_some_and(|n| numeros.contains(&n)))
                .flat_map(|c| c.enfants_de("S21.G00.70"))
                .filter_map(|a| a.valeur("012"))
                .collect();
            for b in v.enfants_de("S21.G00.78") {
                if b.valeur("001") == Some("31")
                    && !b.valeur("005").is_some_and(|id| affiliations.contains(&id))
                {
                    out.push(ligne_de(b, "005"));
                }
            }
        }
    }
    out
}

/// Les bases CIBTP supposent un code de caisse de congés payés valide sur un contrat.
fn bases_cibtp_caisse(ctx: &Contexte<'_>) -> Vec<usize> {
    bases(ctx)
        .into_iter()
        .filter(|(ind, _, b)| dans(BASES_CIBTP, b.valeur("001")) && !individu_a_caisse_valide(ind))
        .map(|(_, _, b)| ligne_de(b, "001"))
        .collect()
}

/// En DSN mensuelle, chaque affiliation d'un individu a une base 31 de même identifiant.
fn base_31_par_affiliation(ctx: &Contexte<'_>) -> Vec<usize> {
    if !mensuelle(ctx) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for ind in ctx.individus() {
        let identifiants: Vec<&str> = ind
            .enfants_de("S21.G00.50")
            .flat_map(|v| v.enfants_de("S21.G00.78"))
            .filter(|b| b.valeur("001") == Some("31"))
            .filter_map(|b| b.valeur("005"))
            .collect();
        for a in ind
            .enfants_de("S21.G00.40")
            .flat_map(|c| c.enfants_de("S21.G00.70"))
        {
            if let Some(id) = a.valeur("012")
                && !identifiants.contains(&id)
            {
                out.push(ligne_de(a, "012"));
            }
        }
    }
    out
}

/// Un signalement de fin de contrat ne déclare pas de base 31.
fn base_31_interdite_signalement(ctx: &Contexte<'_>) -> Vec<usize> {
    if !signalement_fin(ctx) {
        return Vec::new();
    }
    bases_code(ctx, "31")
        .into_iter()
        .map(|(_, _, b)| ligne_de(b, "001"))
        .collect()
}

/// La base 20 (congés payés) suppose un code de caisse sur un contrat.
fn base_20_caisse(ctx: &Contexte<'_>) -> Vec<usize> {
    bases_code(ctx, "20")
        .into_iter()
        .filter(|(ind, _, _)| !individu_a_caisse(ind))
        .map(|(_, _, b)| ligne_de(b, "001"))
        .collect()
}

/// Signalement de fin de contrat : bases CIBTP avec un code de caisse valide.
fn bases_cibtp_signalement(ctx: &Contexte<'_>) -> Vec<usize> {
    if !signalement_fin(ctx) {
        return Vec::new();
    }
    bases_cibtp_caisse(ctx)
}

/// Signalement de fin de contrat : la base 20 suppose un code de caisse renseigné.
fn base_20_signalement(ctx: &Contexte<'_>) -> Vec<usize> {
    if !signalement_fin(ctx) {
        return Vec::new();
    }
    base_20_caisse(ctx)
}

/// Un contrat au régime CRPNPAC suppose une base 41 ou 42 pour l'individu.
fn base_crpnpac(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        let a_base = ind
            .enfants_de("S21.G00.50")
            .flat_map(|v| v.enfants_de("S21.G00.78"))
            .any(|b| matches!(b.valeur("001"), Some("41" | "42")));
        if a_base {
            continue;
        }
        for r in ind
            .enfants_de("S21.G00.40")
            .flat_map(|c| c.enfants_de("S21.G00.71"))
        {
            if r.valeur("002") == Some("CRPNPAC") {
                out.push(ligne_de(r, "002"));
            }
        }
    }
    out
}

/// Sur le mois principal, bases 02 et 03 vont par paire de même période dans un versement.
fn bases_plafonnee_deplafonnee(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for v in ind.enfants_de("S21.G00.50") {
            for (code, autre) in [("02", "03"), ("03", "02")] {
                for b in v.enfants_de("S21.G00.78") {
                    if b.valeur("001") != Some(code) || !periode_dans_le_mois(ctx, b) {
                        continue;
                    }
                    let jumelle = v.enfants_de("S21.G00.78").any(|o| {
                        o.valeur("001") == Some(autre)
                            && o.valeur("002") == b.valeur("002")
                            && o.valeur("003") == b.valeur("003")
                    });
                    if !jumelle {
                        out.push(ligne_de(b, "001"));
                    }
                }
            }
        }
    }
    out
}

/// Signe de la cotisation individuelle 059 d'une base : vrai si négative.
fn cotisation_negative(b: &Noeud) -> Option<bool> {
    cotisations(b)
        .find(|c| c.valeur("001") == Some("059"))
        .and_then(|c| c.valeur("004"))
        .and_then(centimes)
        .map(|m| m < 0)
}

/// Deux bases 31 d'un versement ne partagent pas période, affiliation et signe de cotisation,
/// sauf si l'affiliation relève d'un contrat de mission.
fn bases_31_doublon(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for v in ind.enfants_de("S21.G00.50") {
            let b31: Vec<&Noeud> = v
                .enfants_de("S21.G00.78")
                .filter(|b| b.valeur("001") == Some("31"))
                .collect();
            for (i, b) in b31.iter().enumerate() {
                let mission = ind
                    .enfants_de("S21.G00.40")
                    .filter(|c| c.valeur("007") == Some("03"))
                    .flat_map(|c| c.enfants_de("S21.G00.70"))
                    .any(|a| a.valeur("012").is_some() && a.valeur("012") == b.valeur("005"));
                if mission {
                    continue;
                }
                let doublon = b31.iter().take(i).any(|o| {
                    o.valeur("002") == b.valeur("002")
                        && o.valeur("003") == b.valeur("003")
                        && o.valeur("005") == b.valeur("005")
                        && cotisation_negative(o).is_some()
                        && cotisation_negative(o) == cotisation_negative(b)
                });
                if doublon {
                    out.push(ligne_de(b, "001"));
                }
            }
        }
    }
    out
}

fn base_periode_ordonnee(ctx: &Contexte<'_>) -> Vec<usize> {
    bases(ctx)
        .into_iter()
        .filter(|(_, _, b)| {
            matches!((date_de(b, "002"), date_de(b, "003")), (Some(d), Some(f)) if f < d)
        })
        .map(|(_, _, b)| ligne_de(b, "003"))
        .collect()
}

/// La fin de période d'une base ne dépasse pas le mois principal.
fn base_fin_dans_mois(ctx: &Contexte<'_>) -> Vec<usize> {
    let Some(fin) = ctx.fin_mois_principal() else {
        return Vec::new();
    };
    bases(ctx)
        .into_iter()
        .filter(|(_, _, b)| date_de(b, "003").is_some_and(|d| d > fin))
        .map(|(_, _, b)| ligne_de(b, "003"))
        .collect()
}

fn base_meme_annee(ctx: &Contexte<'_>) -> Vec<usize> {
    bases(ctx)
        .into_iter()
        .filter(|(_, _, b)| {
            matches!((date_de(b, "002"), date_de(b, "003")), (Some(d), Some(f)) if d.year() != f.year())
        })
        .map(|(_, _, b)| ligne_de(b, "003"))
        .collect()
}

/// La base 31 tient dans un mois civil.
fn base_31_meme_mois(ctx: &Contexte<'_>) -> Vec<usize> {
    bases_code(ctx, "31")
        .into_iter()
        .filter(|(_, _, b)| {
            matches!((date_de(b, "002"), date_de(b, "003")), (Some(d), Some(f)) if mois_de(d) != mois_de(f))
        })
        .map(|(_, _, b)| ligne_de(b, "003"))
        .collect()
}

/// Le montant d'une base 31 est zéro.
fn base_31_montant_nul(ctx: &Contexte<'_>) -> Vec<usize> {
    bases_code(ctx, "31")
        .into_iter()
        .filter(|(_, _, b)| !est_zero(b.valeur("004")))
        .map(|(_, _, b)| ligne_de(b, "004"))
        .collect()
}

/// L'identifiant d'affiliation est présent et connu de l'individu pour la base 31, et
/// absent sinon.
fn affiliation_ssi_base_31(ctx: &Contexte<'_>) -> Vec<usize> {
    bases(ctx)
        .into_iter()
        .filter(|(ind, _, b)| {
            let connus: Vec<&str> = ind
                .enfants_de("S21.G00.40")
                .flat_map(|c| c.enfants_de("S21.G00.70"))
                .filter_map(|a| a.valeur("012"))
                .collect();
            match (b.valeur("001") == Some("31"), b.valeur("005")) {
                (true, Some(id)) => !connus.contains(&id),
                (true, None) => true,
                (false, presente) => presente.is_some(),
            }
        })
        .map(|(_, _, b)| ligne_de(b, "001"))
        .collect()
}

/// Une référence de CRM de régularisation ne se déclare que pour une période antérieure au
/// mois principal (fin de période avant son premier jour).
fn periode_anterieure(ctx: &Contexte<'_>, b: &Noeud) -> bool {
    matches!((date_de(b, "003"), ctx.mois_principal()), (Some(f), Some(debut)) if f < debut)
}

fn base_crm_regularisation(ctx: &Contexte<'_>) -> Vec<usize> {
    bases(ctx)
        .into_iter()
        .filter(|(_, _, b)| b.valeur("007").is_some() && !periode_anterieure(ctx, b))
        .map(|(_, _, b)| ligne_de(b, "007"))
        .collect()
}

fn composant_crm_regularisation(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, _, b) in bases(ctx) {
        for c in composants(b) {
            if c.valeur("005").is_some() && !periode_anterieure(ctx, b) {
                out.push(ligne_de(c, "005"));
            }
        }
    }
    out
}

fn cotisation_crm_regularisation(ctx: &Contexte<'_>) -> Vec<usize> {
    toutes_cotisations(ctx)
        .into_iter()
        .filter(|(b, c)| c.valeur("006").is_some() && !periode_anterieure(ctx, b))
        .map(|(_, c)| ligne_de(c, "006"))
        .collect()
}

/// La base 31 porte au moins un composant.
fn base_31_composant_present(ctx: &Contexte<'_>) -> Vec<usize> {
    bases_code(ctx, "31")
        .into_iter()
        .filter(|(_, _, b)| composants(b).next().is_none())
        .map(|(_, _, b)| ligne_de(b, "001"))
        .collect()
}

/// Le type de composant d'une base 31 est compris entre 10 et 21, ou vaut 23 ou 24.
fn type_composant_prevoyance(t: &str) -> bool {
    t.parse::<u8>()
        .is_ok_and(|n| (10..=21).contains(&n) || n == 23 || n == 24)
}

fn base_31_composant_type(ctx: &Contexte<'_>) -> Vec<usize> {
    bases_code(ctx, "31")
        .into_iter()
        .filter(|(_, _, b)| {
            !composants(b).any(|c| c.valeur("001").is_some_and(type_composant_prevoyance))
        })
        .map(|(_, _, b)| ligne_de(b, "001"))
        .collect()
}

/// Un composant « sans composant » (23) impose une cotisation nulle sur la base.
fn composant_23_cotisation_nulle(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, _, b) in bases(ctx) {
        if !composants(b).any(|c| c.valeur("001") == Some("23")) {
            continue;
        }
        for c in cotisations(b) {
            if c.valeur("004").is_some_and(|v| !est_zero(Some(v))) {
                out.push(ligne_de(c, "004"));
            }
        }
    }
    out
}

/// Le composant de SMIC (01) se rattache à une base 03 ou 19.
fn composant_smic_base(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, _, b) in bases(ctx) {
        if dans(&["03", "19"], b.valeur("001")) {
            continue;
        }
        for c in composants(b) {
            if c.valeur("001") == Some("01") {
                out.push(ligne_de(c, "001"));
            }
        }
    }
    out
}

/// Une base 31 n'a qu'un composant par type de prévoyance.
fn composants_prevoyance_uniques(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, _, b) in bases_code(ctx, "31") {
        let mut vus: Vec<&str> = Vec::new();
        for c in composants(b) {
            let Some(t) = c.valeur("001") else { continue };
            if !COMPOSANTS_UNIQUES.contains(&t) {
                continue;
            }
            if vus.contains(&t) {
                out.push(ligne_de(c, "001"));
            } else {
                vus.push(t);
            }
        }
    }
    out
}

/// Une base 31 n'admet pas les composants de type paie.
fn composants_prevoyance_interdits(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, _, b) in bases_code(ctx, "31") {
        for c in composants(b) {
            if dans(COMPOSANTS_INTERDITS_BASE_31, c.valeur("001")) {
                out.push(ligne_de(c, "001"));
            }
        }
    }
    out
}

/// Le composant 23 est le seul composant de sa base.
fn composant_23_unique(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, _, b) in bases(ctx) {
        if composants(b).count() < 2 {
            continue;
        }
        for c in composants(b) {
            if c.valeur("001") == Some("23") {
                out.push(ligne_de(c, "001"));
            }
        }
    }
    out
}

/// Le montant d'un composant 23 est nul.
fn composant_23_montant_nul(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, _, b) in bases(ctx) {
        for c in composants(b) {
            if c.valeur("001") == Some("23") && !est_zero(c.valeur("004")) {
                out.push(ligne_de(c, "004"));
            }
        }
    }
    out
}

/// La base 28 (IRCANTEC) porte une cotisation 060 ou 061.
fn base_28_ircantec(ctx: &Contexte<'_>) -> Vec<usize> {
    bases_code(ctx, "28")
        .into_iter()
        .filter(|(_, _, b)| !cotisations(b).any(|c| matches!(c.valeur("001"), Some("060" | "061"))))
        .map(|(_, _, b)| ligne_de(b, "001"))
        .collect()
}

/// La cotisation 059 n'existe que sous une base 31.
fn cotisation_059_base_31(ctx: &Contexte<'_>) -> Vec<usize> {
    toutes_cotisations(ctx)
        .into_iter()
        .filter(|(b, c)| c.valeur("001") == Some("059") && b.valeur("001") != Some("31"))
        .map(|(_, c)| ligne_de(c, "001"))
        .collect()
}

/// Une base 31 porte une et une seule cotisation 059.
fn base_31_une_cotisation_059(ctx: &Contexte<'_>) -> Vec<usize> {
    bases_code(ctx, "31")
        .into_iter()
        .filter(|(_, _, b)| {
            cotisations(b)
                .filter(|c| c.valeur("001") == Some("059"))
                .count()
                != 1
        })
        .map(|(_, _, b)| ligne_de(b, "001"))
        .collect()
}

/// Les réductions 018 et 106 déclarent assiette et montant.
fn reduction_montants_presents(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, c) in toutes_cotisations(ctx) {
        if dans(REDUCTIONS, c.valeur("001")) {
            for r in ["003", "004"] {
                if c.valeur(r).is_none() {
                    out.push(ligne_de(c, r));
                }
            }
        }
    }
    out
}

/// Les réductions 018 et 106 sont sous une base 03 qui porte un composant de SMIC (01).
fn reduction_smic_present(ctx: &Contexte<'_>) -> Vec<usize> {
    toutes_cotisations(ctx)
        .into_iter()
        .filter(|(b, c)| {
            dans(REDUCTIONS, c.valeur("001"))
                && !(b.valeur("001") == Some("03")
                    && composants(b).any(|k| k.valeur("001") == Some("01")))
        })
        .map(|(_, c)| ligne_de(c, "001"))
        .collect()
}

/// Sur le mois principal, une cotisation 131 appelle une cotisation 142 dans le versement.
fn agirc_arrco_142(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for v in ind.enfants_de("S21.G00.50") {
            let a_142 = v
                .enfants_de("S21.G00.78")
                .flat_map(cotisations)
                .any(|c| c.valeur("001") == Some("142"));
            if a_142 {
                continue;
            }
            for b in v.enfants_de("S21.G00.78") {
                if !periode_dans_le_mois(ctx, b) {
                    continue;
                }
                for c in cotisations(b) {
                    if c.valeur("001") == Some("131") {
                        out.push(ligne_de(c, "001"));
                    }
                }
            }
        }
    }
    out
}

fn avec_cotisation<'a>(
    ctx: &Contexte<'a>,
    codes: &'static [&'static str],
    f: impl Fn(&Noeud) -> Option<&'static str>,
) -> Vec<usize> {
    toutes_cotisations(ctx)
        .into_iter()
        .filter(|(_, c)| dans(codes, c.valeur("001")))
        .filter_map(|(_, c)| f(c).map(|r| ligne_de(c, r)))
        .collect()
}

/// La cotisation 059 ne porte pas d'identifiant d'organisme.
fn cotisation_059_sans_ops(ctx: &Contexte<'_>) -> Vec<usize> {
    avec_cotisation(ctx, &["059"], |c| c.valeur("002").map(|_| "002"))
}

/// La cotisation 059 ne porte pas d'assiette.
fn cotisation_059_sans_assiette(ctx: &Contexte<'_>) -> Vec<usize> {
    avec_cotisation(ctx, &["059"], |c| c.valeur("003").map(|_| "003"))
}

/// La cotisation 059 ne porte pas de code commune.
fn cotisation_059_sans_commune(ctx: &Contexte<'_>) -> Vec<usize> {
    avec_cotisation(ctx, &["059"], |c| c.valeur("005").map(|_| "005"))
}

/// La cotisation 059 porte un montant.
fn cotisation_059_montant(ctx: &Contexte<'_>) -> Vec<usize> {
    avec_cotisation(ctx, &["059"], |c| {
        c.valeur("004").is_none().then_some("001")
    })
}

/// Les cotisations 131 et 132 portent un montant.
fn agirc_apec_montant(ctx: &Contexte<'_>) -> Vec<usize> {
    avec_cotisation(ctx, &["131", "132"], |c| {
        c.valeur("004").is_none().then_some("001")
    })
}

/// Les cotisations IRCANTEC portent un montant.
fn ircantec_montant(ctx: &Contexte<'_>) -> Vec<usize> {
    avec_cotisation(ctx, &["060", "061"], |c| {
        c.valeur("004").is_none().then_some("001")
    })
}

/// Les cotisations IRCANTEC portent une assiette.
fn ircantec_assiette(ctx: &Contexte<'_>) -> Vec<usize> {
    avec_cotisation(ctx, &["060", "061"], |c| {
        c.valeur("003").is_none().then_some("001")
    })
}
