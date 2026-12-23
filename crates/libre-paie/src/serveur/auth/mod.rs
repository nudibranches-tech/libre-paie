//! Authentification OIDC (Authorization Code + PKCE), sessions côté serveur, autorisations,
//! CSRF et journal d'audit.
//!
//! ```text
//! navigateur ──GET /auth/connexion──▶ libre-paie : flux (state, nonce, PKCE) chiffré dans le cookie de flux
//!            ◀──303 vers le fournisseur (code, S256, acr_values)
//! navigateur ──GET /auth/retour?code&state──▶ libre-paie
//!            libre-paie ──POST code + vérificateur──▶ point de jeton ──▶ ID token
//!            validation (JWKS, iss, aud, exp, nonce) → annuaire (iss, sub) → MFA → session
//!            ◀──303 + cookie de session (__Host-, HttpOnly, Secure, SameSite=Lax)
//! chaque requête : cookie → session → annuaire relu (actif ? rôles ?) → Session → CSRF
//! ```
//!
//! Les revendications du jeton ne servent qu'à identifier. Rôles et rattachements viennent de
//! l'[`annuaire`]. Un utilisateur inconnu, désactivé ou sans habilitation est refusé.

pub(crate) mod aleatoire;
pub(crate) mod annuaire;
pub(crate) mod audit;
pub(crate) mod autorisation;
pub(crate) mod bornes;
pub(crate) mod config;
pub(crate) mod fournisseur;
pub(crate) mod jeton;
pub(crate) mod sessions;
pub(crate) mod transport;

#[cfg(test)]
pub(crate) mod tests;

use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::extract::{Extension, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{Html, IntoResponse, Response};

use self::annuaire::{Annuaire, Utilisateur};
use self::audit::{Bruit, ChampBorne, Entree, Evenement, Journal, LimiteurAnonyme, MotifEchec};
use self::autorisation::{Action, Habilitation, Refus, UtilisateurId, autoriser};
use self::fournisseur::{ErreurFournisseur, Fournisseur};
use self::sessions::{Magasin, RefusFlux, SessionOuverte};
use super::depot::Tenant;

/// Cookie de session.
pub(crate) const COOKIE_SESSION: &str = "__Host-lp_session";
/// Cookie qui porte le flux de connexion, chiffré et authentifié, dans le navigateur qui l'a
/// ouvert (aucun état côté serveur avant le retour).
pub(crate) const COOKIE_FLUX: &str = "__Host-lp_flux";
/// Champ de formulaire du jeton CSRF.
pub(crate) const CHAMP_CSRF: &str = "_csrf";
/// En-tête du jeton CSRF (requêtes htmx).
pub(crate) const ENTETE_CSRF: &str = "x-csrf-token";

/// Horloge : secondes depuis l'époque Unix. Injectée pour les tests.
pub(crate) type Horloge = Arc<dyn Fn() -> u64 + Send + Sync>;

/// Horloge du système.
pub(crate) fn horloge_systeme() -> Horloge {
    Arc::new(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    })
}

/// Mode d'authentification.
#[derive(Debug)]
pub(crate) enum Mode {
    /// OIDC, fournisseur validé au démarrage.
    Oidc(Arc<Fournisseur>),
    /// Démonstration **locale** (boucle locale seulement, garde-fou d'exposition) : un utilisateur
    /// fixe de l'annuaire, sans connexion. Les autorisations, le CSRF et l'audit s'appliquent.
    DemonstrationLocale {
        /// Utilisateur de la démonstration.
        utilisateur: UtilisateurId,
        /// Jeton CSRF de l'instance.
        csrf: String,
    },
}

/// État de l'authentification.
pub(crate) struct Authentification {
    /// Mode.
    pub(crate) mode: Mode,
    /// Annuaire.
    pub(crate) annuaire: Arc<dyn Annuaire>,
    /// Journal d'audit.
    pub(crate) journal: Arc<dyn Journal>,
    /// Flux et sessions.
    pub(crate) magasin: Magasin,
    /// Horloge.
    pub(crate) horloge: Horloge,
    /// Limiteur des refus de connexion anonymes dans le journal.
    pub(crate) bruit: LimiteurAnonyme,
}

