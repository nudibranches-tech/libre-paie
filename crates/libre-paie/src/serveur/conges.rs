//! Bordure des congés : le seul module du serveur qui appelle `paie-conges`.
//!
//! Fonctions pures : le compte lu dans le dépôt, le paramétrage du dossier, la date du jour et
//! l'utilisateur arrivent en paramètres ; le compte modifié sort, et le handler l'enregistre (par
//! comparaison de version). Aucune règle de droit ici : décompte, solde, transitions, prises et
//! acquisitions sont décidés par `paie-conges`. Les nombres affichés sont ceux qu'il rend.

use std::collections::BTreeSet;

use num_rational::BigRational;
use num_traits::One;
use paie_conges::demande::{self, Avertissement, Contexte, Demande, Effet, Etat, Role, TypeConge};
use paie_conges::{
    Declaration, ErreurConges, Exercice, Journal, MoisAcquisition, Nature, ParametresConges,
    ParametresEquivalence, PartReprise, PeriodeConge, Source, besoins_conges, besoins_equivalence,
    decompter, part_mois_contrat,
};
use paie_moteur::{Nombre, resoudre_instantane};
use paie_referentiel::time::{Date, OffsetDateTime};
use paie_referentiel::{Referentiel, SansSurcharges};
use paie_types::Periode;

use super::depot::{
    AcquisitionRefusee, CompteConges, DemandeConge, Geste, ParametrageConges, PartsMois,
    Regularisation, Trace,
};
use super::format;

/// Qui agit, et quand (date de la bordure, identifiant de l'utilisateur).
#[derive(Debug, Clone)]
pub(crate) struct Acte {
    /// Date du jour.
    pub(crate) date: Date,
    /// Identifiant de l'utilisateur (jamais son nom).
    pub(crate) utilisateur: String,
    /// Qualité dans le workflow.
    pub(crate) role: Role,
}

/// Décision sur une demande.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Decision {
    /// L'employeur (ou le manager) valide.
    ValiderEmployeur,
    /// L'employeur (ou le manager) refuse.
    RefuserEmployeur {
        /// Motif.
        motif: String,
    },
    /// Le gestionnaire valide.
    ValiderGestionnaire,
    /// Le gestionnaire refuse.
    RefuserGestionnaire {
        /// Motif.
        motif: String,
    },
    /// Annulation.
    Annuler,
}

impl Decision {
    fn libelle(&self) -> &'static str {
        match self {
            Self::ValiderEmployeur => "valider (employeur)",
            Self::RefuserEmployeur { .. } => "refuser (employeur)",
            Self::ValiderGestionnaire => "valider (gestionnaire)",
            Self::RefuserGestionnaire { .. } => "refuser (gestionnaire)",
            Self::Annuler => "annuler",
        }
    }

    fn evenement(&self) -> (demande::Evenement, Geste) {
        match self {
            Self::ValiderEmployeur => (demande::Evenement::ValiderManager, Geste::ValideeEmployeur),
            Self::RefuserEmployeur { motif } => (
                demande::Evenement::RefuserManager {
                    motif: motif.clone(),
                },
                Geste::RefuseeEmployeur,
            ),
            Self::ValiderGestionnaire => (
                demande::Evenement::ValiderGestionnaire,
                Geste::ValideeGestionnaire,
            ),
            Self::RefuserGestionnaire { motif } => (
                demande::Evenement::RefuserGestionnaire {
                    motif: motif.clone(),
                },
                Geste::RefuseeGestionnaire,
            ),
            Self::Annuler => (demande::Evenement::Annuler, Geste::Annulee),
        }
    }
}

/// Refus d'une opération sur les congés : rien n'est enregistré.
#[derive(Debug)]
pub(crate) enum RefusConges {
    /// Une année de la période n'a pas de calendrier des jours fériés déclaré.
    Calendrier {
        /// Année sans calendrier.
        annee: i32,
    },
    /// Le compteur de la période de référence sur laquelle le congé serait imputé est incomplet
    /// (acquisition refusée, non régularisée) : pas de congés payés sur cette période.
    CompteurIncomplet {
        /// Motif de l'acquisition refusée.
        motif: String,
    },
    /// Aucune demande de ce numéro.
    DemandeInconnue {
        /// Numéro.
        id: u64,
    },
    /// La décision n'est pas possible dans l'état de la demande (ou pas pour ce rôle).
    Interdite {
        /// Décision demandée.
        decision: &'static str,
        /// État de la demande.
        etat: String,
    },
    /// Refus de `paie-conges` (chevauchement, solde, période, motif absent…).
    Conges(ErreurConges),
    /// Saisie refusée par la bordure (motif en français).
    Saisie(String),
}

impl From<ErreurConges> for RefusConges {
    fn from(e: ErreurConges) -> Self {
        Self::Conges(e)
    }
}

impl std::fmt::Display for RefusConges {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Calendrier { annee } => write!(
                f,
                "le calendrier des jours fériés chômés de {annee} n'est pas déclaré pour ce dossier : \
                 le décompte des jours serait faux, la demande est refusée"
            ),
            Self::CompteurIncomplet { motif } => write!(
                f,
                "le congé serait pris sur une période de référence dont le compteur est incomplet \
                 ({motif}) : il ne peut être ni demandé ni validé tant que le mois n'est pas \
                 régularisé"
            ),
            Self::DemandeInconnue { id } => write!(f, "aucune demande n° {id} pour ce salarié"),
            Self::Interdite { decision, etat } => write!(
                f,
                "« {decision} » n'est pas possible : la demande est {etat}"
            ),
            Self::Conges(e) => write!(f, "{}", expliquer(e)),
            Self::Saisie(m) => write!(f, "{m}"),
        }
    }
}

