//! Sessions côté serveur et flux de connexion en cours.
//!
//! - Le navigateur ne reçoit **aucun jeton** OIDC : seulement un identifiant de session opaque
//!   (256 bits d'aléa) dans un cookie `__Host-`, `HttpOnly`, `Secure`, `SameSite=Lax`.
//! - La table des sessions est indexée par l'**empreinte** SHA-256 de l'identifiant : une fuite
//!   de la mémoire ne donne pas de cookie utilisable, et la recherche ne compare jamais le secret.
//! - Un flux de connexion (`state`, `nonce`, vérificateur PKCE, retour, date) n'occupe **aucune
//!   place côté serveur** tant qu'il n'est pas revenu : il voyage dans le cookie de flux, chiffré
//!   et authentifié (ChaCha20-Poly1305) par une clé tirée au démarrage du processus. Un anonyme
//!   qui ouvre des flux en masse ne remplit donc aucune table et ne bloque personne.
//! - Un flux se consomme **une seule fois** : son `state` entre dans une table bornée des flux
//!   consommés (le plus ancien est évincé quand elle est pleine) ; un retour rejoué est refusé.
//!   Au-delà de l'éviction, le code d'autorisation reste à usage unique chez le fournisseur.
//! - Bornes : flux 10 min ; session 8 h au plus, 30 min d'inactivité ; table des sessions
//!   plafonnée (refus au-delà, après purge des entrées expirées).
//!
//! Limite : en mémoire du processus. Deux réplicas ne partagent ni les sessions ni la clé des
//! flux : un seul réplica, imposé par le module Terraform.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;
use std::sync::Mutex;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::aead::{Aad, CHACHA20_POLY1305, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};

use super::aleatoire::{self, AleaIndisponible, Empreinte};
use super::autorisation::{Habilitation, UtilisateurId};

use super::bornes::{COOKIE_FLUX_MAX, FLUX_CONSOMMES_MAX, SESSIONS_MAX};
pub(crate) use super::bornes::{DUREE_FLUX, DUREE_SESSION, INACTIVITE_MAX};

/// Données authentifiées associées au chiffrement du cookie de flux (version du format).
const AAD_FLUX: &[u8] = b"libre-paie/flux/v1";

/// Flux de connexion en cours, tel que le cookie de flux le transporte.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Flux {
    /// `state` envoyé au fournisseur.
    state: String,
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
    /// `state`.
    pub(crate) state: String,
    /// Valeur du cookie de flux (flux chiffré et authentifié).
    pub(crate) cookie: String,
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

/// Refus d'un retour de connexion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RefusFlux {
    /// Cookie de flux absent, illisible, falsifié, expiré, ou flux déjà consommé (rejeu).
    Inconnu,
    /// Le `state` reçu n'est pas celui du cookie de flux de ce navigateur.
    AutreNavigateur,
}

/// Flux déjà consommés : file bornée (ordre d'arrivée) et ensemble pour la recherche.
#[derive(Debug, Default)]
struct Consommes {
    ordre: VecDeque<Empreinte>,
    presents: HashSet<Empreinte>,
}

impl Consommes {
    /// Marque `e` consommé ; faux s'il l'était déjà. Table pleine : le plus ancien est évincé.
    fn marquer(&mut self, e: Empreinte) -> bool {
        if self.presents.contains(&e) {
            return false;
        }
        while self.ordre.len() >= FLUX_CONSOMMES_MAX {
            match self.ordre.pop_front() {
                Some(ancien) => {
                    self.presents.remove(&ancien);
                }
                None => break,
            }
        }
        self.ordre.push_back(e);
        self.presents.insert(e);
        true
    }
}

/// Magasin des sessions, clé des flux et flux consommés.
pub(crate) struct Magasin {
    cle_flux: LessSafeKey,
    consommes: Mutex<Consommes>,
    sessions: Mutex<HashMap<Empreinte, SessionOuverte>>,
}

impl fmt::Debug for Magasin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Magasin")
    }
}

fn session_vivante(s: &SessionOuverte, maintenant: u64) -> bool {
    maintenant < s.cree_a.saturating_add(DUREE_SESSION)
        && maintenant < s.vue_a.saturating_add(INACTIVITE_MAX)
}

