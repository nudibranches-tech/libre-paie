//! Dépôt de données du serveur : un **trait**, implémenté en mémoire
//! ([`super::memoire::DepotMemoire`], démonstration et tests) et sur PostgreSQL
//! ([`super::postgres::DepotPostgres`], `paie-stockage` : RLS forcée, chiffrement par dossier).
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
    /// L'écriture est refusée par une règle du dépôt (SIREN déjà enregistré, matricule en double,
    /// dossier de démonstration en lecture seule…). Le motif est publiable : aucune donnée.
    #[snafu(display("écriture refusée : {motif}"))]
    Refuse {
        /// Motif.
        motif: String,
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
#[derive(Debug, Clone, PartialEq, Eq)]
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

    // --- Saisie (création et modification) ---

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

    /// Modifie la fiche d'un salarié saisi ; sa saisie du mois redevient « à confirmer ».
    fn modifier_salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
        saisie: &SaisieSalarie,
    ) -> impl Future<Output = ResultatDepot<()>> + Send;
}

/// Un dépôt partagé (deux sessions de test sur les mêmes données).
#[cfg(test)]
impl<D: Depot> Depot for std::sync::Arc<D> {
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
    fn creer_dossier(
        &self,
        t: &Tenant,
        s: &SaisieDossier,
    ) -> impl Future<Output = ResultatDepot<String>> + Send {
        (**self).creer_dossier(t, s)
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
}