fn role_fr(r: Role) -> &'static str {
    match r {
        Role::Salarie => "le salarié",
        Role::Manager => "l'employeur",
        Role::Gestionnaire => "le gestionnaire",
    }
}

fn etat_fr(e: &Etat) -> &'static str {
    match e {
        Etat::EnAttenteManager => "en attente de l'employeur",
        Etat::EnAttenteGestionnaire => "en attente du gestionnaire",
        Etat::Validee => "validée",
        Etat::Refusee { .. } => "refusée",
        Etat::Annulee { .. } => "annulée",
    }
}

/// Message français d'une erreur de `paie-conges`.
fn expliquer(e: &ErreurConges) -> String {
    match e {
        ErreurConges::Chevauchement { avec } => {
            format!("la période chevauche la demande n° {avec}, toujours active")
        }
        ErreurConges::SoldeInsuffisant { manque } => format!(
            "solde insuffisant : il manque {} jour(s), et le dossier bloque les demandes au-delà du solde",
            format::valeur_canonique(manque)
        ),
        autre => autre.to_string(),
    }
}

/// Libellé d'un type de congé.
pub(crate) fn type_fr(t: TypeConge) -> &'static str {
    match t {
        TypeConge::CongesPayes => "Congés payés",
        TypeConge::CongeSansSolde => "Congé sans solde",
        TypeConge::EvenementFamilial => "Événement familial",
    }
}

/// Libellé de l'état d'une demande.
pub(crate) fn libelle_etat(e: &Etat) -> String {
    match e {
        Etat::Refusee { par, motif } => format!("refusée par {} : {motif}", role_fr(*par)),
        Etat::Annulee { par } => format!("annulée par {}", role_fr(*par)),
        autre => etat_fr(autre).to_owned(),
    }
}

/// Libellé d'un geste de l'historique.
pub(crate) fn libelle_geste(g: Geste) -> &'static str {
    match g {
        Geste::Saisie => "Saisie de la demande",
        Geste::ValideeEmployeur => "Validée par l'employeur",
        Geste::RefuseeEmployeur => "Refusée par l'employeur",
        Geste::ValideeGestionnaire => "Validée par le gestionnaire : prise inscrite au compteur",
        Geste::RefuseeGestionnaire => "Refusée par le gestionnaire",
        Geste::Annulee => "Annulée",
    }
}

/// Qualité de l'acteur, pour l'historique.
pub(crate) fn libelle_role(r: Role) -> &'static str {
    match r {
        Role::Salarie => "salarié",
        Role::Manager => "employeur",
        Role::Gestionnaire => "gestionnaire",
    }
}

/// Jours écrits en français (`2,5`), tels que `paie-conges` les rend.
pub(crate) fn jours(r: &BigRational) -> String {
    format::quantite(&Nombre(r.clone()))
}

/// Compte vide d'un salarié qui n'a encore aucun mouvement.
pub(crate) fn compte_vide(p: &ParametrageConges) -> CompteConges {
    CompteConges {
        version: 0,
        journal: Journal::nouveau(p.config.unite),
        demandes: Vec::new(),
        acquisitions_refusees: Vec::new(),
        date_anciennete: None,
        remunerations: Vec::new(),
    }
}

/// Refuse un congé payé dont l'une des prises toucherait une période de référence au compteur
/// incomplet. `apres` est le journal avec la prise inscrite, `avant` celui d'avant : seuls les
/// mouvements ajoutés comptent.
fn controler_imputation(
    compte: &CompteConges,
    avant: &Journal,
    apres: &Journal,
) -> Result<(), RefusConges> {
    for m in apres.mouvements().iter().skip(avant.mouvements().len()) {
        if let Some(r) = compte.refus_ouvert(m.exercice) {
            return Err(RefusConges::CompteurIncomplet {
                motif: r.motif.clone(),
            });
        }
    }
    Ok(())
}

fn controler_calendrier(p: &ParametrageConges, periode: &PeriodeConge) -> Result<(), RefusConges> {
    for annee in periode.debut.year()..=periode.fin.year() {
        if !p.annees_calendrier.contains(&annee) {
            return Err(RefusConges::Calendrier { annee });
        }
    }
    Ok(())
}

fn feries(p: &ParametrageConges) -> &BTreeSet<Date> {
    &p.feries_chomes
}

fn avertir(a: &Avertissement) -> String {
    match a {
        Avertissement::SoldeInsuffisant { manque } => format!(
            "solde insuffisant : il manque {} jour(s) ; le dossier accepte la demande et le signale",
            jours(manque)
        ),
    }
}

