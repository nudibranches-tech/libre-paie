//! Serveur HTTP de l'interface (axum, gabarits Maud, htmx vendoré) : écrans 01 à 06, DSN
//! mensuelle d'essai (07), congés (08, 09) et DPAE d'essai (10).
//!
//! - Données : un [`Depot`] (trait), en mémoire ([`memoire::DepotMemoire`], démonstration) ou
//!   sur PostgreSQL ([`postgres::DepotPostgres`], `paie-stockage`), choisi par configuration
//!   ([`config`]).
//! - Saisie : formulaires ([`vues::saisie`]) validés côté serveur ([`saisie`]).
//! - Calculs : [`calcul::Calculateur`], bordure qui appelle `paie-moteur` et `paie-bulletin`.
//! - DSN : [`dsn`], bordure qui appelle `paie-dsn` en mode **essai** seulement ; rien n'est transmis.
//! - Données déclaratives (DSN, DPAE) et paramétrage des congés saisis : [`declaratif`].
//! - DPAE : [`dpae`], bordure qui appelle `paie-dpae`, essai seulement (écran 10).
//! - Congés : [`conges`], [`reprise_conges`] et [`cloture`], bordure qui appelle `paie-conges` :
//!   compteurs et demandes, reprise des congés validés dans le bulletin, clôture mensuelle.
//! - Authentification : [`auth`] (OIDC, sessions côté serveur, autorisations, CSRF, audit). Un
//!   handler n'obtient un [`Tenant`] que par [`auth::Session::autoriser`].
//! - Aucune ressource externe : polices et htmx sont servis par ce serveur, et la politique de
//!   sécurité du contenu (`default-src 'self'`) interdit au navigateur d'en charger d'autres.

pub(crate) mod amorce;
pub(crate) mod auth;
pub(crate) mod calcul;
pub(crate) mod cloture;
pub(crate) mod config;
pub(crate) mod conges;
pub(crate) mod declaratif;
pub(crate) mod demo;
pub(crate) mod depot;
pub(crate) mod documents;
pub(crate) mod dpae;
pub(crate) mod dsn;
pub(crate) mod format;
pub(crate) mod garde;
pub(crate) mod memoire;
pub(crate) mod postgres;
pub(crate) mod reprise_conges;
pub(crate) mod saisie;
pub(crate) mod statique;
pub(crate) mod vues;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Extension, Form, Path as Chemin, Query, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use maud::Html as Markup;
use paie_conges::PeriodeConge;
use paie_conges::demande::{Role, TypeConge};
use paie_referentiel::time::format_description::well_known::Iso8601;
use paie_referentiel::time::{Date, OffsetDateTime};

use auth::autorisation::{Action, Refus};
use auth::{Authentification, RefusAcces, Session};
use calcul::{Calculateur, Issue};
use depot::{Cycle, Depot, ErreurDepot, Salarie, Tenant};
use vues::Contexte;

/// Politique de sécurité du contenu : rien d'autre que ce serveur.
pub(crate) const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'";

/// Horloge de la bordure : la date du jour (workflow des congés) et l'instant de constitution
/// d'une DSN. Injectée : les tests la fixent.
#[derive(Clone)]
pub(crate) struct Horloge(pub(crate) Arc<dyn Fn() -> OffsetDateTime + Send + Sync>);

impl std::fmt::Debug for Horloge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Horloge")
    }
}

impl Horloge {
    /// Horloge système (UTC).
    pub(crate) fn systeme() -> Self {
        Self(Arc::new(OffsetDateTime::now_utc))
    }

    fn maintenant(&self) -> OffsetDateTime {
        (self.0)()
    }
}

/// État partagé des requêtes.
#[derive(Debug)]
pub(crate) struct Etat<D> {
    /// Le dépôt de données.
    pub(crate) depot: D,
    /// La bordure de calcul.
    pub(crate) calculateur: Calculateur,
    /// Catalogue DSN et table de correspondance.
    pub(crate) dsn: Arc<dsn::OutilsDsn>,
    /// Catalogue de la DPAE (nature 10).
    pub(crate) dpae: Arc<dpae::OutilsDpae>,
    /// Horloge de la bordure.
    pub(crate) horloge: Horloge,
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
    /// Saisie illisible (date, choix inconnu).
    Requete(String),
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
            Echec::Depot(ErreurDepot::Concurrence { quoi }) => (
                StatusCode::CONFLICT,
                "Modification concurrente",
                format!(
                    "Les données ont changé pendant votre action ({quoi}) : rien n'a été enregistré. Rechargez la page et recommencez."
                ),
            ),
            Echec::Depot(ErreurDepot::Refuse { motif }) => (
                StatusCode::CONFLICT,
                "Écriture refusée",
                format!("Écriture refusée : {motif}."),
            ),
            Echec::Conflit(m) => (StatusCode::CONFLICT, "Action refusée", m.clone()),
            Echec::Requete(m) => (StatusCode::BAD_REQUEST, "Saisie refusée", m.clone()),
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
            demonstration: e.depot.demonstration(),
        },
        t,
    ))
}

fn echec(ctx: &Contexte) -> impl Fn(ErreurDepot) -> Erreur + '_ {
    move |e| Erreur::new(Some(ctx.clone()), e.into())
}

