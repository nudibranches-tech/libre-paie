//! Acquisition mensuelle des congés payés, y compris pendant un arrêt maladie.
//!
//! La règle (L. 3141-3, L. 3141-5, L. 3141-5-1, L. 3141-7, CCN Syntec 5.5) est dans
//! `regles/conges/conges_payes.catala_fr`, compilée dans `paie-regles` : ce module l'appelle et ne
//! recode rien. Comme l'arrondi à l'entier supérieur et le plafond portent sur le **total** de la
//! période de référence, l'acquisition d'un mois est la différence entre le total de la règle
//! appliquée au cumul de l'exercice après ce mois et le total appliqué au cumul d'avant.
//!
//! Le décompte des mois de travail effectif et des mois d'arrêt à partir des absences est fait hors
//! de la règle : l'appelant fournit, pour le mois, la part de mois de chaque nature. Pour un mois
//! couvert en partie par le contrat (entrée ou sortie dans le mois), sans absence ni arrêt,
//! [`part_mois_contrat`] donne la part de travail effectif par l'équivalence de L. 3141-4
//! (`Conges_payes.EquivalenceMois`).

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Signed, Zero};
use paie_moteur::Nombre;
use paie_referentiel::time::Date;
use paie_regles::conges_payes::{
    AcquisitionConges, AcquisitionCongesIn, CongesAnciennete, CongesAncienneteIn, EquivalenceMois,
    EquivalenceMoisIn, PalierAnciennete,
};
use paie_types::Periode;

use crate::calc::{add, date, entier, mul, somme};
use crate::catala::appeler;
use crate::config::{ConfigConges, Exercice, UniteJours};
use crate::erreur::{
    EntreeInvalideSnafu, ErreurConges, MouvementSnafu, NonPrisEnChargeSnafu, Resultat,
};
use crate::journal::{CumulMois, Declaration, Journal, Nature, NouveauMouvement, Source};
use crate::parametres::{ParametresConges, ParametresEquivalence};
use crate::unite::rapport_unite;

/// Part de mois de chaque nature pour un mois de paie. Chaque valeur est dans [0, 1] ; les mois
/// d'arrêt pour accident du travail ou maladie professionnelle comptent dans
/// `travail_effectif` (L. 3141-5 5°).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoisAcquisition {
    /// Mois de paie.
    pub periode: Periode,
    /// Premier jour du contrat de travail (date d'entrée).
    pub debut_contrat: Date,
    /// Dernier jour du contrat de travail, s'il est connu (date de sortie).
    pub fin_contrat: Option<Date>,
    /// Part du mois en travail effectif ou assimilé.
    pub travail_effectif: Nombre,
    /// Part du mois en arrêt non professionnel (L. 3141-5 7°).
    pub arret_non_professionnel: Nombre,
    /// Parmi cette part, celle avec maintien de salaire conventionnel (CCN Syntec 5.5).
    pub arret_avec_maintien: Nombre,
    /// Date à partir de laquelle court l'ancienneté du salarié dans l'entreprise (congés
    /// d'ancienneté Syntec 5.1, 2.), **déclarée** par le dossier. L'ancienneté est définie par
    /// l'art. 3.7 de la CCN (KALIARTI000047513829) : certains contrats antérieurs sont déduits
    /// selon leur fin, et les arrêts de plus de six mois ininterrompus ne comptent pas. Ce module
    /// compte des années révolues depuis cette date : elle doit donc déjà être corrigée de ces
    /// périodes. Exigée pour un dossier Syntec le mois d'ouverture de la période de prise ; aucune
    /// valeur par défaut (ni la date du contrat, ni l'ancienneté du bulletin).
    pub date_anciennete: Option<Date>,
}

fn invalide(champ: &'static str, raison: impl Into<String>) -> ErreurConges {
    EntreeInvalideSnafu {
        champ,
        raison: raison.into(),
    }
    .build()
}