/// Saisit une demande (le salarié, ou le gestionnaire pour son compte).
///
/// # Errors
/// Calendrier non déclaré, compteur incomplet (congés payés), refus de `paie-conges`.
pub(crate) fn soumettre(
    compte: &CompteConges,
    p: &ParametrageConges,
    type_conge: TypeConge,
    periode: PeriodeConge,
    acte: &Acte,
) -> Result<CompteConges, RefusConges> {
    controler_calendrier(p, &periode)?;
    if type_conge == TypeConge::CongesPayes && compte.incomplet() {
        // Prise simulée sur une copie : les périodes qu'elle toucherait doivent être complètes.
        let mut essai = compte.journal.clone();
        essai.prendre_periode(&p.config, u64::MAX, &periode, feries(p))?;
        controler_imputation(compte, &compte.journal, &essai)?;
    }
    let jours = decompter(&p.config, &periode, feries(p))?;
    let solde = compte.journal.solde_disponible(&p.config, periode.debut)?;
    let autres: Vec<Demande> = compte.demandes.iter().map(|d| d.demande.clone()).collect();
    let id = compte
        .demandes
        .iter()
        .map(|d| d.demande.id)
        .max()
        .map_or(Some(1), |m| m.checked_add(1))
        .ok_or_else(|| {
            RefusConges::Conges(ErreurConges::Calcul {
                raison: "numéro de demande".to_owned(),
            })
        })?;
    let ctx = Contexte {
        date_du_jour: acte.date,
        politique_solde: p.config.politique_solde,
        solde_disponible: solde,
        autres_demandes: &autres,
    };
    let t = demande::soumettre(id, type_conge, periode, jours, &ctx)?;
    let mut suivant = compte.clone();
    suivant.demandes.push(DemandeConge {
        demande: t.demande,
        historique: vec![Trace {
            date: acte.date,
            geste: Geste::Saisie,
            role: acte.role,
            utilisateur: acte.utilisateur.clone(),
            avertissement: t.avertissements.first().map(avertir),
        }],
    });
    Ok(suivant)
}

/// Applique une décision à la demande `id`, et ses effets sur le journal : la validation du
/// gestionnaire inscrit la prise des congés payés, l'annulation d'une demande validée la
/// contre-passe.
///
/// # Errors
/// Demande inconnue, calendrier non déclaré, compteur incomplet, refus de `paie-conges` : le
/// compte rendu n'est jamais partiellement modifié.
pub(crate) fn decider(
    compte: &CompteConges,
    p: &ParametrageConges,
    id: u64,
    decision: &Decision,
    acte: &Acte,
) -> Result<CompteConges, RefusConges> {
    let rang = compte
        .demandes
        .iter()
        .position(|d| d.demande.id == id)
        .ok_or(RefusConges::DemandeInconnue { id })?;
    let mut suivant = compte.clone();
    let courante = suivant
        .demandes
        .get(rang)
        .ok_or(RefusConges::DemandeInconnue { id })?
        .demande
        .clone();
    let (evenement, geste) = decision.evenement();
    let autres: Vec<Demande> = compte
        .demandes
        .iter()
        .filter(|d| d.demande.id != id)
        .map(|d| d.demande.clone())
        .collect();
    let solde = compte
        .journal
        .solde_disponible(&p.config, courante.periode.debut)?;
    let ctx = Contexte {
        date_du_jour: acte.date,
        politique_solde: p.config.politique_solde,
        solde_disponible: solde,
        autres_demandes: &autres,
    };
    let t = demande::transition(&courante, acte.role, &evenement, &ctx).map_err(|e| match e {
        // Transition non prévue par la machine à états : message en français, sans le `Debug`.
        ErreurConges::Transition { raison }
            if raison.contains("n'est pas possible dans l'état") =>
        {
            RefusConges::Interdite {
                decision: decision.libelle(),
                etat: libelle_etat(&courante.etat),
            }
        }
        autre => RefusConges::Conges(autre),
    })?;
    let mut avertissements: Vec<String> = t.avertissements.iter().map(avertir).collect();
    for effet in &t.effets {
        match effet {
            Effet::EnregistrerPrise {
                type_conge: TypeConge::CongesPayes,
                ..
            } => {
                controler_calendrier(p, &courante.periode)?;
                let r =
                    suivant
                        .journal
                        .prendre_periode(&p.config, id, &courante.periode, feries(p))?;
                controler_imputation(compte, &compte.journal, &suivant.journal)?;
                if let Some(m) = r.manque {
                    avertissements.push(format!(
                        "la prise dépasse le solde de {} jour(s) : le dépassement est imputé à la période en cours",
                        jours(&m)
                    ));
                }
            }
            Effet::AnnulerPrise {
                type_conge: TypeConge::CongesPayes,
                ..
            } => {
                suivant.journal.annuler_prises(acte.date, id)?;
            }
            // Congés sans effet sur le compteur ; notifications : aucun canal aujourd'hui.
            Effet::EnregistrerPrise { .. }
            | Effet::AnnulerPrise { .. }
            | Effet::NotifierManager { .. }
            | Effet::NotifierGestionnaire { .. }
            | Effet::NotifierSalarie { .. } => {}
        }
    }
    let cible = suivant
        .demandes
        .get_mut(rang)
        .ok_or(RefusConges::DemandeInconnue { id })?;
    cible.demande = t.demande;
    cible.historique.push(Trace {
        date: acte.date,
        geste,
        role: acte.role,
        utilisateur: acte.utilisateur.clone(),
        avertissement: (!avertissements.is_empty()).then(|| avertissements.join(" ; ")),
    });
    Ok(suivant)
}

/// Paramètres de congés en vigueur le dernier jour de `mois`, tels que connus à `connu_a`.
///
/// # Errors
/// Paramètre irrésoluble (message en français).
pub(crate) fn parametres_du_mois(
    referentiel: &Referentiel,
    connu_a: OffsetDateTime,
    mois: Periode,
) -> Result<ParametresConges, String> {
    let fin = paie_referentiel::time::Date::from_calendar_date(
        i32::from(mois.annee()),
        paie_referentiel::time::Month::try_from(mois.mois()).map_err(|e| e.to_string())?,
        mois.nombre_de_jours(),
    )
    .map_err(|e| e.to_string())?;
    let instantane = resoudre_instantane(
        referentiel,
        &besoins_conges(),
        fin,
        connu_a,
        &SansSurcharges,
    )
    .map_err(|e| e.to_string())?;
    ParametresConges::depuis_instantane(&instantane).map_err(|e| e.to_string())
}

