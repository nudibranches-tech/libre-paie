//! Serveur HTTP de l'interface (axum, gabarits Maud, htmx vendoré) : écrans 01 à 06.
//!
//! - Données : un [`Depot`] (trait), en mémoire aujourd'hui ([`memoire::DepotMemoire`]).
//! - Calculs : [`calcul::Calculateur`], bordure qui appelle `paie-moteur` et `paie-bulletin`.
//! - Authentification : [`auth`] (OIDC, sessions côté serveur, autorisations, CSRF, audit). Un
//!   handler n'obtient un [`Tenant`] que par [`auth::Session::autoriser`].
//! - Aucune ressource externe : polices et htmx sont servis par ce serveur, et la politique de
//!   sécurité du contenu (`default-src 'self'`) interdit au navigateur d'en charger d'autres.

pub(crate) mod auth;
pub(crate) mod calcul;
pub(crate) mod demo;
pub(crate) mod depot;
pub(crate) mod format;
pub(crate) mod garde;
pub(crate) mod memoire;
pub(crate) mod statique;
pub(crate) mod vues;

#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Extension, Path as Chemin, Query, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use maud::Html as Markup;

use auth::autorisation::{Action, Refus};
use auth::{Authentification, RefusAcces, Session};
use calcul::{Calculateur, Issue};
use depot::{Cycle, Depot, ErreurDepot, Tenant};
use vues::Contexte;

/// Politique de sécurité du contenu : rien d'autre que ce serveur.
pub(crate) const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'";

/// État partagé des requêtes.
#[derive(Debug)]
pub(crate) struct Etat<D> {
    /// Le dépôt de données.
    pub(crate) depot: D,
    /// La bordure de calcul.
    pub(crate) calculateur: Calculateur,
}

type Partage<D> = Arc<Etat<D>>;

/// Erreur d'une requête, rendue en page HTML.
#[derive(Debug)]
pub(crate) enum Echec {
    /// Erreur du dépôt.
    Depot(ErreurDepot),
    /// Action refusée dans l'état courant.
    Conflit(String),
    /// Erreur interne (rendu du PDF…).
    Interne(String),
    /// Refus des autorisations ou journal d'audit indisponible.
    Acces(RefusAcces),
}

impl From<ErreurDepot> for Echec {
    fn from(e: ErreurDepot) -> Self {
        Self::Depot(e)
    }
}

/// Réponse d'erreur : le contexte peut manquer si le cabinet lui-même est illisible.
struct Erreur(Box<(Option<Contexte>, Echec)>);

impl Erreur {
    fn new(ctx: Option<Contexte>, e: Echec) -> Self {
        Self(Box::new((ctx, e)))
    }
}

impl IntoResponse for Erreur {
    fn into_response(self) -> Response {
        let (ctx, echec) = *self.0;
        let (statut, titre, message) = match &echec {
            Echec::Depot(ErreurDepot::Introuvable { quoi }) => (
                StatusCode::NOT_FOUND,
                "Page introuvable",
                format!("Rien ici pour votre cabinet ({quoi})."),
            ),
            Echec::Depot(ErreurDepot::Indisponible { raison }) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Données indisponibles",
                format!("Le dépôt de données ne répond pas : {raison}. Réessayez."),
            ),
            Echec::Conflit(m) => (StatusCode::CONFLICT, "Action refusée", m.clone()),
            Echec::Interne(m) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Erreur interne",
                m.clone(),
            ),
            // Hors périmètre : exactement comme une donnée inexistante.
            Echec::Acces(RefusAcces::Refus(Refus::HorsPerimetre)) => (
                StatusCode::NOT_FOUND,
                "Page introuvable",
                "Rien ici pour votre compte.".to_owned(),
            ),
            Echec::Acces(RefusAcces::Refus(Refus::ActionInterdite)) => (
                StatusCode::FORBIDDEN,
                "Accès refusé",
                "Votre rôle ne permet pas cette action.".to_owned(),
            ),
            Echec::Acces(RefusAcces::Journal) => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Journal indisponible",
                "Le journal d'audit est indisponible : action refusée. Réessayez.".to_owned(),
            ),
        };
        match ctx {
            Some(ctx) => (
                statut,
                Html(vues::erreur(&ctx, titre, &message).into_string()),
            )
                .into_response(),
            None => (statut, message).into_response(),
        }
    }
}

