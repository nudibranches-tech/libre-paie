//! Absences prêtes pour la DSN : bloc 60 (arrêts de travail) et bloc 65 (autres suspensions du
//! contrat).
//!
//! **Type défini ici, à aligner avec le générateur DSN (`paie-dsn`).** Les motifs sont ceux du domaine ; le
//! codage des rubriques (`S21.G00.60.*`, `S21.G00.65.*`) et la règle de sélection des absences
//! d'un mois sont du ressort de `paie-dsn` : ce module ne fixe aucun code et ne prétend pas
//! produire une déclaration conforme.

use paie_referentiel::time::Date;
use paie_types::Periode;

use crate::calc::date;
use crate::erreur::{EntreeInvalideSnafu, Resultat};

/// Motif d'une absence ou d'une suspension du contrat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MotifAbsence {
    /// Maladie ou accident non professionnel.
    Maladie,
    /// Accident du travail.
    AccidentDuTravail,
    /// Accident de trajet.
    AccidentDeTrajet,
    /// Maladie professionnelle.
    MaladieProfessionnelle,
    /// Congé de maternité.
    Maternite,
    /// Congé de paternité et d'accueil de l'enfant.
    PaterniteEtAccueilEnfant,
    /// Congé sans solde.
    CongeSansSolde,
    /// Congé sabbatique.
    CongeSabbatique,
    /// Congé parental d'éducation.
    CongeParentalEducation,
    /// Congés payés : jamais déclarés dans ces blocs.
    CongesPayes,
}

/// Bloc DSN de destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BlocDsn {
    /// Bloc 60 : arrêt de travail.
    Arret60,
    /// Bloc 65 : autre suspension de l'exécution du contrat.
    Suspension65,
}

/// Absence telle que le module congés la connaît.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Absence {
    /// Identifiant de l'absence.
    pub id: u64,
    /// Motif.
    pub motif: MotifAbsence,
    /// Premier jour d'absence.
    pub debut: Date,
    /// Dernier jour d'absence, absent tant que l'absence est en cours.
    pub fin: Option<Date>,
    /// Dernier jour travaillé avant l'arrêt (obligatoire pour un arrêt).
    pub dernier_jour_travaille: Option<Date>,
}

/// Absence prête pour la DSN.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbsenceDsn {
    /// Bloc de destination.
    pub bloc: BlocDsn,
    /// Motif.
    pub motif: MotifAbsence,
    /// Premier jour.
    pub debut: Date,
    /// Dernier jour, absent si l'absence est en cours.
    pub fin: Option<Date>,
    /// Dernier jour travaillé (bloc 60).
    pub dernier_jour_travaille: Option<Date>,
    /// Absence d'origine.
    pub absence: u64,
}

fn bloc(m: MotifAbsence) -> Option<BlocDsn> {
    match m {
        MotifAbsence::Maladie
        | MotifAbsence::AccidentDuTravail
        | MotifAbsence::AccidentDeTrajet
        | MotifAbsence::MaladieProfessionnelle
        | MotifAbsence::Maternite
        | MotifAbsence::PaterniteEtAccueilEnfant => Some(BlocDsn::Arret60),
        MotifAbsence::CongeSansSolde
        | MotifAbsence::CongeSabbatique
        | MotifAbsence::CongeParentalEducation => Some(BlocDsn::Suspension65),
        MotifAbsence::CongesPayes => None,
    }
}

/// Absences d'un mois de paie : celles qui recouvrent le mois, hors congés payés, triées par date
/// de début puis identifiant, réparties entre le bloc 60 et le bloc 65.
///
/// # Errors
/// Fin avant le début ; arrêt sans dernier jour travaillé, ou dernier jour travaillé qui ne
/// précède pas le début (échec fermé : on ne devine pas la date).
pub fn absences_dsn(absences: &[Absence], mois: Periode) -> Resultat<Vec<AbsenceDsn>> {
    let premier = date(i32::from(mois.annee()), mois.mois(), 1)?;
    let dernier = date(i32::from(mois.annee()), mois.mois(), mois.nombre_de_jours())?;
    let mut sortie = Vec::new();
    for a in absences {
        if let Some(fin) = a.fin
            && fin < a.debut
        {
            return EntreeInvalideSnafu {
                champ: "absence.fin",
                raison: format!("l'absence {} se termine avant son début", a.id),
            }
            .fail();
        }
        let Some(bloc) = bloc(a.motif) else { continue };
        let recouvre = a.debut <= dernier && a.fin.is_none_or(|f| f >= premier);
        if !recouvre {
            continue;
        }
        if bloc == BlocDsn::Arret60 {
            match a.dernier_jour_travaille {
                Some(d) if d < a.debut => {}
                _ => {
                    return EntreeInvalideSnafu {
                        champ: "absence.dernier_jour_travaille",
                        raison: format!(
                            "l'arrêt {} n'a pas de dernier jour travaillé antérieur à son début",
                            a.id
                        ),
                    }
                    .fail();
                }
            }
        }
        sortie.push(AbsenceDsn {
            bloc,
            motif: a.motif,
            debut: a.debut,
            fin: a.fin,
            dernier_jour_travaille: a.dernier_jour_travaille,
            absence: a.id,
        });
    }
    sortie.sort_by_key(|a| (a.bloc, a.debut, a.absence));
    Ok(sortie)
}