/// Bilan d'un dossier, avec la reprise des congés : un congé validé dans la période de paie
/// devient les variables de congés du salarié ([`reprise_conges::preparer`]) ; hors du cas
/// couvert, le calcul du salarié est refusé à l'étape « congés », avec son motif.
async fn bilan<D: Depot>(
    e: &Etat<D>,
    t: &Tenant,
    ctx: &Contexte,
    d: &depot::Dossier,
    salaries: Vec<Salarie>,
) -> Result<calcul::Bilan, Erreur> {
    let mut bloques = BTreeMap::new();
    let mut prepares = Vec::with_capacity(salaries.len());
    if d.cycle == Cycle::Calcule {
        let p = e
            .depot
            .parametrage_conges(t, &d.code)
            .await
            .map_err(echec(ctx))?;
        for s in salaries {
            let compte = e
                .depot
                .compte_conges(t, &d.code, &s.code)
                .await
                .map_err(echec(ctx))?;
            match reprise_conges::preparer(
                d.periode,
                &s,
                compte.as_ref(),
                p.as_ref(),
                e.calculateur.referentiel(),
            ) {
                Ok(Some(repris)) => prepares.push(repris),
                Ok(None) => prepares.push(s),
                Err(motif) => {
                    bloques.insert(s.code.clone(), motif);
                    prepares.push(s);
                }
            }
        }
    } else {
        prepares = salaries;
    }
    Ok(e.calculateur.bilan(d, prepares, &bloques))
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
        let bilan = bilan(&e, t, &ctx, &d, salaries).await?;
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
    let bilan = bilan(&e, &t, &ctx, &d, salaries.clone()).await?;
    let declaratif = if d.paie.is_some() {
        let x = e
            .depot
            .donnees_declaratives(&t, &code)
            .await
            .map_err(echec(&ctx))?;
        let conges = e
            .depot
            .parametrage_conges(&t, &code)
            .await
            .map_err(echec(&ctx))?
            .is_some();
        let saisis: Vec<&depot::Etablissement> = d
            .etablissements
            .iter()
            .filter(|x| x.paie.is_some())
            .collect();
        Some(vues::dossier::EtatDeclaratif {
            declarant: x.declarant.is_some(),
            etablissements: (
                saisis
                    .iter()
                    .filter(|e| x.etablissements.contains_key(&e.code))
                    .count(),
                saisis.len(),
            ),
            salaries: (
                salaries
                    .iter()
                    .filter(|s| x.salaries.contains_key(&s.code))
                    .count(),
                salaries.len(),
            ),
            conges,
        })
    } else {
        None
    };
    Ok(html(&vues::dossier::vue(
        &ctx,
        &d,
        &salaries,
        &bilan,
        &filtre,
        declaratif.as_ref(),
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
    let bilan = bilan(&e, &t, &ctx, &d, salaries).await?;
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
    let bilan = bilan(&e, &t, &ctx, &d, salaries.clone()).await?;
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
    let bilan = bilan(&e, &t, &ctx, &d, salaries).await?;
    let clotures = e.depot.clotures(&t, &code).await.map_err(echec(&ctx))?;
    Ok(html(&vues::controle::vue(
        &ctx,
        e.calculateur.referentiel(),
        &d,
        &bilan,
        &choix,
        cloture::close(&clotures, d.periode),
        s.peut(&Action::CloturerPeriode { dossier: &code }),
    )))
}

async fn calcul_salarie<D: Depot>(
    e: &Etat<D>,
    t: &Tenant,
    ctx: &Contexte,
    code: &str,
    matricule: &str,
) -> Result<(depot::Dossier, depot::Salarie, calcul::Bilan, Arc<Issue>), Erreur> {
    let d = e.depot.dossier(t, code).await.map_err(echec(ctx))?;
    let sal = e
        .depot
        .salarie(t, code, matricule)
        .await
        .map_err(echec(ctx))?;
    let salaries = e.depot.salaries(t, code).await.map_err(echec(ctx))?;
    let bilan = bilan(e, t, ctx, &d, salaries).await?;
    if d.cycle == Cycle::Saisie {
        return Err(Erreur::new(Some(ctx.clone()),
            Echec::Conflit(
                "Pas de bulletin : la paie du mois n'est pas encore calculée. Terminez la saisie des variables."
                    .to_owned(),
            ),
        ));
    }
    let issue = bilan
        .issues
        .iter()
        .find(|(x, _)| x.code == sal.code)
        .map(|(_, i)| Arc::clone(i))
        .ok_or_else(|| {
            Erreur::new(
                Some(ctx.clone()),
                Echec::Interne("salarié absent du bilan du dossier".to_owned()),
            )
        })?;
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
    match &*issue {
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
    match &*issue {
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

// ---------- DSN mensuelle d'essai (écran 07) ----------

/// Prépare les DSN d'essai du dossier : refuse si la saisie n'est pas close.
async fn preparer_dsn<D: Depot>(
    e: &Etat<D>,
    t: &Tenant,
    ctx: &Contexte,
    code: &str,
) -> Result<
    (
        depot::Dossier,
        calcul::Bilan,
        Option<(depot::ParametresDsn, Vec<dsn::DsnEtablissement>)>,
    ),
    Erreur,
> {
    let d = e.depot.dossier(t, code).await.map_err(echec(ctx))?;
    let salaries = e.depot.salaries(t, code).await.map_err(echec(ctx))?;
    let b = bilan(e, t, ctx, &d, salaries).await?;
    let parametres = e.depot.parametres_dsn(t, code).await.map_err(echec(ctx))?;
    let prepare = match parametres {
        Some(p) if d.cycle == Cycle::Calcule => {
            let v = dsn::preparer(
                &e.dsn,
                e.calculateur.referentiel(),
                &d,
                &b,
                &p,
                e.horloge.maintenant(),
            );
            Some((p, v))
        }
        Some(_) | None => None,
    };
    Ok((d, b, prepare))
}

/// `GET /dossiers/{dossier}/dsn` : écran 07, DSN mensuelle d'essai de chaque établissement.
async fn ecran_dsn<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::PreparerDsn { dossier: &code }).await?;
    let (d, b, prepare) = preparer_dsn(&e, &t, &ctx, &code).await?;
    let configure = e
        .depot
        .parametres_dsn(&t, &code)
        .await
        .map_err(echec(&ctx))?
        .is_some();
    Ok(html(&vues::dsn::vue(
        &ctx,
        &d,
        &b,
        configure,
        prepare.as_ref().map(|(_, v)| v.as_slice()),
    )))
}

/// `GET /dossiers/{dossier}/dsn/{etablissement}/fichier` : le fichier d'essai, octet pour octet
/// celui que `paie-dsn` a produit. Jamais mis en cache (il contient des NIR).
async fn fichier_dsn<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, etablissement)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::PreparerDsn { dossier: &code }).await?;
    let (d, _, prepare) = preparer_dsn(&e, &t, &ctx, &code).await?;
    let refus = |m: &str| Erreur::new(Some(ctx.clone()), Echec::Conflit(m.to_owned()));
    let Some((p, v)) = prepare else {
        return Err(refus(
            "Pas de DSN : la paie du mois n'est pas calculée ou les données déclaratives du dossier ne sont pas saisies.",
        ));
    };
    let Some(x) = v.iter().find(|x| x.etablissement.code == etablissement) else {
        return Err(Erreur::new(
            Some(ctx.clone()),
            Echec::Depot(ErreurDepot::Introuvable {
                quoi: format!("établissement {etablissement}"),
            }),
        ));
    };
    let dsn::IssueDsn::Generee(g) = &x.issue else {
        return Err(refus(
            "Pas de fichier pour cet établissement : la DSN d'essai n'a pas pu être produite (voir l'écran DSN).",
        ));
    };
    let nom = format!("attachment; filename=\"{}\"", dsn::nom_fichier(&p, &d, x));
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_owned()),
            (header::CONTENT_DISPOSITION, nom),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        g.octets().to_vec(),
    )
        .into_response())
}

// ---------- Congés (écrans 08 et 09) ----------

/// `GET /dossiers/{dossier}/conges` : compteurs et demandes de tous les salariés du dossier.
async fn ecran_conges_dossier<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::LireCongesDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    let salaries = e.depot.salaries(&t, &code).await.map_err(echec(&ctx))?;
    let parametrage = e
        .depot
        .parametrage_conges(&t, &code)
        .await
        .map_err(echec(&ctx))?;
    let aujourdhui = e.horloge.maintenant().date();
    let mut lignes = Vec::new();
    if let Some(p) = &parametrage {
        for sal in salaries {
            let compte = e
                .depot
                .compte_conges(&t, &code, &sal.code)
                .await
                .map_err(echec(&ctx))?
                .unwrap_or_else(|| conges::compte_vide(p));
            lignes.push((sal, compte));
        }
    }
    Ok(html(&vues::conges::vue_dossier(
        &ctx,
        &d,
        parametrage.as_ref(),
        &lignes,
        aujourdhui,
    )))
}

/// Ce que la session peut faire sur les congés d'un salarié (affichage ; le handler de chaque
/// action repasse par `autoriser`).
fn droits_conges(s: &Session, dossier: &str, salarie: &str) -> vues::conges::Droits {
    vues::conges::Droits {
        demander: s.peut(&Action::DemanderConge { dossier, salarie }),
        employeur: s.peut(&Action::GererCongesEquipe { dossier, salarie }),
        gestionnaire: s.peut(&Action::DeciderCongeGestionnaire { dossier, salarie }),
        annuler: s.peut(&Action::AnnulerConge { dossier, salarie }),
        compte: s.peut(&Action::GererCompteConges { dossier, salarie }),
    }
}

/// Rend l'écran des congés d'un salarié, avec un message de refus éventuel.
async fn rendre_conges_salarie<D: Depot>(
    e: &Etat<D>,
    s: &Session,
    t: &Tenant,
    ctx: &Contexte,
    code: &str,
    matricule: &str,
    refus: Option<String>,
) -> Reponse {
    let d = e.depot.dossier(t, code).await.map_err(echec(ctx))?;
    let sal = e
        .depot
        .salarie(t, code, matricule)
        .await
        .map_err(echec(ctx))?;
    let parametrage = e
        .depot
        .parametrage_conges(t, code)
        .await
        .map_err(echec(ctx))?;
    let compte = match &parametrage {
        Some(p) => Some(
            e.depot
                .compte_conges(t, code, matricule)
                .await
                .map_err(echec(ctx))?
                .unwrap_or_else(|| conges::compte_vide(p)),
        ),
        None => None,
    };
    let statut = if refus.is_some() {
        StatusCode::CONFLICT
    } else {
        StatusCode::OK
    };
    let page = vues::conges::vue_salarie(
        ctx,
        &d,
        &sal,
        parametrage.as_ref().zip(compte.as_ref()),
        e.horloge.maintenant().date(),
        &droits_conges(s, code, matricule),
        refus.as_deref(),
    );
    Ok((statut, Html(page.into_string())).into_response())
}

/// `GET /dossiers/{dossier}/salaries/{salarie}/conges` : compteurs, demandes, historique.
async fn ecran_conges_salarie<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::LireConges {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    rendre_conges_salarie(&e, &s, &t, &ctx, &code, &matricule, None).await
}

/// Formulaire de saisie d'une demande de congé.
#[derive(Debug, serde::Deserialize)]
pub(crate) struct FormDemande {
    /// `conges_payes`, `conge_sans_solde` ou `evenement_familial`.
    type_conge: String,
    /// Premier jour (`AAAA-MM-JJ`).
    du: String,
    /// Dernier jour (`AAAA-MM-JJ`).
    au: String,
    /// Premier jour : après-midi seulement (case cochée).
    demi_debut: Option<String>,
    /// Dernier jour : matin seulement (case cochée).
    demi_fin: Option<String>,
}

fn lire_date_saisie(ctx: &Contexte, champ: &str, v: &str) -> Result<Date, Erreur> {
    Date::parse(v.trim(), &Iso8601::DATE).map_err(|_| {
        Erreur::new(
            Some(ctx.clone()),
            Echec::Requete(format!("{champ} : date illisible (attendu AAAA-MM-JJ).")),
        )
    })
}