/// Vrai si aucun jour du mois n'est couvert par le contrat de travail. L. 3141-3 n'ouvre un droit
/// que « par mois de travail effectif chez le même employeur » : un mois entièrement antérieur à
/// l'entrée ou postérieur à la sortie n'acquiert rien. Un mois couvert en partie (entrée ou sortie
/// dans le mois) n'est pas hors du contrat : sa part de travail effectif est celle que l'appelant
/// déclare (équivalence de L. 3141-4).
///
/// # Errors
/// Mois de paie qui ne donne pas de date de calendrier.
pub fn mois_hors_contrat(periode: Periode, debut: Date, fin: Option<Date>) -> Resultat<bool> {
    let annee = i32::from(periode.annee());
    let premier = date(annee, periode.mois(), 1)?;
    let dernier = date(annee, periode.mois(), periode.nombre_de_jours())?;
    Ok(debut > dernier || fin.is_some_and(|f| f < premier))
}

/// Part du mois de paie `periode` en travail effectif quand le contrat ne le couvre qu'en partie
/// (entrée après le premier jour, sortie avant le dernier), **sans absence ni arrêt** dans le
/// mois : l'équivalence de L. 3141-4 (« quatre semaines ou vingt-quatre jours de travail »)
/// calculée par `Conges_payes.EquivalenceMois` sur les jours de présence au contrat. Un mois
/// entièrement couvert vaut un mois. Les jours sont comptés ici (calendrier), la règle et ses
/// paramètres (`conges-equivalence-semaines-par-mois`, `conges-equivalence-jours-par-mois`) sont
/// dans Catala et le référentiel.
///
/// L'appelant garantit l'absence d'absence et d'arrêt : ce module ne les voit pas.
///
/// # Errors
/// Mois hors du contrat, fin du contrat avant son début, règle Catala en échec.
pub fn part_mois_contrat(
    params: &ParametresEquivalence,
    periode: Periode,
    debut: Date,
    fin: Option<Date>,
) -> Resultat<BigRational> {
    if fin.is_some_and(|f| f < debut) {
        return Err(invalide("fin_contrat", "fin du contrat avant son début"));
    }
    if mois_hors_contrat(periode, debut, fin)? {
        return Err(invalide(
            "periode",
            format!("{periode} est hors du contrat de travail : aucune présence à compter"),
        ));
    }
    let annee = i32::from(periode.annee());
    let premier = date(annee, periode.mois(), 1)?;
    let dernier = date(annee, periode.mois(), periode.nombre_de_jours())?;
    let du = debut.max(premier);
    let au = fin.map_or(dernier, |f| f.min(dernier));
    let (mut calendaires, mut lundi_samedi) = (0_i64, 0_i64);
    let mut jour = du;
    while jour <= au {
        calendaires = calendaires.saturating_add(1);
        if jour.weekday() != paie_referentiel::time::Weekday::Sunday {
            lundi_samedi = lundi_samedi.saturating_add(1);
        }
        jour = crate::calc::jour_suivant(jour)?;
    }
    let r: EquivalenceMois = appeler(
        "EquivalenceMois",
        paie_regles::conges_payes::equivalence_mois,
        EquivalenceMoisIn {
            jours_calendaires_presence_in: entier(calendaires),
            jours_lundi_samedi_presence_in: entier(lundi_samedi),
            semaines_par_mois_in: params.semaines_par_mois.clone(),
            jours_travail_par_mois_in: params.jours_par_mois.clone(),
        },
    )?;
    Ok(r.part_mois)
}

impl MoisAcquisition {
    fn controler(&self) -> Resultat<()> {
        if self.fin_contrat.is_some_and(|f| f < self.debut_contrat) {
            return Err(invalide("fin_contrat", "fin du contrat avant son début"));
        }
        if mois_hors_contrat(self.periode, self.debut_contrat, self.fin_contrat)? {
            return Err(invalide(
                "periode",
                format!(
                    "{} est hors du contrat de travail (entrée le {}{}) : aucun congé ne s'y \
                     acquiert (L. 3141-3, « par mois de travail effectif chez le même employeur »)",
                    self.periode,
                    self.debut_contrat,
                    self.fin_contrat
                        .map(|f| format!(", sortie le {f}"))
                        .unwrap_or_default()
                ),
            ));
        }
        let un = entier(1);
        for (champ, v) in [
            ("travail_effectif", &self.travail_effectif),
            ("arret_non_professionnel", &self.arret_non_professionnel),
            ("arret_avec_maintien", &self.arret_avec_maintien),
        ] {
            if v.valeur().is_negative() || *v.valeur() > un {
                return Err(invalide(
                    champ,
                    "une part de mois est comprise entre 0 et 1",
                ));
            }
        }
        if self.arret_avec_maintien.valeur() > self.arret_non_professionnel.valeur() {
            return Err(invalide(
                "arret_avec_maintien",
                "le maintien de salaire porte sur une part de l'arrêt non professionnel",
            ));
        }
        let total = add(
            self.travail_effectif.valeur(),
            self.arret_non_professionnel.valeur(),
        )?;
        if total > un {
            return Err(invalide(
                "travail_effectif",
                "travail et arrêt non professionnel dépassent un mois",
            ));
        }
        Ok(())
    }
}

