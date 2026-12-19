//! Propriété : la résolution bitemporelle concorde avec un modèle naïf, écrit indépendamment.
#![allow(clippy::expect_used, clippy::panic, clippy::arithmetic_side_effects)] // oracle de test sur des plages bornées

mod common;

use common::*;
use paie_referentiel::{Cle, ErreurResolution, SansSurcharges};
use proptest::prelude::*;
use time::{Date, Month, OffsetDateTime, Time, UtcOffset};

/// Résultat attendu d'une lecture.
#[derive(Debug, PartialEq, Eq)]
enum Attendu {
    Valeur(String),
    Absente,
    Annulee,
}

/// Une valeur générée : jours de début et de fin d'effet de janvier 2027, rang de saisie.
#[derive(Debug, Clone)]
struct Spec {
    debut: u32,
    fin: Option<u32>,
    rang: u32,
}

/// Demi-heures écoulées depuis le 2026-12-18 00:00 UTC, écrites `hh:00` ou `hh:30`.
fn horodatage(demi_heures: u32) -> String {
    format!(
        "2026-12-18T{:02}:{:02}:00Z",
        demi_heures / 2,
        (demi_heures % 2) * 30
    )
}

fn instant(demi_heures: u32) -> OffsetDateTime {
    let heure = Time::from_hms(
        u8::try_from(demi_heures / 2).expect("heure"),
        u8::try_from((demi_heures % 2) * 30).expect("minute"),
        0,
    )
    .expect("heure valide");
    Date::from_calendar_date(2026, Month::December, 18)
        .expect("date")
        .with_time(heure)
        .assume_offset(UtcOffset::UTC)
}

/// Modèle naïf : on parcourt tout, sans trier ni indexer.
fn modele(specs: &[Spec], annulations: &[(usize, u32)], jour: u32, connu: u32) -> Attendu {
    let mut meilleure: Option<(u32, usize)> = None;
    let mut annulee = false;
    for (i, s) in specs.iter().enumerate() {
        let couvre = s.debut <= jour && s.fin.is_none_or(|f| jour <= f);
        let saisi = s.rang * 2;
        if !(couvre && saisi <= connu) {
            continue;
        }
        if annulations
            .iter()
            .any(|(cible, k)| cible % specs.len() == i && *k <= connu)
        {
            annulee = true;
        } else if meilleure.is_none_or(|(m, _)| saisi > m) {
            meilleure = Some((saisi, i));
        }
    }
    match (meilleure, annulee) {
        (Some((_, i)), _) => Attendu::Valeur(format!("v{i}")),
        (None, true) => Attendu::Annulee,
        (None, false) => Attendu::Absente,
    }
}

fn fichier(specs: &[Spec], annulations: &[(usize, u32)]) -> String {
    let mut s = entete_simple();
    for (i, sp) in specs.iter().enumerate() {
        let fin = sp.fin.map(|f| format!("2027-01-{f:02}"));
        s += &valeur(&Val {
            id: &format!("v{i}"),
            debut: &format!("2027-01-{:02}", sp.debut),
            fin: fin.as_deref(),
            saisi: &horodatage(sp.rang * 2),
            val: &format!("valeur = \"{i}\""),
            ..VAL
        });
    }
    for (k, (cible, quand)) in annulations.iter().enumerate() {
        s += &format!(
            "\n[[valeur]]\nid = \"a{k}\"\nannule = \"v{}\"\nsaisi_le = {}\nsaisi_par = \"agent:test\"\n[valeur.source]\nreference = \"Motif\"\nurl = \"https://exemple.invalid/\"\nconsulte_le = 2026-12-19\n",
            cible % specs.len(),
            horodatage(*quand)
        );
    }
    s
}

fn specs() -> impl Strategy<Value = Vec<Spec>> {
    (
        prop::collection::vec((1u32..=20, prop::option::of(0u32..=10)), 1..=6),
        Just((0u32..6).collect::<Vec<_>>()).prop_shuffle(),
    )
        .prop_map(|(bruts, rangs)| {
            bruts
                .into_iter()
                .zip(rangs)
                .map(|((debut, longueur), rang)| Spec {
                    debut,
                    fin: longueur.map(|l| debut.saturating_add(l).min(28)),
                    rang,
                })
                .collect()
        })
}

proptest! {
    #[test]
    fn resolution_bitemporelle_conforme_au_modele_naif(
        specs in specs(),
        annulations in prop::collection::vec((0usize..6, 0u32..28), 0..=3),
        jour in 1u32..=28,
        connu in 0u32..28,
    ) {
        let r = ok(&[("divers/essai.toml", fichier(&specs, &annulations))]);
        let date = Date::from_calendar_date(2027, Month::January, u8::try_from(jour).expect("jour"))
            .expect("date");
        let reel = match r.resoudre("essai", &Cle::default(), date, instant(connu), &SansSurcharges) {
            Ok(v) => Attendu::Valeur(v.valeur.id),
            Err(ErreurResolution::ValeurAbsente { .. }) => Attendu::Absente,
            Err(ErreurResolution::ValeurAnnulee { .. }) => Attendu::Annulee,
            Err(e) => return Err(TestCaseError::fail(format!("erreur inattendue : {e}"))),
        };
        prop_assert_eq!(reel, modele(&specs, &annulations, jour, connu));
    }

    /// La valeur retenue ne dépend pas de l'ordre des entrées dans le fichier.
    #[test]
    fn resolution_independante_de_l_ordre_du_fichier(
        specs in specs(),
        jour in 1u32..=28,
        connu in 0u32..28,
    ) {
        let date = Date::from_calendar_date(2027, Month::January, u8::try_from(jour).expect("jour"))
            .expect("date");
        let lis = |s: &[Spec]| {
            let r = ok(&[("divers/essai.toml", fichier(s, &[]))]);
            r.resoudre("essai", &Cle::default(), date, instant(connu), &SansSurcharges)
                .map(|v| v.valeur.cle.to_string() + &v.valeur.saisi_le.to_string())
                .map_err(|e| std::mem::discriminant(&e))
        };
        let mut inverse = specs.clone();
        inverse.reverse();
        // Les identifiants suivent la position : on compare donc l'instant de saisie retenu.
        prop_assert_eq!(lis(&specs), lis(&inverse));
    }
}