/// Premier et dernier jour d'un mois de paie.
fn bornes_mois(mois: Periode) -> Result<(Date, Date), String> {
    super::reprise_conges::bornes(mois)
}

/// Parts du mois de paie `mois` pour un salarié **sans absence ni arrêt** dans le mois (la clôture
/// le vérifie) : un mois entier de travail effectif si le contrat le couvre en entier ; sinon, pour
/// une entrée ou une sortie dans le mois, l'équivalence de L. 3141-4 calculée par `paie-conges`
/// (`Conges_payes.EquivalenceMois`), avec les paramètres en vigueur le dernier jour du mois tels que
/// connus à `connu_a`.
///
/// # Errors
/// Mois hors du contrat, paramètre irrésoluble, règle en échec (message en français).
pub(crate) fn parts_presence(
    referentiel: &Referentiel,
    connu_a: OffsetDateTime,
    mois: Periode,
    contrat: &paie_moteur::Contrat,
) -> Result<PartsMois, String> {
    let (premier, dernier) = bornes_mois(mois)?;
    if contrat.date_debut <= premier && contrat.date_fin.is_none_or(|f| f >= dernier) {
        return Ok(PartsMois::travail(Nombre(BigRational::one())));
    }
    let instantane = resoudre_instantane(
        referentiel,
        &besoins_equivalence(),
        dernier,
        connu_a,
        &SansSurcharges,
    )
    .map_err(|e| e.to_string())?;
    let params =
        ParametresEquivalence::depuis_instantane(&instantane).map_err(|e| e.to_string())?;
    part_mois_contrat(&params, mois, contrat.date_debut, contrat.date_fin)
        .map(|part| PartsMois::travail(Nombre(part)))
        .map_err(|e| e.to_string())
}

/// Inscrit au journal l'acquisition de `mois` pour ces parts (règle Catala de `paie-conges`,
/// paramètres du référentiel en vigueur le dernier jour du mois, connus à `connu_a`), déclarée si
/// `declaration` est donnée. Le mois d'ouverture de la période de prise, `paie-conges` attribue
/// aussi les congés d'ancienneté Syntec à partir de [`CompteConges::date_anciennete`]. Renvoie les
/// jours acquis pour le mois.
#[allow(clippy::too_many_arguments)]
fn inscrire(
    compte: &mut CompteConges,
    p: &ParametrageConges,
    referentiel: &Referentiel,
    connu_a: OffsetDateTime,
    mois: Periode,
    contrat: (Date, Option<Date>),
    parts: &PartsMois,
    declaration: Option<Declaration>,
) -> Result<BigRational, String> {
    let params = parametres_du_mois(referentiel, connu_a, mois)?;
    let m = MoisAcquisition {
        periode: mois,
        debut_contrat: contrat.0,
        fin_contrat: contrat.1,
        travail_effectif: parts.travail_effectif.clone(),
        arret_non_professionnel: parts.arret_non_professionnel.clone(),
        arret_avec_maintien: parts.arret_avec_maintien.clone(),
        date_anciennete: compte.date_anciennete,
    };
    let r = match declaration {
        None => compte.journal.acquerir_mois(&p.config, &params, &m),
        Some(d) => compte
            .journal
            .acquerir_mois_declare(&p.config, &params, &m, d),
    };
    r.map(|(_, jours)| jours).map_err(|e| e.to_string())
}

/// Compte rendu d'une acquisition : jours du mois, part de mois si elle n'est pas entière, congés
/// d'ancienneté inscrits depuis le mouvement `avant`.
fn compte_rendu_acquisition(
    compte: &CompteConges,
    avant: usize,
    mois: Periode,
    jours: &BigRational,
    parts: &PartsMois,
) -> String {
    let mut texte = format!(
        "{} jour(s) acquis pour {}",
        jours_fr(jours),
        format::periode(mois)
    );
    if parts.travail_effectif.valeur() != &BigRational::one() || !parts.nulles_hors_travail() {
        texte.push_str(&format!(
            " ({} mois de travail effectif{})",
            format::quantite(&parts.travail_effectif),
            if parts.nulles_hors_travail() {
                String::new()
            } else {
                format!(
                    ", {} mois d'arrêt non professionnel dont {} avec maintien",
                    format::quantite(&parts.arret_non_professionnel),
                    format::quantite(&parts.arret_avec_maintien)
                )
            }
        ));
    }
    for m in compte.journal.mouvements().iter().skip(avant) {
        if let Source::AncienneteSyntec {
            annees,
            appreciee_le,
        } = &m.source
        {
            texte.push_str(&format!(
                " ; {} jour(s) de congés d'ancienneté Syntec ({annees} an(s) au {}) pour la période de référence {}–{}",
                jours_fr(m.jours.valeur()),
                format::date(*appreciee_le),
                m.exercice.0,
                m.exercice.0.saturating_add(1)
            ));
        }
    }
    texte
}

