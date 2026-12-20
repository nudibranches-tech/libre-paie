//! Dépôt de données du serveur : un **trait** que l'implémentation en mémoire
//! ([`super::memoire::DepotMemoire`]) satisfait aujourd'hui et que `paie-stockage` (PostgreSQL,
//! RLS forcée, à venir) satisfera ensuite.
//!
//! Toute lecture et toute écriture reçoivent le [`Tenant`] de la session : aucune donnée n'est
//! accessible hors d'un contexte tenant (principe 5). Une donnée d'un autre cabinet est
//! [`ErreurDepot::Introuvable`], exactement comme une donnée qui n'existe pas : le serveur ne
//! révèle pas son existence.

use std::future::Future;

use paie_moteur::EntreesBulletin;
use paie_referentiel::time::{Date, OffsetDateTime};
use paie_types::{CabinetId, Periode};
use snafu::Snafu;

use super::auth::autorisation::UtilisateurId;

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
#[derive(Debug, Clone)]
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
}

/// Le dépôt. Méthodes asynchrones natives (pas d'`async_trait`), futures `Send` pour axum.
pub(crate) trait Depot: Send + Sync + 'static {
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
}
