//! Justification systématique (revue du moteur, point 3) : pour chaque ligne de chaque
//! bulletin de référence, la position citée est celle de la définition de la variable qui
//! produit le montant, vérifiée en relisant `regles/`. La table attendue est écrite ici,
//! indépendamment du moteur.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use paie_moteur::Origine;

/// Origine attendue d'une rubrique : `None` pour une étape du moteur, sinon (fichier, champ
/// d'application, variable qui produit le montant).
fn attendu(rubrique: &str) -> Option<(&'static str, &'static str, String)> {
    const COT: &str = "regles/legal/cotisations.catala_fr";
    let moteur = [
        "salaire_base",
        "absence_",
        "heures_supplementaires_",
        "prime_",
    ];
    if moteur.iter().any(|p| rubrique.starts_with(p)) {
        return None;
    }
    Some(match rubrique {
        "indemnite_conges_payes" | "indemnite_compensatrice_conges_payes" => (
            "regles/conges/conges_payes.catala_fr",
            "IndemniteConges",
            "indemnite".to_owned(),
        ),
        "maintien_maladie" => (
            "regles/syntec/syntec_maintien_maladie.catala_fr",
            "MaintienSalaire",
            "indemnite_complementaire".to_owned(),
        ),
        "rgdu_urssaf" => (
            "regles/legal/rgdu.catala_fr",
            "VentilationRgdu",
            "part_urssaf".to_owned(),
        ),
        "rgdu_retraite_complementaire" => (
            "regles/legal/rgdu.catala_fr",
            "VentilationRgdu",
            "part_retraite_complementaire".to_owned(),
        ),
        "reduction_salariale_heures_supplementaires" => (
            "regles/legal/heures_supplementaires.catala_fr",
            "ReductionSalariale",
            "reduction".to_owned(),
        ),
        "deduction_patronale_heures_supplementaires" => (
            "regles/legal/heures_supplementaires.catala_fr",
            "DeductionPatronale",
            "deduction".to_owned(),
        ),
        "prevoyance_t1" | "prevoyance_t2" | "frais_sante" | "forfait_social" => (
            "regles/legal/protection_sociale.catala_fr",
            "ProtectionSocialeComplementaire",
            match rubrique {
                "prevoyance_t1" => "prevoyance_tranche_1",
                "prevoyance_t2" => "prevoyance_tranche_2",
                "frais_sante" => "total_sante",
                _ => "forfait_social",
            }
            .to_owned(),
        ),
        "maladie"
        | "vieillesse_plafonnee"
        | "vieillesse_deplafonnee"
        | "allocations_familiales"
        | "accidents_du_travail"
        | "csa"
        | "fnal"
        | "chomage"
        | "ags"
        | "dialogue_social"
        | "versement_mobilite"
        | "retraite_t1"
        | "retraite_t2"
        | "ceg_t1"
        | "ceg_t2"
        | "cet"
        | "apec"
        | "csg_deductible"
        | "csg_non_deductible"
        | "crds" => (COT, "CotisationsLegales", rubrique.to_owned()),
        autre => panic!("rubrique sans justification attendue : {autre}"),
    })
}

/// Vérifie dans le texte que `ligne` est `définition <variable>` dans le bloc du champ
/// d'application `scope`.
fn verifie_position(fichier: &str, scope: &str, variable: &str, ligne: usize) {
    let texte = std::fs::read_to_string(commun::racine().join(fichier)).unwrap();
    let lignes: Vec<&str> = texte.lines().collect();
    let l = lignes[ligne - 1].trim_start();
    let nom = l
        .strip_prefix("définition ")
        .and_then(|r| r.split_whitespace().next());
    assert_eq!(nom, Some(variable), "{fichier}:{ligne} : {l:?}");
    let entete = lignes[..ligne]
        .iter()
        .rev()
        .find(|x| x.starts_with("champ d'application ") || x.starts_with("déclaration "))
        .unwrap();
    assert_eq!(
        *entete,
        format!("champ d'application {scope}:"),
        "{fichier}:{ligne} n'est pas dans {scope}"
    );
}

#[test]
fn chaque_ligne_cite_la_definition_de_sa_variable() {
    let referentiel = commun::referentiel_golden();
    let mut lignes_vues = 0;
    let mut rubriques = std::collections::BTreeSet::new();
    for nom in commun::noms_des_cas() {
        let cas = commun::lire_cas(&nom);
        let Ok(b) = commun::calcule(&referentiel, &cas.entrees, cas.connu_a, &cas.at_mp) else {
            continue;
        };
        for l in &b.lignes {
            lignes_vues += 1;
            rubriques.insert(l.rubrique.clone());
            match (attendu(&l.rubrique), &l.justification.origine) {
                (None, Origine::Moteur(_)) => {}
                (Some((fichier, scope, variable)), Origine::Regle(r)) => {
                    assert_eq!(
                        (r.fichier, r.scope, r.variable),
                        (fichier, scope, variable.as_str()),
                        "{nom} : {}",
                        l.rubrique
                    );
                    verifie_position(fichier, scope, &variable, r.ligne);
                    let mut tries = l.justification.parametres.clone();
                    tries.sort();
                    tries.dedup();
                    assert_eq!(
                        tries, l.justification.parametres,
                        "{} : paramètres non triés",
                        l.rubrique
                    );
                }
                (a, o) => panic!("{nom} : {} : attendu {a:?}, obtenu {o:?}", l.rubrique),
            }
        }
        let n = &b.justification_nets;
        if let Origine::Regle(r) = &n.origine {
            verifie_position(r.fichier, r.scope, r.variable, r.ligne);
        }
        if let Origine::Regle(r) = &b.pas.justification.origine {
            verifie_position(r.fichier, r.scope, r.variable, r.ligne);
        }
    }
    // Les cas couvrent les lignes propres à la RGDU, aux heures, aux congés et au maintien.
    for r in [
        "rgdu_urssaf",
        "rgdu_retraite_complementaire",
        "reduction_salariale_heures_supplementaires",
        "deduction_patronale_heures_supplementaires",
        "indemnite_conges_payes",
        "indemnite_compensatrice_conges_payes",
        "maintien_maladie",
        "retraite_t2",
        "apec",
    ] {
        assert!(
            rubriques.contains(r),
            "rubrique non couverte par les cas : {r}"
        );
    }
    assert!(lignes_vues > 100);
}