/// Charge le paramétrage et le compte d'un salarié (refus si le dossier n'a pas de paramétrage).
async fn compte_et_parametrage<D: Depot>(
    e: &Etat<D>,
    t: &Tenant,
    ctx: &Contexte,
    code: &str,
    matricule: &str,
) -> Result<(depot::ParametrageConges, depot::CompteConges), Erreur> {
    let p = e
        .depot
        .parametrage_conges(t, code)
        .await
        .map_err(echec(ctx))?
        .ok_or_else(|| {
            Erreur::new(
                Some(ctx.clone()),
                Echec::Conflit(
                    "Le paramétrage des congés de ce dossier n'est pas saisi : aucune demande possible."
                        .to_owned(),
                ),
            )
        })?;
    let c = e
        .depot
        .compte_conges(t, code, matricule)
        .await
        .map_err(echec(ctx))?
        .unwrap_or_else(|| conges::compte_vide(&p));
    Ok((p, c))
}

/// `POST /dossiers/{dossier}/salaries/{salarie}/conges/demandes` : saisie d'une demande.
async fn demander_conge<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
    Form(f): Form<FormDemande>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::DemanderConge {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    let type_conge = match f.type_conge.as_str() {
        "conges_payes" => TypeConge::CongesPayes,
        "conge_sans_solde" => TypeConge::CongeSansSolde,
        "evenement_familial" => TypeConge::EvenementFamilial,
        _ => {
            return Err(Erreur::new(
                Some(ctx),
                Echec::Requete("Type de congé inconnu.".to_owned()),
            ));
        }
    };
    let periode = PeriodeConge {
        debut: lire_date_saisie(&ctx, "Premier jour", &f.du)?,
        fin: lire_date_saisie(&ctx, "Dernier jour", &f.au)?,
        demi_debut: f.demi_debut.is_some(),
        demi_fin: f.demi_fin.is_some(),
    };
    let (p, compte) = compte_et_parametrage(&e, &t, &ctx, &code, &matricule).await?;
    let clotures = e.depot.clotures(&t, &code).await.map_err(echec(&ctx))?;
    if let Some(clos) = cloture::mois_clos_touche(&clotures, periode.debut, periode.fin) {
        return rendre_conges_salarie(
            &e,
            &s,
            &t,
            &ctx,
            &code,
            &matricule,
            Some(motif_mois_clos(clos)),
        )
        .await;
    }
    let role = if s.peut(&Action::DeciderCongeGestionnaire {
        dossier: &code,
        salarie: &matricule,
    }) {
        Role::Gestionnaire
    } else {
        Role::Salarie
    };
    let acte = conges::Acte {
        date: e.horloge.maintenant().date(),
        utilisateur: s.utilisateur.as_str().to_owned(),
        role,
    };
    match conges::soumettre(&compte, &p, type_conge, periode, &acte) {
        Ok(nouveau) => {
            e.depot
                .enregistrer_compte_conges(&t, &code, &matricule, nouveau)
                .await
                .map_err(echec(&ctx))?;
            Ok(
                Redirect::to(&format!("/dossiers/{code}/salaries/{matricule}/conges"))
                    .into_response(),
            )
        }
        Err(r) => {
            rendre_conges_salarie(&e, &s, &t, &ctx, &code, &matricule, Some(r.to_string())).await
        }
    }
}

/// Formulaire d'une décision (motif obligatoire pour un refus).
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct FormDecision {
    /// Motif du refus.
    #[serde(default)]
    motif: String,
}

/// `POST /dossiers/{dossier}/salaries/{salarie}/conges/demandes/{id}/{decision}`.
async fn decider_conge<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule, id, decision)): Chemin<(String, String, u64, String)>,
    Form(f): Form<FormDecision>,
) -> Reponse {
    let (dossier, salarie) = (code.as_str(), matricule.as_str());
    let (action, decision, role) = match decision.as_str() {
        "valider-employeur" => (
            Action::GererCongesEquipe { dossier, salarie },
            conges::Decision::ValiderEmployeur,
            Role::Manager,
        ),
        "refuser-employeur" => (
            Action::GererCongesEquipe { dossier, salarie },
            conges::Decision::RefuserEmployeur { motif: f.motif },
            Role::Manager,
        ),
        "valider-gestionnaire" => (
            Action::DeciderCongeGestionnaire { dossier, salarie },
            conges::Decision::ValiderGestionnaire,
            Role::Gestionnaire,
        ),
        "refuser-gestionnaire" => (
            Action::DeciderCongeGestionnaire { dossier, salarie },
            conges::Decision::RefuserGestionnaire { motif: f.motif },
            Role::Gestionnaire,
        ),
        "annuler" => (
            Action::AnnulerConge { dossier, salarie },
            conges::Decision::Annuler,
            if s.peut(&Action::DeciderCongeGestionnaire { dossier, salarie }) {
                Role::Gestionnaire
            } else {
                Role::Salarie
            },
        ),
        _ => {
            return Err(Erreur::new(
                None,
                Echec::Depot(ErreurDepot::Introuvable {
                    quoi: "décision".to_owned(),
                }),
            ));
        }
    };
    let (ctx, t) = autoriser(&e, &s, action).await?;
    let (p, compte) = compte_et_parametrage(&e, &t, &ctx, &code, &matricule).await?;
    let clotures = e.depot.clotures(&t, &code).await.map_err(echec(&ctx))?;
    if let Some(dem) = compte.demandes.iter().find(|x| x.demande.id == id)
        && let Some(clos) = cloture::mois_clos_touche(
            &clotures,
            dem.demande.periode.debut,
            dem.demande.periode.fin,
        )
    {
        return rendre_conges_salarie(
            &e,
            &s,
            &t,
            &ctx,
            &code,
            &matricule,
            Some(motif_mois_clos(clos)),
        )
        .await;
    }
    let acte = conges::Acte {
        date: e.horloge.maintenant().date(),
        utilisateur: s.utilisateur.as_str().to_owned(),
        role,
    };
    match conges::decider(&compte, &p, id, &decision, &acte) {
        Ok(nouveau) => {
            e.depot
                .enregistrer_compte_conges(&t, &code, &matricule, nouveau)
                .await
                .map_err(echec(&ctx))?;
            Ok(
                Redirect::to(&format!("/dossiers/{code}/salaries/{matricule}/conges"))
                    .into_response(),
            )
        }
        Err(r) => {
            rendre_conges_salarie(&e, &s, &t, &ctx, &code, &matricule, Some(r.to_string())).await
        }
    }
}

// ---------- Saisie ----------

/// Formulaire envoyé : couples dans l'ordre, pour refuser un champ en double.
type Envoi = Form<Vec<(String, String)>>;

/// Formulaire refusé : la page du formulaire, avec ses erreurs, en 422.
fn refus_saisie(m: &Markup) -> Response {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        Html(m.clone().into_string()),
    )
        .into_response()
}

fn redirection(chemin: &str) -> Response {
    Redirect::to(chemin).into_response()
}

/// Instant de la saisie (bordure : horloge du système, à la seconde) : instant de connaissance
/// du référentiel retenu pour le calcul.
fn instant_de_saisie() -> paie_referentiel::time::OffsetDateTime {
    let t = paie_referentiel::time::OffsetDateTime::now_utc();
    t.replace_nanosecond(0).unwrap_or(t)
}

/// Lit les champs admis d'un envoi ; un champ inconnu ou en double est une requête refusée.
fn champs(ctx: &Contexte, envoi: Envoi, admis: &[&str]) -> Result<saisie::Champs, Erreur> {
    saisie::Champs::lire(envoi.0, admis)
        .map_err(|m| Erreur::new(Some(ctx.clone()), Echec::Requete(m)))
}

/// Un dossier de démonstration (entrées des bulletins de référence) ne se modifie pas.
fn saisissable(ctx: &Contexte, d: &depot::Dossier) -> Result<(), Erreur> {
    if d.paie.is_some() {
        Ok(())
    } else {
        Err(Erreur::new(
            Some(ctx.clone()),
            Echec::Conflit(
                "Dossier de démonstration en lecture seule : ses entrées sont celles des bulletins de référence. Créez un dossier pour saisir."
                    .to_owned(),
            ),
        ))
    }
}

/// `GET /dossiers/nouveau`.
async fn formulaire_nouveau_dossier<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
) -> Reponse {
    let (ctx, _) = autoriser(&e, &s, Action::CreerDossier).await?;
    Ok(html(&vues::saisie::dossier(
        &ctx,
        None,
        &saisie::Champs::default(),
        &saisie::Erreurs::default(),
    )))
}

