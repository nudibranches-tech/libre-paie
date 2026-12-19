//! Équivalence entre jours ouvrés et jours ouvrables, validée par la règle Catala
//! `EquivalenceOuvres` (plancher : le salarié n'est pas désavantagé).

use num_bigint::BigInt;
use num_rational::BigRational;
use paie_regles::conges_payes::{EquivalenceOuvres, EquivalenceOuvresIn};

use crate::calc::entier;
use crate::catala::appeler;
use crate::config::{ConfigConges, JourSemaine, UniteJours};
use crate::erreur::{EntreeInvalideSnafu, Resultat};
use crate::parametres::ParametresConges;

fn valider(
    params: &ParametresConges,
    equivalence: &BigRational,
    jours_par_semaine: usize,
) -> Resultat<BigRational> {
    let n = i64::try_from(jours_par_semaine).map_err(|_| {
        EntreeInvalideSnafu {
            champ: "jours_decomptes",
            raison: "trop de jours".to_owned(),
        }
        .build()
    })?;
    let r: EquivalenceOuvres = appeler(
        "EquivalenceOuvres",
        paie_regles::conges_payes::equivalence_ouvres,
        EquivalenceOuvresIn {
            equivalence_ouvres_in: equivalence.clone(),
            semaine_decomptee_in: entier(n),
            jours_semaine_ouvrables_in: params.semaine_ouvrable.clone(),
        },
    )?;
    Ok(r.rapport_retenu)
}

/// Semaine de référence des jours ouvrés de la convention : du lundi au vendredi (CCN Syntec
/// 5.1, 2.).
fn semaine_ouvree() -> usize {
    [
        JourSemaine::Lundi,
        JourSemaine::Mardi,
        JourSemaine::Mercredi,
        JourSemaine::Jeudi,
        JourSemaine::Vendredi,
    ]
    .len()
}

/// Rapport Syntec (jours ouvrés pour un jour ouvrable), du référentiel, validé par la règle.
///
/// # Errors
/// Rapport sous le plancher ou au-dessus de 1.
pub(crate) fn rapport_syntec(params: &ParametresConges) -> Resultat<BigRational> {
    valider(params, &params.syntec_ratio_ouvres, semaine_ouvree())
}

/// Facteur qui exprime des jours ouvrables dans l'unité du journal : 1 en jours ouvrables ;
/// en jours ouvrés, l'équivalence de la convention (Syntec) ou du dossier, validée par la règle.
///
/// # Errors
/// Unité en jours ouvrés hors Syntec sans équivalence, ou équivalence refusée par la règle.
pub(crate) fn rapport_unite(
    config: &ConfigConges,
    params: &ParametresConges,
) -> Resultat<BigRational> {
    match config.unite {
        UniteJours::Ouvrables => Ok(BigRational::from_integer(BigInt::from(1))),
        UniteJours::Ouvres if config.convention_syntec => rapport_syntec(params),
        UniteJours::Ouvres => match &config.ratio_ouvres {
            Some(r) => valider(params, r.valeur(), config.jours_decomptes.len()),
            None => EntreeInvalideSnafu {
                champ: "ratio_ouvres",
                raison: "un dossier en jours ouvrés hors Syntec exige une équivalence".to_owned(),
            }
            .fail(),
        },
    }
}