impl Magasin {
    /// Magasin vide, avec une clé de flux neuve tirée de l'aléa du système.
    pub(crate) fn nouveau() -> Result<Self, AleaIndisponible> {
        let mut cle = [0_u8; 32];
        SystemRandom::new()
            .fill(&mut cle)
            .map_err(|_| AleaIndisponible)?;
        let cle = UnboundKey::new(&CHACHA20_POLY1305, &cle).map_err(|_| AleaIndisponible)?;
        Ok(Self {
            cle_flux: LessSafeKey::new(cle),
            consommes: Mutex::new(Consommes::default()),
            sessions: Mutex::new(HashMap::new()),
        })
    }

    /// Ouvre un flux de connexion qui reviendra vers `retour`. Rien n'est conservé côté
    /// serveur : le flux est rendu chiffré et authentifié, pour le cookie de flux.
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
        let flux = Flux {
            state: state.clone(),
            nonce: nonce.clone(),
            verificateur,
            retour,
            cree_a: maintenant,
        };
        let mut octets = serde_json::to_vec(&flux).map_err(|_| MagasinIndisponible)?;
        let mut n = [0_u8; NONCE_LEN];
        SystemRandom::new()
            .fill(&mut n)
            .map_err(|_| MagasinIndisponible)?;
        self.cle_flux
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(n),
                Aad::from(AAD_FLUX),
                &mut octets,
            )
            .map_err(|_| MagasinIndisponible)?;
        let mut scelle = n.to_vec();
        scelle.extend_from_slice(&octets);
        Ok(FluxOuvert {
            state,
            cookie: URL_SAFE_NO_PAD.encode(scelle),
            nonce,
            defi,
        })
    }

    /// Ouvre le cookie de flux : déchiffré, authentifié, ni expiré ni daté du futur.
    fn lire_flux(&self, cookie: &str, maintenant: u64) -> Option<Flux> {
        if cookie.len() > COOKIE_FLUX_MAX {
            return None;
        }
        let mut octets = URL_SAFE_NO_PAD.decode(cookie).ok()?;
        if octets.len() < NONCE_LEN {
            return None;
        }
        let mut chiffre = octets.split_off(NONCE_LEN);
        let n = Nonce::try_assume_unique_for_key(&octets).ok()?;
        let clair = self
            .cle_flux
            .open_in_place(n, Aad::from(AAD_FLUX), &mut chiffre)
            .ok()?;
        let flux: Flux = serde_json::from_slice(clair).ok()?;
        (maintenant >= flux.cree_a && maintenant < flux.cree_a.saturating_add(DUREE_FLUX))
            .then_some(flux)
    }

    /// Consomme le flux du cookie `cookie` pour le retour qui porte `state`. Le flux doit être
    /// authentique, non expiré, porter ce `state` (comparé en temps constant) et n'avoir jamais
    /// été consommé.
    pub(crate) fn consommer_flux(
        &self,
        cookie: Option<&str>,
        state: &str,
        maintenant: u64,
    ) -> Result<Flux, RefusFlux> {
        let flux = cookie
            .and_then(|c| self.lire_flux(c, maintenant))
            .ok_or(RefusFlux::Inconnu)?;
        if !aleatoire::egaux(&flux.state, state) {
            return Err(RefusFlux::AutreNavigateur);
        }
        let mut c = self.consommes.lock().map_err(|_| RefusFlux::Inconnu)?;
        if c.marquer(aleatoire::empreinte(&flux.state)) {
            Ok(flux)
        } else {
            Err(RefusFlux::Inconnu)
        }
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
    #![allow(
        clippy::unwrap_used,
        clippy::arithmetic_side_effects,
        clippy::indexing_slicing
    )]
    use super::*;

    fn u() -> UtilisateurId {
        UtilisateurId::nouveau("u").unwrap()
    }

    fn m() -> Magasin {
        Magasin::nouveau().unwrap()
    }

    #[test]
    fn flux_consomme_une_seule_fois_et_borne_dans_le_temps() {
        let m = m();
        let f = m.ouvrir_flux("/a".to_owned(), 1000).unwrap();
        let c = Some(f.cookie.as_str());
        let lu = m.consommer_flux(c, &f.state, 1001).unwrap();
        assert_eq!(
            (lu.nonce.as_str(), lu.retour.as_str(), lu.verificateur.len()),
            (f.nonce.as_str(), "/a", 43),
            "contrôle positif"
        );
        assert_eq!(
            m.consommer_flux(c, &f.state, 1001).unwrap_err(),
            RefusFlux::Inconnu,
            "rejeu"
        );
        let g = m.ouvrir_flux("/".to_owned(), 1000).unwrap();
        let cg = Some(g.cookie.as_str());
        assert_eq!(
            m.consommer_flux(cg, &g.state, 1000 + DUREE_FLUX)
                .unwrap_err(),
            RefusFlux::Inconnu,
            "expiré"
        );
        assert_eq!(
            m.consommer_flux(cg, &g.state, 999).unwrap_err(),
            RefusFlux::Inconnu,
            "daté du futur"
        );
        assert_eq!(
            m.consommer_flux(cg, &f.state, 1001).unwrap_err(),
            RefusFlux::AutreNavigateur,
            "state d'un autre flux"
        );
        assert!(
            m.consommer_flux(cg, &g.state, 1000 + DUREE_FLUX - 1)
                .is_ok(),
            "contrôle positif, à la limite"
        );
        assert_eq!(
            m.consommer_flux(None, "inconnu", 1000).unwrap_err(),
            RefusFlux::Inconnu
        );
    }

    /// Cookie de flux falsifié, tronqué, d'un autre processus ou démesuré : refusé.
    #[test]
    fn cookie_de_flux_authentifie() {
        let (m1, m2) = (m(), m());
        let f = m1.ouvrir_flux("/a".to_owned(), 1000).unwrap();
        let mut octets = URL_SAFE_NO_PAD.decode(&f.cookie).unwrap();
        let dernier = octets.len() - 1;
        octets[dernier] ^= 1;
        let altere = URL_SAFE_NO_PAD.encode(&octets);
        let tronque = &f.cookie[..f.cookie.len() - 4];
        let enorme = "A".repeat(COOKIE_FLUX_MAX + 1);
        for (nom, c) in [
            ("altéré", altere.as_str()),
            ("tronqué", tronque),
            ("vide", ""),
            ("pas du base64", "!!!"),
            ("démesuré", enorme.as_str()),
        ] {
            assert_eq!(
                m1.consommer_flux(Some(c), &f.state, 1001).unwrap_err(),
                RefusFlux::Inconnu,
                "{nom}"
            );
        }
        assert_eq!(
            m2.consommer_flux(Some(&f.cookie), &f.state, 1001)
                .unwrap_err(),
            RefusFlux::Inconnu,
            "clé d'un autre processus"
        );
        let long = m1
            .ouvrir_flux(
                format!("/{}", "x".repeat(super::super::bornes::RETOUR_MAX - 1)),
                1000,
            )
            .unwrap();
        assert!(long.cookie.len() <= COOKIE_FLUX_MAX, "taille du cookie");
        assert!(
            m1.consommer_flux(Some(&f.cookie), &f.state, 1001).is_ok(),
            "contrôle positif"
        );
    }

    /// Aucun plafond sur les flux ouverts : ils n'occupent aucune place côté serveur. La table
    /// des flux consommés est bornée ; pleine, elle évince le plus ancien au lieu de refuser.
    #[test]
    fn flux_sans_plafond_et_table_des_consommes_bornee() {
        let m = m();
        let premier = m.ouvrir_flux("/".to_owned(), 1000).unwrap();
        for _ in 0..FLUX_CONSOMMES_MAX + 10 {
            let f = m.ouvrir_flux("/".to_owned(), 1000).unwrap();
            assert!(m.consommer_flux(Some(&f.cookie), &f.state, 1000).is_ok());
        }
        assert_eq!(
            m.consommes.lock().unwrap().ordre.len(),
            FLUX_CONSOMMES_MAX,
            "table bornée"
        );
        assert!(
            m.consommer_flux(Some(&premier.cookie), &premier.state, 1001)
                .is_ok(),
            "un flux ouvert avant l'attaque aboutit"
        );
    }

    #[test]
    fn session_expire_et_se_ferme() {
        let m = m();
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
}