/// Total de jours ouvrables acquis par l'exercice pour ce cumul, calculé par la règle Catala.
pub(crate) fn total_ouvrables(
    config: &ConfigConges,
    params: &ParametresConges,
    cumul: &CumulMois,
) -> Resultat<BigRational> {
    let r: AcquisitionConges = appeler(
        "AcquisitionConges",
        paie_regles::conges_payes::acquisition_conges,
        AcquisitionCongesIn {
            mois_travail_effectif_in: cumul.travail_effectif.valeur().clone(),
            mois_arret_non_professionnel_in: cumul.arret_non_professionnel.valeur().clone(),
            mois_arret_avec_maintien_conventionnel_in: cumul.arret_avec_maintien.valeur().clone(),
            convention_syntec_applicable_in: config.convention_syntec,
            jours_par_mois_in: params.jours_par_mois.clone(),
            jours_par_mois_arret_non_professionnel_in: params.jours_par_mois_arret.clone(),
            plafond_jours_arret_non_professionnel_in: params.plafond_arret.clone(),
            plafond_jours_total_in: params.plafond.clone(),
        },
    )?;
    Ok(r.jours_acquis)
}

/// Droit de la période, dans l'unité du dossier, pour un cumul de mois : la règle
/// `AcquisitionConges` (arrondi et plafond compris) appliquée au cumul.
///
/// # Errors
/// Règle Catala en échec, équivalence de l'unité refusée.
pub fn droit_du_cumul(
    config: &ConfigConges,
    params: &ParametresConges,
    cumul: &CumulMois,
) -> Resultat<BigRational> {
    dans_l_unite(config, params, &total_ouvrables(config, params, cumul)?)
}

/// Droit de la période **avant** l'arrondi à l'entier supérieur de L. 3141-7, pour un cumul de
/// mois de travail effectif sans arrêt : jours par mois × mois, au plus le plafond (L. 3141-3),
/// dans l'unité du dossier. Borne basse d'un droit repris en cours de période (un autre logiciel
/// peut ne pas avoir arrondi avant la fin de la période) ; [`droit_du_cumul`] est la borne haute.
///
/// # Errors
/// Cumul avec des mois d'arrêt (non pris en charge), équivalence de l'unité refusée.
pub fn droit_du_cumul_avant_arrondi(
    config: &ConfigConges,
    params: &ParametresConges,
    cumul: &CumulMois,
) -> Resultat<BigRational> {
    if !cumul.arret_non_professionnel.valeur().is_zero()
        || !cumul.arret_avec_maintien.valeur().is_zero()
    {
        return NonPrisEnChargeSnafu {
            quoi: "borne du droit d'un cumul avec des mois d'arrêt".to_owned(),
        }
        .fail();
    }
    let ouvrables = mul(&params.jours_par_mois, cumul.travail_effectif.valeur())?;
    let plafonne = if ouvrables > params.plafond {
        params.plafond.clone()
    } else {
        ouvrables
    };
    dans_l_unite(config, params, &plafonne)
}

/// Convertit des jours ouvrables dans l'unité du dossier.
pub(crate) fn dans_l_unite(
    config: &ConfigConges,
    params: &ParametresConges,
    ouvrables: &BigRational,
) -> Resultat<BigRational> {
    mul(ouvrables, &rapport_unite(config, params)?)
}

