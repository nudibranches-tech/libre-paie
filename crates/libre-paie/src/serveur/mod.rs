//! Serveur HTTP de l'interface (axum, gabarits Maud, htmx vendoré) : écrans 01 à 06.
//!
//! - Données : un [`Depot`] (trait), en mémoire aujourd'hui ([`memoire::DepotMemoire`]).
//! - Calculs : [`calcul::Calculateur`], bordure qui appelle `paie-moteur` et `paie-bulletin`.
//! - Session : [`session::authentifier`], point d'insertion d'OIDC (TODO : authentification OIDC).
//! - Aucune ressource externe : polices et htmx sont servis par ce serveur, et la politique de
//!   sécurité du contenu (`default-src 'self'`) interdit au navigateur d'en charger d'autres.

pub(crate) mod calcul;
pub(crate) mod demo;
pub(crate) mod depot;
pub(crate) mod format;
pub(crate) mod garde;
pub(crate) mod memoire;
pub(crate) mod session;
pub(crate) mod statique;
pub(crate) mod vues;

#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Extension, Path as Chemin, Query, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use maud::Html as Markup;

use calcul::{Calculateur, Issue};
use depot::{Cycle, Depot, ErreurDepot, Tenant};
use session::{Role, Session, SessionFixe};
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
    /// Mode démonstration exposé hors boucle locale, sans authentification : bandeau d'alerte.
    pub(crate) exposee_sans_authentification: bool,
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
}

impl From<ErreurDepot> for Echec {
    fn from(e: ErreurDepot) -> Self {
        Self::Depot(e)
    }
}

/// Réponse d'erreur : le contexte peut manquer si le cabinet lui-même est illisible.
struct Erreur(Option<Contexte>, Echec);

impl IntoResponse for Erreur {
    fn into_response(self) -> Response {
        let (statut, titre, message) = match &self.1 {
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
        };
        match self.0 {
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

async fn contexte<D: Depot>(e: &Etat<D>, s: &Session) -> Result<Contexte, Erreur> {
    let cabinet = e
        .depot
        .cabinet(&s.tenant)
        .await
        .map_err(|x| Erreur(None, x.into()))?;
    Ok(Contexte {
        cabinet,
        utilisateur: s.utilisateur.clone(),
        role: s.role.libelle(),
        exposee_sans_authentification: e.exposee_sans_authentification,
    })
}

fn echec(ctx: &Contexte) -> impl Fn(ErreurDepot) -> Erreur + '_ {
    move |e| Erreur(Some(ctx.clone()), e.into())
}

/// `GET /` : écran 01.
async fn ecran_cabinet<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Query(filtre): Query<vues::cabinet::Filtre>,
) -> Reponse {
    let ctx = contexte(&e, &s).await?;
    let t = &s.tenant;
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
    let ctx = contexte(&e, &s).await?;
    let d = e
        .depot
        .dossier(&s.tenant, &code)
        .await
        .map_err(echec(&ctx))?;
    let salaries = e
        .depot
        .salaries(&s.tenant, &code)
        .await
        .map_err(echec(&ctx))?;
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
    let ctx = contexte(&e, &s).await?;
    let d = e
        .depot
        .dossier(&s.tenant, &code)
        .await
        .map_err(echec(&ctx))?;
    let sal = e
        .depot
        .salarie(&s.tenant, &code, &matricule)
        .await
        .map_err(echec(&ctx))?;
    let salaries = e
        .depot
        .salaries(&s.tenant, &code)
        .await
        .map_err(echec(&ctx))?;
    let bilan = e.calculateur.bilan(&d, salaries);
    Ok(html(&vues::salarie::vue(&ctx, &d, &sal, &bilan)))
}

/// `GET /dossiers/{dossier}/variables` : écran 04.
async fn ecran_variables<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let ctx = contexte(&e, &s).await?;
    let d = e
        .depot
        .dossier(&s.tenant, &code)
        .await
        .map_err(echec(&ctx))?;
    let salaries = e
        .depot
        .salaries(&s.tenant, &code)
        .await
        .map_err(echec(&ctx))?;
    let bilan = e.calculateur.bilan(&d, salaries.clone());
    Ok(html(&vues::variables::vue(&ctx, &d, &salaries, &bilan)))
}