/// `POST /dossiers` : crée un dossier employeur.
async fn creer_dossier<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::CreerDossier).await?;
    let c = champs(&ctx, envoi, saisie::CHAMPS_DOSSIER)?;
    let refus = |err: &saisie::Erreurs| refus_saisie(&vues::saisie::dossier(&ctx, None, &c, err));
    let valide = match saisie::valider_dossier(&c) {
        Ok(v) => v,
        Err(err) => return Ok(refus(&err)),
    };
    match e.depot.creer_dossier(&t, &valide).await {
        Ok(code) => Ok(redirection(&format!("/dossiers/{code}"))),
        Err(ErreurDepot::Refuse { motif }) => Ok(refus(&saisie::Erreurs::generale(motif))),
        Err(x) => Err(Erreur::new(Some(ctx.clone()), x.into())),
    }
}

/// `GET /dossiers/{dossier}/modifier`.
async fn formulaire_dossier<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    Ok(html(&vues::saisie::dossier(
        &ctx,
        Some(&d),
        &saisie::champs_dossier(&d),
        &saisie::Erreurs::default(),
    )))
}

/// `POST /dossiers/{dossier}/modifier`.
async fn modifier_dossier<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let mut c = champs(&ctx, envoi, saisie::CHAMPS_DOSSIER)?;
    // Le SIREN ne se modifie pas : celui du dossier fait foi, quoi que le formulaire envoie.
    c.poser("siren", d.siren.clone());
    let refus =
        |err: &saisie::Erreurs| refus_saisie(&vues::saisie::dossier(&ctx, Some(&d), &c, err));
    let valide = match saisie::valider_dossier(&c) {
        Ok(v) => v,
        Err(err) => return Ok(refus(&err)),
    };
    match e.depot.modifier_dossier(&t, &code, &valide).await {
        Ok(()) => {}
        Err(ErreurDepot::Refuse { motif }) => return Ok(refus(&saisie::Erreurs::generale(motif))),
        Err(x) => return Err(Erreur::new(Some(ctx.clone()), x.into())),
    }
    Ok(redirection(&format!("/dossiers/{code}")))
}

/// `GET /dossiers/{dossier}/protection-sociale` : contrats de prévoyance et de frais de santé.
async fn formulaire_contrats_psc<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let c = d
        .contrats_psc
        .as_ref()
        .map(saisie::champs_contrats_psc_depuis)
        .unwrap_or_default();
    Ok(html(&vues::saisie::contrats_psc(
        &ctx,
        &d,
        &c,
        &saisie::Erreurs::default(),
    )))
}

/// `POST /dossiers/{dossier}/protection-sociale`.
async fn enregistrer_contrats_psc<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let admis = saisie::champs_contrats_psc();
    let admis: Vec<&str> = admis.iter().map(String::as_str).collect();
    let c = champs(&ctx, envoi, &admis)?;
    let refus =
        |err: &saisie::Erreurs| refus_saisie(&vues::saisie::contrats_psc(&ctx, &d, &c, err));
    let valide = match saisie::valider_contrats_psc(&c, instant_de_saisie()) {
        Ok(v) => v,
        Err(err) => return Ok(refus(&err)),
    };
    match e.depot.enregistrer_contrats_psc(&t, &code, &valide).await {
        Ok(()) => {}
        Err(ErreurDepot::Refuse { motif }) => return Ok(refus(&saisie::Erreurs::generale(motif))),
        Err(x) => return Err(Erreur::new(Some(ctx.clone()), x.into())),
    }
    Ok(redirection(&format!("/dossiers/{code}")))
}

/// `GET /dossiers/{dossier}/etablissements/nouveau`.
async fn formulaire_nouvel_etablissement<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let territoires = saisie::territoires(e.calculateur.referentiel());
    Ok(html(&vues::saisie::etablissement(
        &ctx,
        &d,
        None,
        &territoires,
        &saisie::Champs::default(),
        &saisie::Erreurs::default(),
    )))
}

/// `POST /dossiers/{dossier}/etablissements`.
async fn creer_etablissement<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let c = champs(&ctx, envoi, saisie::CHAMPS_ETABLISSEMENT)?;
    let territoires = saisie::territoires(e.calculateur.referentiel());
    let refus = |err: &saisie::Erreurs| {
        refus_saisie(&vues::saisie::etablissement(
            &ctx,
            &d,
            None,
            &territoires,
            &c,
            err,
        ))
    };
    let valide = match saisie::valider_etablissement(&c, &d.siren, &territoires) {
        Ok(v) => v,
        Err(err) => return Ok(refus(&err)),
    };
    match e.depot.creer_etablissement(&t, &code, &valide).await {
        Ok(_) => {}
        Err(ErreurDepot::Refuse { motif }) => return Ok(refus(&saisie::Erreurs::generale(motif))),
        Err(x) => return Err(Erreur::new(Some(ctx.clone()), x.into())),
    }
    Ok(redirection(&format!("/dossiers/{code}")))
}

/// `GET /dossiers/{dossier}/etablissements/{etablissement}/modifier`.
async fn formulaire_etablissement<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, etab)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let x = d
        .etablissement(&etab)
        .filter(|x| x.paie.is_some())
        .ok_or_else(|| {
            Erreur::new(
                Some(ctx.clone()),
                ErreurDepot::Introuvable {
                    quoi: "établissement".to_owned(),
                }
                .into(),
            )
        })?;
    let territoires = saisie::territoires(e.calculateur.referentiel());
    Ok(html(&vues::saisie::etablissement(
        &ctx,
        &d,
        Some(x),
        &territoires,
        &saisie::champs_etablissement(x),
        &saisie::Erreurs::default(),
    )))
}

/// `POST /dossiers/{dossier}/etablissements/{etablissement}/modifier`.
async fn modifier_etablissement<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, etab)): Chemin<(String, String)>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let x = d.etablissement(&etab).cloned().ok_or_else(|| {
        Erreur::new(
            Some(ctx.clone()),
            ErreurDepot::Introuvable {
                quoi: "établissement".to_owned(),
            }
            .into(),
        )
    })?;
    let mut c = champs(&ctx, envoi, saisie::CHAMPS_ETABLISSEMENT)?;
    c.poser("siret", x.siret.clone());
    let territoires = saisie::territoires(e.calculateur.referentiel());
    let refus = |err: &saisie::Erreurs| {
        refus_saisie(&vues::saisie::etablissement(
            &ctx,
            &d,
            Some(&x),
            &territoires,
            &c,
            err,
        ))
    };
    let valide = match saisie::valider_etablissement(&c, &d.siren, &territoires) {
        Ok(v) => v,
        Err(err) => return Ok(refus(&err)),
    };
    match e
        .depot
        .modifier_etablissement(&t, &code, &etab, &valide)
        .await
    {
        Ok(()) => {}
        Err(ErreurDepot::Refuse { motif }) => return Ok(refus(&saisie::Erreurs::generale(motif))),
        Err(x) => return Err(Erreur::new(Some(ctx.clone()), x.into())),
    }
    Ok(redirection(&format!("/dossiers/{code}")))
}

/// `GET /dossiers/{dossier}/salaries/nouveau`.
async fn formulaire_nouveau_salarie<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    Ok(html(&vues::saisie::salarie(
        &ctx,
        &d,
        None,
        &saisie::Champs::default(),
        &saisie::Erreurs::default(),
    )))
}

/// Fusionne les erreurs de deux validations.
fn deux<A, B>(
    a: Result<A, saisie::Erreurs>,
    b: Result<B, saisie::Erreurs>,
) -> Result<(A, B), saisie::Erreurs> {
    match (a, b) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (Err(mut x), Err(y)) => {
            for (k, v) in y.0 {
                x.0.entry(k).or_insert(v);
            }
            Err(x)
        }
        (Err(x), _) | (_, Err(x)) => Err(x),
    }
}

/// `POST /dossiers/{dossier}/salaries`.
async fn creer_salarie<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let c = champs(&ctx, envoi, &saisie::champs_creation_salarie())?;
    let refus =
        |err: &saisie::Erreurs| refus_saisie(&vues::saisie::salarie(&ctx, &d, None, &c, err));
    let (identite, fiche) = match deux(
        saisie::valider_identite(&c),
        saisie::valider_fiche(&c, &d, instant_de_saisie()),
    ) {
        Ok(v) => v,
        Err(err) => return Ok(refus(&err)),
    };
    let nouveau = match e.depot.creer_salarie(&t, &code, &identite, &fiche).await {
        Ok(n) => n,
        Err(ErreurDepot::Refuse { motif }) => return Ok(refus(&saisie::Erreurs::generale(motif))),
        Err(x) => return Err(Erreur::new(Some(ctx.clone()), x.into())),
    };
    Ok(redirection(&format!("/dossiers/{code}/salaries/{nouveau}")))
}

/// `GET /dossiers/{dossier}/salaries/{salarie}/modifier`.
async fn formulaire_salarie<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let sal = e
        .depot
        .salarie(&t, &code, &matricule)
        .await
        .map_err(echec(&ctx))?;
    Ok(html(&vues::saisie::salarie(
        &ctx,
        &d,
        Some(&sal),
        &saisie::champs_salarie(&sal),
        &saisie::Erreurs::default(),
    )))
}

