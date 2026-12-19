//! Contrôles des blocs versement individu (S21.G00.50) et de ses enfants (51, 52, 53, 54, 58).
//!
//! Contrôles non évalués faute de pouvoir les décider sur ce catalogue : ceux qui lisent le bloc
//! « Fin du contrat » (S21.G00.62), absent du périmètre ; ceux de la datation (§4.4.12) ; les
//! règles propres au régime maritime (S21.G00.51.011/CCH-12 et CCH-13), dont la lecture est
//! ambiguë.

use paie_referentiel::time::{Date, Month};

use super::{Contexte, ControleNatif, date_de, ligne_de};
use crate::message::Noeud;
use crate::validation::outils::centimes;

/// Types de rémunération « de base » (brut, chômage, rétabli, salaire de base).
const TYPES_BASE: &[&str] = &["001", "002", "003", "010"];
/// Types de rémunération qui exigent un nombre d'heures.
const TYPES_HEURES: &[&str] = &[
    "012", "013", "016", "017", "018", "019", "020", "025", "036",
];
/// Primes dont la période de rattachement est obligatoire (début).
const PRIMES_PERIODE_DEBUT: &[&str] = &["026", "027", "029", "052", "053", "054", "902"];
/// Primes dont la période de rattachement est obligatoire (fin).
const PRIMES_PERIODE_FIN: &[&str] = &["026", "027", "029", "052", "053", "054"];
/// Natures de contrat pour lesquelles le complément de rémunération de l'État est interdit.
const NATURES_SANS_COMPLEMENT_ETAT: &[&str] = &[
    "01", "02", "03", "07", "08", "53", "54", "60", "82", "91", "92",
];
/// Codes de base brute déplafonnée ou assimilée.
const BASES_BRUTES: &[&str] = &["03", "11", "22", "23"];

/// Contrôles implémentés.
pub(super) const CONTROLES: &[ControleNatif] = &[
    ControleNatif {
        id: "S21.G00.50.001/CCH-13",
        verifier: date_versement_mois_suivant,
    },
    ControleNatif {
        id: "S21.G00.50.001/CCH-14",
        verifier: net_social_hors_decalage,
    },
    ControleNatif {
        id: "S21.G00.50.001/CCH-15",
        verifier: net_social_decalage,
    },
    ControleNatif {
        id: "S21.G00.50.001/CCH-16",
        verifier: dds_numero_contrat,
    },
    ControleNatif {
        id: "S21.G00.50.003/CCH-11",
        verifier: numero_versement_unique,
    },
    ControleNatif {
        id: "S21.G00.50.003/CCH-12",
        verifier: numero_versement_obligatoire,
    },
    ControleNatif {
        id: "S21.G00.50.007/CCH-11",
        verifier: pas_indu_taux_nul,
    },
    ControleNatif {
        id: "S21.G00.50.008/CCH-11",
        verifier: identifiant_taux_pas,
    },
    ControleNatif {
        id: "S21.G00.50.009/CCH-11",
        verifier: montant_pas,
    },
    ControleNatif {
        id: "S21.G00.51.001/CCH-11",
        verifier: debut_periode_chomage,
    },
    ControleNatif {
        id: "S21.G00.51.002/CCH-11",
        verifier: fin_periode_paie,
    },
    ControleNatif {
        id: "S21.G00.51.010/CCH-11",
        verifier: remuneration_contrat_connu,
    },
    ControleNatif {
        id: "S21.G00.51.011/CCH-11",
        verifier: remunerations_requises,
    },
    ControleNatif {
        id: "S21.G00.51.011/CCH-15",
        verifier: remunerations_signalement_fin,
    },
    ControleNatif {
        id: "S21.G00.51.011/CCH-16",
        verifier: base_brute_pour_remuneration,
    },
    ControleNatif {
        id: "S21.G00.51.012/CCH-12",
        verifier: heures_zero_interdit,
    },
    ControleNatif {
        id: "S21.G00.51.012/SIG-11",
        verifier: heures_obligatoires,
    },
    ControleNatif {
        id: "S21.G00.51.012/SIG-13",
        verifier: heures_interdites,
    },
    ControleNatif {
        id: "S21.G00.51.013/SIG-11",
        verifier: assiette_deplafonnee_presente,
    },
    ControleNatif {
        id: "S21.G00.51.014/CCH-11",
        verifier: taux_fp_interdit,
    },
    ControleNatif {
        id: "S21.G00.52.001/CCH-11",
        verifier: indemnite_unique,
    },
    ControleNatif {
        id: "S21.G00.52.001/CCH-20",
        verifier: indemnites_legales_exclusives,
    },
    ControleNatif {
        id: "S21.G00.52.001/CCH-32",
        verifier: complement_etat_interdit,
    },
    ControleNatif {
        id: "S21.G00.52.001/CCH-33",
        verifier: dommages_mission,
    },
    ControleNatif {
        id: "S21.G00.52.001/CCH-34",
        verifier: supplements_avant_2027,
    },
    ControleNatif {
        id: "S21.G00.52.003/CCH-12",
        verifier: prime_debut_obligatoire,
    },
    ControleNatif {
        id: "S21.G00.52.004/CCH-11",
        verifier: prime_periode_ordonnee,
    },
    ControleNatif {
        id: "S21.G00.52.004/CCH-13",
        verifier: prime_fin_obligatoire,
    },
    ControleNatif {
        id: "S21.G00.52.004/CCH-14",
        verifier: pepa_fin_avant_avril_2022,
    },
    ControleNatif {
        id: "S21.G00.52.006/CCH-11",
        verifier: prime_contrat_connu,
    },
    ControleNatif {
        id: "S21.G00.52.007/CCH-13",
        verifier: pepa_versement_origine,
    },
    ControleNatif {
        id: "S21.G00.53.001/CCH-11",
        verifier: activite_unite_hors_40,
    },
    ControleNatif {
        id: "S21.G00.53.001/CCH-12",
        verifier: activite_unite_40,
    },
    ControleNatif {
        id: "S21.G00.53.002/CCH-11",
        verifier: mesure_heures_sans_unite,
    },
    ControleNatif {
        id: "S21.G00.53.002/CCH-12",
        verifier: mesure_jours_sans_unite,
    },
    ControleNatif {
        id: "S21.G00.53.003/CCH-12",
        verifier: unite_pige,
    },
    ControleNatif {
        id: "S21.G00.53.003/CCH-13",
        verifier: mesure_heures_avec_unite,
    },
    ControleNatif {
        id: "S21.G00.53.003/CCH-14",
        verifier: mesure_jours_avec_unite,
    },
    ControleNatif {
        id: "S21.G00.53.003/CCH-15",
        verifier: unite_40_type_travail,
    },
    ControleNatif {
        id: "S21.G00.53.003/CCH-16",
        verifier: unite_41_contrat_esat,
    },
    ControleNatif {
        id: "S21.G00.53.003/SIG-11",
        verifier: jours_crpnpac,
    },
    ControleNatif {
        id: "S21.G00.53.003/SIG-13",
        verifier: unite_vacation,
    },
    ControleNatif {
        id: "S21.G00.54.004/CCH-11",
        verifier: autre_revenu_periode_ordonnee,
    },
    ControleNatif {
        id: "S21.G00.54.004/SIG-12",
        verifier: autre_revenu_pas_futur,
    },
    ControleNatif {
        id: "S21.G00.54.005/CCH-11",
        verifier: autre_revenu_contrat_connu,
    },
    ControleNatif {
        id: "S21.G00.58.002/CCH-11",
        verifier: net_periode_ordonnee,
    },
    ControleNatif {
        id: "S21.G00.58.002/CCH-12",
        verifier: net_fin_avant_mois_suivant,
    },
    ControleNatif {
        id: "S21.G00.58.002/CCH-13",
        verifier: net_meme_annee,
    },
    ControleNatif {
        id: "S21.G00.58.002/CCH-14",
        verifier: net_periode_complete,
    },
];

