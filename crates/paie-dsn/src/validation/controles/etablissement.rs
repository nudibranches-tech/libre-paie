//! Contrôles des blocs entreprise, établissement, adhésion, versement et cotisations agrégées
//! (S21.G00.06, 11, 15, 20, 22, 23, 55).

use std::collections::BTreeSet;

use super::{Contexte, ControleNatif, date_de, ligne_de};
use crate::message::Noeud;
use crate::validation::outils::{centimes, luhn};

/// Contrôles implémentés.
pub(super) const CONTROLES: &[ControleNatif] = &[
    ControleNatif {
        id: "S21.G00.06.001/CSL-11",
        verifier: siren_entreprise,
    },
    ControleNatif {
        id: "S21.G00.06.002/CSL-11",
        verifier: siret_siege,
    },
    ControleNatif {
        id: "S21.G00.06.005/CCH-11",
        verifier: adresse_entreprise_exclusive,
    },
    ControleNatif {
        id: "S21.G00.06.006/CCH-11",
        verifier: localite_entreprise,
    },
    ControleNatif {
        id: "S21.G00.11.001/CSL-12",
        verifier: siret_etablissement,
    },
    ControleNatif {
        id: "S21.G00.11.004/CCH-11",
        verifier: adresse_etablissement_exclusive,
    },
    ControleNatif {
        id: "S21.G00.11.005/CCH-11",
        verifier: localite_etablissement,
    },
    ControleNatif {
        id: "S21.G00.11.017/CCH-11",
        verifier: nature_juridique_obligatoire,
    },
    ControleNatif {
        id: "S21.G00.11.019/SIG-11",
        verifier: date_adhesion_tese_cea,
    },
    ControleNatif {
        id: "S21.G00.11.024/CCH-11",
        verifier: sortie_dsn_sans_individu,
    },
    ControleNatif {
        id: "S21.G00.15.001/CCH-11",
        verifier: adhesion_doublon,
    },
    ControleNatif {
        id: "S21.G00.15.001/CCH-13",
        verifier: adhesion_couverte_affiliee,
    },
    ControleNatif {
        id: "S21.G00.15.001/CCH-14",
        verifier: adhesion_non_couverte_sans_affiliation,
    },
    ControleNatif {
        id: "S21.G00.15.005/CCH-11",
        verifier: identifiant_adhesion_unique,
    },
    ControleNatif {
        id: "S21.G00.20.002/CCH-11",
        verifier: entite_dgfip,
    },
    ControleNatif {
        id: "S21.G00.20.002/CCH-12",
        verifier: entite_cnieg_versement,
    },
    ControleNatif {
        id: "S21.G00.20.003/CCH-12",
        verifier: bic_payeur_distinct,
    },
    ControleNatif {
        id: "S21.G00.20.004/CCH-12",
        verifier: iban_payeur_distinct,
    },
    ControleNatif {
        id: "S21.G00.20.004/CSL-11",
        verifier: cle_iban,
    },
    ControleNatif {
        id: "S21.G00.20.005/CCH-13",
        verifier: plafond_dgfip,
    },
    ControleNatif {
        id: "S21.G00.20.007/CCH-11",
        verifier: fin_versement_apres_debut,
    },
    ControleNatif {
        id: "S21.G00.20.007/CCH-13",
        verifier: fin_versement_dans_mois,
    },
    ControleNatif {
        id: "S21.G00.20.010/CCH-12",
        verifier: sepa_iban_obligatoire,
    },
    ControleNatif {
        id: "S21.G00.20.010/CCH-14",
        verifier: dgfip_mode_paiement,
    },
    ControleNatif {
        id: "S21.G00.20.010/SIG-13",
        verifier: sepa_bic_attendu,
    },
    ControleNatif {
        id: "S21.G00.20.010/SIG-14",
        verifier: payeur_distinct_mode_autre,
    },
    ControleNatif {
        id: "S21.G00.20.012/CCH-12",
        verifier: mode_autre_etablissement_payeur,
    },
    ControleNatif {
        id: "S21.G00.20.012/CCH-13",
        verifier: dgfip_sepa_sans_payeur,
    },
    ControleNatif {
        id: "S21.G00.20.012/CCH-14",
        verifier: dgfip_payeur_meme_siren,
    },
    ControleNatif {
        id: "S21.G00.20.013/CCH-11",
        verifier: crm_versement,
    },
    ControleNatif {
        id: "S21.G00.20.014/CCH-11",
        verifier: identifiant_versement_satd,
    },
    ControleNatif {
        id: "S21.G00.22.002/CCH-13",
        verifier: entite_cnieg_bordereau,
    },
    ControleNatif {
        id: "S21.G00.22.004/CCH-11",
        verifier: fin_bordereau_apres_debut,
    },
    ControleNatif {
        id: "S21.G00.22.004/CCH-12",
        verifier: fin_bordereau_dans_mois,
    },
    ControleNatif {
        id: "S21.G00.22.006/CCH-11",
        verifier: crm_bordereau,
    },
    ControleNatif {
        id: "S21.G00.23.006/CCH-11",
        verifier: commune_versement_mobilite,
    },
    ControleNatif {
        id: "S21.G00.23.007/CCH-11",
        verifier: crm_cotisation,
    },
    ControleNatif {
        id: "S21.G00.55.003/CCH-11",
        verifier: composant_affectation_connue,
    },
    ControleNatif {
        id: "S21.G00.55.005/CCH-11",
        verifier: crm_composant,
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

/// Un établissement et son entreprise.
struct Etab<'a> {
    entreprise: &'a Noeud,
    etab: &'a Noeud,
}

impl Etab<'_> {
    /// SIRET de l'établissement d'affectation (SIREN + NIC).
    fn siret(&self) -> Option<String> {
        Some(format!(
            "{}{}",
            self.entreprise.valeur("001")?,
            self.etab.valeur("001")?
        ))
    }
}