/// `POST /dossiers/{dossier}/salaries/{salarie}/modifier`.
async fn modifier_salarie<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let sal = e
        .depot
        .salarie(&t, &code, &matricule)
        .await
        .map_err(echec(&ctx))?;
    let c = champs(&ctx, envoi, saisie::CHAMPS_FICHE)?;
    let refus =
        |err: &saisie::Erreurs| refus_saisie(&vues::saisie::salarie(&ctx, &d, Some(&sal), &c, err));
    let fiche = match saisie::valider_fiche(&c, &d, instant_de_saisie()) {
        Ok(v) => v,
        Err(err) => return Ok(refus(&err)),
    };
    match e
        .depot
        .modifier_salarie(&t, &code, &matricule, &fiche)
        .await
    {
        Ok(()) => {}
        Err(ErreurDepot::Refuse { motif }) => return Ok(refus(&saisie::Erreurs::generale(motif))),
        Err(x) => return Err(Erreur::new(Some(ctx.clone()), x.into())),
    }
    Ok(redirection(&format!(
        "/dossiers/{code}/salaries/{matricule}"
    )))
}

// ---------- Données déclaratives, paramétrage des congés et DPAE d'essai (ADR-0022) ----------

/// Règles de la norme qui contrôlent les codes saisis.
fn regles<D>(e: &Etat<D>) -> declaratif::Regles<'_> {
    declaratif::Regles::new(e.dsn.norme(), e.dpae.catalogue())
}

/// Enregistre les données déclaratives (à version attendue). `Ok(Some(motif))` : refus du dépôt
/// à réafficher dans le formulaire.
async fn ecrire_declaratifs<D: Depot>(
    e: &Etat<D>,
    t: &Tenant,
    ctx: &Contexte,
    code: &str,
    x: declaratif::DonneesDeclaratives,
) -> Result<Option<String>, Erreur> {
    match e.depot.enregistrer_donnees_declaratives(t, code, x).await {
        Ok(()) => Ok(None),
        Err(ErreurDepot::Refuse { motif }) => Ok(Some(motif)),
        Err(x) => Err(Erreur::new(Some(ctx.clone()), x.into())),
    }
}

/// `GET /dossiers/{dossier}/declarations` : déclarant et envoi.
async fn formulaire_declarant<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let x = e
        .depot
        .donnees_declaratives(&t, &code)
        .await
        .map_err(echec(&ctx))?;
    let c = x
        .declarant
        .as_ref()
        .map(declaratif::champs_declarant)
        .unwrap_or_default();
    Ok(html(&vues::declaratif::declarant(
        &ctx,
        &d,
        &regles(&e),
        &c,
        &saisie::Erreurs::default(),
    )))
}

/// `POST /dossiers/{dossier}/declarations`.
async fn enregistrer_declarant<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let c = champs(&ctx, envoi, declaratif::CHAMPS_DECLARANT)?;
    let r = regles(&e);
    let refus =
        |err: &saisie::Erreurs| refus_saisie(&vues::declaratif::declarant(&ctx, &d, &r, &c, err));
    let v = match declaratif::valider_declarant(&c, &r, &d) {
        Ok(v) => v,
        Err(err) => return Ok(refus(&err)),
    };
    let mut x = e
        .depot
        .donnees_declaratives(&t, &code)
        .await
        .map_err(echec(&ctx))?;
    x.declarant = Some(v);
    if let Some(m) = ecrire_declaratifs(&e, &t, &ctx, &code, x).await? {
        return Ok(refus(&saisie::Erreurs::generale(m)));
    }
    Ok(redirection(&format!("/dossiers/{code}")))
}

/// Établissement saisi du dossier ; introuvable sinon (code inconnu ou démonstration).
fn etablissement_saisi(
    ctx: &Contexte,
    d: &depot::Dossier,
    code: &str,
) -> Result<depot::Etablissement, Erreur> {
    d.etablissement(code)
        .filter(|x| x.paie.is_some())
        .cloned()
        .ok_or_else(|| {
            Erreur::new(
                Some(ctx.clone()),
                Echec::Depot(ErreurDepot::Introuvable {
                    quoi: format!("établissement {code}"),
                }),
            )
        })
}

/// `GET /dossiers/{dossier}/etablissements/{etablissement}/declarations`.
async fn formulaire_etablissement_dsn<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, etab)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let x = etablissement_saisi(&ctx, &d, &etab)?;
    let decl = e
        .depot
        .donnees_declaratives(&t, &code)
        .await
        .map_err(echec(&ctx))?;
    let c = decl
        .etablissements
        .get(&etab)
        .map(declaratif::champs_etablissement_dsn)
        .unwrap_or_default();
    Ok(html(&vues::declaratif::etablissement(
        &ctx,
        &d,
        &x,
        &regles(&e),
        &c,
        &saisie::Erreurs::default(),
    )))
}

/// `POST /dossiers/{dossier}/etablissements/{etablissement}/declarations`.
async fn enregistrer_etablissement_dsn<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, etab)): Chemin<(String, String)>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let x = etablissement_saisi(&ctx, &d, &etab)?;
    let c = champs(&ctx, envoi, declaratif::CHAMPS_ETABLISSEMENT_DSN)?;
    let r = regles(&e);
    let refus = |err: &saisie::Erreurs| {
        refus_saisie(&vues::declaratif::etablissement(&ctx, &d, &x, &r, &c, err))
    };
    let v = match declaratif::valider_etablissement_dsn(&c, &r) {
        Ok(v) => v,
        Err(err) => return Ok(refus(&err)),
    };
    let mut decl = e
        .depot
        .donnees_declaratives(&t, &code)
        .await
        .map_err(echec(&ctx))?;
    decl.etablissements.insert(etab.clone(), v);
    if let Some(m) = ecrire_declaratifs(&e, &t, &ctx, &code, decl).await? {
        return Ok(refus(&saisie::Erreurs::generale(m)));
    }
    Ok(redirection(&format!("/dossiers/{code}")))
}

/// Salarié saisi du dossier (fiche de paie) ; refus pour un salarié de démonstration.
async fn salarie_saisi<D: Depot>(
    e: &Etat<D>,
    t: &Tenant,
    ctx: &Contexte,
    code: &str,
    salarie: &str,
) -> Result<(depot::Dossier, Salarie), Erreur> {
    let d = e.depot.dossier(t, code).await.map_err(echec(ctx))?;
    saisissable(ctx, &d)?;
    let sal = e
        .depot
        .salarie(t, code, salarie)
        .await
        .map_err(echec(ctx))?;
    if sal.saisie.is_none() {
        return Err(Erreur::new(
            Some(ctx.clone()),
            Echec::Conflit("Salarié de démonstration en lecture seule.".to_owned()),
        ));
    }
    Ok((d, sal))
}

/// `GET /dossiers/{dossier}/salaries/{salarie}/declarations`.
async fn formulaire_salarie_dsn<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let (d, sal) = salarie_saisi(&e, &t, &ctx, &code, &matricule).await?;
    let decl = e
        .depot
        .donnees_declaratives(&t, &code)
        .await
        .map_err(echec(&ctx))?;
    let c = match decl.salaries.get(&matricule) {
        Some(x) => declaratif::champs_salarie_dsn_depuis(x),
        None => {
            // Première saisie : le lieu de travail (SIRET de l'établissement d'affectation) est
            // proposé dans une zone de texte, à vérifier ; aucun choix n'est présélectionné.
            let mut c = saisie::Champs::default();
            if let Some(x) = d.etablissement(&sal.etablissement) {
                c.poser("lieu_travail", x.siret.clone());
            }
            c
        }
    };
    Ok(html(&vues::declaratif::salarie(
        &ctx,
        &d,
        &sal,
        &regles(&e),
        &c,
        &saisie::Erreurs::default(),
    )))
}

/// `POST /dossiers/{dossier}/salaries/{salarie}/declarations`.
async fn enregistrer_salarie_dsn<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let (d, sal) = salarie_saisi(&e, &t, &ctx, &code, &matricule).await?;
    let admis = declaratif::champs_salarie_dsn();
    let c = champs(&ctx, envoi, &admis)?;
    let r = regles(&e);
    let refus = |err: &saisie::Erreurs| {
        refus_saisie(&vues::declaratif::salarie(&ctx, &d, &sal, &r, &c, err))
    };
    let v = match declaratif::valider_salarie_dsn(&c, &r) {
        Ok(v) => v,
        Err(err) => return Ok(refus(&err)),
    };
    let mut decl = e
        .depot
        .donnees_declaratives(&t, &code)
        .await
        .map_err(echec(&ctx))?;
    decl.salaries.insert(matricule.clone(), v);
    if let Some(m) = ecrire_declaratifs(&e, &t, &ctx, &code, decl).await? {
        return Ok(refus(&saisie::Erreurs::generale(m)));
    }
    Ok(redirection(&format!(
        "/dossiers/{code}/salaries/{matricule}"
    )))
}