/// Années révolues entre `depuis` et `a` (0 si `a` précède `depuis`). Un anniversaire au
/// 29 février est atteint le 1er mars les années non bissextiles (comparaison du mois et du jour).
#[must_use]
pub fn annees_revolues(depuis: Date, a: Date) -> u32 {
    if a < depuis {
        return 0;
    }
    let ecart = a.year().saturating_sub(depuis.year());
    let anniversaire_passe =
        (u8::from(a.month()), a.day()) >= (u8::from(depuis.month()), depuis.day());
    let annees = if anniversaire_passe {
        ecart
    } else {
        ecart.saturating_sub(1)
    };
    u32::try_from(annees).unwrap_or(0)
}

/// Jours ouvrés de congés d'ancienneté Syntec (5.1, 2.) dus pour `annees` d'ancienneté, calculés
/// par `CongesAnciennete` avec les paliers du référentiel.
///
/// # Errors
/// Règle Catala en échec.
pub fn jours_anciennete_syntec(params: &ParametresConges, annees: u32) -> Resultat<BigRational> {
    let paliers: Vec<PalierAnciennete> = params
        .syntec_paliers_anciennete
        .iter()
        .map(|(a, j)| PalierAnciennete {
            annees: a.clone(),
            jours: j.clone(),
        })
        .collect();
    let r: CongesAnciennete = appeler(
        "CongesAnciennete",
        paie_regles::conges_payes::conges_anciennete,
        CongesAncienneteIn {
            annees_anciennete_in: BigInt::from(annees),
            paliers_in: paie_regles::runtime::array(paliers),
        },
    )?;
    Ok(r.jours_ouvres_supplementaires)
}

/// Mouvement de congés d'ancienneté Syntec à inscrire avec l'acquisition du mois `mois`, si ce
/// mois contient la date d'ouverture de la période de prise (le 1er du mois
/// `conges-periode-prise-mois-debut`, le 1er mai à défaut de stipulation : CCN 5.1, 2. et
/// L. 3141-13).
///
/// Cas couvert, sinon refus (`NonPrisEnCharge`, question juridique ouverte) : dossier en jours
/// ouvrés (l'unité de la convention : aucune conversion), période de référence du 1er juin au
/// 31 mai (R. 3141-4), refus seulement si des jours sont dus ; les jours vont à l'exercice qui contient la date d'ouverture, celui dont
/// les congés s'ouvrent ce jour-là. Une stipulation qui déplace la période de prise n'est pas
/// modélisée par [`ConfigConges`] : elle n'est pas prise en charge.
fn anciennete_du_mois(
    config: &ConfigConges,
    params: &ParametresConges,
    mois: &MoisAcquisition,
) -> Resultat<Option<NouveauMouvement>> {
    if !config.convention_syntec || BigInt::from(mois.periode.mois()) != params.prise_mois_debut {
        return Ok(None);
    }
    let ouverture = date(i32::from(mois.periode.annee()), mois.periode.mois(), 1)?;
    let non_pris = |quoi: String| -> Resultat<Option<NouveauMouvement>> {
        NonPrisEnChargeSnafu {
            quoi: format!("congés d'ancienneté de la convention Syntec au {ouverture} : {quoi}"),
        }
        .fail()
    };
    let Some(depuis) = mois.date_anciennete else {
        return non_pris(
            "date d'ancienneté du salarié non déclarée (aucune valeur par défaut)".to_owned(),
        );
    };
    let exercice = config.exercice_de(ouverture);
    let annees = annees_revolues(depuis, ouverture);
    let jours = jours_anciennete_syntec(params, annees)?;
    if !jours.is_positive() {
        return Ok(None);
    }
    if config.unite != UniteJours::Ouvres {
        return non_pris(
            "dossier en jours ouvrables : la convention compte ces jours en jours ouvrés, \
             conversion non sourcée"
                .to_owned(),
        );
    }
    if (
        config.debut_periode_reference.mois(),
        config.debut_periode_reference.jour(),
    ) != (6, 1)
    {
        return non_pris(
            "période de référence autre que du 1er juin au 31 mai : exercice de rattachement \
             non défini"
                .to_owned(),
        );
    }
    Ok(Some(NouveauMouvement {
        date: ouverture,
        exercice,
        nature: Nature::Acquisition,
        jours,
        nouvelle_echeance: None,
        source: Source::AncienneteSyntec {
            annees,
            appreciee_le: ouverture,
        },
    }))
}