/// Inscrit au compte l'acquisition du mois clos `mois` : `parts` sont les parts établies par la
/// clôture ([`parts_presence`]), ou le motif qui l'en a empêchée (absence, arrêt : équivalence de
/// L. 3141-4 non formalisée). Un refus, de la clôture ou de `paie-conges` (date d'ancienneté non
/// déclarée, mois hors du contrat…), est consigné dans [`CompteConges::acquisitions_refusees`] :
/// la période de référence du mois devient incomplète jusqu'à sa régularisation
/// ([`regulariser_mois`]). Les autres mois s'acquièrent normalement : le cumul de la période les
/// porte, l'arrondi et le plafond s'appliquent au total, et le mois régularisé s'y ajoutera.
///
/// Renvoie le compte rendu en français (jours acquis, congés d'ancienneté, ou refus).
pub(crate) fn acquerir_mois_clos(
    compte: &mut CompteConges,
    p: &ParametrageConges,
    referentiel: &Referentiel,
    connu_a: OffsetDateTime,
    mois: Periode,
    contrat: &paie_moteur::Contrat,
    parts: Result<PartsMois, String>,
) -> String {
    let avant = compte.journal.mouvements().len();
    let dates = (contrat.date_debut, contrat.date_fin);
    let resultat = match &parts {
        Ok(x) => inscrire(compte, p, referentiel, connu_a, mois, dates, x, None),
        Err(motif) => Err(motif.clone()),
    };
    match (resultat, parts) {
        (Ok(jours), Ok(x)) => compte_rendu_acquisition(compte, avant, mois, &jours, &x),
        (Err(motif), parts) => {
            let texte = format!("acquisition de {mois} refusée : {motif}");
            let exercice = bornes_mois(mois)
                .map(|(premier, _)| p.config.exercice_de(premier))
                .unwrap_or(Exercice(i32::from(mois.annee())));
            compte.acquisitions_refusees.push(AcquisitionRefusee {
                mois,
                exercice,
                motif: texte.clone(),
                debut_contrat: contrat.date_debut,
                fin_contrat: contrat.date_fin,
                parts: parts.ok(),
                regularisation: None,
            });
            texte
        }
        (Ok(_), Err(motif)) => motif,
    }
}

/// Acquisition d'un mois **entier** hors clôture (historique de la démonstration) : un mois que
/// le contrat ne couvre pas en entier est refusé comme par la clôture d'un mois avec absence (il
/// se régularise), un mois couvert s'acquiert. Voir [`acquerir_mois_clos`].
pub(crate) fn acquerir_mois_entier(
    compte: &mut CompteConges,
    p: &ParametrageConges,
    referentiel: &Referentiel,
    connu_a: OffsetDateTime,
    mois: Periode,
    contrat: &paie_moteur::Contrat,
) -> String {
    let hors = paie_conges::mois_hors_contrat(mois, contrat.date_debut, contrat.date_fin)
        .map_err(|e| e.to_string());
    let parts = bornes_mois(mois).and_then(|(premier, dernier)| {
        if hors? {
            // `paie-conges` refuse le mois, avec le motif de L. 3141-3.
            Ok(PartsMois::travail(Nombre(BigRational::one())))
        } else if contrat.date_debut > premier {
            Err(format!(
                "{mois} n'est pas couvert en entier par le contrat (entrée le {}) : seule la \
                 clôture applique l'équivalence de L. 3141-4",
                format::date(contrat.date_debut)
            ))
        } else if let Some(sortie) = contrat.date_fin.filter(|f| *f < dernier) {
            Err(format!(
                "{mois} n'est pas couvert en entier par le contrat (sortie le {}) : seule la \
                 clôture applique l'équivalence de L. 3141-4",
                format::date(sortie)
            ))
        } else {
            Ok(PartsMois::travail(Nombre(BigRational::one())))
        }
    });
    acquerir_mois_clos(compte, p, referentiel, connu_a, mois, contrat, parts)
}

fn jours_fr(r: &BigRational) -> String {
    jours(r)
}

/// Régularisation d'un mois refusé, saisie par le gestionnaire.
#[derive(Debug, Clone)]
pub(crate) struct SaisieRegularisation {
    /// Mois refusé.
    pub(crate) mois: Periode,
    /// Parts du mois déclarées. `None` : reprendre les parts établies par la clôture (relance).
    pub(crate) parts: Option<PartsMois>,
    /// Motif (obligatoire).
    pub(crate) motif: String,
}

