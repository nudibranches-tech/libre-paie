//! Sorties vers `paie-moteur` : variables de congés du mois et indemnité calculée par Catala.

use std::collections::BTreeMap;

use num_rational::BigRational;
use num_traits::Signed;
use paie_moteur::{CongesPris, Nombre};
use paie_regles::conges_payes::{IndemniteConges, IndemniteCongesIn};
use paie_types::{Montant, Periode};

use crate::calc::{add, oppose, sub, zero};
use crate::catala::{appeler, depuis_catala, vers_catala};
use crate::config::Exercice;
use crate::erreur::{CalculSnafu, EntreeInvalideSnafu, NonPrisEnChargeSnafu, Resultat};
use crate::journal::{Journal, Nature, Source};
use crate::parametres::{ParametresConges, ParametresIndemnite};

/// Rémunérations d'un exercice nécessaires à l'indemnité (L. 3141-24), fournies par la paie : le
/// cumul de la période de référence n'est pas connu du compteur de jours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemunerationsReference {
    /// Rémunération brute totale de la période de référence (L. 3141-24 I).
    pub reference: Montant,
    /// Rémunération réputée perçue pendant les arrêts non professionnels (L. 3141-5 7°).
    pub arrets_non_professionnels: Montant,
    /// Rémunération qui aurait été perçue pendant le congé (L. 3141-24 II).
    pub maintien: Montant,
}

/// Indemnité de congés payés d'un lot, calculée par `Conges_payes.IndemniteConges`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndemniteMois {
    /// Règle du dixième, au prorata des jours pris.
    pub dixieme: Montant,
    /// Indemnité retenue : le plus élevé du dixième et du maintien.
    pub indemnite: Montant,
    /// Le maintien de salaire est plus favorable que le dixième.
    pub maintien_plus_favorable: bool,
}

/// Congés pris dans un mois sur un exercice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CongesLot {
    /// Exercice dont les jours ont été pris.
    pub exercice: Exercice,
    /// Variable d'entrée de `paie-moteur`.
    pub conges_pris: CongesPris,
    /// Indemnité calculée ici (le moteur la recalcule à partir de `conges_pris`).
    pub indemnite: IndemniteMois,
}

/// Variables de congés d'un mois de paie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariablesCongesMois {
    /// Mois de paie.
    pub periode: Periode,
    /// Un élément par exercice sur lequel des jours ont été pris ce mois-ci.
    pub lots: Vec<CongesLot>,
    /// Valeurs du référentiel `non_validee` lues pour ce calcul (ADR-0007) : tant qu'il y en a,
    /// ces variables ne sont pas émissibles.
    pub valeurs_non_validees: Vec<String>,
}

impl VariablesCongesMois {
    /// Vrai si aucune valeur `non_validee` n'a servi : seul cas où les variables sont émissibles.
    #[must_use]
    pub fn emissible(&self) -> bool {
        self.valeurs_non_validees.is_empty()
    }

    /// La variable `conges_pris` de `paie-moteur`, qui n'accepte qu'un exercice par mois.
    ///
    /// # Errors
    /// Jours pris sur deux exercices dans le même mois : refusé (demande de contrat au moteur,
    /// `docs/dev/demandes-de-contrat/paie-conges.md`).
    pub fn conges_pris_unique(&self) -> Resultat<Option<CongesPris>> {
        match self.lots.as_slice() {
            [] => Ok(None),
            [un] => Ok(Some(un.conges_pris.clone())),
            _ => NonPrisEnChargeSnafu {
                quoi: "jours pris sur deux périodes de référence dans le même mois : \
                       `paie-moteur` ne lit qu'un `conges_pris`"
                    .to_owned(),
            }
            .fail(),
        }
    }
}