/// Un compte de congés existe-t-il dans le dossier ?
async fn comptes_existent<D: Depot>(
    e: &Etat<D>,
    t: &Tenant,
    ctx: &Contexte,
    code: &str,
) -> Result<bool, Erreur> {
    for s in e.depot.salaries(t, code).await.map_err(echec(ctx))? {
        if e.depot
            .compte_conges(t, code, &s.code)
            .await
            .map_err(echec(ctx))?
            .is_some()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `GET /dossiers/{dossier}/conges/parametrage`.
async fn formulaire_conges<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let c = e
        .depot
        .parametrage_conges(&t, &code)
        .await
        .map_err(echec(&ctx))?
        .as_ref()
        .map(declaratif::champs_conges_depuis)
        .unwrap_or_default();
    let comptes = comptes_existent(&e, &t, &ctx, &code).await?;
    Ok(html(&vues::declaratif::conges(
        &ctx,
        &d,
        comptes,
        &c,
        &saisie::Erreurs::default(),
    )))
}

/// `POST /dossiers/{dossier}/conges/parametrage`.
async fn enregistrer_conges<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
    envoi: Envoi,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::SaisirDossier { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    saisissable(&ctx, &d)?;
    let admis = declaratif::champs_conges();
    let c = champs(&ctx, envoi, &admis)?;
    let comptes = comptes_existent(&e, &t, &ctx, &code).await?;
    let refus =
        |err: &saisie::Erreurs| refus_saisie(&vues::declaratif::conges(&ctx, &d, comptes, &c, err));
    let p = match declaratif::valider_parametrage_conges(&c) {
        Ok(p) => p,
        Err(err) => return Ok(refus(&err)),
    };
    match e.depot.enregistrer_parametrage_conges(&t, &code, &p).await {
        Ok(()) => {}
        Err(ErreurDepot::Refuse { motif }) => return Ok(refus(&saisie::Erreurs::generale(motif))),
        Err(x) => return Err(Erreur::new(Some(ctx.clone()), x.into())),
    }
    Ok(redirection(&format!("/dossiers/{code}")))
}

/// Prépare la DPAE d'essai d'un salarié, déclarée à l'instant de l'horloge de la bordure.
async fn preparer_dpae<D: Depot>(
    e: &Etat<D>,
    t: &Tenant,
    ctx: &Contexte,
    code: &str,
    salarie: &str,
) -> Result<(depot::Dossier, Salarie, dpae::PreparationDpae), Erreur> {
    let d = e.depot.dossier(t, code).await.map_err(echec(ctx))?;
    let sal = e
        .depot
        .salarie(t, code, salarie)
        .await
        .map_err(echec(ctx))?;
    let x = e
        .depot
        .donnees_declaratives(t, code)
        .await
        .map_err(echec(ctx))?;
    let p = e.depot.parametres_dsn(t, code).await.map_err(echec(ctx))?;
    let prep = dpae::preparer(
        &e.dpae,
        e.calculateur.referentiel(),
        &d,
        &sal,
        p.as_ref(),
        &x,
        e.horloge.maintenant(),
    );
    Ok((d, sal, prep))
}

/// `GET /dossiers/{dossier}/salaries/{salarie}/dpae` : écran 10, DPAE d'essai.
async fn ecran_dpae<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::PreparerDpae {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    let (d, sal, prep) = preparer_dpae(&e, &t, &ctx, &code, &matricule).await?;
    Ok(html(&vues::dpae::vue(&ctx, &d, &sal, &prep)))
}

/// `GET /dossiers/{dossier}/salaries/{salarie}/dpae/fichier` : le fichier d'essai, octet pour
/// octet celui que `paie-dpae` a produit. Jamais mis en cache (il contient le NIR) ; son nom ne
/// porte aucune donnée personnelle. Aucun paramètre ne change le mode : la crate n'a pas de
/// variante réelle.
async fn fichier_dpae<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::PreparerDpae {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    let (d, sal, prep) = preparer_dpae(&e, &t, &ctx, &code, &matricule).await?;
    let (dpae::IssueDpae::Generee(g), Some(c)) = (&prep.issue, &prep.calendrier) else {
        return Err(Erreur::new(
            Some(ctx),
            Echec::Conflit(
                "Pas de fichier : la DPAE d'essai n'a pas pu être produite (voir l'écran DPAE)."
                    .to_owned(),
            ),
        ));
    };
    let nom = format!(
        "attachment; filename=\"{}\"",
        dpae::nom_fichier(&d, &sal, c.declaree_le.date())
    );
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_owned()),
            (header::CONTENT_DISPOSITION, nom),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        g.octets().to_vec(),
    )
        .into_response())
}

/// Formulaire de la date d'ancienneté.
#[derive(Debug, serde::Deserialize)]
pub(crate) struct FormAnciennete {
    /// Date (`AAAA-MM-JJ`).
    date_anciennete: String,
}

/// Formulaire de reprise d'une période de référence.
#[derive(Debug, serde::Deserialize)]
pub(crate) struct FormReprise {
    /// Année du premier jour de la période de référence.
    exercice: String,
    /// Jours de droit.
    droit: String,
    /// Jours supplémentaires déjà accordés.
    supplementaires: String,
    /// Jours déjà pris.
    pris: String,
    /// Mois de travail effectif ou assimilés jusqu'au dernier mois repris.
    mois_acquis: String,
    /// Dernier mois couvert (`AAAA-MM`).
    jusqu_a: String,
    /// Rémunération brute de la période jusqu'à ce mois.
    remuneration: String,
    /// Rémunération réputée perçue pendant les arrêts non professionnels.
    arrets_non_professionnels: String,
    /// Motif.
    motif: String,
}

fn requete(ctx: &Contexte, m: String) -> Erreur {
    Erreur::new(Some(ctx.clone()), Echec::Requete(m))
}

fn lire_nombre(ctx: &Contexte, champ: &str, v: &str) -> Result<num_rational::BigRational, Erreur> {
    paie_referentiel::rationnel(&v.trim().replace(',', ".")).ok_or_else(|| {
        requete(
            ctx,
            format!("{champ} : nombre illisible (chiffres, avec une virgule décimale si besoin)."),
        )
    })
}

fn lire_montant(ctx: &Contexte, champ: &str, v: &str) -> Result<paie_types::Montant, Erreur> {
    let texte: String = v.chars().filter(|c| !c.is_whitespace()).collect();
    texte
        .replace(',', ".")
        .parse::<paie_types::Montant>()
        .map_err(|_| {
            requete(
                ctx,
                format!("{champ} : montant illisible (euros, centimes après la virgule)."),
            )
        })
}

fn lire_mois(ctx: &Contexte, champ: &str, v: &str) -> Result<paie_types::Periode, Erreur> {
    let illisible = || requete(ctx, format!("{champ} : mois illisible (attendu AAAA-MM)."));
    let (a, m) = v.trim().split_once('-').ok_or_else(illisible)?;
    let a: u16 = a.parse().map_err(|_| illisible())?;
    let m: u8 = m.parse().map_err(|_| illisible())?;
    paie_types::Periode::new(a, m).map_err(|_| illisible())
}

/// Enregistre le compte modifié, ou rend l'écran avec le refus.
async fn ecrire_compte<D: Depot>(
    e: &Etat<D>,
    s: &Session,
    t: &Tenant,
    ctx: &Contexte,
    (code, matricule): (&str, &str),
    resultat: Result<depot::CompteConges, conges::RefusConges>,
) -> Reponse {
    match resultat {
        Ok(nouveau) => {
            e.depot
                .enregistrer_compte_conges(t, code, matricule, nouveau)
                .await
                .map_err(echec(ctx))?;
            Ok(
                Redirect::to(&format!("/dossiers/{code}/salaries/{matricule}/conges"))
                    .into_response(),
            )
        }
        Err(r) => rendre_conges_salarie(e, s, t, ctx, code, matricule, Some(r.to_string())).await,
    }
}

/// `POST /dossiers/{dossier}/salaries/{salarie}/conges/anciennete` : date d'ancienneté déclarée.
async fn declarer_anciennete<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
    Form(f): Form<FormAnciennete>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::GererCompteConges {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    let date = lire_date_saisie(&ctx, "Date d'ancienneté", &f.date_anciennete)?;
    let (p, compte) = compte_et_parametrage(&e, &t, &ctx, &code, &matricule).await?;
    let r = conges::declarer_anciennete(
        &compte,
        &p,
        e.calculateur.referentiel(),
        e.horloge.maintenant(),
        date,
        &acte_gestionnaire(&e, &s),
    );
    ecrire_compte(&e, &s, &t, &ctx, (&code, &matricule), r).await
}