/// Régularise un mois refusé par la clôture : inscrit son acquisition au journal pour les parts
/// déclarées par le gestionnaire (ou celles que la clôture avait établies), avec le motif et
/// l'auteur (`Journal::acquerir_mois_declare`), et consigne la régularisation dans le refus, qui
/// reste visible. Des parts toutes nulles (aucun travail effectif ni arrêt assimilé, mois hors du
/// contrat) n'inscrivent aucun jour. La période de référence redevient complète si c'était son
/// dernier refus ouvert.
///
/// # Errors
/// Aucun refus ouvert pour ce mois, motif vide, parts à reprendre absentes, refus de
/// `paie-conges` (parts hors de [0, 1], mois hors du contrat avec des parts, congés d'ancienneté
/// hors du cas couvert…) : rien n'est modifié.
pub(crate) fn regulariser_mois(
    compte: &CompteConges,
    p: &ParametrageConges,
    referentiel: &Referentiel,
    connu_a: OffsetDateTime,
    saisie: &SaisieRegularisation,
    acte: &Acte,
) -> Result<CompteConges, RefusConges> {
    let motif = saisie.motif.trim();
    if motif.is_empty() {
        return Err(RefusConges::Saisie(
            "une régularisation exige un motif".to_owned(),
        ));
    }
    let rang = compte
        .acquisitions_refusees
        .iter()
        .position(|r| r.mois == saisie.mois && r.regularisation.is_none())
        .ok_or_else(|| {
            RefusConges::Saisie(format!(
                "aucune acquisition refusée à régulariser pour {}",
                format::periode(saisie.mois)
            ))
        })?;
    let mut suivant = compte.clone();
    let refus = suivant
        .acquisitions_refusees
        .get(rang)
        .cloned()
        .ok_or_else(|| RefusConges::Saisie("refus introuvable".to_owned()))?;
    let parts = match (&saisie.parts, &refus.parts) {
        (Some(x), _) | (None, Some(x)) => x.clone(),
        (None, None) => {
            return Err(RefusConges::Saisie(format!(
                "la clôture n'a pas établi les parts de {} : déclarez-les",
                format::periode(saisie.mois)
            )));
        }
    };
    let jours = if parts.nulles() {
        BigRational::from_integer(0.into())
    } else {
        inscrire(
            &mut suivant,
            p,
            referentiel,
            connu_a,
            refus.mois,
            (refus.debut_contrat, refus.fin_contrat),
            &parts,
            Some(Declaration {
                motif: motif.to_owned(),
                auteur: acte.utilisateur.clone(),
            }),
        )
        .map_err(RefusConges::Saisie)?
    };
    let cible = suivant
        .acquisitions_refusees
        .get_mut(rang)
        .ok_or_else(|| RefusConges::Saisie("refus introuvable".to_owned()))?;
    cible.regularisation = Some(Regularisation {
        le: acte.date,
        par: acte.utilisateur.clone(),
        motif: motif.to_owned(),
        parts,
        jours: Nombre(jours),
    });
    Ok(suivant)
}

/// Déclare la date à partir de laquelle court l'ancienneté du salarié (congés d'ancienneté Syntec,
/// CCN art. 5.1, 2.). La date est celle que le dossier déclare **après** application de l'art. 3.7
/// de la CCN (KALIARTI000047513829) : contrats antérieurs déduits ou non, arrêts de plus de six mois
/// ininterrompus non comptés ; libre-paie compte ensuite des années révolues depuis cette date.
/// Refusée une fois des congés d'ancienneté attribués : la changer les fausserait.
///
/// Les mois refusés dont la clôture avait établi les parts (refus venu d'ailleurs, typiquement la
/// date d'ancienneté manquante le mois d'ouverture de la période de prise) sont **relancés** avec
/// la nouvelle date, au nom du déclarant, motif à l'appui ; un mois qui reste refusé reste ouvert,
/// sans erreur pour la déclaration.
///
/// # Errors
/// Congés d'ancienneté déjà attribués avec la date précédente.
pub(crate) fn declarer_anciennete(
    compte: &CompteConges,
    p: &ParametrageConges,
    referentiel: &Referentiel,
    connu_a: OffsetDateTime,
    date: Date,
    acte: &Acte,
) -> Result<CompteConges, RefusConges> {
    if compte
        .journal
        .mouvements()
        .iter()
        .any(|m| matches!(m.source, Source::AncienneteSyntec { .. }))
    {
        return Err(RefusConges::Saisie(
            "des congés d'ancienneté ont déjà été attribués avec la date précédente : la changer \
             fausserait le compteur (une correction passe par une régularisation motivée)"
                .to_owned(),
        ));
    }
    let mut suivant = compte.clone();
    suivant.date_anciennete = Some(date);
    let a_relancer: Vec<Periode> = suivant
        .refus_ouverts()
        .filter(|r| r.parts.is_some())
        .map(|r| r.mois)
        .collect();
    for mois in a_relancer {
        let saisie = SaisieRegularisation {
            mois,
            parts: None,
            motif: format!(
                "acquisition relancée après la déclaration de la date d'ancienneté ({})",
                format::date(date)
            ),
        };
        if let Ok(relance) = regulariser_mois(&suivant, p, referentiel, connu_a, &saisie, acte) {
            suivant = relance;
        }
    }
    Ok(suivant)
}

/// Reprise d'une période de référence tenue par un autre logiciel, saisie par le gestionnaire.
#[derive(Debug, Clone)]
pub(crate) struct SaisieReprise {
    /// Exercice (année du premier jour de la période de référence).
    pub(crate) exercice: Exercice,
    /// Jours de droit (hors jours supplémentaires).
    pub(crate) droit: BigRational,
    /// Jours supplémentaires déjà accordés (ancienneté, fractionnement).
    pub(crate) supplementaires: BigRational,
    /// Jours déjà pris dans l'ancien logiciel.
    pub(crate) pris: BigRational,
    /// Mois de travail effectif ou assimilés de la période jusqu'au dernier mois repris : ils
    /// entrent dans le cumul de la période, pour que l'arrondi (L. 3141-7) et le plafond
    /// (L. 3141-3) portent sur toute la période.
    pub(crate) mois_acquis: BigRational,
    /// Dernier mois couvert par la reprise (jours et rémunérations).
    pub(crate) jusqu_a: Periode,
    /// Rémunération brute de la période jusqu'à ce mois (L. 3141-24 I).
    pub(crate) remuneration: paie_types::Montant,
    /// Rémunération réputée perçue pendant les arrêts non professionnels.
    pub(crate) arrets_non_professionnels: paie_types::Montant,
    /// Motif.
    pub(crate) motif: String,
}

