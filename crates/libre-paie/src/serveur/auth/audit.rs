//! Journal d'audit : connexions, échecs, déconnexions, refus d'accès, changements de
//! rôle et actions sensibles.
//!
//! - **Ajout seul** : le trait [`Journal`] n'a qu'une opération, `consigner`. Aucune
//!   implémentation ne relit, ne modifie ni ne supprime.
//! - **Sans secret** : un événement est un type fermé, sans champ libre pour un jeton, un code,
//!   un cookie, un `state`, un `nonce` ou le secret du client. Le sujet OIDC d'une identité
//!   inconnue n'est écrit que sous forme d'empreinte courte.
//! - **Échec fermé** : si le journal refuse l'écriture, l'opération journalisée est refusée.
//!
//! Aujourd'hui : [`JournalSortie`] écrit une ligne JSON par événement sur la sortie d'erreur,
//! collectée par la plateforme. Avec le stockage PostgreSQL : une table en ajout seul (voir le README).

use std::fmt;
use std::io::Write;
#[cfg(test)]
use std::sync::Mutex;

use serde::Serialize;
use snafu::Snafu;

use super::transport::Futur;

/// Motif d'un échec de connexion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum MotifEchec {
    /// Retour sans flux en cours, flux expiré ou déjà consommé (rejeu).
    FluxInconnu,
    /// Le `state` ne correspond pas au cookie de flux du navigateur.
    FluxDuNavigateur,
    /// Le fournisseur a renvoyé une erreur.
    RefusFournisseur,
    /// L'échange du code a échoué.
    Echange,
    /// L'ID token est refusé (le motif précis est dans `detail`).
    Jeton,
    /// Identité inconnue de l'annuaire.
    UtilisateurInconnu,
    /// Utilisateur désactivé.
    UtilisateurDesactive,
    /// Utilisateur sans habilitation exploitable.
    SansHabilitation,
    /// Le rôle exige une authentification multifacteur que le jeton ne prouve pas.
    MfaAbsente,
}

/// Événement d'audit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "evenement", rename_all = "snake_case")]
pub(crate) enum Evenement {
    /// Connexion réussie.
    ConnexionReussie {
        /// Utilisateur.
        utilisateur: String,
        /// `acr` du jeton.
        acr: Option<String>,
        /// `amr` du jeton.
        amr: Vec<String>,
    },
    /// Connexion refusée.
    ConnexionRefusee {
        /// Motif.
        motif: MotifEchec,
        /// Détail codé (motif de refus du jeton…), jamais une valeur reçue.
        detail: Option<&'static str>,
        /// Utilisateur, s'il est identifié.
        utilisateur: Option<String>,
        /// Empreinte courte du sujet OIDC, pour une identité inconnue.
        sujet_empreinte: Option<String>,
    },
    /// Déconnexion.
    Deconnexion {
        /// Utilisateur.
        utilisateur: String,
    },
    /// Session refusée en cours de route : utilisateur désactivé ou disparu, MFA devenue exigée.
    SessionRevoquee {
        /// Utilisateur.
        utilisateur: String,
        /// Motif.
        motif: MotifEchec,
    },
    /// Les habilitations de l'utilisateur ont changé depuis l'ouverture de sa session.
    HabilitationsModifiees {
        /// Utilisateur.
        utilisateur: String,
        /// Rôles avant.
        avant: Vec<String>,
        /// Rôles après.
        apres: Vec<String>,
    },
    /// Accès refusé par les autorisations.
    AccesRefuse {
        /// Utilisateur.
        utilisateur: String,
        /// Action (codes de dossier et de salarié seulement).
        action: String,
        /// Motif.
        refus: &'static str,
    },
    /// Requête non sûre sans jeton CSRF valide.
    CsrfRefuse {
        /// Utilisateur.
        utilisateur: String,
        /// Chemin demandé.
        chemin: String,
    },
    /// Action sensible autorisée (avant son exécution).
    ActionSensible {
        /// Utilisateur.
        utilisateur: String,
        /// Action.
        action: String,
    },
}

/// Entrée du journal : horodatage (secondes Unix) et événement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Entree {
    /// Horodatage.
    pub(crate) horodatage: u64,
    /// Événement.
    #[serde(flatten)]
    pub(crate) evenement: Evenement,
}

/// Le journal refuse l'écriture.
#[derive(Debug, Snafu)]
#[snafu(display("journal d'audit indisponible"))]
pub(crate) struct ErreurJournal;

/// Journal en ajout seul.
pub(crate) trait Journal: Send + Sync + fmt::Debug + 'static {
    /// Ajoute `entree`.
    fn consigner(&self, entree: Entree) -> Futur<'_, Result<(), ErreurJournal>>;
}

/// Journal sur la sortie d'erreur : une ligne JSON par entrée, préfixée `audit `.
#[derive(Debug, Default)]
pub(crate) struct JournalSortie;

impl Journal for JournalSortie {
    fn consigner(&self, entree: Entree) -> Futur<'_, Result<(), ErreurJournal>> {
        Box::pin(async move {
            let ligne = serde_json::to_string(&entree).map_err(|_| ErreurJournal)?;
            let mut e = std::io::stderr().lock();
            writeln!(e, "audit {ligne}").map_err(|_| ErreurJournal)
        })
    }
}

/// Journal en mémoire (tests).
#[cfg(test)]
#[derive(Debug, Default)]
pub(crate) struct JournalMemoire {
    entrees: Mutex<Vec<Entree>>,
}

#[cfg(test)]
impl JournalMemoire {
    /// Copie des entrées, dans l'ordre.
    pub(crate) fn entrees(&self) -> Vec<Entree> {
        self.entrees.lock().map(|e| e.clone()).unwrap_or_default()
    }
}

#[cfg(test)]
impl Journal for JournalMemoire {
    fn consigner(&self, entree: Entree) -> Futur<'_, Result<(), ErreurJournal>> {
        Box::pin(async move {
            self.entrees.lock().map_err(|_| ErreurJournal)?.push(entree);
            Ok(())
        })
    }
}
