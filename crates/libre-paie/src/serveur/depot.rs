//! Dépôt de données du serveur : un **trait**, implémenté en mémoire
//! ([`super::memoire::DepotMemoire`], démonstration et tests) et sur PostgreSQL
//! ([`super::postgres::DepotPostgres`], `paie-stockage` : RLS forcée, chiffrement par dossier).
//!
//! Toute lecture et toute écriture reçoivent le [`Tenant`] de la session : aucune donnée n'est
//! accessible hors d'un contexte tenant (principe 5). Une donnée d'un autre cabinet est
//! [`ErreurDepot::Introuvable`], exactement comme une donnée qui n'existe pas : le serveur ne
//! révèle pas son existence.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;

use paie_conges::demande::{Demande, Role};
use paie_conges::{ConfigConges, Exercice, Journal};
use paie_dsn::generateur::{
    ContactEntree, EmetteurEntree, EntrepriseEntree, EnvoiEntree, EtablissementEntree,
    OrganismeEntree, SalarieEntree,
};
use paie_moteur::{EntreesBulletin, Nombre};
use paie_referentiel::time::{Date, OffsetDateTime};
use paie_types::{CabinetId, Montant, Periode};
use serde::Deserialize;
use snafu::Snafu;

use super::auth::autorisation::UtilisateurId;
use super::declaratif::DonneesDeclaratives;

/// Contexte tenant d'une requête : l'utilisateur authentifié et le cabinet que ses
/// habilitations désignent pour l'action demandée.
///
/// Les handlers n'en obtiennent un que par `Session::autoriser` (module `auth`). Le dépôt
/// PostgreSQL posera `lp.utilisateur_id` (et `lp.dossier_id`) à chaque transaction : la
/// RLS revérifie alors, en base, appartenance et mandat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tenant {
    cabinet: CabinetId,
    utilisateur: UtilisateurId,
}

impl Tenant {
    /// Contexte du `cabinet` pour `utilisateur`.
    pub(in crate::serveur) fn nouveau(cabinet: CabinetId, utilisateur: UtilisateurId) -> Self {
        Self {
            cabinet,
            utilisateur,
        }
    }

    /// Cabinet dont la requête peut lire et écrire les données.
    pub(crate) fn cabinet(&self) -> CabinetId {
        self.cabinet
    }

    /// Utilisateur authentifié (contexte `lp.utilisateur_id` de la RLS). Lu par le dépôt
    /// PostgreSQL ; le dépôt en mémoire est rangé par cabinet seulement.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn utilisateur(&self) -> &UtilisateurId {
        &self.utilisateur
    }
}

/// Erreurs du dépôt.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub(crate) enum ErreurDepot {
    /// Rien à ce chemin pour ce tenant (inexistant **ou** d'un autre cabinet).
    #[snafu(display("introuvable : {quoi}"))]
    Introuvable {
        /// Ce qui a été demandé.
        quoi: String,
    },
    /// Le dépôt est indisponible.
    #[snafu(display("dépôt indisponible : {raison}"))]
    Indisponible {
        /// Raison.
        raison: String,
    },
    /// L'écriture est refusée par une règle du dépôt (SIREN déjà enregistré, matricule en double,
    /// dossier de démonstration en lecture seule…). Le motif est publiable : aucune donnée.
    #[snafu(display("écriture refusée : {motif}"))]
    Refuse {
        /// Motif.
        motif: String,
    },
    /// Écriture concurrente : la donnée a changé depuis sa lecture. Rien n'est écrit.
    #[snafu(display("écriture concurrente : {quoi}"))]
    Concurrence {
        /// Ce qui a changé.
        quoi: String,
    },
}

/// Résultat d'une opération du dépôt.
pub(crate) type ResultatDepot<T> = Result<T, ErreurDepot>;

/// Cabinet (premier niveau de la hiérarchie).
#[derive(Debug, Clone)]
pub(crate) struct Cabinet {
    /// Identifiant.
    pub(crate) id: CabinetId,
    /// Nom affiché.
    pub(crate) nom: String,
}

/// Établissement d'un dossier employeur.
#[derive(Debug, Clone)]
pub(crate) struct Etablissement {
    /// Code court, unique dans le dossier.
    pub(crate) code: String,
    /// Désignation.
    pub(crate) nom: String,
    /// SIRET.
    pub(crate) siret: String,
    /// Code d'activité (NAF).
    pub(crate) naf: String,
    /// Commune affichée.
    pub(crate) commune: String,
    /// Taux AT/MP notifié (décimal, fraction : `0.009`), s'il est renseigné. Absent : le calcul
    /// des salariés de l'établissement est refusé (échec fermé), jamais une valeur par défaut.
    pub(crate) at_mp: Option<String>,
    /// Référence de la notification du taux AT/MP.
    pub(crate) at_mp_source: Option<String>,
    /// Entrées du moteur de niveau établissement, pour un établissement saisi. Absent : établissement
    /// de démonstration, dont les salariés portent les entrées d'un bulletin de référence.
    pub(crate) paie: Option<paie_moteur::Etablissement>,
}