impl fmt::Debug for Authentification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Authentification")
            .field("mode", &self.mode)
            .finish_non_exhaustive()
    }
}

impl Authentification {
    fn maintenant(&self) -> u64 {
        (self.horloge)()
    }

    async fn consigner(&self, evenement: Evenement) -> Result<(), Response> {
        self.journal
            .consigner(Entree {
                horodatage: self.maintenant(),
                evenement,
            })
            .await
            .map_err(|_| indisponible())
    }

    fn fournisseur(&self) -> Option<&Fournisseur> {
        match &self.mode {
            Mode::Oidc(f) => Some(f),
            Mode::DemonstrationLocale { .. } => None,
        }
    }
}

/// Session authentifiée d'une requête, posée par [`authentifier`]. Seul chemin vers un
/// [`Tenant`] : [`Session::autoriser`].
#[derive(Clone)]
pub(crate) struct Session {
    /// Utilisateur.
    pub(crate) utilisateur: UtilisateurId,
    /// Nom affiché.
    pub(crate) nom: String,
    /// Jeton CSRF à placer dans les formulaires.
    pub(crate) csrf: String,
    /// Connexion OIDC (faux : démonstration locale).
    pub(crate) oidc: bool,
    habilitations: Vec<Habilitation>,
    journal: Arc<dyn Journal>,
    horloge: Horloge,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("utilisateur", &self.utilisateur)
            .field("habilitations", &self.habilitations)
            .finish_non_exhaustive()
    }
}

/// Refus d'un accès.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RefusAcces {
    /// Refus des autorisations.
    Refus(Refus),
    /// Journal d'audit indisponible : action refusée.
    Journal,
}

impl Session {
    /// Autorise `action` et rend le contexte tenant. Un refus est journalisé ; une action
    /// sensible autorisée l'est aussi, avant son exécution (journal indisponible : refus).
    pub(crate) async fn autoriser(&self, action: Action<'_>) -> Result<Tenant, RefusAcces> {
        let entree = |evenement| Entree {
            horodatage: (self.horloge)(),
            evenement,
        };
        match autoriser(&self.habilitations, &action) {
            Ok(cabinet) => {
                if action.sensible() {
                    self.journal
                        .consigner(entree(Evenement::ActionSensible {
                            utilisateur: self.utilisateur.as_str().to_owned(),
                            action: ChampBorne::nouveau(&action.decrire()),
                        }))
                        .await
                        .map_err(|_| RefusAcces::Journal)?;
                }
                Ok(Tenant::nouveau(cabinet, self.utilisateur.clone()))
            }
            Err(refus) => {
                let _ = self
                    .journal
                    .consigner(entree(Evenement::AccesRefuse {
                        utilisateur: self.utilisateur.as_str().to_owned(),
                        action: ChampBorne::nouveau(&action.decrire()),
                        refus: refus.code(),
                    }))
                    .await;
                Err(RefusAcces::Refus(refus))
            }
        }
    }

    /// Consigne un événement au nom de la session. Journal indisponible : erreur (échec fermé).
    pub(crate) async fn consigner(&self, evenement: Evenement) -> Result<(), RefusAcces> {
        self.journal
            .consigner(Entree {
                horodatage: (self.horloge)(),
                evenement,
            })
            .await
            .map_err(|_| RefusAcces::Journal)
    }