/// Salaire qui aurait été perçu pendant les jours de congé du mois (L. 3141-24 II), valorisé
/// comme une absence par la méthode des unités réelles du moteur : `salaire_base × jours de congé
/// du mois ÷ jours décomptés du mois`, arrondi par `Arrondis.arrondi_centime_plus_proche`
/// (`regles/legal/arrondis.catala_fr`).
///
/// Hypothèse du cas couvert, vérifiée par l'appelant : horaire réparti également sur les jours
/// décomptés du mois (temps plein, jours ouvrés du dossier). La méthode des unités réelles est un
/// choix du moteur (aucune méthode légale imposée) et l'arrondi attend la question juridique
/// ouverte sur les arrondis : valeur non validée.
///
/// # Errors
/// Jours du mois non strictement positifs, jours de congé négatifs ou supérieurs aux jours du
/// mois, règle Catala en échec.
pub fn maintien_au_prorata(
    salaire_base: Montant,
    jours_conge: &BigRational,
    jours_du_mois: &BigRational,
) -> Resultat<Montant> {
    if !jours_du_mois.is_positive() {
        return EntreeInvalideSnafu {
            champ: "jours_du_mois",
            raison: "le mois doit compter au moins un jour décompté".to_owned(),
        }
        .fail();
    }
    if jours_conge.is_negative() || jours_conge > jours_du_mois {
        return EntreeInvalideSnafu {
            champ: "jours_conge",
            raison:
                "les jours de congé du mois sont compris entre 0 et les jours décomptés du mois"
                    .to_owned(),
        }
        .fail();
    }
    let base = BigRational::new(
        num_bigint::BigInt::from(salaire_base.centimes()),
        num_bigint::BigInt::from(100),
    );
    let exact = crate::calc::div(&crate::calc::mul(&base, jours_conge)?, jours_du_mois)?;
    let arrondi = appeler(
        "Arrondis.arrondi_centime_plus_proche",
        paie_regles::arrondis::arrondi_centime_plus_proche,
        exact,
    )?;
    depuis_catala(&arrondi, "maintien de salaire pendant le congé")
}

/// Indemnité d'un lot de jours pris (ou non pris à la rupture), par la règle Catala.
///
/// # Errors
/// Jours de droit (hors fractionnement) non strictement positifs, règle en échec.
pub fn indemnite(
    params: &ParametresIndemnite,
    jours: &BigRational,
    jours_droit: &BigRational,
    jours_fractionnement: &BigRational,
    r: &RemunerationsReference,
) -> Resultat<IndemniteMois> {
    if !jours_droit.is_positive() {
        return EntreeInvalideSnafu {
            champ: "jours_droit",
            raison: "les jours de droit de l'exercice doivent être strictement positifs".to_owned(),
        }
        .fail();
    }
    let sortie: IndemniteConges = appeler(
        "IndemniteConges",
        paie_regles::conges_payes::indemnite_conges,
        IndemniteCongesIn {
            remuneration_reference_in: vers_catala(r.reference),
            remuneration_arrets_non_professionnels_in: vers_catala(r.arrets_non_professionnels),
            fraction_indemnite_in: params.fraction_indemnite.clone(),
            prise_en_compte_arrets_non_professionnels_in: params.prise_en_compte_arrets.clone(),
            jours_indemnises_in: jours.clone(),
            jours_droit_in: jours_droit.clone(),
            jours_fractionnement_in: jours_fractionnement.clone(),
            remuneration_maintien_in: vers_catala(r.maintien),
        },
    )?;
    Ok(IndemniteMois {
        dixieme: depuis_catala(&sortie.indemnite_dixieme, "indemnité du dixième")?,
        indemnite: depuis_catala(&sortie.indemnite, "indemnité de congés payés")?,
        maintien_plus_favorable: sortie.maintien_plus_favorable,
    })
}