/// Un individu, l'un de ses versements.
type IndVersement<'a> = (&'a Noeud, &'a Noeud);

fn versements<'a>(ctx: &Contexte<'a>) -> Vec<IndVersement<'a>> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for v in ind.enfants_de("S21.G00.50") {
            out.push((ind, v));
        }
    }
    out
}

/// Individu, versement et bloc enfant direct du versement.
fn enfants<'a>(ctx: &Contexte<'a>, bloc: &'static str) -> Vec<(&'a Noeud, &'a Noeud, &'a Noeud)> {
    let mut out = Vec::new();
    for (ind, v) in versements(ctx) {
        for b in v.enfants_de(bloc) {
            out.push((ind, v, b));
        }
    }
    out
}

/// Individu, rémunération et bloc activité de celle-ci.
fn activites<'a>(ctx: &Contexte<'a>) -> Vec<(&'a Noeud, &'a Noeud, &'a Noeud)> {
    let mut out = Vec::new();
    for (ind, _, r) in enfants(ctx, "S21.G00.51") {
        for a in r.enfants_de("S21.G00.53") {
            out.push((ind, r, a));
        }
    }
    out
}

fn contrat<'a>(ind: &'a Noeud, numero: Option<&str>) -> Option<&'a Noeud> {
    let numero = numero?;
    ind.enfants_de("S21.G00.40")
        .find(|c| c.valeur("009") == Some(numero))
}

fn nature_contrat<'a>(ind: &'a Noeud, numero: Option<&str>) -> Option<&'a str> {
    contrat(ind, numero).and_then(|c| c.valeur("007"))
}

fn dans(liste: &[&str], v: Option<&str>) -> bool {
    v.is_some_and(|x| liste.contains(&x))
}

/// Montant non nul (centimes) ; faux si absent ou illisible.
fn non_nul(v: Option<&str>) -> bool {
    v.and_then(centimes).is_some_and(|m| m != 0)
}

fn est_nul(v: Option<&str>) -> bool {
    v.and_then(centimes).is_some_and(|m| m == 0)
}