/// Où en est la saisie du mois d'un dossier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cycle {
    /// Variables en cours de saisie : rien n'est calculé.
    Saisie,
    /// Le calcul a été lancé : les bulletins sont produits par le moteur.
    Calcule,
}

/// Dossier employeur.
#[derive(Debug, Clone)]
pub(crate) struct Dossier {
    /// Code court, unique dans le cabinet (chemin des URL).
    pub(crate) code: String,
    /// Raison sociale.
    pub(crate) raison_sociale: String,
    /// SIREN.
    pub(crate) siren: String,
    /// Adresse du siège (lignes).
    pub(crate) adresse: Vec<String>,
    /// Intitulé de la convention collective.
    pub(crate) convention: String,
    /// Période de paie en cours.
    pub(crate) periode: Periode,
    /// État de la saisie du mois.
    pub(crate) cycle: Cycle,
    /// Établissements.
    pub(crate) etablissements: Vec<Etablissement>,
    /// Entrées du moteur de niveau dossier, pour un dossier saisi. Absent : dossier de
    /// démonstration en lecture seule (entrées des bulletins de référence).
    pub(crate) paie: Option<paie_moteur::Dossier>,
    /// Contrats de prévoyance et de frais de santé du dossier (paramètres de portée tenant).
    /// Absents : le calcul échoue fermé (paramètres `psc-*` sans valeur).
    pub(crate) contrats_psc: Option<paie_moteur::ContratsPsc>,
}

impl Dossier {
    /// Établissement de code `code`.
    pub(crate) fn etablissement(&self, code: &str) -> Option<&Etablissement> {
        self.etablissements.iter().find(|e| e.code == code)
    }
}

/// Salarié d'un dossier, avec les entrées de paie du mois en cours.
#[derive(Clone)]
pub(crate) struct Salarie {
    /// Code court, unique dans le dossier.
    pub(crate) code: String,
    /// Nom affiché (NOM Prénom).
    pub(crate) nom: String,
    /// Matricule.
    pub(crate) matricule: String,
    /// Emploi occupé.
    pub(crate) emploi: String,
    /// Position dans la classification conventionnelle.
    pub(crate) classification: Option<String>,
    /// Code de l'établissement d'affectation.
    pub(crate) etablissement: String,
    /// Entrées du moteur pour la période en cours.
    pub(crate) entrees: EntreesBulletin,
    /// Instant de connaissance du référentiel retenu pour le calcul.
    pub(crate) connu_a: OffsetDateTime,
    /// Dates du congé pris dans le mois (mention du bulletin), si un congé est pris.
    pub(crate) conge: Option<(Date, Date)>,
    /// Le gestionnaire a confirmé la saisie du mois pour ce salarié.
    pub(crate) variables_confirmees: bool,
    /// Bulletin de référence (`tests/golden/cas/`) dont viennent les entrées de démonstration.
    pub(crate) cas_reference: Option<String>,
    /// Données saisies, d'où `entrees` est assemblé. Absent : salarié de démonstration.
    pub(crate) saisie: Option<SaisieSalarie>,
}

/// Saisie d'un dossier employeur (création ou modification), validée par `saisie.rs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SaisieDossier {
    /// Raison sociale.
    pub(crate) raison_sociale: String,
    /// SIREN (clé de Luhn vérifiée). Non modifiable après la création.
    pub(crate) siren: String,
    /// Adresse du siège, une à quatre lignes.
    pub(crate) adresse: Vec<String>,
    /// Intitulé de la convention collective.
    pub(crate) convention: String,
    /// Période de paie en cours.
    pub(crate) periode: Periode,
    /// Entrées du moteur de niveau dossier (IDCC, catégories d'effectif, régularisation RGDU).
    pub(crate) paie: paie_moteur::Dossier,
}

/// Saisie d'un établissement (création ou modification).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SaisieEtablissement {
    /// SIRET (clé vérifiée, commence par le SIREN du dossier). Non modifiable après la création.
    pub(crate) siret: String,
    /// Désignation.
    pub(crate) nom: String,
    /// Code NAF (`6202A`).
    pub(crate) naf: String,
    /// Commune affichée.
    pub(crate) commune: String,
    /// Entrées du moteur de niveau établissement (commune INSEE, territoire, versement mobilité,
    /// horaire collectif).
    pub(crate) paie: paie_moteur::Etablissement,
    /// Taux AT/MP notifié, en fraction décimale exacte (`0.009`).
    pub(crate) at_mp: Option<String>,
    /// Référence de la notification du taux AT/MP (exigée avec le taux).
    pub(crate) at_mp_source: Option<String>,
}