impl Journal {
    /// Cumul de l'exercice avant la prochaine acquisition : celui de la dernière acquisition, sinon
    /// celui de la reprise, sinon nul.
    fn dernier_cumul(&self, e: Exercice) -> Option<CumulMois> {
        self.mouvements
            .iter()
            .rev()
            .filter(|m| m.exercice == e)
            .find_map(|m| match &m.source {
                Source::Acquisition { cumul, .. } if m.nature == Nature::Acquisition => {
                    Some(cumul.clone())
                }
                _ => None,
            })
            .or_else(|| self.couverture_reprise(e).map(|c| c.cumul.clone()))
    }

    /// Inscrit l'acquisition d'un mois de paie. Renvoie l'identifiant du mouvement et le nombre de
    /// jours acquis ce mois-ci (dans l'unité du journal, éventuellement nul).
    ///
    /// Le mois qui contient la date d'ouverture de la période de prise, un dossier Syntec reçoit
    /// aussi ses congés d'ancienneté (CCN 5.1, 2.), dans un second mouvement daté de ce jour
    /// (voir `anciennete_du_mois`). Atomique : en cas de refus, rien n'est inscrit.
    ///
    /// Un mois ne s'acquiert qu'une fois ; une correction passe par [`Journal::regulariser`].
    ///
    /// # Errors
    /// Parts de mois incohérentes, mois déjà acquis, unité du dossier différente de celle du
    /// journal, règle Catala en échec, congés d'ancienneté dus hors du cas couvert ou déjà
    /// attribués.
    pub fn acquerir_mois(
        &mut self,
        config: &ConfigConges,
        params: &ParametresConges,
        mois: &MoisAcquisition,
    ) -> Resultat<(u64, BigRational)> {
        self.acquerir(config, params, mois, None)
    }

    /// Inscrit l'acquisition d'un mois dont les parts sont **déclarées** par le gestionnaire (la
    /// clôture a refusé le mois : absence, arrêt, date d'ancienneté manquante…), avec son motif.
    /// Même calcul que [`Journal::acquerir_mois`] : la règle `AcquisitionConges` sur le cumul de
    /// l'exercice ; la déclaration est conservée dans le mouvement. Un mois antérieur à des mois
    /// déjà acquis de l'exercice s'ajoute au cumul : l'arrondi et le plafond portent toujours sur
    /// le total de la période.
    ///
    /// # Errors
    /// Celles de [`Journal::acquerir_mois`] ; motif ou auteur vide.
    pub fn acquerir_mois_declare(
        &mut self,
        config: &ConfigConges,
        params: &ParametresConges,
        mois: &MoisAcquisition,
        declaration: Declaration,
    ) -> Resultat<(u64, BigRational)> {
        if declaration.motif.trim().is_empty() || declaration.auteur.trim().is_empty() {
            return Err(invalide(
                "declaration",
                "une acquisition déclarée exige un motif et un auteur",
            ));
        }
        self.acquerir(config, params, mois, Some(declaration))
    }