type Reponse = Result<Response, Erreur>;

fn html(m: &Markup) -> Response {
    Html(m.clone().into_string()).into_response()
}

/// Autorise `action` et prépare l'en-tête de page. Seul chemin vers le [`Tenant`].
async fn autoriser<D: Depot>(
    e: &Etat<D>,
    s: &Session,
    action: Action<'_>,
) -> Result<(Contexte, Tenant), Erreur> {
    let t = s
        .autoriser(action)
        .await
        .map_err(|r| Erreur::new(None, Echec::Acces(r)))?;
    let cabinet = e
        .depot
        .cabinet(&t)
        .await
        .map_err(|x| Erreur::new(None, x.into()))?;
    Ok((
        Contexte {
            cabinet,
            utilisateur: s.nom.clone(),
            role: s.role(),
            csrf: s.csrf.clone(),
            oidc: s.oidc,
        },
        t,
    ))
}

fn echec(ctx: &Contexte) -> impl Fn(ErreurDepot) -> Erreur + '_ {
    move |e| Erreur::new(Some(ctx.clone()), e.into())
}

/// `GET /` : écran 01.
async fn ecran_cabinet<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Query(filtre): Query<vues::cabinet::Filtre>,
) -> Reponse {
    if let Some(accueil) = s.accueil()
        && !s.peut_lister()
    {
        return Ok(Redirect::to(&accueil).into_response());
    }
    let (ctx, t) = autoriser(&e, &s, Action::ListerDossiers).await?;
    let t = &t;
    let mut lignes = Vec::new();
    for d in e.depot.dossiers(t).await.map_err(echec(&ctx))? {
        let salaries = e.depot.salaries(t, &d.code).await.map_err(echec(&ctx))?;
        let nombre = salaries.len();
        let bilan = e.calculateur.bilan(&d, salaries);
        lignes.push(vues::cabinet::LigneDossier {
            dossier: d,
            salaries: nombre,
            bilan,
        });
    }
    Ok(html(&vues::cabinet::vue(&ctx, &lignes, &filtre)))
}

/// `GET /dossiers/{dossier}` : écran 02.
async fn ecran_dossier<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
    Query(filtre): Query<vues::dossier::FiltreSalaries>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::LireDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    let salaries = e.depot.salaries(&t, &code).await.map_err(echec(&ctx))?;
    let bilan = e.calculateur.bilan(&d, salaries.clone());
    Ok(html(&vues::dossier::vue(
        &ctx, &d, &salaries, &bilan, &filtre,
    )))
}

/// `GET /dossiers/{dossier}/salaries/{salarie}` : écran 03.
async fn ecran_salarie<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::LireSalarie {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    let sal = e
        .depot
        .salarie(&t, &code, &matricule)
        .await
        .map_err(echec(&ctx))?;
    let salaries = e.depot.salaries(&t, &code).await.map_err(echec(&ctx))?;
    let bilan = e.calculateur.bilan(&d, salaries);
    Ok(html(&vues::salarie::vue(&ctx, &d, &sal, &bilan)))
}

/// `GET /dossiers/{dossier}/variables` : écran 04.
async fn ecran_variables<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::LireDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    let salaries = e.depot.salaries(&t, &code).await.map_err(echec(&ctx))?;
    let bilan = e.calculateur.bilan(&d, salaries.clone());
    Ok(html(&vues::variables::vue(&ctx, &d, &salaries, &bilan)))
}

/// `POST /dossiers/{dossier}/variables/{salarie}/confirmer`.
async fn confirmer<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::ConfirmerVariables {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    if d.cycle != Cycle::Saisie {
        return Err(Erreur::new(
            Some(ctx),
            Echec::Conflit("La saisie est close : la paie est déjà calculée.".to_owned()),
        ));
    }
    e.depot
        .confirmer_variables(&t, &code, &matricule)
        .await
        .map_err(echec(&ctx))?;
    Ok(Redirect::to(&format!("/dossiers/{code}/variables")).into_response())
}