/// Le gestionnaire (ou le responsable du cabinet) qui tient le compte, maintenant.
fn acte_gestionnaire<D: Depot>(e: &Etat<D>, s: &Session) -> conges::Acte {
    conges::Acte {
        date: e.horloge.maintenant().date(),
        utilisateur: s.utilisateur.as_str().to_owned(),
        role: Role::Gestionnaire,
    }
}

/// Formulaire de régularisation d'un mois refusé par la clôture.
#[derive(Debug, serde::Deserialize)]
pub(crate) struct FormRegularisation {
    /// Mois refusé (`AAAA-MM`).
    mois: String,
    /// `declarer` : parts saisies ; `relancer` : parts établies par la clôture.
    mode: String,
    /// Part du mois en travail effectif ou assimilé (vide en relance).
    #[serde(default)]
    travail_effectif: String,
    /// Part du mois en arrêt non professionnel (vide en relance).
    #[serde(default)]
    arret_non_professionnel: String,
    /// Parmi elle, part avec maintien de salaire conventionnel (vide en relance).
    #[serde(default)]
    arret_avec_maintien: String,
    /// Motif.
    motif: String,
}

/// `POST /dossiers/{dossier}/salaries/{salarie}/conges/regularisation` : régularisation motivée
/// d'un mois dont la clôture a refusé l'acquisition (gestionnaire ou responsable du cabinet).
async fn regulariser_mois<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
    Form(f): Form<FormRegularisation>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::GererCompteConges {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    let mois = lire_mois(&ctx, "Mois", &f.mois)?;
    let parts = match f.mode.as_str() {
        "declarer" => Some(depot::PartsMois {
            travail_effectif: paie_moteur::Nombre(lire_nombre(
                &ctx,
                "Travail effectif",
                &f.travail_effectif,
            )?),
            arret_non_professionnel: paie_moteur::Nombre(lire_nombre(
                &ctx,
                "Arrêt non professionnel",
                &f.arret_non_professionnel,
            )?),
            arret_avec_maintien: paie_moteur::Nombre(lire_nombre(
                &ctx,
                "Dont maintien conventionnel",
                &f.arret_avec_maintien,
            )?),
        }),
        "relancer"
            if f.travail_effectif.is_empty()
                && f.arret_non_professionnel.is_empty()
                && f.arret_avec_maintien.is_empty() =>
        {
            None
        }
        _ => {
            return Err(requete(
                &ctx,
                "Régularisation : mode inconnu, ou parts saisies avec une relance.".to_owned(),
            ));
        }
    };
    let (p, compte) = compte_et_parametrage(&e, &t, &ctx, &code, &matricule).await?;
    let saisie = conges::SaisieRegularisation {
        mois,
        parts,
        motif: f.motif.trim().to_owned(),
    };
    let r = conges::regulariser_mois(
        &compte,
        &p,
        e.calculateur.referentiel(),
        e.horloge.maintenant(),
        &saisie,
        &acte_gestionnaire(&e, &s),
    );
    ecrire_compte(&e, &s, &t, &ctx, (&code, &matricule), r).await
}

/// `POST /dossiers/{dossier}/salaries/{salarie}/conges/reprise` : reprise d'une période de
/// référence tenue par un autre logiciel.
async fn reprendre_exercice<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin((code, matricule)): Chemin<(String, String)>,
    Form(f): Form<FormReprise>,
) -> Reponse {
    let (ctx, t) = autoriser(
        &e,
        &s,
        Action::GererCompteConges {
            dossier: &code,
            salarie: &matricule,
        },
    )
    .await?;
    let exercice: i32 = f
        .exercice
        .trim()
        .parse()
        .map_err(|_| requete(&ctx, "Période de référence : année illisible.".to_owned()))?;
    let saisie = conges::SaisieReprise {
        exercice: paie_conges::Exercice(exercice),
        droit: lire_nombre(&ctx, "Jours de droit", &f.droit)?,
        supplementaires: lire_nombre(&ctx, "Jours supplémentaires", &f.supplementaires)?,
        pris: lire_nombre(&ctx, "Jours déjà pris", &f.pris)?,
        mois_acquis: lire_nombre(&ctx, "Mois de travail effectif", &f.mois_acquis)?,
        jusqu_a: lire_mois(&ctx, "Dernier mois repris", &f.jusqu_a)?,
        remuneration: lire_montant(&ctx, "Rémunération brute", &f.remuneration)?,
        arrets_non_professionnels: lire_montant(
            &ctx,
            "Rémunération des arrêts",
            &f.arrets_non_professionnels,
        )?,
        motif: f.motif.trim().to_owned(),
    };
    let (p, compte) = compte_et_parametrage(&e, &t, &ctx, &code, &matricule).await?;
    let acte = acte_gestionnaire(&e, &s);
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    let sal = e
        .depot
        .salarie(&t, &code, &matricule)
        .await
        .map_err(echec(&ctx))?;
    let params = conges::parametres_du_mois(
        e.calculateur.referentiel(),
        e.horloge.maintenant(),
        saisie.jusqu_a,
    )
    .map_err(|m| Erreur::new(Some(ctx.clone()), Echec::Conflit(m)))?;
    let r = conges::reprendre_exercice(
        &compte,
        &p,
        &params,
        d.periode,
        sal.entrees.contrat.date_debut,
        &saisie,
        &acte,
    );
    ecrire_compte(&e, &s, &t, &ctx, (&code, &matricule), r).await
}

fn motif_mois_clos(p: paie_types::Periode) -> String {
    format!(
        "la paie de {} est close : un congé qui touche ce mois ne peut plus être saisi, validé ni \
         annulé (la clôture ne se rouvre pas ; une erreur se corrige par une régularisation motivée)",
        format::periode(p)
    )
}

// ---------- Clôture mensuelle ----------

