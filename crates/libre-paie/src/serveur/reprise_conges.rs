//! Reprise des congés validés dans le bulletin : la bordure transforme le compte de congés d'un
//! salarié en variables du moteur, ou refuse le calcul avec un motif.
//!
//! Fonction pure : compte, paramétrage, salarié et référentiel arrivent en paramètres. Aucune
//! règle ici : les jours pris, les jours de droit et l'indemnité viennent de `paie-conges` (règle
//! Catala `IndemniteConges`), le maintien de `paie_conges::maintien_au_prorata`, les paramètres du
//! référentiel. Le serveur ne fait que vérifier que le cas est couvert, lire et assembler.
//!
//! **Cas couvert** (tout autre cas refuse le calcul du salarié, avec son motif) :
//! - des congés payés validés, une seule demande dans le mois, aucun autre congé validé ;
//! - un compteur complet sur la période de référence du congé (aucune acquisition refusée non
//!   régularisée sur cette période : sinon ses jours de droit sont faux ; les autres périodes
//!   ne comptent pas) ;
//! - pris sur une seule période de référence, **close** avant le mois de paie, dont les
//!   rémunérations de référence sont complètes (reprise et clôtures mensuelles) ;
//! - dossier en jours ouvrés dont le calendrier des fériés chômés de l'année est déclaré ;
//! - salarié à temps plein (horaire réparti également sur les jours ouvrés du mois) ou au forfait
//!   en jours dont les unités du mois sont les jours ouvrés du mois ; aucune autre absence, aucun
//!   arrêt, aucune indemnité compensatrice, aucun congé déjà saisi dans les variables.

use std::collections::BTreeMap;

use num_rational::BigRational;
use num_traits::Zero;
use paie_conges::demande::TypeConge;
use paie_conges::{
    Exercice, ParametresIndemnite, RemunerationsReference, UniteJours, besoins_indemnite,
    jours_decomptes_du_mois, maintien_au_prorata, variables_du_mois_indemnite,
};
use paie_moteur::{TempsTravail, resoudre_instantane};
use paie_referentiel::time::{Date, Month};
use paie_referentiel::{Referentiel, SansSurcharges};
use paie_types::{Montant, Periode};

use super::conges::{type_fr, validees_dans};
use super::depot::{CompteConges, DemandeConge, OrigineRemuneration, ParametrageConges, Salarie};
use super::format;

/// Premier et dernier jour d'un mois de paie.
pub(crate) fn bornes(p: Periode) -> Result<(Date, Date), String> {
    let m = Month::try_from(p.mois()).map_err(|e| e.to_string())?;
    let a = i32::from(p.annee());
    Ok((
        Date::from_calendar_date(a, m, 1).map_err(|e| e.to_string())?,
        Date::from_calendar_date(a, m, p.nombre_de_jours()).map_err(|e| e.to_string())?,
    ))
}

fn periode_de(d: Date) -> Result<Periode, String> {
    let annee = u16::try_from(d.year()).map_err(|e| e.to_string())?;
    Periode::new(annee, u8::from(d.month())).map_err(|e| e.to_string())
}

/// Motif du refus d'un congé validé que le bulletin ne sait pas reprendre.
fn motif_non_repris(d: &DemandeConge, raison: &str) -> String {
    format!(
        "congé validé ({}) du {} au {} dans la période de paie : {raison} Calcul refusé plutôt \
         qu'un bulletin qui l'ignore.",
        type_fr(d.demande.type_conge).to_lowercase(),
        format::date(d.demande.periode.debut),
        format::date(d.demande.periode.fin)
    )
}

/// Mois de l'exercice `e`, du premier au dernier.
fn mois_de_l_exercice(p: &ParametrageConges, e: Exercice) -> Result<Vec<Periode>, String> {
    let debut = periode_de(p.config.debut_exercice(e).map_err(|x| x.to_string())?)?;
    let fin = periode_de(p.config.fin_exercice(e).map_err(|x| x.to_string())?)?;
    let mut v = Vec::new();
    let mut m = debut;
    while m <= fin {
        v.push(m);
        m = m.suivante().map_err(|x| x.to_string())?;
    }
    Ok(v)
}