    /// Libellé du rôle principal.
    pub(crate) fn role(&self) -> &'static str {
        self.habilitations
            .iter()
            .min()
            .map_or("Aucun rôle", Habilitation::libelle)
    }

    /// L'utilisateur voit-il la liste des dossiers (sans journaliser de refus) ?
    pub(crate) fn peut_lister(&self) -> bool {
        autoriser(&self.habilitations, &Action::ListerDossiers).is_ok()
    }

    /// L'utilisateur a-t-il le droit de faire `action` ? Sans journal et sans contexte tenant :
    /// sert à choisir ce que l'écran propose et en quelle qualité l'utilisateur agit. Le handler
    /// de l'action repasse toujours par [`Session::autoriser`].
    pub(crate) fn peut(&self, action: &Action<'_>) -> bool {
        autoriser(&self.habilitations, action).is_ok()
    }

    /// Page d'accueil d'un utilisateur qui ne voit pas la liste des dossiers.
    pub(crate) fn accueil(&self) -> Option<String> {
        self.habilitations.iter().find_map(|h| match h {
            Habilitation::Employeur { dossier, .. } => Some(format!("/dossiers/{dossier}")),
            Habilitation::Salarie {
                dossier, salarie, ..
            } => Some(format!("/dossiers/{dossier}/salaries/{salarie}/bulletin")),
            _ => None,
        })
    }

    /// Session de test, sans passer par la connexion.
    #[cfg(test)]
    pub(crate) fn pour_test(
        utilisateur: &str,
        habilitations: Vec<Habilitation>,
        journal: Arc<dyn Journal>,
    ) -> Self {
        Self {
            utilisateur: UtilisateurId::nouveau(utilisateur).unwrap_or_else(|| unreachable!()),
            nom: utilisateur.to_owned(),
            csrf: "csrf-test".to_owned(),
            oidc: false,
            habilitations,
            journal,
            horloge: Arc::new(|| 0),
        }
    }
}

// ---------- Cookies ----------

/// Valeur du cookie `nom`, s'il est présent **une seule fois** (sinon : aucun).
pub(crate) fn lire_cookie(entetes: &HeaderMap, nom: &str) -> Option<String> {
    let mut trouves = entetes
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|c| c.trim().split_once('='))
        .filter(|(n, _)| *n == nom)
        .map(|(_, v)| v.to_owned());
    let premier = trouves.next()?;
    trouves.next().is_none().then_some(premier)
}

fn cookie(nom: &str, valeur: &str, max_age: Option<u64>) -> HeaderValue {
    let duree = max_age
        .map(|s| format!("; Max-Age={s}"))
        .unwrap_or_default();
    HeaderValue::from_str(&format!(
        "{nom}={valeur}; Path=/; Secure; HttpOnly; SameSite=Lax{duree}"
    ))
    .unwrap_or_else(|_| HeaderValue::from_static(""))
}

fn effacer(nom: &str) -> HeaderValue {
    cookie(nom, "", Some(0))
}

// ---------- Réponses ----------

fn page(statut: StatusCode, titre: &str, message: &str, lien: Option<(&str, &str)>) -> Response {
    (
        statut,
        Html(super::vues::page_publique(titre, message, lien).into_string()),
    )
        .into_response()
}

fn indisponible() -> Response {
    page(
        StatusCode::SERVICE_UNAVAILABLE,
        "Service indisponible",
        "L'authentification est momentanément indisponible. Réessayez.",
        None,
    )
}