/// Décimal `-?E.D…` (au plus `echelle` décimales) en entier multiplié par `10^echelle`.
fn mis_a_l_echelle(v: &str, echelle: u32) -> Option<i128> {
    let (neg, v) = match v.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, v),
    };
    let (e, d) = v.split_once('.').unwrap_or((v, ""));
    if e.is_empty()
        || e.len() > 20
        || u32::try_from(d.len()).ok()? > echelle
        || !e.bytes().all(|b| b.is_ascii_digit())
        || !d.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let mut entier: i128 = e.parse().ok()?;
    for i in 0..echelle {
        let chiffre = d
            .as_bytes()
            .get(usize::try_from(i).ok()?)
            .map_or(0, |b| i128::from(b.saturating_sub(b'0')));
        entier = entier.checked_mul(10)?.checked_add(chiffre)?;
    }
    if neg {
        entier.checked_neg()
    } else {
        Some(entier)
    }
}

/// Premier jour du mois situé `mois` mois après celui de `d`.
fn premier_du_mois_apres(d: Date, mois: u8) -> Option<Date> {
    let mut m = d.month();
    let mut a = d.year();
    for _ in 0..mois {
        if m == Month::December {
            a = a.checked_add(1)?;
        }
        m = m.next();
    }
    Date::from_calendar_date(a, m, 1).ok()
}

/// Dernier jour du mois qui suit le mois principal.
fn fin_mois_suivant(ctx: &Contexte<'_>) -> Option<Date> {
    premier_du_mois_apres(ctx.mois_principal()?, 2)?.previous_day()
}

fn mensuelle(ctx: &Contexte<'_>) -> bool {
    ctx.nature_declaration() == Some("01")
}

fn dans_le_mois(ctx: &Contexte<'_>, d: Option<Date>) -> bool {
    match (d, ctx.mois_principal(), ctx.fin_mois_principal()) {
        (Some(d), Some(debut), Some(fin)) => d >= debut && d <= fin,
        _ => false,
    }
}

/// Le code postal de l'établissement est renseigné et n'est pas monégasque (98).
fn etablissement_hors_monaco(ctx: &Contexte<'_>) -> bool {
    ctx.occurrences("S21.G00.11")
        .first()
        .and_then(|e| e.valeur("004"))
        .is_some_and(|c| !c.is_empty() && !c.starts_with("98"))
}

fn a_net_social(v: &Noeud) -> bool {
    v.enfants_de("S21.G00.58")
        .any(|b| b.valeur("003") == Some("03"))
}

/// La date de versement ne dépasse pas la fin du mois qui suit le mois principal.
fn date_versement_mois_suivant(ctx: &Contexte<'_>) -> Vec<usize> {
    let Some(fin) = fin_mois_suivant(ctx) else {
        return Vec::new();
    };
    versements(ctx)
        .into_iter()
        .filter(|(_, v)| date_de(v, "001").is_some_and(|d| d > fin))
        .map(|(_, v)| ligne_de(v, "001"))
        .collect()
}

/// Hors décalage de paie (aucun versement après le mois principal), un versement du mois ou
/// postérieur déclare un montant net social.
fn net_social_hors_decalage(ctx: &Contexte<'_>) -> Vec<usize> {
    let (Some(debut), Some(fin)) = (ctx.mois_principal(), ctx.fin_mois_principal()) else {
        return Vec::new();
    };
    if !etablissement_hors_monaco(ctx) {
        return Vec::new();
    }
    let vs = versements(ctx);
    if vs
        .iter()
        .any(|(_, v)| date_de(v, "001").is_some_and(|d| d > fin))
    {
        return Vec::new();
    }
    vs.into_iter()
        .filter(|(_, v)| date_de(v, "001").is_some_and(|d| d >= debut) && !a_net_social(v))
        .map(|(_, v)| ligne_de(v, "001"))
        .collect()
}

/// Un versement postérieur au mois principal (décalage de paie) déclare un montant net social.
fn net_social_decalage(ctx: &Contexte<'_>) -> Vec<usize> {
    let Some(fin) = ctx.fin_mois_principal() else {
        return Vec::new();
    };
    if !etablissement_hors_monaco(ctx) {
        return Vec::new();
    }
    versements(ctx)
        .into_iter()
        .filter(|(_, v)| date_de(v, "001").is_some_and(|d| d > fin) && !a_net_social(v))
        .map(|(_, v)| ligne_de(v, "001"))
        .collect()
}

/// Quand un versement porte des rémunérations de plusieurs contrats, la déduction forfaitaire
/// spécifique (type 10) précise son contrat.
fn dds_numero_contrat(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, v) in versements(ctx) {
        let mut numeros: Vec<&str> = v
            .enfants_de("S21.G00.51")
            .filter_map(|r| r.valeur("010"))
            .collect();
        numeros.sort_unstable();
        numeros.dedup();
        if numeros.len() < 2 {
            continue;
        }
        for b in v.enfants_de("S21.G00.54") {
            if b.valeur("001") == Some("10") && b.valeur("005").is_none() {
                out.push(ligne_de(b, "001"));
            }
        }
    }
    out
}