/// Tous les établissements (S21.G00.11) avec leur entreprise.
fn etablissements<'a>(ctx: &Contexte<'a>) -> Vec<Etab<'a>> {
    let mut v = Vec::new();
    for entreprise in ctx.occurrences("S21.G00.06") {
        for etab in entreprise.enfants_de("S21.G00.11") {
            v.push(Etab { entreprise, etab });
        }
    }
    v
}

/// Tous les nœuds d'un bloc enfant direct des établissements.
fn enfants_etab<'a>(ctx: &Contexte<'a>, bloc: &str) -> Vec<(Etab<'a>, &'a Noeud)> {
    let mut v = Vec::new();
    for e in etablissements(ctx) {
        let etab = e.etab;
        for n in etab.enfants.iter().filter(|n| n.bloc == bloc) {
            v.push((
                Etab {
                    entreprise: e.entreprise,
                    etab,
                },
                n,
            ));
        }
    }
    v
}

fn adresse_en_conflit(n: &Noeud, postal: &str, pays: &str, distrib: &str) -> bool {
    n.valeur(postal).is_some() && (n.valeur(pays).is_some() || n.valeur(distrib).is_some())
}

fn est_dgfip(v: Option<&str>) -> bool {
    v.is_some_and(|x| x.eq_ignore_ascii_case("DGFIP"))
}

/// Clé de Luhn du SIREN de l'entreprise.
fn siren_entreprise(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.06")
        .into_iter()
        .filter(|n| n.valeur("001").is_some_and(|v| !luhn(v)))
        .map(|n| ligne_de(n, "001"))
        .collect()
}

/// Clé de Luhn du SIRET du siège (SIREN + NIC du siège).
fn siret_siege(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.06")
        .into_iter()
        .filter(|n| match (n.valeur("001"), n.valeur("002")) {
            (Some(s), Some(nic)) => !luhn(&format!("{s}{nic}")),
            _ => false,
        })
        .map(|n| ligne_de(n, "002"))
        .collect()
}

fn adresse_entreprise_exclusive(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.06")
        .into_iter()
        .filter(|n| adresse_en_conflit(n, "005", "010", "011"))
        .map(|n| ligne_de(n, "005"))
        .collect()
}

fn localite_entreprise(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.06")
        .into_iter()
        .filter(|n| n.valeur("005").is_some() && n.valeur("006").is_none())
        .map(|n| ligne_de(n, "005"))
        .collect()
}