/// `POST /dossiers/{dossier}/calcul` : refusé tant qu'un salarié n'est pas confirmé.
async fn lancer_calcul<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::LancerCalcul { dossier: &code }).await?;
    let salaries = e.depot.salaries(&t, &code).await.map_err(echec(&ctx))?;
    let manquants = salaries.iter().filter(|x| !x.variables_confirmees).count();
    if manquants > 0 {
        return Err(Erreur::new(
            Some(ctx),
            Echec::Conflit(format!(
                "Calcul refusé : {manquants} salarié(s) sans confirmation de la saisie du mois."
            )),
        ));
    }
    e.depot
        .changer_cycle(&t, &code, Cycle::Calcule)
        .await
        .map_err(echec(&ctx))?;
    Ok(Redirect::to(&format!("/dossiers/{code}/controle")).into_response())
}

/// `GET /dossiers/{dossier}/controle` : écran 05.
async fn ecran_controle<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
    Query(choix): Query<vues::controle::Choix>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::LireDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    let salaries = e.depot.salaries(&t, &code).await.map_err(echec(&ctx))?;
    let bilan = e.calculateur.bilan(&d, salaries);
    Ok(html(&vues::controle::vue(
        &ctx,
        e.calculateur.referentiel(),
        &d,
        &bilan,
        &choix,
    )))
}

async fn calcul_salarie<D: Depot>(
    e: &Etat<D>,
    t: &Tenant,
    ctx: &Contexte,
    code: &str,
    matricule: &str,
) -> Result<(depot::Dossier, depot::Salarie, calcul::Bilan, Issue), Erreur> {
    let d = e.depot.dossier(t, code).await.map_err(echec(ctx))?;
    let sal = e
        .depot
        .salarie(t, code, matricule)
        .await
        .map_err(echec(ctx))?;
    let salaries = e.depot.salaries(t, code).await.map_err(echec(ctx))?;
    let bilan = e.calculateur.bilan(&d, salaries);
    if d.cycle == Cycle::Saisie {
        return Err(Erreur::new(Some(ctx.clone()),
            Echec::Conflit(
                "Pas de bulletin : la paie du mois n'est pas encore calculée. Terminez la saisie des variables."
                    .to_owned(),
            ),
        ));
    }
    let issue = e.calculateur.calculer(&d, &sal);
    Ok((d, sal, bilan, issue))
}

/// `GET /dossiers/{dossier}/salaries/{salarie}/bulletin` : écran 06.
async fn ecran_bulletin<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::LireBulletin {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    let (d, sal, bilan, issue) = calcul_salarie(&e, &t, &ctx, &code, &matricule).await?;
    match issue {
        Issue::Calcule(c) => Ok(html(&vues::bulletin::vue(
            &ctx,
            &d,
            &sal,
            &bilan,
            &c.clarifie,
        ))),
        Issue::Refuse { etape, motif } => Err(Erreur::new(
            Some(ctx),
            Echec::Conflit(format!(
                "Pas de bulletin pour {} : calcul refusé à l'étape « {etape} ». {motif}",
                sal.nom
            )),
        )),
    }
}

/// `GET /dossiers/{dossier}/salaries/{salarie}/bulletin.pdf` : le PDF de `paie-bulletin`.
async fn bulletin_pdf<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::LireBulletin {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    let (_, sal, _, issue) = calcul_salarie(&e, &t, &ctx, &code, &matricule).await?;
    match issue {
        Issue::Calcule(c) => {
            let octets = c
                .clarifie
                .pdf()
                .map_err(|x| Erreur::new(Some(ctx.clone()), Echec::Interne(x.to_string())))?;
            let nom = format!(
                "attachment; filename=\"bulletin-{}-{}-{:02}.pdf\"",
                sal.matricule,
                c.scelle.bulletin().periode.annee(),
                c.scelle.bulletin().periode.mois()
            );
            Ok((
                [
                    (header::CONTENT_TYPE, "application/pdf".to_owned()),
                    (header::CONTENT_DISPOSITION, nom),
                ],
                octets,
            )
                .into_response())
        }
        Issue::Refuse { etape, motif } => Err(Erreur::new(
            Some(ctx),
            Echec::Conflit(format!(
                "Pas de PDF : calcul refusé à l'étape « {etape} ». {motif}"
            )),
        )),
    }
}