/// Redirection 303 vers `vers` ; une destination qui n'est pas une valeur d'en-tête valide
/// ramène à `/` (jamais de 303 sans `Location`).
fn redirection(vers: &str) -> Response {
    let mut r = StatusCode::SEE_OTHER.into_response();
    let location = HeaderValue::from_str(vers).unwrap_or(HeaderValue::from_static("/"));
    r.headers_mut().insert(header::LOCATION, location);
    r.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

/// Chemin local sûr où revenir : commence par un seul `/`, sans `\`, en ASCII imprimable
/// seulement (ni espace, ni caractère de contrôle, ni non-ASCII : un chemin légitime arrive
/// encodé en pourcents). Tout le reste ramène à `/`.
pub(crate) fn retour_local(v: Option<&str>) -> String {
    match v {
        Some(r)
            if r.starts_with('/')
                && !r.starts_with("//")
                && !r.contains('\\')
                && !r.starts_with("/auth/")
                && r.len() <= bornes::RETOUR_MAX
                && r.bytes().all(|o| o.is_ascii_graphic()) =>
        {
            r.to_owned()
        }
        _ => "/".to_owned(),
    }
}

fn non_authentifie(auth: &Authentification, requete: &Request) -> Response {
    let navigation = requete.method().is_safe() && !requete.headers().contains_key("hx-request");
    if navigation && auth.fournisseur().is_some() {
        let chemin = requete.uri().path_and_query().map_or("/", |p| p.as_str());
        let retour: String = url::form_urlencoded::byte_serialize(chemin.as_bytes()).collect();
        return redirection(&format!("/auth/connexion?retour={retour}"));
    }
    let mut r = page(
        StatusCode::UNAUTHORIZED,
        "Connexion requise",
        "Votre session est absente ou expirée.",
        Some(("/auth/connexion", "Se connecter")),
    );
    // Requête htmx : la page entière part vers la connexion (une requête en arrière-plan ne
    // peut pas suivre la redirection vers le fournisseur).
    if requete.headers().contains_key("hx-request") && auth.fournisseur().is_some() {
        r.headers_mut()
            .insert("hx-redirect", HeaderValue::from_static("/auth/connexion"));
    }
    r
}

// ---------- Couche d'authentification ----------

fn roles(h: &[Habilitation]) -> Vec<String> {
    let mut v: Vec<String> = h.iter().map(|x| format!("{x:?}")).collect();
    v.sort();
    v
}

/// Couche d'authentification : session → annuaire relu → [`Session`] → CSRF. Échec fermé.
pub(crate) async fn authentifier(
    State(auth): State<Arc<Authentification>>,
    requete: Request,
    suite: Next,
) -> Response {
    let maintenant = auth.maintenant();
    let (id_session, ouverte): (Option<String>, SessionOuverte) = match &auth.mode {
        Mode::Oidc(_) => {
            let Some(id) = lire_cookie(requete.headers(), COOKIE_SESSION) else {
                return non_authentifie(&auth, &requete);
            };
            let Some(s) = auth.magasin.session(&id, maintenant) else {
                return non_authentifie(&auth, &requete);
            };
            (Some(id), s)
        }
        Mode::DemonstrationLocale { utilisateur, csrf } => (
            None,
            SessionOuverte::demonstration(utilisateur.clone(), csrf.clone()),
        ),
    };
    let utilisateur = match auth.annuaire.par_id(&ouverte.utilisateur).await {
        Ok(u) => u,
        Err(_) => return indisponible(),
    };
    let revoquer = |motif| Evenement::SessionRevoquee {
        utilisateur: ouverte.utilisateur.as_str().to_owned(),
        motif,
    };
    let motif = match &utilisateur {
        None => Some(MotifEchec::UtilisateurInconnu),
        Some(u) if !u.actif => Some(MotifEchec::UtilisateurDesactive),
        Some(u) if !habilitations_coherentes(&u.habilitations) => {
            Some(MotifEchec::SansHabilitation)
        }
        Some(u) if exige_mfa(u) && !ouverte.mfa && id_session.is_some() => {
            Some(MotifEchec::MfaAbsente)
        }
        Some(_) => None,
    };
    let (Some(u), None) = (utilisateur, motif) else {
        if let Some(id) = &id_session {
            auth.magasin.fermer(id);
        }
        if let Err(r) = auth
            .consigner(revoquer(motif.unwrap_or(MotifEchec::UtilisateurInconnu)))
            .await
        {
            return r;
        }
        let mut r = non_authentifie(&auth, &requete);
        r.headers_mut()
            .append(header::SET_COOKIE, effacer(COOKIE_SESSION));
        return r;
    };
    if id_session.is_some() && roles(&u.habilitations) != roles(&ouverte.habilitations) {
        if let Err(r) = auth
            .consigner(Evenement::HabilitationsModifiees {
                utilisateur: u.id.as_str().to_owned(),
                avant: roles(&ouverte.habilitations),
                apres: roles(&u.habilitations),
            })
            .await
        {
            return r;
        }
        if let Some(id) = &id_session {
            auth.magasin
                .noter_habilitations(id, u.habilitations.clone());
        }
    }
    let session = Session {
        utilisateur: u.id.clone(),
        nom: u.nom.clone(),
        csrf: ouverte.csrf.clone(),
        oidc: id_session.is_some(),
        habilitations: u.habilitations,
        journal: auth.journal.clone(),
        horloge: auth.horloge.clone(),
    };
    let requete = if requete.method().is_safe() {
        requete
    } else {
        match verifier_csrf(requete, &session.csrf).await {
            Ok(r) => r,
            Err((statut, chemin)) => {
                if let Err(r) = auth
                    .consigner(Evenement::CsrfRefuse {
                        utilisateur: session.utilisateur.as_str().to_owned(),
                        chemin: ChampBorne::nouveau(&chemin),
                    })
                    .await
                {
                    return r;
                }
                return page(
                    statut,
                    "Requête refusée",
                    "Le formulaire a expiré ou ne vient pas de cette session. Rechargez la page.",
                    None,
                );
            }
        }
    };
    let mut requete = requete;
    requete.extensions_mut().insert(session);
    suite.run(requete).await
}

fn exige_mfa(u: &Utilisateur) -> bool {
    u.habilitations.iter().any(Habilitation::exige_mfa)
}

/// Au moins une habilitation, toutes dans un même cabinet.
fn habilitations_coherentes(h: &[Habilitation]) -> bool {
    h.iter()
        .map(Habilitation::cabinet)
        .collect::<BTreeSet<_>>()
        .len()
        == 1
}

/// Jeton CSRF : en-tête `x-csrf-token`, ou champ `_csrf` d'un formulaire urlencodé.
async fn verifier_csrf(requete: Request, attendu: &str) -> Result<Request, (StatusCode, String)> {
    let chemin = requete.uri().path().to_owned();
    let (parties, corps) = requete.into_parts();
    let octets = to_bytes(corps, bornes::CORPS_MAX)
        .await
        .map_err(|_| (StatusCode::PAYLOAD_TOO_LARGE, chemin.clone()))?;
    let par_entete = parties
        .headers
        .get(ENTETE_CSRF)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let formulaire = parties
        .headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| t.starts_with("application/x-www-form-urlencoded"));
    let par_champ = formulaire
        .then(|| {
            let mut v = url::form_urlencoded::parse(&octets)
                .filter(|(k, _)| k == CHAMP_CSRF)
                .map(|(_, v)| v.into_owned());
            let premier = v.next();
            if v.next().is_some() { None } else { premier }
        })
        .flatten();
    let present = par_entete.or(par_champ);
    if present.is_some_and(|p| aleatoire::egaux(&p, attendu)) {
        Ok(Request::from_parts(parties, Body::from(octets)))
    } else {
        Err((StatusCode::FORBIDDEN, chemin))
    }
}