/// Clé de Luhn du SIRET de l'établissement.
fn siret_etablissement(ctx: &Contexte<'_>) -> Vec<usize> {
    etablissements(ctx)
        .into_iter()
        .filter(|e| e.etab.valeur("001").is_some() && e.siret().is_some_and(|s| !luhn(&s)))
        .map(|e| ligne_de(e.etab, "001"))
        .collect()
}

fn adresse_etablissement_exclusive(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.11")
        .into_iter()
        .filter(|n| adresse_en_conflit(n, "004", "015", "016"))
        .map(|n| ligne_de(n, "004"))
        .collect()
}

fn localite_etablissement(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.11")
        .into_iter()
        .filter(|n| n.valeur("004").is_some() && n.valeur("005").is_none())
        .map(|n| ligne_de(n, "004"))
        .collect()
}

/// Nature juridique de l'employeur obligatoire si un contrat relève d'une adhésion à
/// l'assurance chômage (types de gestion 03 ou 04).
fn nature_juridique_obligatoire(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.11")
        .into_iter()
        .filter(|e| {
            e.valeur("017").is_none()
                && descendants(e, "S21.G00.40")
                    .iter()
                    .any(|c| matches!(c.valeur("029"), Some("03" | "04")))
        })
        .map(|e| ligne_de(e, "001"))
        .collect()
}

/// Date d'effet d'adhésion TESE/CEA attendue pour un éditeur TESE ou CEA en DSN mensuelle.
fn date_adhesion_tese_cea(ctx: &Contexte<'_>) -> Vec<usize> {
    let editeur = ctx
        .occurrences("S10.G00.00")
        .first()
        .and_then(|n| n.valeur("002"));
    if !matches!(editeur, Some("TESE" | "CEA")) || ctx.nature_declaration() != Some("01") {
        return Vec::new();
    }
    ctx.occurrences("S21.G00.11")
        .into_iter()
        .filter(|e| e.valeur("019").is_none())
        .map(|e| ligne_de(e, "001"))
        .collect()
}

/// Demande de sortie de la DSN réservée aux déclarations sans individu (types 02 et 05).
fn sortie_dsn_sans_individu(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for d in ctx.declarations() {
        if matches!(d.valeur("002"), Some("02" | "05")) {
            continue;
        }
        for e in descendants(d, "S21.G00.11") {
            if e.valeur("024").is_some() {
                out.push(ligne_de(e, "024"));
            }
        }
    }
    out
}

/// Deux adhésions ne partagent pas la même référence de contrat et le même organisme.
fn adhesion_doublon(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut vus = BTreeSet::new();
    let mut out = Vec::new();
    for (_, a) in enfants_etab(ctx, "S21.G00.15") {
        if let (Some(r), Some(o)) = (a.valeur("001"), a.valeur("002"))
            && !vus.insert((r, o))
        {
            out.push(ligne_de(a, "001"));
        }
    }
    out
}

/// Identifiants techniques d'adhésion référencés par les affiliations (S21.G00.70.013).
fn affiliations_de<'a>(ctx: &Contexte<'a>) -> Vec<&'a str> {
    ctx.occurrences("S21.G00.70")
        .into_iter()
        .filter_map(|a| a.valeur("013"))
        .collect()
}

/// Vrai s'il existe un contrat de mission ou intérimaire (natures 03 et 08).
fn contrat_interim(ctx: &Contexte<'_>) -> bool {
    ctx.occurrences("S21.G00.40")
        .iter()
        .any(|c| matches!(c.valeur("007"), Some("03" | "08")))
}

/// Adhésion avec personnel couvert : référencée par au moins une affiliation.
fn adhesion_couverte_affiliee(ctx: &Contexte<'_>) -> Vec<usize> {
    if contrat_interim(ctx) {
        return Vec::new();
    }
    let affiliees = affiliations_de(ctx);
    enfants_etab(ctx, "S21.G00.15")
        .into_iter()
        .map(|(_, a)| a)
        .filter(|a| {
            a.valeur("004") == Some("01")
                && a.valeur("005").is_some_and(|i| !affiliees.contains(&i))
        })
        .map(|a| ligne_de(a, "001"))
        .collect()
}