impl Journal {
    /// Jours pris par exercice dans un mois de paie, annulations déduites. Une annulation compte
    /// dans le mois de la prise qu'elle contre-passe.
    ///
    /// # Errors
    /// Dépassement de calcul.
    pub fn jours_pris_du_mois(&self, mois: Periode) -> Resultat<BTreeMap<Exercice, BigRational>> {
        let (annee, m) = (i32::from(mois.annee()), mois.mois());
        let dans_le_mois =
            |d: paie_referentiel::time::Date| d.year() == annee && u8::from(d.month()) == m;
        let mut par: BTreeMap<Exercice, BigRational> = BTreeMap::new();
        for mv in &self.mouvements {
            let (date_prise, jours) = match (&mv.nature, &mv.source) {
                (Nature::Prise, Source::Demande { .. }) => (mv.date, oppose(mv.jours.valeur())?),
                (Nature::Regularisation, Source::AnnulationDemande { mouvement, .. }) => {
                    let Some(origine) = self.mouvements.iter().find(|o| o.id == *mouvement) else {
                        continue;
                    };
                    (origine.date, oppose(mv.jours.valeur())?)
                }
                _ => continue,
            };
            if dans_le_mois(date_prise) {
                let courant = par.entry(mv.exercice).or_insert_with(zero);
                *courant = add(courant, &jours)?;
            }
        }
        par.retain(|_, j| j.is_positive());
        Ok(par)
    }
}

/// Variables de congés du mois pour `paie-moteur`, avec tous les paramètres de congés (voir
/// [`variables_du_mois_indemnite`]).
///
/// # Errors
/// Voir [`variables_du_mois_indemnite`].
pub fn variables_du_mois(
    journal: &Journal,
    params: &ParametresConges,
    mois: Periode,
    remunerations: &BTreeMap<Exercice, RemunerationsReference>,
) -> Resultat<VariablesCongesMois> {
    let mut v = variables_du_mois_indemnite(journal, &params.indemnite(), mois, remunerations)?;
    // Tous les paramètres lus par le module (fractionnement compris, qui fixe les jours de droit
    // hors supplément) : la liste reste celle de l'instantané complet.
    v.valeurs_non_validees = params.valeurs_non_validees.clone();
    Ok(v)
}

/// Variables de congés du mois pour `paie-moteur`.
///
/// `remunerations` donne, par exercice, les rémunérations de référence et de maintien ; il en faut
/// une par exercice sur lequel des jours ont été pris (échec fermé sinon).
///
/// # Errors
/// Rémunérations absentes pour un exercice, jours de droit nuls, règle Catala en échec.
pub fn variables_du_mois_indemnite(
    journal: &Journal,
    params: &ParametresIndemnite,
    mois: Periode,
    remunerations: &BTreeMap<Exercice, RemunerationsReference>,
) -> Resultat<VariablesCongesMois> {
    let mut lots = Vec::new();
    for (exercice, jours) in journal.jours_pris_du_mois(mois)? {
        let r = remunerations.get(&exercice).ok_or_else(|| {
            CalculSnafu {
                raison: format!(
                    "rémunérations de référence absentes pour l'exercice {}",
                    exercice.0
                ),
            }
            .build()
        })?;
        // L. 3141-24 I, dernier alinéa : un congé plus long que celui de L. 3141-3 est indemnisé
        // « proportionnellement à la durée du congé effectivement dû » ; les jours supplémentaires
        // (fractionnement, ancienneté conventionnelle) ne diluent donc pas le dixième.
        let droit = sub(
            &journal.droit_exercice(exercice)?,
            &journal.jours_supplementaires_conventionnels(exercice)?,
        )?;
        let fractionnement = journal.jours_fractionnement(exercice)?;
        let ind = indemnite(params, &jours, &droit, &fractionnement, r)?;
        let droit_hors_fractionnement = sub(&droit, &fractionnement)?;
        lots.push(CongesLot {
            exercice,
            conges_pris: CongesPris {
                jours: Nombre(jours),
                jours_droit: Nombre(droit_hors_fractionnement),
                remuneration_reference: r.reference,
                remuneration_arrets_non_professionnels: r.arrets_non_professionnels,
                remuneration_maintien: r.maintien,
            },
            indemnite: ind,
        });
    }
    Ok(VariablesCongesMois {
        periode: mois,
        lots,
        valeurs_non_validees: params.valeurs_non_validees.clone(),
    })
}
