//! Amorçage de la démonstration sur PostgreSQL (`libre-paie stockage amorcer-demo`, appelé par
//! `just demo-pg`) : les dossiers fictifs de la démonstration en mémoire sont recréés **par le
//! dépôt PostgreSQL**, avec les mêmes règles que la saisie (dossier, contrats de protection
//! sociale, établissements, salariés et leurs fiches chiffrées, paramétrage et comptes de congés),
//! pour qu'un essai sur PostgreSQL montre les mêmes écrans que `just demo`.
//!
//! Données entièrement fictives (`demo/`), écrites au nom du gestionnaire de démonstration ; le
//! NIR de chaque salarié est un NIR fictif de département 99 (aucun registre public des NIR). Les
//! données déclaratives DSN ne sont pas amorcées (pas de forme stockable : elles ne se saisissent
//! pas encore sur PostgreSQL). Refus si le cabinet a déjà des dossiers (pas de double amorçage).

use std::collections::BTreeMap;

use super::depot::{
    CompteConges, Cycle, Depot, ErreurDepot, IdentiteSaisie, ResultatDepot, SaisieDossier,
    SaisieEtablissement, SaisieSalarie, Tenant,
};
use super::memoire::DonneesCabinet;
use super::postgres::DepotPostgres;

fn refuse(motif: impl Into<String>) -> ErreurDepot {
    ErreurDepot::Refuse {
        motif: motif.into(),
    }
}

/// NIR fictif valide (clé calculée) : homme, né en janvier 1980 à l'étranger (département 99),
/// pays 999, numéro d'ordre `rang`.
fn nir_fictif(rang: u64) -> String {
    let corps = format!("{PREFIXE_NIR_FICTIF}{:03}", rang % ORDRES_NIR);
    let n: u64 = corps.parse().unwrap_or_default();
    let cle = MODULE_CLE_NIR.saturating_sub(n % MODULE_CLE_NIR);
    format!("{corps}{cle:02}")
}

/// Début de NIR fictif : sexe 1, né en 1980, janvier, département 99 (étranger), pays 999.
const PREFIXE_NIR_FICTIF: &str = "1800199999";
/// Numéros d'ordre sur trois chiffres ; module de la clé du NIR (format de l'INSEE).
const ORDRES_NIR: u64 = 1000;
const MODULE_CLE_NIR: u64 = 97;

/// « NOM Prénoms » → (nom, prénoms) : les mots en capitales forment le nom.
fn identite(nom_affiche: &str, rang: u64) -> IdentiteSaisie {
    let mots: Vec<&str> = nom_affiche.split_whitespace().collect();
    let coupe = mots
        .iter()
        .position(|m| m.chars().any(char::is_lowercase))
        .unwrap_or(mots.len());
    let (nom, prenoms) = mots.split_at(coupe.max(1).min(mots.len()));
    IdentiteSaisie {
        nom: nom.join(" "),
        prenoms: if prenoms.is_empty() {
            "(fictif)".to_owned()
        } else {
            prenoms.join(" ")
        },
        nir: nir_fictif(rang),
    }
}

/// « Position 2.1, coefficient 115 » → (« 2.1 », 115).
fn classification(texte: &str) -> Option<(String, u16)> {
    let reste = texte.strip_prefix("Position ")?;
    let (position, coefficient) = reste.split_once(", coefficient ")?;
    Some((position.to_owned(), coefficient.trim().parse().ok()?))
}