/// Identité d'un salarié, saisie à la création seulement : nom, prénoms et NIR sont chiffrés par
/// le dépôt PostgreSQL et ne sont pas modifiables (ADR-0015).
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct IdentiteSaisie {
    /// Nom de famille.
    pub(crate) nom: String,
    /// Prénoms.
    pub(crate) prenoms: String,
    /// NIR (clé vérifiée).
    pub(crate) nir: String,
}

impl std::fmt::Debug for IdentiteSaisie {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("IdentiteSaisie { .. }")
    }
}

impl IdentiteSaisie {
    /// Nom affiché : NOM Prénoms.
    pub(crate) fn nom_affiche(&self) -> String {
        format!("{} {}", self.nom.to_uppercase(), self.prenoms)
    }
}

/// Saisie de la fiche de paie d'un salarié : affectation, contrat Syntec, prélèvement à la source,
/// variables du mois en cours et cumuls de l'année.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SaisieSalarie {
    /// Matricule.
    pub(crate) matricule: String,
    /// Emploi occupé.
    pub(crate) emploi: String,
    /// Position de la classification Syntec (`2.1`).
    pub(crate) position: String,
    /// Coefficient de la classification Syntec.
    pub(crate) coefficient: u16,
    /// Code de l'établissement d'affectation.
    pub(crate) etablissement: String,
    /// Entrées du moteur de niveau salarié (ancienneté, prélèvement à la source).
    pub(crate) salarie: paie_moteur::Salarie,
    /// Contrat de travail.
    pub(crate) contrat: paie_moteur::Contrat,
    /// Variables du mois en cours.
    pub(crate) variables: paie_moteur::Variables,
    /// Cumuls de l'année arrêtés au mois précédent.
    pub(crate) cumuls: paie_moteur::Cumuls,
    /// Instant de la saisie : instant de connaissance du référentiel retenu pour le calcul.
    pub(crate) connu_a: OffsetDateTime,
}

impl SaisieSalarie {
    /// Classification affichée.
    pub(crate) fn classification(&self) -> String {
        format!(
            "Position {}, coefficient {}",
            self.position, self.coefficient
        )
    }

    /// Entrées du moteur, assemblées avec celles du dossier et de l'établissement. `None` si le
    /// dossier ou l'établissement n'a pas d'entrées saisies, ou si la période est illisible.
    pub(crate) fn entrees(&self, d: &Dossier) -> Option<EntreesBulletin> {
        let e = d.etablissement(&self.etablissement)?;
        Some(EntreesBulletin {
            periode: d.periode,
            date_fait_generateur: dernier_jour(d.periode)?,
            dossier: d.paie.clone()?,
            etablissement: e.paie.clone()?,
            salarie: self.salarie.clone(),
            contrat: self.contrat.clone(),
            variables: self.variables.clone(),
            cumuls: self.cumuls.clone(),
        })
    }
}

/// Dernier jour d'une période : date du fait générateur retenue pour une paie saisie (date d'effet
/// à laquelle le référentiel est lu, comme pour les bulletins de référence).
pub(crate) fn dernier_jour(p: Periode) -> Option<Date> {
    let mois = paie_referentiel::time::Month::try_from(p.mois()).ok()?;
    Date::from_calendar_date(i32::from(p.annee()), mois, p.nombre_de_jours()).ok()
}

/// Premier jour d'une période.
pub(crate) fn premier_jour(p: Periode) -> Option<Date> {
    let mois = paie_referentiel::time::Month::try_from(p.mois()).ok()?;
    Date::from_calendar_date(i32::from(p.annee()), mois, 1).ok()
}

/// Données déclaratives de la DSN d'un dossier : tout ce que la paie scellée ne porte pas
/// (identification de l'émetteur, organismes, NIR, contrat au sens DSN). Elles sont saisies,
/// jamais calculées ; le serveur n'y ajoute que le mois, l'instant de connaissance, la date de
/// constitution et les salariés, et force l'essai.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ParametresDsn {
    /// Envoi (logiciel, éditeur, point de dépôt).
    pub(crate) envoi: EnvoiEntree,
    /// Émetteur.
    pub(crate) emetteur: EmetteurEntree,
    /// Contact (`Debug` masqué par `paie-dsn`).
    pub(crate) contact: ContactEntree,
    /// Nature, type, fraction, numéro d'ordre, champ et devise de la déclaration.
    pub(crate) declaration: NatureDeclaration,
    /// Entreprise.
    pub(crate) entreprise: EntrepriseEntree,
    /// Établissements déclarés, par code d'établissement du dossier.
    pub(crate) etablissements: BTreeMap<String, EtablissementDsn>,
    /// Données déclaratives par code de salarié (`Debug` masqué par `paie-dsn`).
    pub(crate) salaries: BTreeMap<String, SalarieEntree>,
}

