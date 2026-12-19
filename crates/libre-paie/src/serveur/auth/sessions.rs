//! Sessions côté serveur et flux de connexion en cours.
//!
//! - Le navigateur ne reçoit **aucun jeton** OIDC : seulement un identifiant de session opaque
//!   (256 bits d'aléa) dans un cookie `__Host-`, `HttpOnly`, `Secure`, `SameSite=Lax`.
//! - Les tables sont indexées par l'**empreinte** SHA-256 de l'identifiant : une fuite de la
//!   mémoire ne donne pas de cookie utilisable, et la recherche ne compare jamais le secret.
//! - Un flux (`state`, `nonce`, vérificateur PKCE) se consomme **une seule fois** : un retour
//!   rejoué ne trouve plus rien.
//! - Bornes : flux 10 min ; session 8 h au plus, 30 min d'inactivité ; tailles des tables
//!   plafonnées (refus au-delà, après purge des entrées expirées).
//!
//! Limite : en mémoire du processus. Deux réplicas ne partagent pas les sessions (voir README).

use std::collections::HashMap;
use std::sync::Mutex;

use super::aleatoire::{self, AleaIndisponible, Empreinte};
use super::autorisation::{Habilitation, UtilisateurId};

pub(crate) use super::bornes::{DUREE_FLUX, DUREE_SESSION, INACTIVITE_MAX};
use super::bornes::{FLUX_MAX, SESSIONS_MAX};

/// Flux de connexion en cours.
#[derive(Debug, Clone)]
pub(crate) struct Flux {
    /// `nonce` envoyé au fournisseur.
    pub(crate) nonce: String,
    /// Vérificateur PKCE.
    pub(crate) verificateur: String,
    /// Chemin local où revenir après la connexion.
    pub(crate) retour: String,
    cree_a: u64,
}

/// Paramètres d'un flux qui vient d'être ouvert.
#[derive(Debug)]
pub(crate) struct FluxOuvert {
    /// `state` (aussi valeur du cookie de flux).
    pub(crate) state: String,
    /// `nonce`.
    pub(crate) nonce: String,
    /// Défi PKCE `S256`.
    pub(crate) defi: String,
}

/// Session ouverte.
#[derive(Debug, Clone)]
pub(crate) struct SessionOuverte {
    /// Utilisateur.
    pub(crate) utilisateur: UtilisateurId,
    /// Jeton CSRF de la session.
    pub(crate) csrf: String,
    /// Habilitations à l'ouverture (ou au dernier changement journalisé).
    pub(crate) habilitations: Vec<Habilitation>,
    /// L'authentification de cette session est multifacteur (prouvée par le jeton).
    pub(crate) mfa: bool,
    cree_a: u64,
    vue_a: u64,
}

impl SessionOuverte {
    /// Session de la démonstration locale (aucune connexion) : jamais rangée dans le magasin.
    pub(crate) fn demonstration(utilisateur: UtilisateurId, csrf: String) -> Self {
        Self {
            utilisateur,
            csrf,
            habilitations: Vec::new(),
            mfa: true,
            cree_a: 0,
            vue_a: 0,
        }
    }
}

/// Le magasin est plein ou indisponible : on refuse (503).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MagasinIndisponible;

impl From<AleaIndisponible> for MagasinIndisponible {
    fn from(_: AleaIndisponible) -> Self {
        Self
    }
}

/// Magasin des flux et des sessions.
#[derive(Debug, Default)]
pub(crate) struct Magasin {
    flux: Mutex<HashMap<Empreinte, Flux>>,
    sessions: Mutex<HashMap<Empreinte, SessionOuverte>>,
}

fn session_vivante(s: &SessionOuverte, maintenant: u64) -> bool {
    maintenant < s.cree_a.saturating_add(DUREE_SESSION)
        && maintenant < s.vue_a.saturating_add(INACTIVITE_MAX)
}

impl Magasin {
    /// Ouvre un flux de connexion qui reviendra vers `retour`.
    pub(crate) fn ouvrir_flux(
        &self,
        retour: String,
        maintenant: u64,
    ) -> Result<FluxOuvert, MagasinIndisponible> {
        let (state, nonce, verificateur) = (
            aleatoire::jeton()?,
            aleatoire::jeton()?,
            aleatoire::jeton()?,
        );
        let defi = aleatoire::defi_pkce(&verificateur);
        let mut t = self.flux.lock().map_err(|_| MagasinIndisponible)?;
        if t.len() >= FLUX_MAX {
            t.retain(|_, f| maintenant < f.cree_a.saturating_add(DUREE_FLUX));
        }
        if t.len() >= FLUX_MAX {
            return Err(MagasinIndisponible);
        }
        t.insert(
            aleatoire::empreinte(&state),
            Flux {
                nonce: nonce.clone(),
                verificateur,
                retour,
                cree_a: maintenant,
            },
        );
        Ok(FluxOuvert { state, nonce, defi })
    }