/// Rémunérations de la période de référence de l'exercice `e` (L. 3141-24 I) : somme exacte des
/// reprises et des mois clos, si **chaque** mois de l'exercice depuis l'entrée du salarié est
/// couvert une fois et une seule.
///
/// # Errors
/// Mois non couvert ou couvert deux fois, mois clos dont le cumul a été refusé, plus d'une
/// reprise, dépassement.
pub(crate) fn remunerations_reference(
    compte: &CompteConges,
    p: &ParametrageConges,
    e: Exercice,
    entree: Date,
) -> Result<(Montant, Montant), String> {
    let lignes: Vec<_> = compte
        .remunerations
        .iter()
        .filter(|r| r.exercice == e)
        .collect();
    let reprises: Vec<Periode> = lignes
        .iter()
        .filter_map(|r| match &r.origine {
            OrigineRemuneration::Reprise { jusqu_a, .. } => Some(*jusqu_a),
            OrigineRemuneration::Cloture { .. } => None,
        })
        .collect();
    if reprises.len() > 1 {
        return Err(format!(
            "plusieurs reprises de rémunérations pour la période de référence {}–{}",
            e.0,
            e.0.saturating_add(1)
        ));
    }
    let entree = periode_de(entree)?;
    let mut manquants = Vec::new();
    for m in mois_de_l_exercice(p, e)? {
        if m < entree {
            continue;
        }
        let par_reprise = reprises.iter().any(|j| m <= *j);
        let clos: Vec<&Option<String>> = lignes
            .iter()
            .filter_map(|r| match &r.origine {
                OrigineRemuneration::Cloture { mois, refus } if *mois == m => Some(refus),
                _ => None,
            })
            .collect();
        if let Some(Some(refus)) = clos.first() {
            return Err(format!(
                "la rémunération de {} n'a pas été retenue à la clôture ({refus})",
                format::periode(m)
            ));
        }
        match (par_reprise, clos.len()) {
            (true, 0) | (false, 1) => {}
            (false, 0) => manquants.push(format::periode(m)),
            _ => {
                return Err(format!(
                    "la rémunération de {} est comptée deux fois (reprise et clôture)",
                    format::periode(m)
                ));
            }
        }
    }
    if !manquants.is_empty() {
        return Err(format!(
            "rémunérations de la période de référence {}–{} incomplètes (L. 3141-24 I) : {} non \
             couvert(s) par une reprise ou une clôture",
            e.0,
            e.0.saturating_add(1),
            manquants.join(", ")
        ));
    }
    let brut = Montant::somme(lignes.iter().map(|r| r.brut)).map_err(|x| x.to_string())?;
    let arrets = Montant::somme(lignes.iter().map(|r| r.arrets_non_professionnels))
        .map_err(|x| x.to_string())?;
    Ok((brut, arrets))
}