/// Inscrit la reprise d'une période de référence : jours au journal
/// (`Journal::reprendre_exercice`) et rémunérations de référence jusqu'au mois déclaré.
///
/// Aucun congé ne s'acquiert avant l'entrée chez le même employeur (C. trav. L. 3141-3) : les mois
/// repris sont bornés par les mois couverts par le contrat (`entree`, date de début du contrat
/// saisi), le mois d'entrée compris. Un transfert du contrat (L. 1224-1) ou un CDD suivi d'un CDI
/// (L. 1243-11) ne sont pas modélisés : la date de début du contrat saisi doit alors être celle du
/// premier contrat ; sinon la reprise est refusée (ADR-0023).
///
/// # Errors
/// Mois hors de la période de référence ou antérieur à l'entrée, mois repris au-delà de ceux du
/// contrat, période qui a déjà des mouvements ou des rémunérations, nombres refusés par
/// `paie-conges`, motif vide.
pub(crate) fn reprendre_exercice(
    compte: &CompteConges,
    p: &ParametrageConges,
    params: &ParametresConges,
    periode_en_cours: Periode,
    entree: Date,
    saisie: &SaisieReprise,
    acte: &Acte,
) -> Result<CompteConges, RefusConges> {
    let refus = |m: String| Err(RefusConges::Saisie(m));
    let debut = p.config.debut_exercice(saisie.exercice)?;
    let fin = p.config.fin_exercice(saisie.exercice)?;
    let rang = |d: Date| (d.year(), u8::from(d.month()));
    let mois = (i32::from(saisie.jusqu_a.annee()), saisie.jusqu_a.mois());
    if mois < rang(debut) || mois > rang(fin) {
        return refus(format!(
            "le dernier mois repris ({}) n'est pas dans la période de référence du {} au {}",
            format::periode(saisie.jusqu_a),
            format::date(debut),
            format::date(fin)
        ));
    }
    if saisie.jusqu_a >= periode_en_cours {
        return refus(format!(
            "le dernier mois repris ({}) doit précéder la paie en cours ({}) : ce mois et les \
             suivants s'acquièrent par la clôture, jamais deux fois",
            format::periode(saisie.jusqu_a),
            format::periode(periode_en_cours)
        ));
    }
    if saisie.remuneration < paie_types::Montant::ZERO
        || saisie.arrets_non_professionnels < paie_types::Montant::ZERO
        || saisie.arrets_non_professionnels > saisie.remuneration
    {
        return refus(
            "les rémunérations reprises sont positives ou nulles, celles des arrêts comprises dans \
             la rémunération brute"
                .to_owned(),
        );
    }
    if mois < rang(entree) {
        return refus(format!(
            "le dernier mois repris ({}) précède l'entrée du salarié le {} : aucun congé ne \
             s'acquiert avant l'entrée chez le même employeur (C. trav. L. 3141-3). Un transfert \
             du contrat ou un CDD suivi d'un CDI se saisissent avec la date de début du premier \
             contrat",
            format::periode(saisie.jusqu_a),
            format::date(entree)
        ));
    }
    // Premier mois que couvrent à la fois la période de référence et le contrat.
    let depuis = rang(debut).max(rang(entree));
    let mois_couverts = i64::from(mois.0.saturating_sub(depuis.0))
        .saturating_mul(12)
        .saturating_add(i64::from(mois.1))
        .saturating_sub(i64::from(depuis.1))
        .saturating_add(1);
    if saisie.mois_acquis < BigRational::from_integer(0.into())
        || saisie.mois_acquis > BigRational::from_integer(mois_couverts.into())
    {
        return refus(format!(
            "les mois de travail effectif repris sont compris entre 0 et les {mois_couverts} mois \
             de la période couverts par le contrat jusqu'au dernier mois repris (entrée le {} ; \
             C. trav. L. 3141-3 : rien ne s'acquiert avant l'entrée chez le même employeur)",
            format::date(entree)
        ));
    }
    if compte
        .remunerations
        .iter()
        .any(|r| r.exercice == saisie.exercice)
    {
        return refus(
            "cette période de référence a déjà des rémunérations (reprise ou clôture) : une reprise \
             ne s'ajoute qu'à une période vide"
                .to_owned(),
        );
    }
    let couverture = paie_conges::Couverture {
        jusqu_a: saisie.jusqu_a,
        cumul: paie_conges::CumulMois {
            travail_effectif: Nombre(saisie.mois_acquis.clone()),
            arret_non_professionnel: Nombre::zero(),
            arret_avec_maintien: Nombre::zero(),
        },
    };
    let plancher = paie_conges::droit_du_cumul_avant_arrondi(&p.config, params, &couverture.cumul)?;
    if saisie.droit < plancher {
        return refus(format!(
            "les jours de droit repris ({}) sont inférieurs au droit de {} mois de travail effectif \
             (au moins {} : L. 3141-3, avant l'arrondi de L. 3141-7) ; corrigez le droit ou le \
             nombre de mois",
            jours(&saisie.droit),
            jours(&saisie.mois_acquis),
            jours(&plancher)
        ));
    }
    let plafond = paie_conges::droit_du_cumul(&p.config, params, &couverture.cumul)?;
    if saisie.droit > plafond {
        return refus(format!(
            "les jours de droit repris ({}) dépassent le droit de {} mois de travail effectif \
             (au plus {} : L. 3141-3, arrondi de L. 3141-7) ; les jours en plus sont des jours \
             supplémentaires",
            jours(&saisie.droit),
            jours(&saisie.mois_acquis),
            jours(&plafond)
        ));
    }
    let mut suivant = compte.clone();
    suivant
        .journal
        .reprendre_exercice(&paie_conges::RepriseExercice {
            date: debut,
            exercice: saisie.exercice,
            droit: saisie.droit.clone(),
            supplementaires: saisie.supplementaires.clone(),
            pris: saisie.pris.clone(),
            couverture,
            motif: saisie.motif.clone(),
            auteur: acte.utilisateur.clone(),
        })?;
    suivant
        .remunerations
        .push(super::depot::RemunerationReference {
            exercice: saisie.exercice,
            brut: saisie.remuneration,
            arrets_non_professionnels: saisie.arrets_non_professionnels,
            origine: super::depot::OrigineRemuneration::Reprise {
                jusqu_a: saisie.jusqu_a,
                le: acte.date,
                par: acte.utilisateur.clone(),
                motif: saisie.motif.clone(),
            },
        });
    Ok(suivant)
}