/// Nature et forme de la déclaration (S20.G00.05), sans le mois ni la date de constitution.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NatureDeclaration {
    /// Nature.
    pub(crate) nature: String,
    /// Type.
    pub(crate) type_declaration: String,
    /// Fraction.
    pub(crate) fraction: String,
    /// Numéro d'ordre.
    pub(crate) numero_ordre: String,
    /// Champ.
    pub(crate) champ: String,
    /// Devise.
    pub(crate) devise: String,
}

/// Un établissement déclaré et ses organismes destinataires.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EtablissementDsn {
    /// Établissement (NIC, adresse, IDCC).
    pub(crate) entree: EtablissementEntree,
    /// Urssaf.
    pub(crate) urssaf: OrganismeEntree,
    /// Groupe de protection sociale Agirc-Arrco.
    pub(crate) retraite_complementaire: Option<OrganismeEntree>,
}

/// Choix du dossier pour les congés : configuration de `paie-conges` et calendrier des jours
/// fériés chômés (une donnée du dossier, pas une règle).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParametrageConges {
    /// Configuration (unité, politique de solde, début de la période de référence…).
    pub(crate) config: ConfigConges,
    /// Années civiles dont le calendrier des jours fériés chômés est déclaré. Une demande qui
    /// touche une autre année est refusée (échec fermé) : un férié inconnu fausserait le décompte.
    pub(crate) annees_calendrier: BTreeSet<i32>,
    /// Jours fériés chômés de ces années.
    pub(crate) feries_chomes: BTreeSet<Date>,
}

/// Ce qui s'est passé sur une demande de congé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Geste {
    /// Saisie de la demande.
    Saisie,
    /// Validée par l'employeur ou le manager.
    ValideeEmployeur,
    /// Refusée par l'employeur ou le manager.
    RefuseeEmployeur,
    /// Validée par le gestionnaire : la prise est inscrite au journal.
    ValideeGestionnaire,
    /// Refusée par le gestionnaire.
    RefuseeGestionnaire,
    /// Annulée.
    Annulee,
}

/// Une ligne de l'historique d'une demande.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Trace {
    /// Date du geste (horloge de la bordure).
    pub(crate) date: Date,
    /// Geste.
    pub(crate) geste: Geste,
    /// Qualité de l'acteur dans le workflow.
    pub(crate) role: Role,
    /// Identifiant de l'utilisateur (jamais son nom).
    pub(crate) utilisateur: String,
    /// Avertissement remis au décideur (solde insuffisant signalé…).
    pub(crate) avertissement: Option<String>,
}

/// Une demande de congé et son historique.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct DemandeConge {
    /// La demande, telle que la machine à états de `paie-conges` l'a laissée.
    pub(crate) demande: Demande,
    /// Historique, du plus ancien au plus récent.
    pub(crate) historique: Vec<Trace>,
}

/// Le compte de congés d'un salarié : son journal et ses demandes, versionnés ensemble.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct CompteConges {
    /// Version lue : l'écriture n'aboutit que si elle n'a pas changé entre-temps.
    pub(crate) version: u64,
    /// Journal des mouvements (le compteur).
    pub(crate) journal: Journal,
    /// Demandes, dans l'ordre de leur identifiant.
    pub(crate) demandes: Vec<DemandeConge>,
    /// Acquisitions mensuelles refusées par la clôture (absence, arrêt, date d'ancienneté non
    /// déclarée…), dans l'ordre des clôtures, régularisées ou non. Tant qu'un mois n'est pas
    /// régularisé, le compteur de sa période de référence est **incomplet** : un congé payé imputé
    /// sur cette période ne peut être ni demandé, ni validé, ni payé par le bulletin (échec
    /// fermé). Les autres périodes ne sont pas touchées. Un refus n'est jamais effacé : sa
    /// régularisation s'y ajoute.
    pub(crate) acquisitions_refusees: Vec<AcquisitionRefusee>,
    /// Date à partir de laquelle court l'ancienneté du salarié dans l'entreprise, **déclarée**
    /// (congés d'ancienneté Syntec 5.1, 2.) ; aucune valeur par défaut.
    pub(crate) date_anciennete: Option<Date>,
    /// Rémunérations de la période de référence (L. 3141-24 I), par exercice : reprises d'un
    /// autre logiciel ou cumulées par les clôtures mensuelles.
    pub(crate) remunerations: Vec<RemunerationReference>,
}