/// Adhésion sans personnel couvert : aucune affiliation ne la référence.
fn adhesion_non_couverte_sans_affiliation(ctx: &Contexte<'_>) -> Vec<usize> {
    if contrat_interim(ctx) {
        return Vec::new();
    }
    let affiliees = affiliations_de(ctx);
    enfants_etab(ctx, "S21.G00.15")
        .into_iter()
        .map(|(_, a)| a)
        .filter(|a| {
            a.valeur("004") == Some("02") && a.valeur("005").is_some_and(|i| affiliees.contains(&i))
        })
        .map(|a| ligne_de(a, "001"))
        .collect()
}

/// L'identifiant technique d'adhésion est unique dans la déclaration.
fn identifiant_adhesion_unique(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut vus = BTreeSet::new();
    let mut out = Vec::new();
    for a in ctx.occurrences("S21.G00.15") {
        if let Some(i) = a.valeur("005")
            && !vus.insert(i)
        {
            out.push(ligne_de(a, "005"));
        }
    }
    out
}

/// Versement à la DGFIP : entité d'affectation DGFIP_PAS ou DGFIP_SATD.
fn entite_dgfip(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants_etab(ctx, "S21.G00.20")
        .into_iter()
        .map(|(_, v)| v)
        .filter(|v| {
            est_dgfip(v.valeur("001"))
                && !matches!(v.valeur("002"), Some("DGFIP_PAS" | "DGFIP_SATD"))
        })
        .map(|v| ligne_de(v, "001"))
        .collect()
}

fn entite_cnieg(v: Option<&str>) -> bool {
    matches!(v, Some("CNIEG_COT_RS" | "CNIEG_COT_POOL" | "CNIEG_COT_RDC"))
}

/// Au moins un contrat relève du régime de base vieillesse des industries électriques et
/// gazières (code 147).
fn regime_cnieg(ctx: &Contexte<'_>) -> bool {
    ctx.occurrences("S21.G00.40")
        .iter()
        .any(|c| c.valeur("020") == Some("147"))
}

fn entite_cnieg_versement(ctx: &Contexte<'_>) -> Vec<usize> {
    if regime_cnieg(ctx) {
        return Vec::new();
    }
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| entite_cnieg(v.valeur("002")))
        .map(|v| ligne_de(v, "002"))
        .collect()
}

fn entite_cnieg_bordereau(ctx: &Contexte<'_>) -> Vec<usize> {
    if regime_cnieg(ctx) {
        return Vec::new();
    }
    ctx.occurrences("S21.G00.22")
        .into_iter()
        .filter(|v| entite_cnieg(v.valeur("002")))
        .map(|v| ligne_de(v, "002"))
        .collect()
}

/// Versements dont le SIRET payeur est renseigné et diffère de l'établissement d'affectation.
fn versements_autre_payeur<'a>(ctx: &Contexte<'a>) -> Vec<&'a Noeud> {
    enfants_etab(ctx, "S21.G00.20")
        .into_iter()
        .filter(|(e, v)| {
            v.valeur("012")
                .is_some_and(|p| e.siret().is_none_or(|s| s != p))
        })
        .map(|(_, v)| v)
        .collect()
}

fn bic_payeur_distinct(ctx: &Contexte<'_>) -> Vec<usize> {
    versements_autre_payeur(ctx)
        .into_iter()
        .filter(|v| v.valeur("003").is_some())
        .map(|v| ligne_de(v, "003"))
        .collect()
}

fn iban_payeur_distinct(ctx: &Contexte<'_>) -> Vec<usize> {
    versements_autre_payeur(ctx)
        .into_iter()
        .filter(|v| v.valeur("004").is_some())
        .map(|v| ligne_de(v, "004"))
        .collect()
}