/// Une ligne des compteurs : une période de référence.
#[derive(Debug, Clone)]
pub(crate) struct LigneCompteur {
    /// Premier jour de la période de référence.
    pub(crate) du: Date,
    /// Dernier jour.
    pub(crate) au: Date,
    /// Jours acquis (acquisitions et régularisations, reprise comprise).
    pub(crate) acquis: String,
    /// Jours pris (annulations déduites).
    pub(crate) pris: String,
    /// Solde de la période (somme de ses mouvements, pertes comprises).
    pub(crate) solde: String,
    /// Dernier jour pour prendre ces jours.
    pub(crate) echeance: Date,
}

/// Compteurs d'un salarié, une ligne par période de référence, et solde disponible à `a`.
///
/// # Errors
/// Refus de `paie-conges` (date hors calendrier, dépassement).
pub(crate) fn compteurs(
    compte: &CompteConges,
    p: &ParametrageConges,
    a: Date,
) -> Result<(Vec<LigneCompteur>, String), ErreurConges> {
    let mut lignes = Vec::new();
    for e in compte.journal.exercices() {
        lignes.push(LigneCompteur {
            du: p.config.debut_exercice(e)?,
            au: p.config.fin_exercice(e)?,
            acquis: jours(&compte.journal.droit_exercice(e)?),
            pris: jours(&compte.journal.pris_exercice(e)?),
            solde: jours(&compte.journal.solde_exercice(e)?),
            echeance: compte.journal.echeance(&p.config, e)?,
        });
    }
    let disponible = jours(&compte.journal.solde_disponible(&p.config, a)?);
    Ok((lignes, disponible))
}

/// Période de référence qui contient `a`.
///
/// # Errors
/// Date hors calendrier.
pub(crate) fn periode_de_reference(
    p: &ParametrageConges,
    a: Date,
) -> Result<(Date, Date), ErreurConges> {
    let e: Exercice = p.config.exercice_de(a);
    Ok((p.config.debut_exercice(e)?, p.config.fin_exercice(e)?))
}

/// Libellé de la nature et de la source d'un mouvement du journal.
pub(crate) fn libelle_mouvement(nature: Nature, source: &Source) -> String {
    match source {
        Source::Acquisition {
            mois,
            declaration: None,
            ..
        } => {
            format!("Acquisition de {} (règle Catala)", format::periode(*mois))
        }
        Source::Acquisition {
            mois,
            declaration: Some(d),
            ..
        } => format!(
            "Acquisition de {} sur parts déclarées (règle Catala) : {}",
            format::periode(*mois),
            d.motif
        ),
        Source::Fractionnement { .. } => "Jours de fractionnement".to_owned(),
        Source::Demande { demande } => format!("Prise, demande n° {demande}"),
        Source::AnnulationDemande { demande, .. } => {
            format!("Annulation de la prise, demande n° {demande}")
        }
        Source::RestitutionPerte { .. } => "Restitution d'une perte".to_owned(),
        Source::Echeance { .. } => "Perte à l'échéance".to_owned(),
        Source::ReportMaladie { .. } => "Report pour maladie".to_owned(),
        Source::AncienneteSyntec {
            annees,
            appreciee_le,
        } => format!(
            "Congés d'ancienneté Syntec, {annees} an(s) au {}",
            format::date(*appreciee_le)
        ),
        Source::Reprise { part, motif, .. } => match part {
            PartReprise::Droit => format!("Reprise, jours de droit : {motif}"),
            PartReprise::Supplementaires => format!("Reprise, jours supplémentaires : {motif}"),
            PartReprise::Pris => format!("Reprise, jours déjà pris : {motif}"),
        },
        Source::Saisie { motif, .. } => match nature {
            Nature::Regularisation => format!("Régularisation : {motif}"),
            _ => motif.clone(),
        },
    }
}

/// Demandes validées dont la période touche la période de paie `periode`.
pub(crate) fn validees_dans(compte: &CompteConges, periode: Periode) -> Vec<&DemandeConge> {
    let (a, m) = (i32::from(periode.annee()), periode.mois());
    let rang = |d: Date| (d.year(), u8::from(d.month()));
    compte
        .demandes
        .iter()
        .filter(|d| d.demande.etat == Etat::Validee)
        .filter(|d| {
            rang(d.demande.periode.debut) <= (a, m) && (a, m) <= rang(d.demande.periode.fin)
        })
        .collect()
}