/// `POST /dossiers/{dossier}/cloture` : clôture de la période en cours (gestionnaire ou
/// responsable du cabinet, jeton CSRF exigé par la couche d'authentification). Enregistrée
/// atomiquement avec les comptes de congés qu'elle modifie ; une seconde clôture est refusée.
async fn cloturer_periode<D: Depot>(
    State(e): State<Partage<D>>,
    Extension(s): Extension<Session>,
    Chemin(code): Chemin<String>,
) -> Reponse {
    let (ctx, t) = autoriser(&e, &s, Action::CloturerPeriode { dossier: &code }).await?;
    let d = e.depot.dossier(&t, &code).await.map_err(echec(&ctx))?;
    let salaries = e.depot.salaries(&t, &code).await.map_err(echec(&ctx))?;
    let b = bilan(&e, &t, &ctx, &d, salaries).await?;
    let p = e
        .depot
        .parametrage_conges(&t, &code)
        .await
        .map_err(echec(&ctx))?;
    let mut comptes = BTreeMap::new();
    for (sal, _) in &b.issues {
        comptes.insert(
            sal.code.clone(),
            e.depot
                .compte_conges(&t, &code, &sal.code)
                .await
                .map_err(echec(&ctx))?,
        );
    }
    let clotures = e.depot.clotures(&t, &code).await.map_err(echec(&ctx))?;
    let preparation = cloture::preparer(
        &d,
        &b,
        &comptes,
        p.as_ref(),
        e.calculateur.referentiel(),
        &clotures,
        cloture::ActeCloture {
            le: e.horloge.maintenant().date(),
            par: s.utilisateur.as_str(),
            connu_a: e.horloge.maintenant(),
        },
    )
    .map_err(|r| Erreur::new(Some(ctx.clone()), Echec::Conflit(r.to_string())))?;
    e.depot
        .cloturer(&t, &code, preparation.cloture, preparation.comptes)
        .await
        .map_err(echec(&ctx))?;
    Ok(Redirect::to(&format!("/dossiers/{code}/controle")).into_response())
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
        .route("/dossiers", post(creer_dossier::<D>))
        .route("/dossiers/nouveau", get(formulaire_nouveau_dossier::<D>))
        .route("/dossiers/{dossier}", get(ecran_dossier::<D>))
        .route(
            "/dossiers/{dossier}/modifier",
            get(formulaire_dossier::<D>).post(modifier_dossier::<D>),
        )
        .route(
            "/dossiers/{dossier}/protection-sociale",
            get(formulaire_contrats_psc::<D>).post(enregistrer_contrats_psc::<D>),
        )
        .route(
            "/dossiers/{dossier}/etablissements",
            post(creer_etablissement::<D>),
        )
        .route(
            "/dossiers/{dossier}/etablissements/nouveau",
            get(formulaire_nouvel_etablissement::<D>),
        )
        .route(
            "/dossiers/{dossier}/etablissements/{etablissement}/modifier",
            get(formulaire_etablissement::<D>).post(modifier_etablissement::<D>),
        )
        .route("/dossiers/{dossier}/salaries", post(creer_salarie::<D>))
        .route(
            "/dossiers/{dossier}/salaries/nouveau",
            get(formulaire_nouveau_salarie::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/modifier",
            get(formulaire_salarie::<D>).post(modifier_salarie::<D>),
        )
        .route(
            "/dossiers/{dossier}/declarations",
            get(formulaire_declarant::<D>).post(enregistrer_declarant::<D>),
        )
        .route(
            "/dossiers/{dossier}/etablissements/{etablissement}/declarations",
            get(formulaire_etablissement_dsn::<D>).post(enregistrer_etablissement_dsn::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/declarations",
            get(formulaire_salarie_dsn::<D>).post(enregistrer_salarie_dsn::<D>),
        )
        .route(
            "/dossiers/{dossier}/conges/parametrage",
            get(formulaire_conges::<D>).post(enregistrer_conges::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/dpae",
            get(ecran_dpae::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/dpae/fichier",
            get(fichier_dpae::<D>),
        )
        .route("/dossiers/{dossier}/variables", get(ecran_variables::<D>))
        .route(
            "/dossiers/{dossier}/variables/{salarie}/confirmer",
            post(confirmer::<D>),
        )
        .route("/dossiers/{dossier}/calcul", post(lancer_calcul::<D>))
        .route("/dossiers/{dossier}/controle", get(ecran_controle::<D>))
        .route("/dossiers/{dossier}/cloture", post(cloturer_periode::<D>))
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
        .route("/dossiers/{dossier}/dsn", get(ecran_dsn::<D>))
        .route(
            "/dossiers/{dossier}/dsn/{etablissement}/fichier",
            get(fichier_dsn::<D>),
        )
        .route("/dossiers/{dossier}/conges", get(ecran_conges_dossier::<D>))
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/conges",
            get(ecran_conges_salarie::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/conges/demandes",
            post(demander_conge::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/conges/anciennete",
            post(declarer_anciennete::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/conges/reprise",
            post(reprendre_exercice::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/conges/regularisation",
            post(regulariser_mois::<D>),
        )
        .route(
            "/dossiers/{dossier}/salaries/{salarie}/conges/demandes/{demande}/{decision}",
            post(decider_conge::<D>),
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

/// Identifiant de l'utilisateur de la démonstration locale : un UUID, pour que la démonstration
/// sur PostgreSQL (`just demo-pg`) l'amorce tel quel dans `paie.utilisateur`.
pub(crate) const UTILISATEUR_DEMO: &str = "0d0d0d0d-0000-4000-8000-000000000001";

/// Habilitations de l'utilisateur de la démonstration locale : gestionnaire du cabinet, et aussi
/// employeur fictif de chaque dossier, pour parcourir seul le workflow des congés (décision de
/// l'employeur, puis du gestionnaire). Démonstration seulement : un annuaire réel sépare ces rôles.
pub(crate) fn habilitations_demo() -> Result<Vec<auth::autorisation::Habilitation>, demo::ErreurDemo>
{
    let mut h = vec![auth::autorisation::Habilitation::Gestionnaire {
        cabinet: demo::CABINET_DEMO,
    }];
    h.extend(demo::codes_dossiers_demo()?.into_iter().map(|dossier| {
        auth::autorisation::Habilitation::Employeur {
            cabinet: demo::CABINET_DEMO,
            dossier,
        }
    }));
    Ok(h)
}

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
                habilitations: habilitations_demo()?,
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
    /// Dépôt de données choisi par l'environnement.
    pub(crate) depot: config::ConfigDepot,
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

/// Ouvre le dépôt PostgreSQL : KEK lue, rôle d'exécution vérifié par sa liste blanche fermée
/// (ADR-0016), pool ouvert. Tout échec arrête le démarrage. L'URL n'est jamais écrite.
pub(crate) async fn connecter_postgres(
    p: &config::ConfigPostgres,
) -> Result<postgres::DepotPostgres, String> {
    use sqlx::Connection as _;
    // Les options vérifiées par la configuration (TLS, hôte) sont celles de la connexion.
    let options = p.options.exposer().clone();
    let kek = paie_stockage::Kek::depuis_fichier(&p.kek).map_err(|e| format!("KEK : {e}"))?;
    let mut verification = sqlx::PgConnection::connect_with(
        &options
            .clone()
            .options([("search_path", p.schema.search_path())]),
    )
    .await
    .map_err(|e| format!("connexion à la base : {e}"))?;
    paie_stockage::verifier_role_execution(&mut verification, &p.schema)
        .await
        .map_err(|e| format!("rôle d'exécution refusé : {e}"))?;
    verification
        .close()
        .await
        .map_err(|e| format!("connexion à la base : {e}"))?;
    let stockage = paie_stockage::Stockage::connecter(options, &p.schema, kek, p.connexions)
        .await
        .map_err(|e| format!("pool de connexions : {e}"))?;
    Ok(postgres::DepotPostgres::nouveau(stockage))
}

/// Sert le routeur sur `adresse` jusqu'à Ctrl-C.
async fn servir<D: Depot>(
    depot: D,
    calculateur: Calculateur,
    dsn: Arc<dsn::OutilsDsn>,
    auth: Arc<Authentification>,
    garde: garde::Garde,
    adresse: SocketAddr,
) -> Result<(), String> {
    let dpae = Arc::new(dpae::OutilsDpae::p27v01()?);
    let routeur = routeur(
        Etat {
            depot,
            calculateur,
            dsn,
            dpae,
            horloge: Horloge::systeme(),
        },
        auth,
        garde,
    );
    let ecoute = tokio::net::TcpListener::bind(adresse)
        .await
        .map_err(|e| format!("écoute sur {adresse} : {e}"))?;
    axum::serve(ecoute, routeur)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .map_err(|e| format!("serveur : {e}"))
}

/// `libre-paie serveur` : sert l'interface jusqu'à Ctrl-C.
///
/// Échec fermé : refus de démarrer hors boucle locale si l'OIDC n'est pas configuré et validé ;
/// refus du dépôt en mémoire (données de démonstration) avec l'OIDC ; refus du dépôt PostgreSQL
/// si la KEK, la connexion ou le rôle d'exécution ne sont pas conformes.
pub(crate) fn lancer(l: Lancement) -> Result<(), String> {
    if l.oidc.is_some() && matches!(l.depot, config::ConfigDepot::Memoire) {
        return Err("le dépôt en mémoire (données de démonstration) est réservé à la démonstration locale : avec l'OIDC, configurez LIBRE_PAIE_DEPOT=postgresql".to_owned());
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("démarrage du runtime : {e}"))?;
    runtime.block_on(async move {
        let (auth, hotes) = preparer(&l).await?;
        let garde = garde::Garde::pour(l.adresse, &hotes, matches!(auth.mode, auth::Mode::Oidc(_)));
        let calculateur = Calculateur::nouveau(
            demo::referentiel_demo(&l.referentiel).map_err(|e| e.to_string())?,
        );
        let dsn = Arc::new(dsn::OutilsDsn::p27v01()?);
        match &l.depot {
            config::ConfigDepot::Memoire => {
                let depot = memoire::DepotMemoire::avec(vec![
                    demo::cabinet_demo(calculateur.referentiel()).map_err(|e| e.to_string())?,
                ]);
                servir(depot, calculateur, dsn, auth, garde, l.adresse).await
            }
            config::ConfigDepot::Postgresql(p) => {
                let depot = connecter_postgres(p).await?;
                servir(depot, calculateur, dsn, auth, garde, l.adresse).await
            }
        }
    })
}

/// `libre-paie stockage amorcer-demo` : recrée les dossiers fictifs de la démonstration dans le
/// stockage PostgreSQL configuré, au nom du gestionnaire de démonstration (cabinet de
/// démonstration). Pour `just demo-pg` seulement : refus si le cabinet a déjà des dossiers.
pub(crate) fn amorcer_demonstration(
    depot: config::ConfigDepot,
    referentiel: &std::path::Path,
) -> Result<usize, String> {
    let config::ConfigDepot::Postgresql(p) = depot else {
        return Err("amorcer-demo exige LIBRE_PAIE_DEPOT=postgresql".to_owned());
    };
    let referentiel = demo::referentiel_demo(referentiel).map_err(|e| e.to_string())?;
    let donnees = demo::cabinet_demo(&referentiel).map_err(|e| e.to_string())?;
    let utilisateur = auth::autorisation::UtilisateurId::nouveau(UTILISATEUR_DEMO)
        .ok_or("identifiant de démonstration invalide")?;
    let t = depot::Tenant::nouveau(demo::CABINET_DEMO, utilisateur);
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("runtime : {e}"))?
        .block_on(async move {
            let depot = connecter_postgres(&p).await?;
            amorce::amorcer(&depot, &t, &donnees)
                .await
                .map_err(|e| e.to_string())
        })
}