// ---------- Routes de connexion ----------

/// `GET /auth/connexion?retour=…` : ouvre un flux et redirige vers le fournisseur.
pub(crate) async fn connexion(
    State(auth): State<Arc<Authentification>>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(f) = auth.fournisseur() else {
        return redirection("/");
    };
    let retour = retour_local(q.get("retour").map(String::as_str));
    let Ok(ouvert) = auth.magasin.ouvrir_flux(retour, auth.maintenant()) else {
        return indisponible();
    };
    let url = f.url_autorisation(&ouvert.state, &ouvert.nonce, &ouvert.defi);
    let mut r = redirection(url.as_str());
    r.headers_mut().append(
        header::SET_COOKIE,
        cookie(COOKIE_FLUX, &ouvert.cookie, Some(sessions::DUREE_FLUX)),
    );
    r
}

/// Refus qu'un anonyme peut provoquer à volonté, sans compte chez le fournisseur : leur
/// journalisation passe par le limiteur.
fn refus_anonyme(motif: MotifEchec) -> bool {
    matches!(
        motif,
        MotifEchec::FluxInconnu
            | MotifEchec::FluxDuNavigateur
            | MotifEchec::RefusFournisseur
            | MotifEchec::Echange
    )
}

/// Code d'erreur d'autorisation reconnu (RFC 6749, § 4.1.2.1 ; OpenID Connect Core 1.0,
/// § 3.1.2.6), sinon `autre` : jamais la valeur reçue telle quelle.
fn erreur_autorisation(code: &str) -> &'static str {
    const CODES: [&str; 16] = [
        "access_denied",
        "invalid_request",
        "unauthorized_client",
        "unsupported_response_type",
        "invalid_scope",
        "server_error",
        "temporarily_unavailable",
        "interaction_required",
        "login_required",
        "account_selection_required",
        "consent_required",
        "invalid_request_uri",
        "invalid_request_object",
        "request_not_supported",
        "request_uri_not_supported",
        "registration_not_supported",
    ];
    CODES
        .iter()
        .find(|c| **c == code)
        .copied()
        .unwrap_or("autre")
}