impl CompteConges {
    /// Refus d'acquisition non régularisés.
    pub(crate) fn refus_ouverts(&self) -> impl Iterator<Item = &AcquisitionRefusee> {
        self.acquisitions_refusees
            .iter()
            .filter(|r| r.regularisation.is_none())
    }

    /// Premier refus non régularisé de la période de référence `e`, s'il y en a un.
    pub(crate) fn refus_ouvert(&self, e: Exercice) -> Option<&AcquisitionRefusee> {
        self.refus_ouverts().find(|r| r.exercice == e)
    }

    /// Vrai si une période de référence au moins est incomplète.
    pub(crate) fn incomplet(&self) -> bool {
        self.refus_ouverts().next().is_some()
    }
}

/// Parts d'un mois de paie, en mois (chacune entre 0 et 1), telles que `paie-conges` les reçoit
/// (`MoisAcquisition`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PartsMois {
    /// Travail effectif et périodes assimilées (accidents du travail compris, L. 3141-5).
    pub(crate) travail_effectif: Nombre,
    /// Arrêt non professionnel (L. 3141-5 7°).
    pub(crate) arret_non_professionnel: Nombre,
    /// Parmi lui, la part avec maintien de salaire conventionnel (CCN Syntec 5.5).
    pub(crate) arret_avec_maintien: Nombre,
}

impl PartsMois {
    /// Un mois de travail effectif.
    pub(crate) fn travail(part: Nombre) -> Self {
        Self {
            travail_effectif: part,
            arret_non_professionnel: Nombre::zero(),
            arret_avec_maintien: Nombre::zero(),
        }
    }

    /// Vrai si les parts d'arrêt sont nulles.
    pub(crate) fn nulles_hors_travail(&self) -> bool {
        self.arret_non_professionnel.valeur() == Nombre::zero().valeur()
            && self.arret_avec_maintien.valeur() == Nombre::zero().valeur()
    }

    /// Vrai si toutes les parts sont nulles.
    pub(crate) fn nulles(&self) -> bool {
        [
            &self.travail_effectif,
            &self.arret_non_professionnel,
            &self.arret_avec_maintien,
        ]
        .iter()
        .all(|n| n.valeur() == Nombre::zero().valeur())
    }
}

/// L'acquisition d'un mois refusée par la clôture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AcquisitionRefusee {
    /// Mois de paie.
    pub(crate) mois: Periode,
    /// Période de référence du mois : son compteur est incomplet tant que le refus est ouvert.
    pub(crate) exercice: Exercice,
    /// Motif du refus.
    pub(crate) motif: String,
    /// Premier jour du contrat à la clôture.
    pub(crate) debut_contrat: Date,
    /// Dernier jour du contrat à la clôture, s'il est connu.
    pub(crate) fin_contrat: Option<Date>,
    /// Parts du mois établies par la clôture, quand le refus vient d'ailleurs (date d'ancienneté
    /// non déclarée, paramètre absent…) : une relance les reprend telles quelles. Absentes quand
    /// la clôture n'a pas pu les établir (absence, arrêt) : le gestionnaire les déclare.
    pub(crate) parts: Option<PartsMois>,
    /// Régularisation, une fois faite.
    pub(crate) regularisation: Option<Regularisation>,
}

/// Régularisation d'un mois refusé : parts déclarées (ou reprises de la clôture), motif, auteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Regularisation {
    /// Date de la régularisation (horloge de la bordure).
    pub(crate) le: Date,
    /// Identifiant de l'utilisateur (jamais son nom).
    pub(crate) par: String,
    /// Motif.
    pub(crate) motif: String,
    /// Parts du mois retenues.
    pub(crate) parts: PartsMois,
    /// Jours inscrits au journal pour ce mois (congés d'ancienneté non compris).
    pub(crate) jours: Nombre,
}

/// D'où vient une rémunération de la période de référence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum OrigineRemuneration {
    /// Reprise d'un autre logiciel : cumul des mois de l'exercice jusqu'à `jusqu_a` inclus.
    Reprise {
        /// Dernier mois couvert par la reprise.
        jusqu_a: Periode,
        /// Date de la saisie.
        le: Date,
        /// Identifiant de l'utilisateur (jamais son nom).
        par: String,
        /// Motif.
        motif: String,
    },
    /// Brut du bulletin scellé d'un mois clos. `refus` : le bulletin porte un élément dont la
    /// place dans l'assiette du dixième n'est pas tranchée ; le mois n'est pas cumulé (montant
    /// nul) et l'indemnité de l'exercice sera refusée.
    Cloture {
        /// Mois clos.
        mois: Periode,
        /// Motif du refus de cumul, s'il y en a un.
        refus: Option<String>,
    },
}

