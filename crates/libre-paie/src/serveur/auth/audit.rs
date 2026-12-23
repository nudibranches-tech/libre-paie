//! Journal d'audit : connexions, échecs, déconnexions, refus d'accès, changements de
//! rôle et actions sensibles.
//!
//! - **Ajout seul** : le trait [`Journal`] n'a qu'une opération, `consigner`. Aucune
//!   implémentation ne relit, ne modifie ni ne supprime.
//! - **Sans secret** : un événement est un type fermé, sans champ libre pour un jeton, un code,
//!   un cookie, un `state`, un `nonce` ou le secret du client. Le sujet OIDC d'une identité
//!   inconnue n'est écrit que sous forme d'empreinte courte.
//! - **Borné** : une valeur venue du client ou du fournisseur (codes tirés du chemin, chemin,
//!   `acr`, `amr`) n'entre que sous forme de [`ChampBorne`] : ASCII restreint, longueur bornée.
//! - **Sans inondation anonyme** : les refus de connexion qu'un anonyme peut provoquer à volonté
//!   (retour sans flux, flux d'un autre navigateur, erreur du fournisseur, échange refusé) passent
//!   par [`LimiteurAnonyme`] : au plus [`REFUS_ANONYMES_MAX`] lignes par fenêtre, le surplus est
//!   compté puis journalisé en une ligne [`Evenement::RefusAnonymesEcartes`].
//! - **Échec fermé** : si le journal refuse l'écriture, l'opération journalisée est refusée.
//!
//! Aujourd'hui : [`JournalSortie`] écrit une ligne JSON par événement sur la sortie d'erreur,
//! collectée par la plateforme. Avec le stockage PostgreSQL : une table en ajout seul (voir le README).

use std::fmt;
use std::io::Write;
use std::ops::Deref;
use std::sync::Mutex;

use serde::Serialize;
use snafu::Snafu;

use super::bornes::{AMR_JOURNAL_MAX, CHAMP_JOURNAL_MAX, FENETRE_BRUIT, REFUS_ANONYMES_MAX};
use super::transport::Futur;

/// Valeur venue du client ou du fournisseur, bornée pour le journal : seuls les caractères ASCII
/// alphanumériques, l'espace et `-_./=:%` sont conservés (les autres deviennent `?`), et la
/// valeur est coupée à [`CHAMP_JOURNAL_MAX`] caractères (un `~` final marque la coupure).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub(crate) struct ChampBorne(String);

impl ChampBorne {
    /// Borne et normalise `valeur`.
    pub(crate) fn nouveau(valeur: &str) -> Self {
        let mut s: String = valeur
            .chars()
            .take(CHAMP_JOURNAL_MAX)
            .map(|c| {
                if c.is_ascii_alphanumeric() || " -_./=:%".contains(c) {
                    c
                } else {
                    '?'
                }
            })
            .collect();
        if valeur.chars().nth(CHAMP_JOURNAL_MAX).is_some() {
            s.push('~');
        }
        Self(s)
    }

    /// Liste bornée : au plus [`AMR_JOURNAL_MAX`] valeurs, chacune bornée.
    pub(crate) fn liste(valeurs: &[String]) -> Vec<Self> {
        valeurs
            .iter()
            .take(AMR_JOURNAL_MAX)
            .map(|v| Self::nouveau(v))
            .collect()
    }
}

impl Deref for ChampBorne {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl PartialEq<str> for ChampBorne {
    fn eq(&self, autre: &str) -> bool {
        self.0 == autre
    }
}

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
        /// `acr` du jeton (borné).
        acr: Option<ChampBorne>,
        /// `amr` du jeton (bornés).
        amr: Vec<ChampBorne>,
    },
    /// Connexion refusée.
    ConnexionRefusee {
        /// Motif.
        motif: MotifEchec,
        /// Détail codé dans une liste fermée (motif de refus du jeton, cause d'échec de
        /// l'échange, code d'erreur OAuth reconnu…), jamais une valeur reçue telle quelle.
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
        /// Action (codes de dossier et de salarié seulement, bornés).
        action: ChampBorne,
        /// Motif.
        refus: &'static str,
    },
    /// Requête non sûre sans jeton CSRF valide.
    CsrfRefuse {
        /// Utilisateur.
        utilisateur: String,
        /// Chemin demandé (borné).
        chemin: ChampBorne,
    },
    /// Action sensible autorisée (avant son exécution).
    ActionSensible {
        /// Utilisateur.
        utilisateur: String,
        /// Action (bornée).
        action: ChampBorne,
    },
    /// Explication d'un bulletin par l'IA locale (ADR-0024) : codes seulement, jamais de prompt,
    /// de texte généré, de nom ni de montant.
    ExplicationBulletin {
        /// Utilisateur.
        utilisateur: String,
        /// Action (codes de dossier et de salarié, bornés).
        action: ChampBorne,
        /// Issue : `ia_acceptee`, `repli` ou `sans_ia`.
        issue: &'static str,
        /// Motif du repli, dans une liste fermée.
        motif: Option<&'static str>,
        /// Modèle épinglé (borné).
        modele: ChampBorne,
        /// Version du gabarit de prompt et du schéma.
        gabarit: &'static str,
        /// Durée de l'échange, en millisecondes.
        duree_ms: u64,
        /// Jetons consommés, s'ils sont annoncés.
        jetons: Option<u64>,
    },
    /// Refus de connexion anonymes écartés du journal par le limiteur, depuis la dernière ligne.
    RefusAnonymesEcartes {
        /// Nombre de refus écartés.
        nombre: u64,
    },
}