/// Refus de connexion : journalisé (refus anonymes : par le limiteur), cookie de flux effacé,
/// page sans détail exploitable.
async fn refuser(
    auth: &Authentification,
    motif: MotifEchec,
    detail: Option<&'static str>,
    utilisateur: Option<String>,
    sujet_empreinte: Option<String>,
) -> Response {
    let bruit = if refus_anonyme(motif) {
        auth.bruit.admettre(auth.maintenant())
    } else {
        Bruit::Journaliser { ecartes: 0 }
    };
    if let Bruit::Journaliser { ecartes } = bruit {
        if ecartes > 0
            && let Err(r) = auth
                .consigner(Evenement::RefusAnonymesEcartes { nombre: ecartes })
                .await
        {
            return r;
        }
        if let Err(r) = auth
            .consigner(Evenement::ConnexionRefusee {
                motif,
                detail,
                utilisateur,
                sujet_empreinte,
            })
            .await
        {
            return r;
        }
    }
    let (statut, message) = match motif {
        MotifEchec::MfaAbsente => (
            StatusCode::FORBIDDEN,
            "Votre rôle exige une authentification à deux facteurs, que la connexion ne prouve pas. Activez un second facteur chez votre fournisseur d'identité, puis reconnectez-vous.",
        ),
        MotifEchec::UtilisateurInconnu
        | MotifEchec::UtilisateurDesactive
        | MotifEchec::SansHabilitation => (
            StatusCode::FORBIDDEN,
            "Votre compte n'est pas habilité à utiliser libre-paie. Contactez le responsable de votre cabinet.",
        ),
        _ => (
            StatusCode::UNAUTHORIZED,
            "La connexion n'a pas abouti. Recommencez depuis le début.",
        ),
    };
    let mut r = page(
        statut,
        "Connexion refusée",
        message,
        Some(("/auth/connexion", "Se connecter")),
    );
    r.headers_mut()
        .append(header::SET_COOKIE, effacer(COOKIE_FLUX));
    r
}