/// Une rémunération de la période de référence d'un exercice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RemunerationReference {
    /// Exercice de congés.
    pub(crate) exercice: Exercice,
    /// Rémunération brute (L. 3141-24 I).
    pub(crate) brut: Montant,
    /// Rémunération réputée perçue pendant les arrêts non professionnels (L. 3141-24 I 4°).
    pub(crate) arrets_non_professionnels: Montant,
    /// Origine.
    pub(crate) origine: OrigineRemuneration,
}

/// Ce que la clôture a fait pour un salarié.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ClotureSalarie {
    /// Code du salarié.
    pub(crate) salarie: String,
    /// Empreinte du bulletin scellé clos.
    pub(crate) empreinte_bulletin: String,
    /// Compte rendu en français (jours acquis, congés d'ancienneté, rémunération cumulée ou refus).
    pub(crate) compte_rendu: Vec<String>,
}

/// Clôture d'une période de paie d'un dossier : la période est figée, définitivement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cloture {
    /// Période close.
    pub(crate) periode: Periode,
    /// Date de la clôture (horloge de la bordure).
    pub(crate) le: Date,
    /// Identifiant de l'utilisateur qui a clos (jamais son nom).
    pub(crate) par: String,
    /// Par salarié, dans l'ordre du dossier.
    pub(crate) salaries: Vec<ClotureSalarie>,
}