/// Deux versements d'un même individu n'ont pas le même numéro de versement.
fn numero_versement_unique(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        let mut vus: Vec<&str> = Vec::new();
        for v in ind.enfants_de("S21.G00.50") {
            if let Some(n) = v.valeur("003") {
                if vus.contains(&n) {
                    out.push(ligne_de(v, "003"));
                } else {
                    vus.push(n);
                }
            }
        }
    }
    out
}

/// Avec au moins deux versements pour un individu, chacun porte un numéro de versement.
fn numero_versement_obligatoire(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        if ind.enfants_de("S21.G00.50").count() < 2 {
            continue;
        }
        for v in ind.enfants_de("S21.G00.50") {
            if v.valeur("003").is_none() {
                out.push(ligne_de(v, "001"));
            }
        }
    }
    out
}

/// Pour un indu d'exercice antérieur (type de taux 99), taux et montant de PAS sont nuls.
fn pas_indu_taux_nul(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, v) in versements(ctx) {
        if v.valeur("007") != Some("99") {
            continue;
        }
        for r in ["006", "009"] {
            if v.valeur(r)
                .and_then(|x| mis_a_l_echelle(x, 6))
                .is_some_and(|m| m != 0)
            {
                out.push(ligne_de(v, r));
            }
        }
    }
    out
}

/// Le type de taux « transmis par la DGFIP » (01) exige l'identifiant du taux.
fn identifiant_taux_pas(ctx: &Contexte<'_>) -> Vec<usize> {
    versements(ctx)
        .into_iter()
        .filter(|(_, v)| v.valeur("007") == Some("01") && v.valeur("008").is_none())
        .map(|(_, v)| ligne_de(v, "007"))
        .collect()
}

/// Facteur d'échelle du produit assiette × taux : taux en pourcentage lu à 10⁻⁴ près, soit
/// 10⁶ par rapport à une fraction (calcul exact, pas un paramètre).
const ECHELLE_TAUX: i128 = 1_000_000;

/// Le montant de PAS vaut l'assiette PAS multipliée par le taux, à un euro près.
fn montant_pas(ctx: &Contexte<'_>) -> Vec<usize> {
    // Écarts comparés en centimes × 10⁶ (taux en dix-millièmes de pourcent).
    let Some(tolerance) = ctx
        .norme
        .constantes()
        .tolerance_montant_pas
        .checked_mul(ECHELLE_TAUX)
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (_, v) in versements(ctx) {
        let (Some(montant), Some(assiette), Some(taux)) = (
            v.valeur("009").and_then(centimes),
            v.valeur("013").and_then(centimes),
            v.valeur("006").and_then(|t| mis_a_l_echelle(t, 4)),
        ) else {
            continue;
        };
        // montant (centimes) = assiette (centimes) × taux (en %) / 100, taux mis à l'échelle 10^4.
        let ecart = montant
            .checked_mul(ECHELLE_TAUX)
            .zip(assiette.checked_mul(taux))
            .and_then(|(a, b)| a.checked_sub(b))
            .and_then(i128::checked_abs);
        if ecart.is_none_or(|e| e > tolerance) {
            out.push(ligne_de(v, "009"));
        }
    }
    out
}

/// Rémunération de type `002` non nulle : la date de début de période, si elle tombe dans le
/// mois principal, n'est pas antérieure à l'avant-veille du début d'un contrat de même numéro.
fn debut_periode_chomage(ctx: &Contexte<'_>) -> Vec<usize> {
    let (Some(debut_mois), Some(fin_mois)) = (ctx.mois_principal(), ctx.fin_mois_principal())
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for r in ind
            .enfants_de("S21.G00.50")
            .flat_map(|v| v.enfants_de("S21.G00.51"))
        {
            if r.valeur("011") != Some("002")
                || r.valeur("013").and_then(centimes).is_none_or(|m| m == 0)
            {
                continue;
            }
            let Some(debut) = date_de(r, "001") else {
                continue;
            };
            if debut < debut_mois || debut > fin_mois {
                continue;
            }
            let contrat = ind
                .enfants_de("S21.G00.40")
                .find(|c| c.valeur("009").is_some() && c.valeur("009") == r.valeur("010"));
            let Some(debut_contrat) = contrat.and_then(|c| date_de(c, "001")) else {
                continue;
            };
            let avant_veille = debut_contrat
                .previous_day()
                .and_then(paie_referentiel::time::Date::previous_day);
            if avant_veille.is_some_and(|av| debut < av) {
                out.push(ligne_de(r, "001"));
            }
        }
    }
    out
}

