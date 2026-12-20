//! Vues Maud des écrans 01 à 06. Une vue ne fait qu'afficher : les montants viennent de
//! `paie-moteur` et de `paie-bulletin`, jamais d'un calcul de l'interface.
//!
//! Accessibilité (RGAA) : `lang="fr"`, lien d'évitement, un seul `h1`, repères `header`, `nav`,
//! `main`, `footer`, tableaux avec légende et `scope`, champs étiquetés, état jamais porté par la
//! seule couleur (pictogramme et texte), focus visible, `prefers-reduced-motion` respecté.

pub(crate) mod bulletin;
pub(crate) mod cabinet;
pub(crate) mod conges;
pub(crate) mod controle;
pub(crate) mod declaratif;
pub(crate) mod dossier;
pub(crate) mod dpae;
pub(crate) mod dsn;
pub(crate) mod saisie;
pub(crate) mod salarie;
pub(crate) mod variables;

use maud::{DOCTYPE, Html as Markup, html};

use super::calcul::{Bilan, EtatPaie, Issue};
use super::depot::{Cabinet, Cycle, Dossier};
use super::format;
use super::statique::{APPLE_TOUCH, CSS, FAVICON_PNG, FAVICON_SVG, HTMX};

/// Marque du logo, en SVG en ligne (couleurs par variables CSS : clair et sombre sans second fichier).
/// Source : `docs/assets/logo/marque.svg`.
pub(crate) fn logo() -> Markup {
    html! {
        svg class="marque__logo" viewBox="0 0 64 64" aria-hidden="true" focusable="false" {
            rect class="logo-fond" width="64" height="64" rx="14" {}
            rect class="logo-trait" x="22" y="12" width="30" height="6" rx="3" {}
            rect class="logo-trait" x="30" y="23" width="22" height="6" rx="3" {}
            rect class="logo-trait" x="18" y="34" width="34" height="6" rx="3" {}
            rect class="logo-regle" x="12" y="45" width="40" height="3" rx="1" {}
            path class="logo-coche" d="M13 55l4 4 8-9" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" {}
            rect class="logo-trait" x="34" y="52" width="18" height="6" rx="3" {}
        }
    }
}

/// Icônes de l'onglet et de l'écran d'accueil, servies par ce serveur.
fn icones() -> Markup {
    html! {
        link rel="icon" href=(FAVICON_SVG) type="image/svg+xml";
        link rel="icon" href=(FAVICON_PNG) type="image/png" sizes="32x32";
        link rel="apple-touch-icon" href=(APPLE_TOUCH);
    }
}

/// Ce que toute page affiche dans son en-tête.
#[derive(Debug, Clone)]
pub(crate) struct Contexte {
    /// Cabinet de la session.
    pub(crate) cabinet: Cabinet,
    /// Utilisateur connecté.
    pub(crate) utilisateur: String,
    /// Rôle affiché.
    pub(crate) role: &'static str,
    /// Jeton CSRF de la session, placé dans chaque formulaire `POST`.
    pub(crate) csrf: String,
    /// Session ouverte par OIDC (faux : démonstration locale, sans connexion).
    pub(crate) oidc: bool,
    /// Données de démonstration (dépôt en mémoire) : le bandeau « démonstration » ne s'affiche
    /// qu'alors, jamais sur des données saisies dans le stockage.
    pub(crate) demonstration: bool,
}

/// Élément du fil d'Ariane : libellé et lien (le dernier n'a pas de lien).
pub(crate) type Miette = (String, Option<String>);

/// Bandeau sous l'en-tête : fil d'Ariane, titre (`h1`), sous-titre, actions, cycle du mois.
#[derive(Debug, Default)]
pub(crate) struct Bandeau {
    /// Fil d'Ariane.
    pub(crate) fil: Vec<Miette>,
    /// Titre de la page (seul `h1`).
    pub(crate) titre: String,
    /// Sous-titre (dossier, période).
    pub(crate) sous_titre: Option<String>,
    /// Actions principales.
    pub(crate) actions: Option<Markup>,
    /// Cycle du mois du dossier.
    pub(crate) cycle: Option<Markup>,
}

