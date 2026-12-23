//! Clôture mensuelle d'un dossier : fige la période de paie, déclenche l'acquisition des congés
//! payés du mois (C. trav. L. 3141-3, périodes assimilées de L. 3141-5 1°) et, le mois
//! d'ouverture de la période de prise, l'attribution des congés d'ancienneté Syntec (CCN 5.1,
//! 2.) ; cumule le brut du mois dans les rémunérations de la période de référence (L. 3141-24 I).
//!
//! Fonction pure : le bilan calculé, les comptes lus et le paramétrage arrivent en paramètres ; la
//! clôture et les comptes modifiés sortent, et le handler les enregistre **atomiquement**. Une
//! clôture n'est ni rejouable (une période close l'est une fois) ni réversible : une erreur se
//! corrige par une régularisation motivée du compteur, jamais en rouvrant le mois.
//!
//! Échec fermé :
//! - refus de toute la clôture si la saisie n'est pas close ou si un bulletin du dossier est
//!   refusé (on ne fige pas une paie incomplète) ;
//! - par salarié, un mois d'entrée ou de sortie sans absence ni arrêt s'acquiert pour sa part de
//!   présence (équivalence de L. 3141-4, `Conges_payes.EquivalenceMois`) ; un mois avec une
//!   absence, un arrêt ou une indemnité compensatrice n'est pas acquis : le compteur de **sa**
//!   période de référence devient incomplet, avec son motif, jusqu'à une régularisation motivée
//!   du gestionnaire (parts du mois déclarées) ; les autres mois et périodes s'acquièrent ;
//! - un bulletin qui porte un élément de salaire autre que le salaire de base, l'absence et
//!   l'indemnité de congés payés n'est pas cumulé dans la rémunération de référence : sa place
//!   dans l'assiette du dixième n'est pas tranchée, l'indemnité de cet exercice sera refusée.

use std::collections::BTreeMap;

use paie_moteur::{EntreesBulletin, NatureAbsence};
use paie_referentiel::Referentiel;
use paie_referentiel::time::{Date, OffsetDateTime};
use paie_types::{Montant, Periode};

use super::calcul::{Bilan, EtatPaie, Issue};
use super::conges::{acquerir_mois_clos, compte_vide, parts_presence};
use super::depot::{
    Cloture, ClotureSalarie, CompteConges, Cycle, Dossier, OrigineRemuneration, ParametrageConges,
    RemunerationReference,
};
use super::format;
use super::reprise_conges::bornes;

/// Lignes de gain dont la place dans la rémunération de référence est sourcée : le salaire
/// (L. 3141-24 I, « rémunération brute totale »), l'absence et l'indemnité de congés payés
/// (L. 3141-24 I 1°, « l'indemnité de congé de l'année précédente » ; L. 3141-5 1°).
const GAINS_CUMULES: &[&str] = &[
    "salaire_base",
    "absence_conges_payes",
    "indemnite_conges_payes",
];

/// Refus de clôturer : rien n'est écrit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RefusCloture {
    /// La saisie du mois n'est pas close.
    Saisie,
    /// La période est déjà close.
    DejaClose {
        /// Date de la clôture.
        le: Date,
    },
    /// Des bulletins du dossier sont refusés : (nom du salarié, étape, motif).
    Bulletins(Vec<(String, &'static str, String)>),
}

impl std::fmt::Display for RefusCloture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Saisie => write!(
                f,
                "Clôture refusée : la paie du mois n'est pas calculée (saisie en cours)."
            ),
            Self::DejaClose { le } => write!(
                f,
                "Cette période est déjà close depuis le {} : une clôture ne se rejoue pas et ne \
                 s'annule pas. Une erreur se corrige par une régularisation motivée du compteur.",
                format::date(*le)
            ),
            Self::Bulletins(v) => {
                write!(
                    f,
                    "Clôture refusée : {} bulletin(s) ne sont pas calculés, on ne fige pas une \
                     paie incomplète.",
                    v.len()
                )?;
                for (nom, etape, motif) in v {
                    write!(f, " {nom} : calcul refusé à l'étape « {etape} » ({motif}).")?;
                }
                Ok(())
            }
        }
    }
}

/// Qui clôt, quand, et l'instant de connaissance du référentiel retenu pour les acquisitions
/// (l'instant de la clôture : ce qui est connu quand on fige le mois).
#[derive(Debug, Clone, Copy)]
pub(crate) struct ActeCloture<'a> {
    /// Date de la clôture.
    pub(crate) le: Date,
    /// Identifiant de l'utilisateur.
    pub(crate) par: &'a str,
    /// Instant de connaissance du référentiel.
    pub(crate) connu_a: OffsetDateTime,
}

/// Résultat de la préparation : à enregistrer atomiquement.
#[derive(Debug, Clone)]
pub(crate) struct Preparation {
    /// La clôture.
    pub(crate) cloture: Cloture,
    /// Comptes modifiés, par code de salarié (version lue conservée : l'écriture la vérifie).
    pub(crate) comptes: Vec<(String, CompteConges)>,
}