/// En DSN mensuelle (01) ou de substitution (09), le numéro de contrat d'une rémunération est
/// celui d'un contrat (S21.G00.40.009) de l'individu.
fn remuneration_contrat_connu(ctx: &Contexte<'_>) -> Vec<usize> {
    if !matches!(ctx.nature_declaration(), Some("01" | "09")) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for ind in ctx.individus() {
        let contrats: Vec<&str> = ind
            .enfants_de("S21.G00.40")
            .filter_map(|c| c.valeur("009"))
            .collect();
        for r in ind
            .enfants_de("S21.G00.50")
            .flat_map(|v| v.enfants_de("S21.G00.51"))
        {
            if let Some(num) = r.valeur("010")
                && !contrats.contains(&num)
            {
                out.push(ligne_de(r, "010"));
            }
        }
    }
    out
}

/// La fin de période de paie n'est pas antérieure au début.
fn fin_periode_paie(ctx: &Contexte<'_>) -> Vec<usize> {
    periodes_inversees(enfants(ctx, "S21.G00.51"), "001", "002")
}

/// Lignes des blocs dont la date de fin (si les deux dates sont lisibles) précède le début.
fn periodes_inversees(blocs: Vec<(&Noeud, &Noeud, &Noeud)>, debut: &str, fin: &str) -> Vec<usize> {
    blocs
        .into_iter()
        .filter(
            |(_, _, b)| matches!((date_de(b, debut), date_de(b, fin)), (Some(d), Some(f)) if f < d),
        )
        .map(|(_, _, b)| ligne_de(b, fin))
        .collect()
}

/// En DSN mensuelle ou de substitution, chaque contrat rémunéré dans un versement (hors ligne
/// de service, nature 93) porte les quatre rémunérations de base.
fn remunerations_requises(ctx: &Contexte<'_>) -> Vec<usize> {
    if !matches!(ctx.nature_declaration(), Some("01" | "09")) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (ind, v) in versements(ctx) {
        let mut numeros: Vec<&str> = v
            .enfants_de("S21.G00.51")
            .filter_map(|r| r.valeur("010"))
            .collect();
        numeros.sort_unstable();
        numeros.dedup();
        for n in numeros {
            if nature_contrat(ind, Some(n)) == Some("93") {
                continue;
            }
            let types: Vec<&str> = v
                .enfants_de("S21.G00.51")
                .filter(|r| r.valeur("010") == Some(n))
                .filter_map(|r| r.valeur("011"))
                .collect();
            if TYPES_BASE.iter().any(|t| !types.contains(t))
                && let Some(r) = v
                    .enfants_de("S21.G00.51")
                    .find(|r| r.valeur("010") == Some(n))
            {
                out.push(ligne_de(r, "010"));
            }
        }
    }
    out
}

/// Signalement de fin de contrat unique (07) : rémunérations 001, 002 et 010 par versement.
fn remunerations_signalement_fin(ctx: &Contexte<'_>) -> Vec<usize> {
    if ctx.nature_declaration() != Some("07") {
        return Vec::new();
    }
    versements(ctx)
        .into_iter()
        .filter(|(_, v)| {
            ["001", "002", "010"].iter().any(|t| {
                !v.enfants_de("S21.G00.51")
                    .any(|r| r.valeur("011") == Some(*t))
            })
        })
        .map(|(_, v)| ligne_de(v, "001"))
        .collect()
}

/// DSN mensuelle : une rémunération brute non plafonnée non nulle sur le mois principal est
/// accompagnée, dans le même versement, d'une base brute sur le mois principal.
fn base_brute_pour_remuneration(ctx: &Contexte<'_>) -> Vec<usize> {
    if !mensuelle(ctx) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (_, v) in versements(ctx) {
        let base_presente = v.enfants_de("S21.G00.78").any(|b| {
            dans(BASES_BRUTES, b.valeur("001"))
                && dans_le_mois(ctx, date_de(b, "002"))
                && dans_le_mois(ctx, date_de(b, "003"))
        });
        if base_presente {
            continue;
        }
        for r in v.enfants_de("S21.G00.51") {
            if r.valeur("011") == Some("001")
                && non_nul(r.valeur("013"))
                && dans_le_mois(ctx, date_de(r, "001"))
                && dans_le_mois(ctx, date_de(r, "002"))
            {
                out.push(ligne_de(r, "011"));
            }
        }
    }
    out
}

/// Le nombre d'heures d'une rémunération de base n'est pas nul.
fn heures_zero_interdit(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.51")
        .into_iter()
        .filter(|(_, _, r)| dans(TYPES_BASE, r.valeur("011")) && est_nul(r.valeur("012")))
        .map(|(_, _, r)| ligne_de(r, "012"))
        .collect()
}

/// Les types « heures » portent un nombre d'heures.
fn heures_obligatoires(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.51")
        .into_iter()
        .filter(|(_, _, r)| dans(TYPES_HEURES, r.valeur("011")) && r.valeur("012").is_none())
        .map(|(_, _, r)| ligne_de(r, "011"))
        .collect()
}

/// Les rémunérations de base ne portent pas de nombre d'heures.
fn heures_interdites(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.51")
        .into_iter()
        .filter(|(_, _, r)| dans(TYPES_BASE, r.valeur("011")) && r.valeur("012").is_some())
        .map(|(_, _, r)| ligne_de(r, "012"))
        .collect()
}