/// Clé de contrôle d'un IBAN (modulo 97 après déplacement des quatre premiers caractères).
fn iban_valide(iban: &str) -> bool {
    if iban.len() < 5 || !iban.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return false;
    }
    let (tete, queue) = iban.split_at(4);
    let mut reste: u32 = 0;
    for b in queue.bytes().chain(tete.bytes()) {
        let chiffres = match b {
            b'0'..=b'9' => u32::from(b.saturating_sub(b'0')),
            b'A'..=b'Z' => u32::from(b.saturating_sub(b'A')).saturating_add(10),
            b'a'..=b'z' => u32::from(b.saturating_sub(b'a')).saturating_add(10),
            _ => return false,
        };
        let facteur: u32 = if chiffres >= 10 { 100 } else { 10 };
        reste = reste
            .saturating_mul(facteur)
            .saturating_add(chiffres)
            .checked_rem(97)
            .unwrap_or(0);
    }
    reste == 1
}

fn cle_iban(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| v.valeur("004").is_some_and(|i| !iban_valide(i)))
        .map(|v| ligne_de(v, "004"))
        .collect()
}

/// Versement à la DGFIP : montant plafonné à 999 999 999,00.
fn plafond_dgfip(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| {
            est_dgfip(v.valeur("001"))
                && v.valeur("005")
                    .and_then(centimes)
                    .is_some_and(|m| m > ctx.norme.constantes().montant_max_versement_dgfip)
        })
        .map(|v| ligne_de(v, "005"))
        .collect()
}

fn fin_versement_apres_debut(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| match (date_de(v, "006"), date_de(v, "007")) {
            (Some(d), Some(f)) => f < d,
            _ => false,
        })
        .map(|v| ligne_de(v, "007"))
        .collect()
}

fn fin_versement_dans_mois(ctx: &Contexte<'_>) -> Vec<usize> {
    let Some(fin_mois) = ctx.fin_mois_principal() else {
        return Vec::new();
    };
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| date_de(v, "007").is_some_and(|f| f > fin_mois))
        .map(|v| ligne_de(v, "007"))
        .collect()
}

/// Prélèvement SEPA (05) : IBAN obligatoire.
fn sepa_iban_obligatoire(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| v.valeur("010") == Some("05") && v.valeur("004").is_none())
        .map(|v| ligne_de(v, "010"))
        .collect()
}

/// Versement à la DGFIP : mode de paiement SEPA (05) ou autre établissement (06).
fn dgfip_mode_paiement(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| {
            est_dgfip(v.valeur("001")) && v.valeur("010").is_some_and(|m| !matches!(m, "05" | "06"))
        })
        .map(|v| ligne_de(v, "010"))
        .collect()
}

/// Prélèvement SEPA (05) : BIC attendu.
fn sepa_bic_attendu(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| v.valeur("010") == Some("05") && v.valeur("003").is_none())
        .map(|v| ligne_de(v, "010"))
        .collect()
}

/// SIRET payeur différent de l'établissement : mode « autre établissement » (06).
fn payeur_distinct_mode_autre(ctx: &Contexte<'_>) -> Vec<usize> {
    versements_autre_payeur(ctx)
        .into_iter()
        .filter(|v| v.valeur("010").is_some_and(|m| m != "06"))
        .map(|v| ligne_de(v, "010"))
        .collect()
}

/// Mode « autre établissement » (06) : SIRET payeur présent et différent de l'établissement.
fn mode_autre_etablissement_payeur(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants_etab(ctx, "S21.G00.20")
        .into_iter()
        .filter(|(e, v)| {
            v.valeur("010") == Some("06")
                && !v
                    .valeur("012")
                    .is_some_and(|p| e.siret().is_none_or(|s| s != p))
        })
        .map(|(_, v)| ligne_de(v, "010"))
        .collect()
}

/// DGFIP en prélèvement SEPA : pas de SIRET payeur.
fn dgfip_sepa_sans_payeur(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| {
            est_dgfip(v.valeur("001")) && v.valeur("010") == Some("05") && v.valeur("012").is_some()
        })
        .map(|v| ligne_de(v, "012"))
        .collect()
}

