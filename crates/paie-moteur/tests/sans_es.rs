//! Le calcul n'écrit rien (revue du moteur, point 2) : une assertion Catala qui échoue ne met
//! aucune valeur de paie sur la sortie d'erreur. Le test relance son propre exécutable et lit la
//! sortie d'erreur du processus enfant.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::print_stderr
)]

mod commun;

use std::process::Command;

use paie_regles::nets::{NetsIn, nets, nets__trace};
use paie_regles::runtime::{PuitsSortieErreur, money_of_cents_i64};

const ENFANT: &str = "LIBRE_PAIE_TEST_ENFANT";

fn entrees_nets() -> NetsIn {
    let m = money_of_cents_i64;
    NetsIn {
        remuneration_brute_in: m(100_000),
        cotisations_salariales_in: m(20_000),
        cotisations_salariales_facultatives_in: m(0),
        cotisations_salariales_non_deductibles_in: m(0),
        reduction_salariale_heures_supplementaires_in: m(0),
        csg_deductible_in: m(0),
        csg_non_deductible_in: m(0),
        crds_in: m(0),
        sommes_brutes_hors_remuneration_in: m(0),
        part_patronale_frais_de_sante_in: m(0),
        heures_supplementaires_exonerees_impot_in: m(0),
        salaire_apprenti_exonere_impot_in: m(0),
        prelevement_a_la_source_in: m(0),
        versements_non_soumis_in: m(0),
        // Retenue supérieure au net : l'assertion `net_a_payer >= 0 €` de `Nets` échoue.
        autres_retenues_in: m(90_000),
    }
}

/// Code exécuté dans le processus enfant, selon le mode demandé.
fn enfant(mode: &str) {
    match mode {
        "moteur" => {
            let referentiel = commun::referentiel_golden();
            let mut cas = commun::lire_cas("02-etam-35h-au-smic");
            cas.entrees.variables.autres_retenues = paie_types::Montant::depuis_centimes(500_000);
            let r = commun::calcule(&referentiel, &cas.entrees, cas.connu_a, &cas.at_mp);
            assert!(
                matches!(
                    r,
                    Err(paie_moteur::ErreurCalcul::Regle { scope: "Nets", .. })
                ),
                "assertion de Nets attendue"
            );
        }
        "regle_muette" => assert!(nets(entrees_nets()).is_err()),
        "regle_tracee" => assert!(nets__trace(entrees_nets(), &PuitsSortieErreur).is_err()),
        autre => panic!("mode inconnu {autre}"),
    }
}

fn stderr_enfant(mode: &str) -> String {
    let sortie = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "processus_enfant",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(ENFANT, mode)
        .output()
        .unwrap();
    assert!(sortie.status.success(), "enfant {mode} : {sortie:?}");
    String::from_utf8(sortie.stderr).unwrap()
}

/// Point d'entrée du processus enfant ; sans la variable d'environnement, ne fait rien.
#[test]
fn processus_enfant() {
    if let Ok(mode) = std::env::var(ENFANT) {
        enfant(&mode);
    }
}

#[test]
fn aucune_ecriture_sur_stderr_quand_une_assertion_catala_echoue() {
    assert_eq!(
        stderr_enfant("moteur").trim(),
        "",
        "le moteur a écrit sur stderr"
    );
    assert_eq!(
        stderr_enfant("regle_muette").trim(),
        "",
        "la règle a écrit sur stderr"
    );
    // Contrôle positif : le même échec, avec un puits explicite, écrit bien ses traces, donc la
    // capture fonctionne.
    let trace = stderr_enfant("regle_tracee");
    assert!(
        trace.contains("net_a_payer"),
        "trace attendue, obtenu {trace:?}"
    );
}