/// Une rémunération brute non plafonnée non nulle appelle une base brute déplafonnée (03).
fn assiette_deplafonnee_presente(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, v) in versements(ctx) {
        if v.enfants_de("S21.G00.78")
            .any(|b| b.valeur("001") == Some("03"))
        {
            continue;
        }
        if let Some(r) = v
            .enfants_de("S21.G00.51")
            .find(|r| r.valeur("011") == Some("001") && non_nul(r.valeur("013")))
        {
            out.push(ligne_de(r, "011"));
        }
    }
    out
}

/// Le taux de rémunération de la fonction publique est interdit pour un statut d'emploi 99.
fn taux_fp_interdit(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.51")
        .into_iter()
        .filter(|(ind, _, r)| {
            r.valeur("014").is_some()
                && contrat(ind, r.valeur("010")).and_then(|c| c.valeur("026")) == Some("99")
        })
        .map(|(_, _, r)| ligne_de(r, "014"))
        .collect()
}

/// Un code d'indemnité de 001 à 025 apparaît une fois par contrat et par versement.
fn indemnite_unique(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for (_, v) in versements(ctx) {
        let mut vus: Vec<(&str, &str)> = Vec::new();
        for p in v.enfants_de("S21.G00.52") {
            let (Some(code), Some(contrat)) = (p.valeur("001"), p.valeur("006")) else {
                continue;
            };
            if !code.parse::<u16>().is_ok_and(|c| (1..=25).contains(&c)) {
                continue;
            }
            if vus.contains(&(code, contrat)) {
                out.push(ligne_de(p, "001"));
            } else {
                vus.push((code, contrat));
            }
        }
    }
    out
}

/// Les indemnités 009 et 010 ne coexistent pas pour un même contrat.
fn indemnites_legales_exclusives(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        let primes: Vec<&Noeud> = ind
            .enfants_de("S21.G00.50")
            .flat_map(|v| v.enfants_de("S21.G00.52"))
            .collect();
        for p in &primes {
            if p.valeur("001") == Some("010")
                && primes
                    .iter()
                    .any(|q| q.valeur("001") == Some("009") && q.valeur("006") == p.valeur("006"))
            {
                out.push(ligne_de(p, "001"));
            }
        }
    }
    out
}

/// Le complément de rémunération à la charge de l'État (039) est interdit pour les contrats de
/// droit privé listés.
fn complement_etat_interdit(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.52")
        .into_iter()
        .filter(|(ind, _, p)| {
            p.valeur("001") == Some("039")
                && dans(
                    NATURES_SANS_COMPLEMENT_ETAT,
                    nature_contrat(ind, p.valeur("006")),
                )
        })
        .map(|(_, _, p)| ligne_de(p, "001"))
        .collect()
}

/// Les dommages et intérêts pour non-remise du contrat de mission (045) visent un contrat de
/// mission (03).
fn dommages_mission(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.52")
        .into_iter()
        .filter(|(ind, _, p)| {
            p.valeur("001") == Some("045")
                && contrat(ind, p.valeur("006")).is_some_and(|c| c.valeur("007") != Some("03"))
        })
        .map(|(_, _, p)| ligne_de(p, "001"))
        .collect()
}

/// Les suppléments 052, 053 et 054 ne se rattachent plus à une période postérieure à 2026.
fn supplements_avant_2027(ctx: &Contexte<'_>) -> Vec<usize> {
    let borne = ctx.norme.constantes().date_supplements;
    enfants(ctx, "S21.G00.52")
        .into_iter()
        .filter(|(_, _, p)| {
            matches!(p.valeur("001"), Some("052" | "053" | "054"))
                && ["003", "004"]
                    .iter()
                    .any(|r| date_de(p, r).is_some_and(|d| d >= borne))
        })
        .map(|(_, _, p)| ligne_de(p, "001"))
        .collect()
}

fn prime_debut_obligatoire(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.52")
        .into_iter()
        .filter(|(_, _, p)| {
            dans(PRIMES_PERIODE_DEBUT, p.valeur("001")) && p.valeur("003").is_none()
        })
        .map(|(_, _, p)| ligne_de(p, "001"))
        .collect()
}

fn prime_fin_obligatoire(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.52")
        .into_iter()
        .filter(|(_, _, p)| dans(PRIMES_PERIODE_FIN, p.valeur("001")) && p.valeur("004").is_none())
        .map(|(_, _, p)| ligne_de(p, "001"))
        .collect()
}

fn prime_periode_ordonnee(ctx: &Contexte<'_>) -> Vec<usize> {
    periodes_inversees(enfants(ctx, "S21.G00.52"), "003", "004")
}