/// Les congés validés du compte dans la période de paie, repris dans les variables du salarié.
///
/// `Ok(None)` : aucun congé à reprendre, le salarié est calculé tel quel. `Ok(Some(s))` : le
/// salarié avec `conges_pris` et la mention des dates du congé. `Err(motif)` : calcul refusé à
/// l'étape « congés ».
///
/// # Errors
/// Tout cas hors du cas couvert (voir le module).
pub(crate) fn preparer(
    periode: Periode,
    s: &Salarie,
    compte: Option<&CompteConges>,
    p: Option<&ParametrageConges>,
    referentiel: &Referentiel,
) -> Result<Option<Salarie>, String> {
    let Some(compte) = compte else {
        return Ok(None);
    };
    let validees = validees_dans(compte, periode);
    let Some(premiere) = validees.first() else {
        return Ok(None);
    };
    for d in &validees {
        match d.demande.type_conge {
            TypeConge::CongesPayes => {}
            TypeConge::CongeSansSolde => {
                return Err(motif_non_repris(
                    d,
                    "une absence non rémunérée n'est pas calculée par le moteur (réduction du \
                     plafond de C. sécu. soc. R. 242-2 non formalisée).",
                ));
            }
            TypeConge::EvenementFamilial => {
                return Err(motif_non_repris(
                    d,
                    "ni la durée du congé pour événement familial (C. trav. L. 3142-4, CCN Syntec \
                     5.7) ni sa déclaration ne sont tenues par le serveur.",
                ));
            }
        }
    }
    let refus = |raison: &str| Err(motif_non_repris(premiere, raison));
    if validees.len() > 1 {
        return refus(
            "plusieurs demandes de congés payés dans le mois : le bulletin ne mentionne qu'une période de congé.",
        );
    }
    let Some(p) = p else {
        return refus("le paramétrage des congés du dossier n'est pas saisi.");
    };
    let e = &s.entrees;
    let v = &e.variables;
    if v.conges_pris.is_some() {
        return refus(
            "des congés payés sont déjà saisis dans les variables du mois : deux sources pour le même congé.",
        );
    }
    if !v.absences.is_empty() || v.arret_maladie.is_some() || v.indemnite_compensatrice.is_some() {
        return refus(
            "le mois porte aussi une absence, un arrêt ou une indemnité compensatrice : cas non couvert.",
        );
    }
    if p.config.unite != UniteJours::Ouvres {
        return refus(
            "dossier en jours ouvrables : le maintien au prorata n'est tenu qu'en jours ouvrés.",
        );
    }
    if !p.annees_calendrier.contains(&i32::from(periode.annee())) {
        return refus("le calendrier des jours fériés chômés de l'année n'est pas déclaré.");
    }
    let jours_du_mois = jours_decomptes_du_mois(&p.config, periode, &p.feries_chomes)
        .map_err(|x| motif_non_repris(premiere, &format!("{x}.")))?;
    match &e.contrat.temps_travail {
        TempsTravail::Heures {
            temps_partiel: true,
            ..
        } => {
            return refus(
                "salarié à temps partiel : l'horaire n'est pas réparti également sur les jours ouvrés.",
            );
        }
        TempsTravail::Heures { .. } => {}
        TempsTravail::ForfaitJours { .. } => {
            if v.unites_theoriques_mois.valeur() != &jours_du_mois {
                return refus(
                    "forfait en jours dont les unités du mois ne sont pas les jours ouvrés du mois.",
                );
            }
        }
    }
    let par_exercice = compte
        .journal
        .jours_pris_du_mois(periode)
        .map_err(|x| motif_non_repris(premiere, &format!("{x}.")))?;
    let mut lots = par_exercice.into_iter();
    let Some((exercice, jours)) = lots.next() else {
        // Aucun jour décompté dans le mois (week-end, fériés) : rien à payer.
        return Ok(None);
    };
    if lots.next().is_some() {
        return refus(
            "jours pris sur deux périodes de référence dans le même mois : le moteur ne lit qu'un lot.",
        );
    }
    if let Some(r) = compte.refus_ouvert(exercice) {
        return Err(motif_non_repris(
            premiere,
            &format!(
                "le compteur de la période de référence du congé est incomplet ({}) : les jours de \
                 droit, dénominateur du dixième (L. 3141-24 I), ne sont pas sûrs. Régularisez le \
                 mois refusé.",
                r.motif
            ),
        ));
    }
    let (premier, dernier) = bornes(periode)?;
    let fin_reference = p
        .config
        .fin_exercice(exercice)
        .map_err(|x| motif_non_repris(premiere, &format!("{x}.")))?;
    if fin_reference >= premier {
        return refus(&format!(
            "congés pris sur la période de référence en cours (jusqu'au {}) : le dixième n'est pas \
             encore connu.",
            format::date(fin_reference)
        ));
    }
    let (reference, arrets) = remunerations_reference(compte, p, exercice, e.contrat.date_debut)
        .map_err(|x| motif_non_repris(premiere, &format!("{x}.")))?;
    let instantane = resoudre_instantane(
        referentiel,
        &besoins_indemnite(),
        dernier,
        s.connu_a,
        &SansSurcharges,
    )
    .map_err(|x| motif_non_repris(premiere, &format!("{x}.")))?;
    let params = ParametresIndemnite::depuis_instantane(&instantane)
        .map_err(|x| motif_non_repris(premiere, &format!("{x}.")))?;
    let maintien = maintien_au_prorata(e.contrat.salaire_base_mensuel, &jours, &jours_du_mois)
        .map_err(|x| motif_non_repris(premiere, &format!("{x}.")))?;
    let variables = variables_du_mois_indemnite(
        &compte.journal,
        &params,
        periode,
        &BTreeMap::from([(
            exercice,
            RemunerationsReference {
                reference,
                arrets_non_professionnels: arrets,
                maintien,
            },
        )]),
    )
    .map_err(|x| motif_non_repris(premiere, &format!("{x}.")))?;
    let Some(cp) = variables
        .conges_pris_unique()
        .map_err(|x| motif_non_repris(premiere, &format!("{x}.")))?
    else {
        return Ok(None);
    };
    if cp.jours.valeur() == &BigRational::zero() {
        return Ok(None);
    }
    let mut repris = s.clone();
    repris.entrees.variables.conges_pris = Some(cp);
    repris.conge = Some((
        premiere.demande.periode.debut.max(premier),
        premiere.demande.periode.fin.min(dernier),
    ));
    Ok(Some(repris))
}