/// DGFIP : le SIRET payeur a le même SIREN que l'entreprise déclarée.
fn dgfip_payeur_meme_siren(ctx: &Contexte<'_>) -> Vec<usize> {
    enfants_etab(ctx, "S21.G00.20")
        .into_iter()
        .filter(|(e, v)| {
            est_dgfip(v.valeur("001"))
                && match (v.valeur("012"), e.entreprise.valeur("001")) {
                    (Some(p), Some(siren)) => p.get(0..9) != Some(siren),
                    _ => false,
                }
        })
        .map(|(_, v)| ligne_de(v, "012"))
        .collect()
}

/// Un identifiant de CRM n'est admis que pour une période de rattachement antérieure au mois
/// principal : la fin de période précède le premier jour du mois principal.
fn crm_admis(ctx: &Contexte<'_>, n: &Noeud, fin_periode: &str) -> Option<bool> {
    let debut_mois = ctx.mois_principal()?;
    Some(date_de(n, fin_periode)? < debut_mois)
}

fn crm_versement(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| v.valeur("013").is_some() && crm_admis(ctx, v, "007") == Some(false))
        .map(|v| ligne_de(v, "013"))
        .collect()
}

fn crm_bordereau(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.22")
        .into_iter()
        .filter(|b| b.valeur("006").is_some() && crm_admis(ctx, b, "004") == Some(false))
        .map(|b| ligne_de(b, "006"))
        .collect()
}

fn crm_cotisation(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for b in ctx.occurrences("S21.G00.22") {
        for c in b.enfants_de("S21.G00.23") {
            if c.valeur("007").is_some() && crm_admis(ctx, b, "004") == Some(false) {
                out.push(ligne_de(c, "007"));
            }
        }
    }
    out
}

fn crm_composant(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for v in ctx.occurrences("S21.G00.20") {
        for c in v.enfants_de("S21.G00.55") {
            if c.valeur("005").is_some() && crm_admis(ctx, v, "007") == Some(false) {
                out.push(ligne_de(c, "005"));
            }
        }
    }
    out
}

/// Versement à l'entité SATD : identifiant du versement obligatoire.
fn identifiant_versement_satd(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.20")
        .into_iter()
        .filter(|v| v.valeur("002") == Some("DGFIP_SATD") && v.valeur("014").is_none())
        .map(|v| ligne_de(v, "002"))
        .collect()
}

fn fin_bordereau_apres_debut(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.22")
        .into_iter()
        .filter(|v| match (date_de(v, "003"), date_de(v, "004")) {
            (Some(d), Some(f)) => f < d,
            _ => false,
        })
        .map(|v| ligne_de(v, "004"))
        .collect()
}

fn fin_bordereau_dans_mois(ctx: &Contexte<'_>) -> Vec<usize> {
    let Some(fin_mois) = ctx.fin_mois_principal() else {
        return Vec::new();
    };
    ctx.occurrences("S21.G00.22")
        .into_iter()
        .filter(|v| date_de(v, "004").is_some_and(|f| f > fin_mois))
        .map(|v| ligne_de(v, "004"))
        .collect()
}

/// Code INSEE de la commune obligatoire pour les codes de cotisation du versement mobilité.
fn commune_versement_mobilite(ctx: &Contexte<'_>) -> Vec<usize> {
    ctx.occurrences("S21.G00.23")
        .into_iter()
        .filter(|c| {
            matches!(
                c.valeur("001"),
                Some("820" | "822" | "900" | "901" | "911" | "917" | "921" | "927")
            ) && c.valeur("006").is_none()
        })
        .map(|c| ligne_de(c, "001"))
        .collect()
}

/// Le code d'affectation d'un composant est une référence de contrat d'une adhésion du même
/// organisme et du même délégataire de gestion.
fn composant_affectation_connue(ctx: &Contexte<'_>) -> Vec<usize> {
    let adhesions = ctx.occurrences("S21.G00.15");
    let mut out = Vec::new();
    for v in ctx.occurrences("S21.G00.20") {
        for c in v.enfants_de("S21.G00.55") {
            let Some(code) = c.valeur("003") else {
                continue;
            };
            let connu = adhesions.iter().any(|a| {
                a.valeur("001") == Some(code)
                    && a.valeur("002") == v.valeur("001")
                    && a.valeur("003") == v.valeur("008")
            });
            if !connu {
                out.push(ligne_de(c, "003"));
            }
        }
    }
    out
}