/// La prime exceptionnelle de pouvoir d'achat (902) est déclarée avec une fin de période au
/// plus tard le 31 mars 2022.
fn pepa_fin_avant_avril_2022(ctx: &Contexte<'_>) -> Vec<usize> {
    let borne = ctx.norme.constantes().date_fin_prime_902;
    enfants(ctx, "S21.G00.52")
        .into_iter()
        .filter(|(_, _, p)| {
            p.valeur("001") == Some("902") && !date_de(p, "004").is_some_and(|d| d <= borne)
        })
        .map(|(_, _, p)| ligne_de(p, "001"))
        .collect()
}

/// En DSN mensuelle, le contrat d'une prime est un contrat de l'individu.
fn prime_contrat_connu(ctx: &Contexte<'_>) -> Vec<usize> {
    contrat_connu(ctx, "S21.G00.52", "006")
}

/// En DSN mensuelle, le contrat d'un autre élément de revenu brut, s'il est renseigné, est un
/// contrat de l'individu.
fn autre_revenu_contrat_connu(ctx: &Contexte<'_>) -> Vec<usize> {
    contrat_connu(ctx, "S21.G00.54", "005")
}

fn contrat_connu(ctx: &Contexte<'_>, bloc: &'static str, rubrique: &str) -> Vec<usize> {
    if !mensuelle(ctx) {
        return Vec::new();
    }
    enfants(ctx, bloc)
        .into_iter()
        .filter(|(ind, _, b)| {
            b.valeur(rubrique)
                .is_some_and(|n| contrat(ind, Some(n)).is_none())
        })
        .map(|(_, _, b)| ligne_de(b, rubrique))
        .collect()
}

/// PEPA (902) : la date de versement d'origine ne dépasse pas la fin de la période.
fn pepa_versement_origine(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.52")
        .into_iter()
        .filter(|(_, _, p)| {
            p.valeur("001") == Some("902")
                && matches!((date_de(p, "007"), date_de(p, "004")), (Some(o), Some(f)) if o > f)
        })
        .map(|(_, _, p)| ligne_de(p, "007"))
        .collect()
}

/// Une activité d'unité autre que 40 n'accompagne qu'une rémunération de type 002. Une unité
/// absente n'est pas l'unité 40 : l'activité sans unité relève aussi du type 002 (définition du
/// bloc S21.G00.53). Lecture plus stricte que DSN-Val, qui ne lève rien sans unité.
fn activite_unite_hors_40(ctx: &Contexte<'_>) -> Vec<usize> {
    activites(ctx)
        .into_iter()
        .filter(|(_, r, a)| a.valeur("003") != Some("40") && r.valeur("011") != Some("002"))
        .map(|(_, _, a)| ligne_de(a, "001"))
        .collect()
}

/// Une activité d'unité 40 n'accompagne qu'une rémunération de type 001.
fn activite_unite_40(ctx: &Contexte<'_>) -> Vec<usize> {
    activites(ctx)
        .into_iter()
        .filter(|(_, r, a)| a.valeur("003") == Some("40") && r.valeur("011") != Some("001"))
        .map(|(_, _, a)| ligne_de(a, "003"))
        .collect()
}

/// Plafond de la mesure (centièmes) selon l'unité : heures 3250,00 ; jours 403,00.
fn mesure_depasse(a: &Noeud, plafond_centimes: i128) -> bool {
    a.valeur("002")
        .and_then(centimes)
        .is_some_and(|m| m > plafond_centimes)
}

/// Sans unité de mesure, la quotité du contrat en heures borne la mesure.
fn mesure_heures_sans_unite(ctx: &Contexte<'_>) -> Vec<usize> {
    mesure_sans_unite(ctx, &["10", "21"], ctx.norme.constantes().mesure_max_heures)
}

/// Sans unité de mesure, la quotité du contrat en jours borne la mesure.
fn mesure_jours_sans_unite(ctx: &Contexte<'_>) -> Vec<usize> {
    mesure_sans_unite(ctx, &["12", "20"], ctx.norme.constantes().mesure_max_jours)
}

fn mesure_sans_unite(ctx: &Contexte<'_>, unites: &[&str], plafond: i128) -> Vec<usize> {
    activites(ctx)
        .into_iter()
        .filter(|(ind, r, a)| {
            a.valeur("003").is_none()
                && dans(
                    unites,
                    contrat(ind, r.valeur("010")).and_then(|c| c.valeur("011")),
                )
                && mesure_depasse(a, plafond)
        })
        .map(|(_, _, a)| ligne_de(a, "002"))
        .collect()
}

fn mesure_heures_avec_unite(ctx: &Contexte<'_>) -> Vec<usize> {
    mesure_avec_unite(ctx, &["10", "21"], ctx.norme.constantes().mesure_max_heures)
}

fn mesure_jours_avec_unite(ctx: &Contexte<'_>) -> Vec<usize> {
    mesure_avec_unite(ctx, &["12", "20"], ctx.norme.constantes().mesure_max_jours)
}

fn mesure_avec_unite(ctx: &Contexte<'_>, unites: &[&str], plafond: i128) -> Vec<usize> {
    activites(ctx)
        .into_iter()
        .filter(|(_, _, a)| dans(unites, a.valeur("003")) && mesure_depasse(a, plafond))
        .map(|(_, _, a)| ligne_de(a, "002"))
        .collect()
}