    fn acquerir(
        &mut self,
        config: &ConfigConges,
        params: &ParametresConges,
        mois: &MoisAcquisition,
        declaration: Option<Declaration>,
    ) -> Resultat<(u64, BigRational)> {
        if config.unite != self.unite {
            return Err(invalide(
                "unite",
                "l'unité du dossier n'est pas celle du journal",
            ));
        }
        mois.controler()?;
        let anciennete = anciennete_du_mois(config, params, mois)?;
        if let Some(a) = &anciennete
            && self
                .jours_supplementaires_conventionnels(a.exercice)?
                .is_positive()
        {
            return Err(MouvementSnafu {
                raison: format!(
                    "l'exercice {} a déjà des congés d'ancienneté ou des jours supplémentaires \
                     repris : une nouvelle attribution pourrait les compter deux fois",
                    a.exercice.0
                ),
            }
            .build());
        }
        let premier = date(i32::from(mois.periode.annee()), mois.periode.mois(), 1)?;
        let dernier = date(
            i32::from(mois.periode.annee()),
            mois.periode.mois(),
            mois.periode.nombre_de_jours(),
        )?;
        let exercice = config.exercice_de(premier);
        if config.exercice_de(dernier) != exercice {
            return Err(invalide(
                "periode",
                "la période de référence ne commence pas au premier jour d'un mois : \
                 l'acquisition mensuelle n'est pas définie",
            ));
        }
        let deja = self.mouvements.iter().any(
            |m| matches!(&m.source, Source::Acquisition { mois: p, .. } if *p == mois.periode),
        ) || self
            .couverture_reprise(exercice)
            .is_some_and(|c| mois.periode <= c.jusqu_a);
        if deja {
            return Err(MouvementSnafu {
                raison: format!(
                    "le mois {} est déjà acquis ou couvert par la reprise de l'exercice",
                    mois.periode
                ),
            }
            .build());
        }
        let avant = self.dernier_cumul(exercice).unwrap_or_else(CumulMois::nul);
        let apres = CumulMois {
            travail_effectif: Nombre(add(
                avant.travail_effectif.valeur(),
                mois.travail_effectif.valeur(),
            )?),
            arret_non_professionnel: Nombre(add(
                avant.arret_non_professionnel.valeur(),
                mois.arret_non_professionnel.valeur(),
            )?),
            arret_avec_maintien: Nombre(add(
                avant.arret_avec_maintien.valeur(),
                mois.arret_avec_maintien.valeur(),
            )?),
        };
        // L. 3141-7 (entier supérieur) et L. 3141-3 (plafond de 30 jours ouvrables) portent sur le
        // total de la période, reprise comprise : le mois acquiert ce qui manque pour atteindre le
        // total du cumul.
        let total_apres = dans_l_unite(config, params, &total_ouvrables(config, params, &apres)?)?;
        let jours = crate::calc::sub(&total_apres, &self.acquis_legaux(exercice)?)?;
        if jours.is_negative() {
            return NonPrisEnChargeSnafu {
                quoi: format!(
                    "le droit déjà inscrit pour l'exercice {} dépasse celui du cumul de la période \
                     (L. 3141-3) : reprise à corriger",
                    exercice.0
                ),
            }
            .fail();
        }
        let mut copie = self.clone();
        let id = copie.ajouter(NouveauMouvement {
            date: dernier,
            exercice,
            nature: Nature::Acquisition,
            jours: jours.clone(),
            nouvelle_echeance: None,
            source: Source::Acquisition {
                mois: mois.periode,
                cumul: apres,
                declaration,
            },
        })?;
        if let Some(a) = anciennete {
            copie.ajouter(a)?;
        }
        *self = copie;
        Ok((id, jours))
    }

    /// Inscrit une régularisation motivée (reprise de compteur, correction). Ce n'est pas la
    /// saisie d'un solde : c'est un mouvement signé, attribué et daté.
    ///
    /// # Errors
    /// Jours nuls, motif ou auteur vide.
    pub fn regulariser(
        &mut self,
        date: Date,
        exercice: Exercice,
        jours: BigRational,
        motif: &str,
        auteur: &str,
    ) -> Resultat<u64> {
        self.ajouter(NouveauMouvement {
            date,
            exercice,
            nature: Nature::Regularisation,
            jours,
            nouvelle_echeance: None,
            source: Source::Saisie {
                motif: motif.to_owned(),
                auteur: auteur.to_owned(),
            },
        })
    }

    /// Total de jours acquis par les acquisitions mensuelles d'un exercice, dans l'unité du
    /// journal.
    ///
    /// # Errors
    /// Dépassement de calcul.
    pub fn acquis_mensuels(&self, e: Exercice) -> Resultat<BigRational> {
        somme(
            self.mouvements
                .iter()
                .filter(|m| m.exercice == e && matches!(m.source, Source::Acquisition { .. }))
                .map(|m| m.jours.valeur()),
        )
    }
}