/// `GET /auth/retour?code&state` : fin du flux, ouverture de la session.
pub(crate) async fn retour(
    State(auth): State<Arc<Authentification>>,
    entetes: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let Some(f) = auth.fournisseur() else {
        return redirection("/");
    };
    let maintenant = auth.maintenant();
    let Some(state) = q.get("state") else {
        return refuser(&auth, MotifEchec::FluxInconnu, None, None, None).await;
    };
    let cookie_flux = lire_cookie(&entetes, COOKIE_FLUX);
    let flux = match auth
        .magasin
        .consommer_flux(cookie_flux.as_deref(), state, maintenant)
    {
        Ok(f) => f,
        Err(RefusFlux::Inconnu) => {
            return refuser(&auth, MotifEchec::FluxInconnu, None, None, None).await;
        }
        Err(RefusFlux::AutreNavigateur) => {
            return refuser(&auth, MotifEchec::FluxDuNavigateur, None, None, None).await;
        }
    };
    if let Some(erreur) = q.get("error") {
        let detail = Some(erreur_autorisation(erreur));
        return refuser(&auth, MotifEchec::RefusFournisseur, detail, None, None).await;
    }
    let Some(code) = q.get("code") else {
        return refuser(&auth, MotifEchec::Echange, Some("code_absent"), None, None).await;
    };
    let identite = match f
        .echanger(code, &flux.verificateur, &flux.nonce, maintenant)
        .await
    {
        Ok(i) => i,
        Err(ErreurFournisseur::Jeton { motif }) => {
            return refuser(&auth, MotifEchec::Jeton, Some(motif.code()), None, None).await;
        }
        Err(e) => return refuser(&auth, MotifEchec::Echange, Some(e.cause()), None, None).await,
    };
    let empreinte = Some(aleatoire::empreinte_courte(&identite.sujet));
    let u = match auth
        .annuaire
        .par_identite(&identite.emetteur, &identite.sujet)
        .await
    {
        Err(_) => return indisponible(),
        Ok(None) => {
            return refuser(&auth, MotifEchec::UtilisateurInconnu, None, None, empreinte).await;
        }
        Ok(Some(u)) => u,
    };
    let id = Some(u.id.as_str().to_owned());
    if !u.actif {
        return refuser(&auth, MotifEchec::UtilisateurDesactive, None, id, None).await;
    }
    if !habilitations_coherentes(&u.habilitations) {
        return refuser(&auth, MotifEchec::SansHabilitation, None, id, None).await;
    }
    let mfa = f
        .config()
        .mfa
        .satisfaite(identite.acr.as_deref(), &identite.amr);
    if exige_mfa(&u) && !mfa {
        return refuser(&auth, MotifEchec::MfaAbsente, None, id, None).await;
    }
    if let Some(ancienne) = lire_cookie(&entetes, COOKIE_SESSION) {
        auth.magasin.fermer(&ancienne);
    }
    let Ok((id_session, _)) =
        auth.magasin
            .ouvrir_session(u.id.clone(), u.habilitations.clone(), mfa, maintenant)
    else {
        return indisponible();
    };
    if let Err(r) = auth
        .consigner(Evenement::ConnexionReussie {
            utilisateur: u.id.as_str().to_owned(),
            acr: identite.acr.as_deref().map(ChampBorne::nouveau),
            amr: ChampBorne::liste(&identite.amr),
        })
        .await
    {
        auth.magasin.fermer(&id_session);
        return r;
    }
    let mut r = redirection(&flux.retour);
    let h = r.headers_mut();
    h.append(
        header::SET_COOKIE,
        cookie(COOKIE_SESSION, &id_session, None),
    );
    h.append(header::SET_COOKIE, effacer(COOKIE_FLUX));
    r
}

/// `POST /auth/deconnexion` (session et CSRF exigés) : ferme la session et renvoie vers
/// `/auth/deconnecte`. La redirection reste locale : la politique `form-action 'self'` interdit
/// à un formulaire d'aboutir chez le fournisseur.
pub(crate) async fn deconnexion(
    State(auth): State<Arc<Authentification>>,
    Extension(session): Extension<Session>,
    entetes: HeaderMap,
) -> Response {
    if let Some(id) = lire_cookie(&entetes, COOKIE_SESSION) {
        auth.magasin.fermer(&id);
    }
    if let Err(r) = auth
        .consigner(Evenement::Deconnexion {
            utilisateur: session.utilisateur.as_str().to_owned(),
        })
        .await
    {
        return r;
    }
    let mut r = redirection("/auth/deconnecte");
    r.headers_mut()
        .append(header::SET_COOKIE, effacer(COOKIE_SESSION));
    r
}

/// `GET /auth/deconnecte` : session fermée ; lien vers la déconnexion chez le fournisseur
/// (RP-initiated logout) s'il en annonce une. Le lien ne porte que `client_id` : aucun jeton ne
/// passe par le navigateur, et le fournisseur demande confirmation.
pub(crate) async fn deconnecte(State(auth): State<Arc<Authentification>>) -> Response {
    let fournisseur = auth.fournisseur().and_then(Fournisseur::url_deconnexion);
    let (message, lien) = match &fournisseur {
        Some(u) => (
            "Votre session libre-paie est fermée. Fermez aussi votre session chez le fournisseur d'identité, surtout sur un poste partagé.",
            (u.as_str(), "Se déconnecter du fournisseur d'identité"),
        ),
        None => (
            "Votre session libre-paie est fermée.",
            ("/auth/connexion", "Se reconnecter"),
        ),
    };
    page(StatusCode::OK, "Vous êtes déconnecté", message, Some(lien))
}