/// Le dépôt. Méthodes asynchrones natives (pas d'`async_trait`), futures `Send` pour axum.
pub(crate) trait Depot: Send + Sync + 'static {
    /// Vrai pour un dépôt de démonstration (données fictives) : seul cas où l'interface affiche
    /// le bandeau « démonstration ».
    fn demonstration(&self) -> bool {
        false
    }

    /// Le cabinet du tenant.
    fn cabinet(&self, t: &Tenant) -> impl Future<Output = ResultatDepot<Cabinet>> + Send;

    /// Dossiers du cabinet, dans un ordre stable.
    fn dossiers(&self, t: &Tenant) -> impl Future<Output = ResultatDepot<Vec<Dossier>>> + Send;

    /// Un dossier du cabinet.
    fn dossier(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Dossier>> + Send;

    /// Salariés d'un dossier, dans un ordre stable.
    fn salaries(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Vec<Salarie>>> + Send;

    /// Un salarié d'un dossier.
    fn salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
    ) -> impl Future<Output = ResultatDepot<Salarie>> + Send;

    /// Enregistre la confirmation de la saisie du mois d'un salarié.
    fn confirmer_variables(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;

    /// Change l'état de la saisie du mois d'un dossier.
    fn changer_cycle(
        &self,
        t: &Tenant,
        dossier: &str,
        cycle: Cycle,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;

    /// Données déclaratives de la DSN d'un dossier ; `None` si elles ne sont pas saisies.
    fn parametres_dsn(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Option<ParametresDsn>>> + Send;

    /// Paramétrage des congés d'un dossier ; `None` s'il n'est pas saisi.
    fn parametrage_conges(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Option<ParametrageConges>>> + Send;

    /// Compte de congés d'un salarié du dossier ; `None` s'il n'a encore aucun mouvement ni
    /// aucune demande (version 0).
    fn compte_conges(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
    ) -> impl Future<Output = ResultatDepot<Option<CompteConges>>> + Send;

    /// Clôtures du dossier, de la plus ancienne à la plus récente.
    fn clotures(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Vec<Cloture>>> + Send;

    /// Enregistre **atomiquement** la clôture d'une période et les comptes de congés qu'elle
    /// modifie : rien n'est écrit si la période n'est pas la période en cours du dossier ou est
    /// déjà close ([`ErreurDepot::Concurrence`]),
    /// si un salarié n'est pas du dossier ([`ErreurDepot::Introuvable`]) ou si un compte a changé
    /// depuis sa lecture ([`ErreurDepot::Concurrence`], même règle de version que
    /// [`Depot::enregistrer_compte_conges`]).
    fn cloturer(
        &self,
        t: &Tenant,
        dossier: &str,
        cloture: Cloture,
        comptes: Vec<(String, CompteConges)>,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;

    /// Remplace le compte de congés d'un salarié si sa version est toujours `compte.version`
    /// (0 : aucun compte) ; la version stockée devient `compte.version + 1`. Sinon :
    /// [`ErreurDepot::Concurrence`], rien n'est écrit.
    fn enregistrer_compte_conges(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
        compte: CompteConges,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;

    // --- Saisie (création et modification) ---
    //
    // Chaque écriture de saisie remet la paie du mois du dossier « en saisie » (calcul annulé)
    // dans la **même** transaction que l'écriture : aucun dossier ne reste « calculé » avec des
    // données modifiées.

    /// Crée un dossier employeur dans le cabinet du tenant (avec le mandat du cabinet). Renvoie son
    /// code. Refus : SIREN déjà enregistré.
    fn creer_dossier(
        &self,
        t: &Tenant,
        saisie: &SaisieDossier,
    ) -> impl Future<Output = ResultatDepot<String>> + Send;

    /// Modifie un dossier saisi (le SIREN ne change pas). Refus : dossier de démonstration.
    fn modifier_dossier(
        &self,
        t: &Tenant,
        dossier: &str,
        saisie: &SaisieDossier,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;

    /// Ajoute un établissement à un dossier saisi. Renvoie son code. Refus : SIRET déjà présent.
    fn creer_etablissement(
        &self,
        t: &Tenant,
        dossier: &str,
        saisie: &SaisieEtablissement,
    ) -> impl Future<Output = ResultatDepot<String>> + Send;

    /// Modifie un établissement saisi (le SIRET ne change pas).
    fn modifier_etablissement(
        &self,
        t: &Tenant,
        dossier: &str,
        etablissement: &str,
        saisie: &SaisieEtablissement,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;

    /// Ajoute un salarié à un dossier saisi. Renvoie son code. Sa saisie du mois n'est pas
    /// confirmée. Refus : matricule déjà présent.
    fn creer_salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        identite: &IdentiteSaisie,
        saisie: &SaisieSalarie,
    ) -> impl Future<Output = ResultatDepot<String>> + Send;

    /// Enregistre les contrats de prévoyance et de frais de santé d'un dossier saisi. Les fiches
    /// des salariés redeviennent « à confirmer » et leur instant de connaissance devient celui de
    /// ces contrats (sinon le calcul ne les verrait pas, ADR-0007).
    fn enregistrer_contrats_psc(
        &self,
        t: &Tenant,
        dossier: &str,
        contrats: &paie_moteur::ContratsPsc,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;

    /// Modifie la fiche d'un salarié saisi ; sa saisie du mois redevient « à confirmer ».
    fn modifier_salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
        saisie: &SaisieSalarie,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;

    // --- Données déclaratives et paramétrage des congés saisis (ADR-0022) ---

    /// Données déclaratives saisies d'un dossier, avec leur version (0 et vides : rien n'est
    /// saisi). Un dossier de démonstration n'en a pas : ses données DSN viennent des fichiers.
    fn donnees_declaratives(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<DonneesDeclaratives>> + Send;

    /// Remplace les données déclaratives d'un dossier saisi si leur version est toujours
    /// `donnees.version` ; la version stockée devient `donnees.version + 1`. Sinon :
    /// [`ErreurDepot::Concurrence`], rien n'est écrit. Refus : dossier de démonstration,
    /// établissement ou salarié qui n'est pas du dossier.
    fn enregistrer_donnees_declaratives(
        &self,
        t: &Tenant,
        dossier: &str,
        donnees: DonneesDeclaratives,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;

    /// Enregistre le paramétrage des congés d'un dossier saisi et remet la paie du mois « en
    /// saisie », dans la même écriture. Refus si un compte de congés existe et que le paramétrage
    /// change la tenue du compteur (unité, période de référence, jours décomptés).
    fn enregistrer_parametrage_conges(
        &self,
        t: &Tenant,
        dossier: &str,
        parametrage: &ParametrageConges,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;
}

/// Un dépôt partagé (deux sessions de test sur les mêmes données).
#[cfg(test)]
impl<D: Depot> Depot for std::sync::Arc<D> {
    fn clotures(
        &self,
        t: &Tenant,
        d: &str,
    ) -> impl Future<Output = ResultatDepot<Vec<Cloture>>> + Send {
        (**self).clotures(t, d)
    }
    fn cloturer(
        &self,
        t: &Tenant,
        d: &str,
        c: Cloture,
        comptes: Vec<(String, CompteConges)>,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        (**self).cloturer(t, d, c, comptes)
    }
    fn demonstration(&self) -> bool {
        (**self).demonstration()
    }
    fn cabinet(&self, t: &Tenant) -> impl Future<Output = ResultatDepot<Cabinet>> + Send {
        (**self).cabinet(t)
    }
    fn dossiers(&self, t: &Tenant) -> impl Future<Output = ResultatDepot<Vec<Dossier>>> + Send {
        (**self).dossiers(t)
    }
    fn dossier(&self, t: &Tenant, d: &str) -> impl Future<Output = ResultatDepot<Dossier>> + Send {
        (**self).dossier(t, d)
    }
    fn salaries(
        &self,
        t: &Tenant,
        d: &str,
    ) -> impl Future<Output = ResultatDepot<Vec<Salarie>>> + Send {
        (**self).salaries(t, d)
    }
    fn salarie(
        &self,
        t: &Tenant,
        d: &str,
        s: &str,
    ) -> impl Future<Output = ResultatDepot<Salarie>> + Send {
        (**self).salarie(t, d, s)
    }
    fn confirmer_variables(
        &self,
        t: &Tenant,
        d: &str,
        s: &str,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        (**self).confirmer_variables(t, d, s)
    }
    fn changer_cycle(
        &self,
        t: &Tenant,
        d: &str,
        c: Cycle,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        (**self).changer_cycle(t, d, c)
    }
    fn parametres_dsn(
        &self,
        t: &Tenant,
        d: &str,
    ) -> impl Future<Output = ResultatDepot<Option<ParametresDsn>>> + Send {
        (**self).parametres_dsn(t, d)
    }
    fn parametrage_conges(
        &self,
        t: &Tenant,
        d: &str,
    ) -> impl Future<Output = ResultatDepot<Option<ParametrageConges>>> + Send {
        (**self).parametrage_conges(t, d)
    }
    fn compte_conges(
        &self,
        t: &Tenant,
        d: &str,
        s: &str,
    ) -> impl Future<Output = ResultatDepot<Option<CompteConges>>> + Send {
        (**self).compte_conges(t, d, s)
    }
    fn enregistrer_compte_conges(
        &self,
        t: &Tenant,
        d: &str,
        s: &str,
        c: CompteConges,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        (**self).enregistrer_compte_conges(t, d, s, c)
    }
    fn creer_dossier(
        &self,
        t: &Tenant,
        s: &SaisieDossier,
    ) -> impl Future<Output = ResultatDepot<String>> + Send {
        (**self).creer_dossier(t, s)
    }
    fn enregistrer_contrats_psc(
        &self,
        t: &Tenant,
        d: &str,
        c: &paie_moteur::ContratsPsc,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        (**self).enregistrer_contrats_psc(t, d, c)
    }
    fn modifier_dossier(
        &self,
        t: &Tenant,
        d: &str,
        s: &SaisieDossier,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        (**self).modifier_dossier(t, d, s)
    }
    fn creer_etablissement(
        &self,
        t: &Tenant,
        d: &str,
        s: &SaisieEtablissement,
    ) -> impl Future<Output = ResultatDepot<String>> + Send {
        (**self).creer_etablissement(t, d, s)
    }
    fn modifier_etablissement(
        &self,
        t: &Tenant,
        d: &str,
        e: &str,
        s: &SaisieEtablissement,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        (**self).modifier_etablissement(t, d, e, s)
    }
    fn creer_salarie(
        &self,
        t: &Tenant,
        d: &str,
        i: &IdentiteSaisie,
        s: &SaisieSalarie,
    ) -> impl Future<Output = ResultatDepot<String>> + Send {
        (**self).creer_salarie(t, d, i, s)
    }
    fn modifier_salarie(
        &self,
        t: &Tenant,
        d: &str,
        x: &str,
        s: &SaisieSalarie,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        (**self).modifier_salarie(t, d, x, s)
    }
    fn donnees_declaratives(
        &self,
        t: &Tenant,
        d: &str,
    ) -> impl Future<Output = ResultatDepot<DonneesDeclaratives>> + Send {
        (**self).donnees_declaratives(t, d)
    }
    fn enregistrer_donnees_declaratives(
        &self,
        t: &Tenant,
        d: &str,
        x: DonneesDeclaratives,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        (**self).enregistrer_donnees_declaratives(t, d, x)
    }
    fn enregistrer_parametrage_conges(
        &self,
        t: &Tenant,
        d: &str,
        p: &ParametrageConges,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        (**self).enregistrer_parametrage_conges(t, d, p)
    }
}

/// `Debug` masqué : données personnelles ou de paie (checklist « Debug masqué »).
impl std::fmt::Debug for Salarie {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Salarie")
            .field("code", &self.code)
            .finish_non_exhaustive()
    }
}

/// `Debug` masqué : données personnelles ou de paie (checklist « Debug masqué »).
impl std::fmt::Debug for SaisieSalarie {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SaisieSalarie")
            .field("etablissement", &self.etablissement)
            .finish_non_exhaustive()
    }
}

/// `Debug` masqué : données personnelles ou de paie (checklist « Debug masqué »).
impl std::fmt::Debug for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Trace")
            .field("date", &self.date)
            .field("geste", &self.geste)
            .finish_non_exhaustive()
    }
}

/// `Debug` masqué : données personnelles ou de paie (checklist « Debug masqué »).
impl std::fmt::Debug for DemandeConge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DemandeConge").finish_non_exhaustive()
    }
}

/// `Debug` masqué : données personnelles ou de paie (checklist « Debug masqué »).
impl std::fmt::Debug for CompteConges {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompteConges")
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}