/// Période close, si elle l'est.
pub(crate) fn close(clotures: &[Cloture], periode: Periode) -> Option<&Cloture> {
    clotures.iter().find(|c| c.periode == periode)
}

/// Pourquoi la clôture ne peut pas établir les parts du mois (absence, arrêt, indemnité
/// compensatrice), s'il y a une raison. L'entrée et la sortie dans le mois n'en sont pas une : la
/// présence au contrat suffit à l'équivalence de L. 3141-4 ([`parts_presence`]).
///
/// L'absence « hors contrat » du bulletin (`NatureAbsence::HorsContrat`) est la retenue des jours
/// d'avant l'entrée ou d'après la sortie : elle n'est admise que si le contrat commence ou finit
/// dans le mois.
fn mois_incomplet(e: &EntreesBulletin, premier: Date, dernier: Date) -> Option<&'static str> {
    let v = &e.variables;
    let partiel =
        e.contrat.date_debut > premier || e.contrat.date_fin.is_some_and(|f| f < dernier);
    let hors_contrat = |a: &paie_moteur::Absence| a.nature == NatureAbsence::HorsContrat;
    if v.absences.iter().any(|a| !hors_contrat(a)) {
        Some("absence dans le mois")
    } else if !partiel && v.absences.iter().any(hors_contrat) {
        Some("absence « hors contrat » alors que le contrat couvre tout le mois")
    } else if v.arret_maladie.is_some() {
        Some("arrêt de travail dans le mois")
    } else if v.indemnite_compensatrice.is_some() {
        Some("indemnité compensatrice de congés payés (rupture)")
    } else {
        None
    }
}

/// Le brut du bulletin s'il ne porte que des gains sourcés pour la rémunération de référence ;
/// sinon le motif du refus de cumul.
fn brut_cumulable(b: &paie_moteur::Bulletin) -> Result<Montant, String> {
    let autres: Vec<&str> = b
        .lignes
        .iter()
        .filter(|l| l.gain.is_some_and(|g| g != Montant::ZERO))
        .filter(|l| !GAINS_CUMULES.contains(&l.rubrique.as_str()))
        .map(|l| l.libelle.as_str())
        .collect();
    if autres.is_empty() {
        Ok(b.brut)
    } else {
        Err(format!(
            "élément(s) {} : place dans l'assiette du dixième (L. 3141-24 I) non tranchée",
            autres.join(", ")
        ))
    }
}