/// L'unité « à la pige » (31) est réservée aux journalistes (PCS 352a).
fn unite_pige(ctx: &Contexte<'_>) -> Vec<usize> {
    activites(ctx)
        .into_iter()
        .filter(|(ind, r, a)| {
            a.valeur("003") == Some("31")
                && contrat(ind, r.valeur("010")).and_then(|c| c.valeur("004")) != Some("352a")
        })
        .map(|(_, _, a)| ligne_de(a, "003"))
        .collect()
}

/// L'unité 40 décrit du travail rémunéré (type d'activité 01).
fn unite_40_type_travail(ctx: &Contexte<'_>) -> Vec<usize> {
    activites(ctx)
        .into_iter()
        .filter(|(_, _, a)| a.valeur("003") == Some("40") && a.valeur("001") != Some("01"))
        .map(|(_, _, a)| ligne_de(a, "003"))
        .collect()
}

/// L'unité 41 (ESAT) suppose un contrat de soutien et d'aide par le travail (nature 70).
fn unite_41_contrat_esat(ctx: &Contexte<'_>) -> Vec<usize> {
    activites(ctx)
        .into_iter()
        .filter(|(ind, r, a)| {
            a.valeur("003") == Some("41") && nature_contrat(ind, r.valeur("010")) != Some("70")
        })
        .map(|(_, _, a)| ligne_de(a, "003"))
        .collect()
}

/// Un contrat de PCS 389b ou 546d déclare au moins une activité en jours CRPNPAC (38).
fn jours_crpnpac(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for c in ind.enfants_de("S21.G00.40") {
            if !matches!(c.valeur("004"), Some("389b" | "546d")) {
                continue;
            }
            let a_activite = ind
                .enfants_de("S21.G00.50")
                .flat_map(|v| v.enfants_de("S21.G00.51"))
                .filter(|r| r.valeur("010") == c.valeur("009"))
                .flat_map(|r| r.enfants_de("S21.G00.53"))
                .any(|a| a.valeur("003") == Some("38"));
            if !a_activite {
                out.push(ligne_de(c, "004"));
            }
        }
    }
    out
}

/// L'unité « à la vacation » (32) est réservée au complément PCS 49 (dockers).
fn unite_vacation(ctx: &Contexte<'_>) -> Vec<usize> {
    activites(ctx)
        .into_iter()
        .filter(|(ind, r, a)| {
            a.valeur("003") == Some("32")
                && contrat(ind, r.valeur("010")).and_then(|c| c.valeur("005")) != Some("49")
        })
        .map(|(_, _, a)| ligne_de(a, "003"))
        .collect()
}

fn autre_revenu_periode_ordonnee(ctx: &Contexte<'_>) -> Vec<usize> {
    periodes_inversees(enfants(ctx, "S21.G00.54"), "003", "004")
}

/// Sauf cotisations patronales et intéressement versé directement (92, 93, 37), la période d'un
/// autre élément de revenu brut ne dépasse pas le mois principal.
fn autre_revenu_pas_futur(ctx: &Contexte<'_>) -> Vec<usize> {
    let Some(fin) = ctx.fin_mois_principal() else {
        return Vec::new();
    };
    enfants(ctx, "S21.G00.54")
        .into_iter()
        .filter(|(_, _, b)| {
            !dans(&["92", "93", "37"], b.valeur("001"))
                && date_de(b, "004").is_some_and(|d| d > fin)
        })
        .map(|(_, _, b)| ligne_de(b, "004"))
        .collect()
}

fn net_periode_ordonnee(ctx: &Contexte<'_>) -> Vec<usize> {
    periodes_inversees(enfants(ctx, "S21.G00.58"), "001", "002")
}

/// La fin de période d'un élément net ne dépasse pas la fin du mois suivant le mois principal.
fn net_fin_avant_mois_suivant(ctx: &Contexte<'_>) -> Vec<usize> {
    let Some(limite) = fin_mois_suivant(ctx) else {
        return Vec::new();
    };
    enfants(ctx, "S21.G00.58")
        .into_iter()
        .filter(|(_, _, b)| date_de(b, "002").is_some_and(|d| d > limite))
        .map(|(_, _, b)| ligne_de(b, "002"))
        .collect()
}

/// Début et fin de période d'un élément net sont dans la même année civile.
fn net_meme_annee(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.58")
        .into_iter()
        .filter(|(_, _, b)| {
            matches!((date_de(b, "001"), date_de(b, "002")), (Some(d), Some(f)) if d.year() != f.year())
        })
        .map(|(_, _, b)| ligne_de(b, "002"))
        .collect()
}

/// Les deux dates de période d'un élément net vont ensemble.
fn net_periode_complete(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants(ctx, "S21.G00.58")
        .into_iter()
        .filter(|(_, _, b)| b.valeur("001").is_some() != b.valeur("002").is_some())
        .map(|(_, _, b)| ligne_de(b, "003"))
        .collect()
}