/// Page complète.
pub(crate) fn page(titre: &str, ctx: &Contexte, bandeau: &Bandeau, contenu: &Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="htmx-config" content=r#"{"includeIndicatorStyles":false,"allowEval":false,"selfRequestsOnly":true}"#;
                title { (titre) " — libre-paie" }
                (icones())
                link rel="stylesheet" href=(CSS);
                script src=(HTMX) defer {}
            }
            body hx-boost="true" {
                a class="evitement" href="#contenu" { "Aller au contenu" }
                header class="entete" {
                    div class="entete__ligne" {
                        a class="marque" href="/" aria-label="libre-paie, accueil du cabinet" {
                            (logo()) "libre-paie"
                        }
                        p class="entete__cabinet" { "Cabinet " strong { (ctx.cabinet.nom) } }
                        nav class="entete__nav" aria-label="Navigation principale" {
                            a href="/" { "Dossiers" }
                        }
                        p class="entete__session" { (ctx.role) " : " (ctx.utilisateur) }
                        @if ctx.oidc {
                            form class="entete__deconnexion" method="post" action="/auth/deconnexion" {
                                input type="hidden" name="_csrf" value=(ctx.csrf);
                                button class="bouton bouton--second bouton--petit" type="submit" { "Se déconnecter" }
                            }
                        }
                    }
                }
                @if ctx.demonstration {
                    div class="demonstration" role="note" {
                        p {
                            "Démonstration : données fictives, aucun bulletin n'est émissible."
                            @if !ctx.oidc { " Session locale sans connexion (boucle locale seulement)." }
                        }
                    }
                } @else if !ctx.oidc {
                    div class="session-locale" role="note" {
                        p { "Session locale sans connexion (boucle locale seulement)." }
                    }
                }
                div class="bandeau" {
                    div class="bandeau__ligne" {
                        @if !bandeau.fil.is_empty() {
                            nav class="fil" aria-label="Fil d'Ariane" {
                                ol {
                                    @for (libelle, lien) in &bandeau.fil {
                                        li {
                                            @if let Some(l) = lien { a href=(l) { (libelle) } }
                                            @else { span aria-current="page" { (libelle) } }
                                        }
                                    }
                                }
                            }
                        }
                        div class="titre" {
                            h1 { (bandeau.titre) }
                            @if let Some(s) = &bandeau.sous_titre { span class="titre__periode" { (s) } }
                            @if let Some(a) = &bandeau.actions { div class="titre__actions" { (a) } }
                        }
                        @if let Some(c) = &bandeau.cycle { (c) }
                        @else { div class="espace-bas" {} }
                    }
                }
                main id="contenu" tabindex="-1" { (contenu) }
                footer class="pied" {
                    p { "libre-paie, logiciel à source disponible, licence BUSL. Les montants viennent du moteur de calcul ; chacun se justifie jusqu'au texte applicable." }
                    p { "Polices Source Sans 3 et Spectral (SIL Open Font License), htmx (0BSD), servies par ce serveur." }
                }
            }
        }
    }
}

/// Pastille d'état de la paie (pictogramme + texte).
pub(crate) fn pastille_etat(e: EtatPaie) -> Markup {
    html! {
        span class={ "pastille " (e.classe()) } {
            span class="pastille__picto" aria-hidden="true" { (e.picto()) } (e.libelle())
        }
    }
}

/// Pastille « non émissible » (hachurée, comme le filigrane du bulletin).
pub(crate) fn pastille_non_emissible() -> Markup {
    html! {
        span class="pastille non-emissible" {
            span class="pastille__picto" aria-hidden="true" { "⚠" } "Non émissible"
        }
    }
}

/// Pastille du statut d'une valeur du référentiel.
pub(crate) fn pastille_statut_valeur(statut: &str) -> Markup {
    let (classe, texte) = if statut == "validee" {
        ("statut-validee", "validée")
    } else {
        ("statut-non-validee", "non validée")
    };
    html! { span class={ "pastille " (classe) } { (texte) } }
}

/// Liens des écrans d'un dossier.
pub(crate) fn url_dossier(d: &Dossier) -> String {
    format!("/dossiers/{}", d.code)
}

/// Lien de l'écran des variables.
pub(crate) fn url_variables(d: &Dossier) -> String {
    format!("/dossiers/{}/variables", d.code)
}

/// Lien de l'écran de contrôle.
pub(crate) fn url_controle(d: &Dossier) -> String {
    format!("/dossiers/{}/controle", d.code)
}