/// `POST /dossiers/{dossier}/variables/{salarie}/confirmer`.
async fn confirmer<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
) -> Reponse {
    let ctx = contexte(&e, &s).await?;
    let d = e
        .depot
        .dossier(&s.tenant, &code)
        .await
        .map_err(echec(&ctx))?;
    if d.cycle != Cycle::Saisie {
        return Err(Erreur(
            Some(ctx),
            Echec::Conflit("La saisie est close : la paie est déjà calculée.".to_owned()),
        ));
    }
    e.depot
        .confirmer_variables(&s.tenant, &code, &matricule)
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
    let ctx = contexte(&e, &s).await?;
    let salaries = e
        .depot
        .salaries(&s.tenant, &code)
        .await
        .map_err(echec(&ctx))?;
    let manquants = salaries.iter().filter(|x| !x.variables_confirmees).count();
    if manquants > 0 {
        return Err(Erreur(
            Some(ctx),
            Echec::Conflit(format!(
                "Calcul refusé : {manquants} salarié(s) sans confirmation de la saisie du mois."
            )),
        ));
    }
    e.depot
        .changer_cycle(&s.tenant, &code, Cycle::Calcule)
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
    let ctx = contexte(&e, &s).await?;
    let d = e
        .depot
        .dossier(&s.tenant, &code)
        .await
        .map_err(echec(&ctx))?;
    let salaries = e
        .depot
        .salaries(&s.tenant, &code)
        .await
        .map_err(echec(&ctx))?;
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
    s: &Session,
    ctx: &Contexte,
    code: &str,
    matricule: &str,
) -> Result<(depot::Dossier, depot::Salarie, calcul::Bilan, Issue), Erreur> {
    let d = e.depot.dossier(&s.tenant, code).await.map_err(echec(ctx))?;
    let sal = e
        .depot
        .salarie(&s.tenant, code, matricule)
        .await
        .map_err(echec(ctx))?;
    let salaries = e
        .depot
        .salaries(&s.tenant, code)
        .await
        .map_err(echec(ctx))?;
    let bilan = e.calculateur.bilan(&d, salaries);
    if d.cycle == Cycle::Saisie {
        return Err(Erreur(
            Some(ctx.clone()),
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
    let ctx = contexte(&e, &s).await?;
    let (d, sal, bilan, issue) = calcul_salarie(&e, &s, &ctx, &code, &matricule).await?;
    match issue {
        Issue::Calcule(c) => Ok(html(&vues::bulletin::vue(
            &ctx,
            &d,
            &sal,
            &bilan,
            &c.clarifie,
        ))),
        Issue::Refuse { etape, motif } => Err(Erreur(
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
    let ctx = contexte(&e, &s).await?;
    let (_, sal, _, issue) = calcul_salarie(&e, &s, &ctx, &code, &matricule).await?;
    match issue {
        Issue::Calcule(c) => {
            let octets = c
                .clarifie
                .pdf()
                .map_err(|x| Erreur(Some(ctx.clone()), Echec::Interne(x.to_string())))?;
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
        Issue::Refuse { etape, motif } => Err(Erreur(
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

/// Le routeur complet, pour un dépôt et une source de session.
pub(crate) fn routeur<D: Depot>(
    etat: Etat<D>,
    session: SessionFixe,
    garde: garde::Garde,
) -> Router {
    let partage: Partage<D> = Arc::new(etat);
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
        .layer(middleware::from_fn_with_state(
            session,
            session::authentifier,
        ))
        .route("/statique/{*chemin}", get(statique::servir))
        .route("/sante", get(|| async { "ok" }))
        .layer(middleware::from_fn_with_state(
            Arc::new(garde),
            garde::garder,
        ))
        .layer(middleware::from_fn(entetes))
}

/// Session de démonstration (TODO : authentification OIDC).
pub(crate) fn session_demo() -> Result<SessionFixe, demo::ErreurDemo> {
    Ok(SessionFixe(Session {
        utilisateur: demo::gestionnaire_demo()?,
        role: Role::Gestionnaire,
        tenant: Tenant {
            cabinet: demo::CABINET_DEMO,
        },
    }))
}

/// Routeur de démonstration : dépôt en mémoire des données fictives, référentiel lu à `racine`.
pub(crate) fn routeur_demo(racine: &Path, garde: garde::Garde) -> Result<Router, demo::ErreurDemo> {
    let depot = memoire::DepotMemoire::avec(vec![demo::cabinet_demo()?]);
    let calculateur = Calculateur::nouveau(demo::referentiel_demo(racine)?);
    let etat = Etat {
        depot,
        calculateur,
        exposee_sans_authentification: garde.exposee_sans_authentification,
    };
    Ok(routeur(etat, session_demo()?, garde))
}

/// `libre-paie serveur` : sert l'interface de démonstration jusqu'à Ctrl-C.
///
/// Échec fermé : refus de démarrer hors boucle locale sans le mode démonstration explicite.
pub(crate) fn lancer(
    adresse: SocketAddr,
    referentiel: &Path,
    hotes: &[String],
    demonstration: bool,
) -> Result<(), String> {
    garde::verifier_exposition(adresse, demonstration)?;
    let garde = garde::Garde::pour(adresse, hotes, demonstration);
    let routeur = routeur_demo(referentiel, garde).map_err(|e| e.to_string())?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("démarrage du runtime : {e}"))?;
    runtime.block_on(async move {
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
