//! Décompte des jours de congé d'une période, dans l'unité du dossier.

use std::collections::BTreeSet;

use num_rational::BigRational;
use paie_referentiel::time::Date;

use crate::calc::{add, entier, jour_suivant};
use crate::config::ConfigConges;
use crate::erreur::{EntreeInvalideSnafu, Resultat};

/// Bornes d'une demande, avec demi-journées éventuelles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeriodeConge {
    /// Premier jour.
    pub debut: Date,
    /// Dernier jour.
    pub fin: Date,
    /// Premier jour : après-midi seulement.
    pub demi_debut: bool,
    /// Dernier jour : matin seulement.
    pub demi_fin: bool,
}

fn moitie() -> Resultat<BigRational> {
    crate::calc::div(&entier(1), &entier(2))
}

/// Jours décomptés d'une période, par mois civil : liste de (premier jour décompté du mois,
/// jours). Un jour décompté est un jour de la semaine de `config.jours_decomptes` qui n'est pas
/// dans `non_decomptes` (jours fériés chômés de l'établissement, fournis par l'appelant : le
/// calendrier des fériés est une donnée, pas une règle de ce module).
///
/// # Errors
/// Dates inversées, demi-journée sur un jour non décompté, ou deux demi-journées sur un seul
/// jour.
pub fn decompter_par_mois(
    config: &ConfigConges,
    p: &PeriodeConge,
    non_decomptes: &BTreeSet<Date>,
) -> Resultat<Vec<(Date, BigRational)>> {
    if p.fin < p.debut {
        return EntreeInvalideSnafu {
            champ: "periode",
            raison: "le dernier jour précède le premier".to_owned(),
        }
        .fail();
    }
    if p.debut == p.fin && p.demi_debut && p.demi_fin {
        return EntreeInvalideSnafu {
            champ: "periode",
            raison:
                "un seul jour ne peut pas être à la fois après-midi seulement et matin seulement"
                    .to_owned(),
        }
        .fail();
    }
    let mut mois: Vec<(Date, BigRational)> = Vec::new();
    let mut courant = p.debut;
    loop {
        if config.decompte(courant) && !non_decomptes.contains(&courant) {
            let demi = (courant == p.debut && p.demi_debut) || (courant == p.fin && p.demi_fin);
            let valeur = if demi { moitie()? } else { entier(1) };
            match mois.last_mut() {
                Some((premier, total))
                    if premier.year() == courant.year() && premier.month() == courant.month() =>
                {
                    *total = add(total, &valeur)?;
                }
                _ => mois.push((courant, valeur)),
            }
        } else if (courant == p.debut && p.demi_debut) || (courant == p.fin && p.demi_fin) {
            return EntreeInvalideSnafu {
                champ: "periode",
                raison: format!("{courant} n'est pas un jour décompté : pas de demi-journée"),
            }
            .fail();
        }
        if courant == p.fin {
            break;
        }
        courant = jour_suivant(courant)?;
    }
    Ok(mois)
}

/// Total de jours décomptés d'une période.
///
/// # Errors
/// Voir [`decompter_par_mois`].
pub fn decompter(
    config: &ConfigConges,
    p: &PeriodeConge,
    non_decomptes: &BTreeSet<Date>,
) -> Resultat<BigRational> {
    let mois = decompter_par_mois(config, p, non_decomptes)?;
    mois.iter().try_fold(entier(0), |acc, (_, j)| add(&acc, j))
}

/// Jours décomptés d'un mois civil entier (les jours de la semaine du dossier, hors
/// `non_decomptes`) : le dénominateur de [`crate::maintien_au_prorata`].
///
/// # Errors
/// Date hors du calendrier.
pub fn jours_decomptes_du_mois(
    config: &ConfigConges,
    mois: paie_types::Periode,
    non_decomptes: &BTreeSet<Date>,
) -> Resultat<BigRational> {
    let annee = i32::from(mois.annee());
    let p = PeriodeConge {
        debut: crate::calc::date(annee, mois.mois(), 1)?,
        fin: crate::calc::date(annee, mois.mois(), mois.nombre_de_jours())?,
        demi_debut: false,
        demi_fin: false,
    };
    decompter(config, &p, non_decomptes)
}