/// Recrée les dossiers de `donnees` dans le stockage, au nom de `t`.
pub(crate) async fn amorcer(
    depot: &DepotPostgres,
    t: &Tenant,
    donnees: &DonneesCabinet,
) -> ResultatDepot<usize> {
    if !depot.dossiers(t).await?.is_empty() {
        return Err(refuse(
            "le cabinet a déjà des dossiers : démonstration déjà amorcée",
        ));
    }
    let mut rang = 0_u64;
    for (dossier, salaries) in &donnees.dossiers {
        let Some(premier) = salaries.first() else {
            continue;
        };
        let code = depot
            .creer_dossier(
                t,
                &SaisieDossier {
                    raison_sociale: dossier.raison_sociale.clone(),
                    siren: dossier.siren.clone(),
                    adresse: dossier.adresse.clone(),
                    convention: dossier.convention.clone(),
                    periode: dossier.periode,
                    paie: premier.entrees.dossier.clone(),
                },
            )
            .await?;
        if let Some(c) = &dossier.contrats_psc {
            depot.enregistrer_contrats_psc(t, &code, c).await?;
        }
        let mut etabs = BTreeMap::new();
        for e in &dossier.etablissements {
            let Some(s) = salaries.iter().find(|s| s.etablissement == e.code) else {
                continue;
            };
            let nouveau = depot
                .creer_etablissement(
                    t,
                    &code,
                    &SaisieEtablissement {
                        siret: e.siret.clone(),
                        nom: e.nom.clone(),
                        naf: e.naf.clone(),
                        commune: e.commune.clone(),
                        paie: s.entrees.etablissement.clone(),
                        at_mp: e.at_mp.clone(),
                        at_mp_source: e.at_mp_source.clone(),
                    },
                )
                .await?;
            etabs.insert(e.code.clone(), nouveau);
        }
        let mut codes = BTreeMap::new();
        for s in salaries {
            rang = rang.saturating_add(1);
            let (position, coefficient) = s
                .classification
                .as_deref()
                .and_then(classification)
                .ok_or_else(|| refuse(format!("classification illisible : {}", s.code)))?;
            let etablissement = etabs
                .get(&s.etablissement)
                .cloned()
                .ok_or_else(|| refuse(format!("établissement inconnu : {}", s.code)))?;
            let nouveau = depot
                .creer_salarie(
                    t,
                    &code,
                    &identite(&s.nom, rang),
                    &SaisieSalarie {
                        matricule: s.matricule.clone(),
                        emploi: s.emploi.clone(),
                        position,
                        coefficient,
                        etablissement,
                        salarie: s.entrees.salarie.clone(),
                        contrat: s.entrees.contrat.clone(),
                        variables: s.entrees.variables.clone(),
                        cumuls: s.entrees.cumuls.clone(),
                        connu_a: s.connu_a,
                    },
                )
                .await?;
            if s.variables_confirmees {
                depot.confirmer_variables(t, &code, &nouveau).await?;
            }
            codes.insert(s.code.clone(), nouveau);
        }
        if let Some(p) = donnees.conges.get(&dossier.code) {
            depot.amorcer_parametrage_conges(t, &code, p).await?;
        }
        for ((d, s), compte) in &donnees.comptes {
            if d != &dossier.code {
                continue;
            }
            let Some(nouveau) = codes.get(s) else {
                continue;
            };
            depot
                .enregistrer_compte_conges(
                    t,
                    &code,
                    nouveau,
                    CompteConges {
                        version: 0,
                        ..compte.clone()
                    },
                )
                .await?;
        }
        if dossier.cycle == Cycle::Calcule {
            depot.changer_cycle(t, &code, Cycle::Calcule).await?;
        }
    }
    Ok(donnees.dossiers.len())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn identites_et_classifications_de_la_demonstration() {
        let i = identite("TEST Chloé", 3);
        assert_eq!((i.nom.as_str(), i.prenoms.as_str()), ("TEST", "Chloé"));
        assert!(crate::serveur::saisie::nir_valide(&i.nir));
        assert_ne!(nir_fictif(1), nir_fictif(2));
        assert_eq!(
            classification("Position 2.1, coefficient 115"),
            Some(("2.1".to_owned(), 115))
        );
        assert_eq!(classification("Cadre"), None);
        // Chaque salarié de la démonstration a une classification lisible.
        for (_, salaries) in &crate::serveur::tests::cabinet().dossiers {
            for s in salaries {
                assert!(
                    s.classification
                        .as_deref()
                        .and_then(classification)
                        .is_some(),
                    "{}",
                    s.code
                );
            }
        }
    }
}