    /// Consomme le flux `state` : il est retiré, qu'il soit expiré ou non.
    pub(crate) fn consommer_flux(&self, state: &str, maintenant: u64) -> Option<Flux> {
        let f = self
            .flux
            .lock()
            .ok()?
            .remove(&aleatoire::empreinte(state))?;
        (maintenant < f.cree_a.saturating_add(DUREE_FLUX)).then_some(f)
    }

    /// Ouvre une session : nouvel identifiant (jamais réutilisé), nouveau jeton CSRF.
    pub(crate) fn ouvrir_session(
        &self,
        utilisateur: UtilisateurId,
        habilitations: Vec<Habilitation>,
        mfa: bool,
        maintenant: u64,
    ) -> Result<(String, SessionOuverte), MagasinIndisponible> {
        let id = aleatoire::jeton()?;
        let s = SessionOuverte {
            utilisateur,
            csrf: aleatoire::jeton()?,
            habilitations,
            mfa,
            cree_a: maintenant,
            vue_a: maintenant,
        };
        let mut t = self.sessions.lock().map_err(|_| MagasinIndisponible)?;
        if t.len() >= SESSIONS_MAX {
            t.retain(|_, s| session_vivante(s, maintenant));
        }
        if t.len() >= SESSIONS_MAX {
            return Err(MagasinIndisponible);
        }
        t.insert(aleatoire::empreinte(&id), s.clone());
        Ok((id, s))
    }

    /// Session d'identifiant `id`, si elle est vivante (et marque l'activité). Une session
    /// expirée est supprimée.
    pub(crate) fn session(&self, id: &str, maintenant: u64) -> Option<SessionOuverte> {
        let mut t = self.sessions.lock().ok()?;
        let cle = aleatoire::empreinte(id);
        let s = t.get_mut(&cle)?;
        if !session_vivante(s, maintenant) {
            t.remove(&cle);
            return None;
        }
        s.vue_a = maintenant;
        Some(s.clone())
    }

    /// Met à jour les habilitations mémorisées de la session `id`.
    pub(crate) fn noter_habilitations(&self, id: &str, habilitations: Vec<Habilitation>) {
        if let Ok(mut t) = self.sessions.lock()
            && let Some(s) = t.get_mut(&aleatoire::empreinte(id))
        {
            s.habilitations = habilitations;
        }
    }

    /// Ferme la session `id`.
    pub(crate) fn fermer(&self, id: &str) {
        if let Ok(mut t) = self.sessions.lock() {
            t.remove(&aleatoire::empreinte(id));
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::arithmetic_side_effects)]
    use super::*;

    fn u() -> UtilisateurId {
        UtilisateurId::nouveau("u").unwrap()
    }

    #[test]
    fn flux_consomme_une_seule_fois_et_borne_dans_le_temps() {
        let m = Magasin::default();
        let f = m.ouvrir_flux("/".to_owned(), 1000).unwrap();
        assert!(
            m.consommer_flux(&f.state, 1001).is_some(),
            "contrôle positif"
        );
        assert!(m.consommer_flux(&f.state, 1001).is_none(), "rejeu");
        let g = m.ouvrir_flux("/".to_owned(), 1000).unwrap();
        assert!(
            m.consommer_flux(&g.state, 1000 + DUREE_FLUX).is_none(),
            "expiré"
        );
        assert!(m.consommer_flux("inconnu", 1000).is_none());
    }

    #[test]
    fn session_expire_et_se_ferme() {
        let m = Magasin::default();
        let (id, s) = m.ouvrir_session(u(), vec![], true, 0).unwrap();
        let (id2, s2) = m.ouvrir_session(u(), vec![], true, 0).unwrap();
        assert_ne!(id, id2, "identifiant régénéré à chaque connexion");
        assert_ne!(s.csrf, s2.csrf);
        assert!(
            m.session(&id, INACTIVITE_MAX - 1).is_some(),
            "contrôle positif"
        );
        assert!(
            m.session(&id, 2 * INACTIVITE_MAX - 2).is_some(),
            "activité prolongée"
        );
        assert!(m.session(&id, 3 * INACTIVITE_MAX).is_none(), "inactivité");
        let mut t = 0;
        while t < DUREE_SESSION {
            assert!(m.session(&id2, t).is_some());
            t += INACTIVITE_MAX / 2;
        }
        assert!(m.session(&id2, DUREE_SESSION).is_none(), "durée absolue");
        let (id3, _) = m.ouvrir_session(u(), vec![], true, 0).unwrap();
        m.fermer(&id3);
        assert!(m.session(&id3, 1).is_none(), "fermée");
    }

    /// Table pleine : refus tant que les flux sont vivants, purge des expirés ensuite.
    #[test]
    fn table_des_flux_plafonnee_puis_purgee() {
        let m = Magasin::default();
        for _ in 0..FLUX_MAX {
            m.ouvrir_flux("/".to_owned(), 1000).unwrap();
        }
        assert_eq!(
            m.ouvrir_flux("/".to_owned(), 1000 + DUREE_FLUX - 1)
                .unwrap_err(),
            MagasinIndisponible
        );
        assert!(
            m.ouvrir_flux("/".to_owned(), 1000 + DUREE_FLUX).is_ok(),
            "expirés purgés"
        );
    }
}