/// Lien de la fiche d'un salarié.
pub(crate) fn url_salarie(d: &Dossier, s: &str) -> String {
    format!("/dossiers/{}/salaries/{s}", d.code)
}

/// Lien du bulletin d'un salarié.
pub(crate) fn url_bulletin(d: &Dossier, s: &str) -> String {
    format!("/dossiers/{}/salaries/{s}/bulletin", d.code)
}

/// Fil d'Ariane d'un écran de dossier.
pub(crate) fn fil_dossier(d: &Dossier, ici: &str) -> Vec<Miette> {
    vec![
        ("Dossiers".to_owned(), Some("/".to_owned())),
        (d.raison_sociale.clone(), Some(url_dossier(d))),
        (ici.to_owned(), None),
    ]
}

/// Sous-titre d'un écran de dossier.
pub(crate) fn sous_titre_dossier(d: &Dossier) -> String {
    format!(
        "{}, paie de {}",
        d.raison_sociale,
        format::periode(d.periode)
    )
}

/// Le cycle du mois : variables → calcul → contrôle → validation → DSN. Une vraie séquence.
pub(crate) fn cycle(d: &Dossier, bilan: &Bilan, ecran: &str) -> Markup {
    let refuses = bilan
        .issues
        .iter()
        .filter(|(_, i)| matches!(**i, Issue::Refuse { .. }))
        .count();
    let calcule = d.cycle == Cycle::Calcule;
    let courant = |nom: &str| if ecran == nom { Some("page") } else { None };
    html! {
        nav aria-label="Étapes de la paie du mois" {
            ol class="cycle" {
                li class=(if calcule { "fait" } else { "courant" }) {
                    a href=(url_variables(d)) aria-current=[courant("variables")] { "Variables du mois" }
                    span class="etat-etape" { (if calcule { "saisie close" } else { "saisie en cours" }) }
                }
                @if !calcule {
                    li { "Calcul" span class="etat-etape" { "à lancer" } }
                } @else if refuses > 0 {
                    li class="bloque" { "Calcul" span class="etat-etape" { "refusé pour " (refuses) " salarié" (if refuses > 1 { "s" } else { "" }) } }
                } @else {
                    li class="fait" { "Calcul" span class="etat-etape" { "fait" } }
                }
                li class=(if calcule { "courant" } else { "" }) {
                    a href=(url_controle(d)) aria-current=[courant("controle")] { "Contrôle" }
                    span class="etat-etape" { (if calcule { "à faire" } else { "après le calcul" }) }
                }
                li class=(if calcule { "ferme" } else { "" }) {
                    "Validation"
                    span class="etat-etape" { (if calcule { "fermée : bulletins non émissibles" } else { "après le contrôle" }) }
                }
                li {
                    a href=(format!("/dossiers/{}/dsn", d.code)) aria-current=[courant("dsn")] { "DSN d'essai" }
                    span class="etat-etape" { (if calcule { "essai seulement" } else { "après le calcul" }) }
                }
            }
        }
    }
}

/// Page hors session (connexion requise ou refusée, déconnexion) : ni cabinet, ni navigation.
pub(crate) fn page_publique(titre: &str, message: &str, lien: Option<(&str, &str)>) -> Markup {
    html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (titre) " — libre-paie" }
                (icones())
                link rel="stylesheet" href=(CSS);
            }
            body {
                a class="evitement" href="#contenu" { "Aller au contenu" }
                header class="entete" {
                    div class="entete__ligne" {
                        span class="marque" { (logo()) "libre-paie" }
                    }
                }
                main id="contenu" tabindex="-1" class="bandeau__ligne" {
                    h1 { (titre) }
                    p { (message) }
                    @if let Some((href, texte)) = lien { p { a class="bouton" href=(href) { (texte) } } }
                }
            }
        }
    }
}

/// Page d'erreur (introuvable, conflit, indisponible).
pub(crate) fn erreur(ctx: &Contexte, titre: &str, message: &str) -> Markup {
    let bandeau = Bandeau {
        fil: vec![("Dossiers".to_owned(), Some("/".to_owned()))],
        titre: titre.to_owned(),
        ..Bandeau::default()
    };
    page(
        titre,
        ctx,
        &bandeau,
        &html! {
            div class="alerte alerte--bloquante" role="alert" {
                p class="alerte__titre" { (titre) }
                p { (message) }
                p { a href="/" { "Revenir à la liste des dossiers" } }
            }
        },
    )
}