/// Prépare la clôture de la période en cours du dossier.
///
/// `comptes` donne le compte lu de chaque salarié du bilan (`None` : aucun compte encore).
///
/// # Errors
/// Saisie en cours, période déjà close, bulletin refusé.
pub(crate) fn preparer(
    d: &Dossier,
    bilan: &Bilan,
    comptes: &BTreeMap<String, Option<CompteConges>>,
    p: Option<&ParametrageConges>,
    referentiel: &Referentiel,
    clotures: &[Cloture],
    acte: ActeCloture<'_>,
) -> Result<Preparation, RefusCloture> {
    if let Some(c) = close(clotures, d.periode) {
        return Err(RefusCloture::DejaClose { le: c.le });
    }
    if d.cycle == Cycle::Saisie || bilan.etat == EtatPaie::APreparer {
        return Err(RefusCloture::Saisie);
    }
    let refuses: Vec<(String, &'static str, String)> = bilan
        .issues
        .iter()
        .filter_map(|(s, i)| match &**i {
            Issue::Refuse { etape, motif } => Some((s.nom.clone(), *etape, motif.clone())),
            Issue::Calcule(_) => None,
        })
        .collect();
    if !refuses.is_empty() {
        return Err(RefusCloture::Bulletins(refuses));
    }
    let (premier, dernier) = bornes(d.periode)
        .map_err(|motif| RefusCloture::Bulletins(vec![(d.code.clone(), "dossier", motif)]))?;
    let mut salaries = Vec::new();
    let mut modifies = Vec::new();
    for (s, issue) in &bilan.issues {
        let Issue::Calcule(c) = &**issue else {
            continue;
        };
        let entrees = c.scelle.entrees();
        let mut compte_rendu = Vec::new();
        if let Some(p) = p {
            let mut compte = comptes
                .get(&s.code)
                .cloned()
                .flatten()
                .unwrap_or_else(|| compte_vide(p));
            let parts = match mois_incomplet(entrees, premier, dernier) {
                Some(raison) => Err(format!(
                    "{raison} : la part du mois en travail effectif ou assimilé (équivalence de \
                     L. 3141-4) n'est pas établie par libre-paie ; le gestionnaire la déclare"
                )),
                None => parts_presence(referentiel, acte.connu_a, d.periode, &entrees.contrat),
            };
            compte_rendu.push(format!(
                "Congés : {}",
                acquerir_mois_clos(
                    &mut compte,
                    p,
                    referentiel,
                    acte.connu_a,
                    d.periode,
                    &entrees.contrat,
                    parts,
                )
            ));
            let exercice = p.config.exercice_de(premier);
            let deja_repris = compte.remunerations.iter().any(|r| {
                r.exercice == exercice
                    && matches!(&r.origine, OrigineRemuneration::Reprise { jusqu_a, .. } if d.periode <= *jusqu_a)
            });
            if deja_repris {
                // Le mois est déjà dans la reprise : rien à cumuler, et surtout aucune ligne qui
                // compterait le mois deux fois ou le marquerait refusé.
                compte_rendu.push(format!(
                    "Rémunération de référence {}–{} : mois déjà couvert par la reprise, non cumulé \
                     une seconde fois",
                    exercice.0,
                    exercice.0.saturating_add(1)
                ));
            } else {
                let (brut, refus) = match brut_cumulable(c.scelle.bulletin()) {
                    Ok(b) => (b, None),
                    Err(motif) => (Montant::ZERO, Some(motif)),
                };
                compte_rendu.push(match &refus {
                    None => format!(
                        "Rémunération de référence {}–{} : {} cumulés",
                        exercice.0,
                        exercice.0.saturating_add(1),
                        format::euros(brut)
                    ),
                    Some(m) => format!(
                        "Rémunération de référence {}–{} : mois non cumulé ({m}) ; l'indemnité de \
                         congés de cette période sera refusée",
                        exercice.0,
                        exercice.0.saturating_add(1)
                    ),
                });
                compte.remunerations.push(RemunerationReference {
                    exercice,
                    brut,
                    arrets_non_professionnels: Montant::ZERO,
                    origine: OrigineRemuneration::Cloture {
                        mois: d.periode,
                        refus,
                    },
                });
            }
            modifies.push((s.code.clone(), compte));
        } else {
            compte_rendu
                .push("Congés : paramétrage du dossier non saisi, aucune acquisition".to_owned());
        }
        salaries.push(ClotureSalarie {
            salarie: s.code.clone(),
            empreinte_bulletin: c.scelle.empreinte().to_owned(),
            compte_rendu,
        });
    }
    Ok(Preparation {
        cloture: Cloture {
            periode: d.periode,
            le: acte.le,
            par: acte.par.to_owned(),
            salaries,
        },
        comptes: modifies,
    })
}

/// Première période close que touche `[du, au]`, s'il y en a une : un congé dans un mois clos ne
/// peut plus être saisi, validé ni annulé (la paie de ce mois est figée).
pub(crate) fn mois_clos_touche(clotures: &[Cloture], du: Date, au: Date) -> Option<Periode> {
    let rang = |d: Date| (d.year(), u8::from(d.month()));
    clotures.iter().map(|c| c.periode).find(|p| {
        let m = (i32::from(p.annee()), p.mois());
        rang(du) <= m && m <= rang(au)
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::serveur::demo::lire_cas;

    fn d(a: i32, m: u8, j: u8) -> Date {
        Date::from_calendar_date(a, paie_referentiel::time::Month::try_from(m).unwrap(), j).unwrap()
    }

    /// L'entrée et la sortie dans le mois ne sont plus des raisons de refus (équivalence de
    /// L. 3141-4) ; l'absence et l'arrêt en restent.
    #[test]
    fn mois_entier_ou_incomplet() {
        let (e, _) = lire_cas("02-etam-35h-au-smic").unwrap();
        let (premier, dernier) = (d(2026, 12, 1), d(2026, 12, 31));
        assert_eq!(mois_incomplet(&e, premier, dernier), None);
        let mut x = e.clone();
        x.contrat.date_fin = Some(d(2026, 12, 30));
        assert_eq!(mois_incomplet(&x, premier, dernier), None);
        let mut x = e.clone();
        x.contrat.date_debut = d(2026, 12, 2);
        assert_eq!(mois_incomplet(&x, premier, dernier), None);
        // Arrêt de travail sans ligne d'absence (le moteur l'accepte) : jamais un mois entier.
        let (mut e5, _) = lire_cas("05-arret-maladie-maintien-syntec").unwrap();
        let nov = (d(2026, 11, 1), d(2026, 11, 30));
        assert_eq!(
            mois_incomplet(&e5, nov.0, nov.1),
            Some("absence dans le mois")
        );
        e5.variables.absences.clear();
        assert_eq!(
            mois_incomplet(&e5, nov.0, nov.1),
            Some("arrêt de travail dans le mois")
        );
        // Entrée le 16/11/2026 : l'absence « hors contrat » des jours d'avant l'entrée est admise.
        let (e3, _) = lire_cas("03-entree-en-cours-de-mois").unwrap();
        assert_eq!(mois_incomplet(&e3, nov.0, nov.1), None);
        // La même absence avec un contrat qui couvre tout le mois : refus.
        let mut x = e3.clone();
        x.contrat.date_debut = d(2026, 11, 1);
        assert_eq!(
            mois_incomplet(&x, nov.0, nov.1),
            Some("absence « hors contrat » alors que le contrat couvre tout le mois")
        );
    }
}