/// Décision du limiteur pour un refus anonyme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bruit {
    /// Journaliser ; `ecartes` refus ont été écartés depuis la dernière ligne (0 : aucun).
    Journaliser {
        /// Refus écartés à signaler d'abord.
        ecartes: u64,
    },
    /// Écarter (compté).
    Ecarter,
}

#[derive(Debug, Default)]
struct EtatLimiteur {
    fenetre: u64,
    journalises: u32,
    ecartes: u64,
}

/// Limiteur des refus de connexion anonymes : au plus [`REFUS_ANONYMES_MAX`] lignes par fenêtre
/// de [`FENETRE_BRUIT`] secondes, pour l'instance entière.
#[derive(Debug, Default)]
pub(crate) struct LimiteurAnonyme {
    etat: Mutex<EtatLimiteur>,
}

impl LimiteurAnonyme {
    /// Décide si le refus anonyme survenu à `maintenant` est journalisé.
    pub(crate) fn admettre(&self, maintenant: u64) -> Bruit {
        let Ok(mut e) = self.etat.lock() else {
            return Bruit::Journaliser { ecartes: 0 };
        };
        let fenetre = maintenant / FENETRE_BRUIT;
        if fenetre != e.fenetre {
            e.fenetre = fenetre;
            e.journalises = 0;
        }
        if e.journalises >= REFUS_ANONYMES_MAX {
            e.ecartes = e.ecartes.saturating_add(1);
            return Bruit::Ecarter;
        }
        e.journalises = e.journalises.saturating_add(1);
        Bruit::Journaliser {
            ecartes: std::mem::take(&mut e.ecartes),
        }
    }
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::arithmetic_side_effects)]
    use super::*;

    #[test]
    fn champ_borne_normalise_et_coupe() {
        assert_eq!(
            &*ChampBorne::nouveau("lire_dossier dossier=a-1"),
            "lire_dossier dossier=a-1",
            "contrôle positif"
        );
        assert_eq!(&*ChampBorne::nouveau("a\n\"é}"), "a????");
        let long = ChampBorne::nouveau(&"é".repeat(10 * CHAMP_JOURNAL_MAX));
        assert_eq!(long.len(), CHAMP_JOURNAL_MAX + 1);
        assert!(long.ends_with('~'));
        let exact = ChampBorne::nouveau(&"x".repeat(CHAMP_JOURNAL_MAX));
        assert!(!exact.ends_with('~'), "pas de coupure à la limite");
        let amr: Vec<String> = (0..100).map(|i| format!("m{i}")).collect();
        assert_eq!(ChampBorne::liste(&amr).len(), AMR_JOURNAL_MAX);
    }

    #[test]
    fn limiteur_par_fenetre() {
        let l = LimiteurAnonyme::default();
        for _ in 0..REFUS_ANONYMES_MAX {
            assert_eq!(l.admettre(100), Bruit::Journaliser { ecartes: 0 });
        }
        assert_eq!(l.admettre(100), Bruit::Ecarter);
        assert_eq!(l.admettre(101), Bruit::Ecarter);
        assert_eq!(
            l.admettre(100 + FENETRE_BRUIT),
            Bruit::Journaliser { ecartes: 2 }
        );
        assert_eq!(
            l.admettre(100 + FENETRE_BRUIT),
            Bruit::Journaliser { ecartes: 0 }
        );
    }
}