/// Entêtes de sécurité sur toutes les réponses.
async fn entetes(requete: Request, suite: Next) -> Response {
    let mut r = suite.run(requete).await;
    let h = r.headers_mut();
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CSP),
    );
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    r
}

/// Le routeur complet, pour un dépôt et une authentification.
pub(crate) fn routeur<D: Depot>(
    etat: Etat<D>,
    auth: Arc<Authentification>,
    garde: garde::Garde,
) -> Router {
    let partage: Partage<D> = Arc::new(etat);
    let deconnexion = Router::new()
        .route("/auth/deconnexion", post(auth::deconnexion))
        .with_state(auth.clone());
    let publiques = Router::new()
        .route("/auth/connexion", get(auth::connexion))
        .route("/auth/retour", get(auth::retour))
        .route("/auth/deconnecte", get(auth::deconnecte))
        .with_state(auth.clone());
    Router::new()
        .route("/", get(ecran_cabinet::<D>))
        .route("/dossiers/{dossier}", get(ecran_dossier::<D>))
        .route("/dossiers/{dossier}/variables", get(ecran_variables::<D>))
        .route(
            "/dossiers/{dossier}/variables/{salarie}/confirmer",
            post(confirmer::<D>),
        )
        .route("/dossiers/{dossier}/calcul", post(lancer_calcul::<D>))
        .route("/dossiers/{dossier}/controle", get(ecran_controle::<D>))
        .route(
            "/dossiers/{dossier}/salaries/{salarie}",
            get(ecran_salarie::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/bulletin",
            get(ecran_bulletin::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/bulletin.pdf",
            get(bulletin_pdf::<D>),
        )
        .with_state(partage)
        .merge(deconnexion)
        .layer(middleware::from_fn_with_state(auth, auth::authentifier))
        .merge(publiques)
        .route("/statique/{*chemin}", get(statique::servir))
        .route("/sante", get(|| async { "ok" }))
        .layer(middleware::from_fn_with_state(
            Arc::new(garde),
            garde::garder,
        ))
        .layer(middleware::from_fn(entetes))
}

/// Identifiant de l'utilisateur de la démonstration locale.
pub(crate) const UTILISATEUR_DEMO: &str = "demo-gestionnaire";

/// Annuaire de la démonstration locale : le gestionnaire fictif du cabinet de démonstration.
pub(crate) fn annuaire_demo() -> Result<auth::annuaire::AnnuaireMemoire, demo::ErreurDemo> {
    let a = auth::annuaire::AnnuaireMemoire::vide();
    if let Some(id) = auth::autorisation::UtilisateurId::nouveau(UTILISATEUR_DEMO) {
        a.inscrire(
            "demonstration-locale",
            UTILISATEUR_DEMO,
            auth::annuaire::Utilisateur {
                id,
                nom: demo::gestionnaire_demo()?,
                actif: true,
                habilitations: vec![auth::autorisation::Habilitation::Gestionnaire {
                    cabinet: demo::CABINET_DEMO,
                }],
            },
        );
    }
    Ok(a)
}

/// Authentification de la démonstration locale (sans connexion ; boucle locale seulement).
pub(crate) fn authentification_demo(
    journal: Arc<dyn auth::audit::Journal>,
) -> Result<Authentification, String> {
    let utilisateur = auth::autorisation::UtilisateurId::nouveau(UTILISATEUR_DEMO)
        .ok_or("identifiant de démonstration invalide")?;
    let csrf = auth::aleatoire::jeton().map_err(|e| e.to_string())?;
    Ok(Authentification {
        mode: auth::Mode::DemonstrationLocale { utilisateur, csrf },
        annuaire: Arc::new(annuaire_demo().map_err(|e| e.to_string())?),
        journal,
        magasin: auth::sessions::Magasin::nouveau().map_err(|e| e.to_string())?,
        horloge: auth::horloge_systeme(),
        bruit: auth::audit::LimiteurAnonyme::default(),
    })
}

/// Paramètres de lancement du serveur.
#[derive(Debug)]
pub(crate) struct Lancement {
    /// Adresse d'écoute.
    pub(crate) adresse: SocketAddr,
    /// Racine du référentiel.
    pub(crate) referentiel: std::path::PathBuf,
    /// Hôtes supplémentaires admis.
    pub(crate) hotes: Vec<String>,
    /// Configuration OIDC lue dans l'environnement.
    pub(crate) oidc: Option<auth::config::ConfigOidc>,
    /// Fichier d'annuaire (exigé avec OIDC).
    pub(crate) annuaire: Option<std::path::PathBuf>,
}

/// Prépare l'authentification : OIDC validé (découverte, JWKS) ou démonstration locale. Vérifie
/// ensuite le garde-fou d'exposition.
async fn preparer(l: &Lancement) -> Result<(Arc<Authentification>, Vec<String>), String> {
    let journal: Arc<dyn auth::audit::Journal> = Arc::new(auth::audit::JournalSortie);
    let mut hotes = l.hotes.clone();
    let auth = match (&l.oidc, &l.annuaire) {
        (Some(config), Some(chemin)) => {
            let texte = std::fs::read_to_string(chemin)
                .map_err(|e| format!("annuaire {} : {e}", chemin.display()))?;
            let annuaire =
                auth::annuaire::AnnuaireMemoire::depuis_toml(&texte).map_err(|e| e.to_string())?;
            let transport =
                auth::transport::TransportHttps::nouveau().map_err(|e| e.to_string())?;
            let horloge = auth::horloge_systeme();
            let fournisseur = auth::fournisseur::Fournisseur::initialiser(
                config.clone(),
                Arc::new(transport),
                horloge(),
            )
            .await
            .map_err(|e| format!("OIDC non validé au démarrage : {e}"))?;
            if fournisseur.nombre_de_cles() == 0 {
                return Err("OIDC non validé au démarrage : JWKS sans clé".to_owned());
            }
            hotes.extend(config.hote());
            Authentification {
                mode: auth::Mode::Oidc(Arc::new(fournisseur)),
                annuaire: Arc::new(annuaire),
                journal,
                magasin: auth::sessions::Magasin::nouveau().map_err(|e| e.to_string())?,
                horloge,
                bruit: auth::audit::LimiteurAnonyme::default(),
            }
        }
        (Some(_), None) => {
            return Err("OIDC configuré sans annuaire : ajoutez --annuaire <fichier> ou LIBRE_PAIE_ANNUAIRE_FILE.".to_owned());
        }
        (None, Some(_)) => {
            return Err("annuaire fourni sans configuration OIDC.".to_owned());
        }
        (None, None) => authentification_demo(journal)?,
    };
    garde::verifier_exposition(l.adresse, matches!(auth.mode, auth::Mode::Oidc(_)))?;
    Ok((Arc::new(auth), hotes))
}

/// `libre-paie serveur` : sert l'interface jusqu'à Ctrl-C.
///
/// Échec fermé : refus de démarrer hors boucle locale si l'OIDC n'est pas configuré et validé.
pub(crate) fn lancer(l: Lancement) -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("démarrage du runtime : {e}"))?;
    runtime.block_on(async move {
        let (auth, hotes) = preparer(&l).await?;
        let garde = garde::Garde::pour(l.adresse, &hotes, matches!(auth.mode, auth::Mode::Oidc(_)));
        let depot =
            memoire::DepotMemoire::avec(vec![demo::cabinet_demo().map_err(|e| e.to_string())?]);
        let calculateur = Calculateur::nouveau(
            demo::referentiel_demo(&l.referentiel).map_err(|e| e.to_string())?,
        );
        let routeur = routeur(Etat { depot, calculateur }, auth, garde);
        let adresse = l.adresse;
        let ecoute = tokio::net::TcpListener::bind(adresse)
            .await
            .map_err(|e| format!("écoute sur {adresse} : {e}"))?;
        axum::serve(ecoute, routeur)
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await
            .map_err(|e| format!("serveur : {e}"))
    })
}
