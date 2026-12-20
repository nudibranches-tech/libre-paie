//! Écran 01 : les dossiers du cabinet et l'état de leur paie.

use maud::{Html as Markup, html};

use super::{
    Bandeau, Contexte, page, pastille_etat, pastille_non_emissible, url_controle, url_dossier,
    url_variables,
};
use crate::serveur::calcul::{Bilan, EtatPaie, Issue};
use crate::serveur::depot::Dossier;
use crate::serveur::format;

/// Une ligne de la liste : le dossier et son bilan.
#[derive(Debug)]
pub(crate) struct LigneDossier {
    /// Dossier.
    pub(crate) dossier: Dossier,
    /// Nombre de salariés.
    pub(crate) salaries: usize,
    /// Bilan du calcul.
    pub(crate) bilan: Bilan,
}

/// Filtre de la liste.
#[derive(Debug, Default, Clone, serde::Deserialize)]
pub(crate) struct Filtre {
    /// Recherche dans la raison sociale ou le SIREN.
    #[serde(default)]
    pub(crate) q: String,
    /// État de la paie (`preparer`, `calculee`, `validee`, `bloquee`), vide pour tous.
    #[serde(default)]
    pub(crate) etat: String,
}

impl Filtre {
    fn retient(&self, l: &LigneDossier) -> bool {
        let q = self.q.trim().to_lowercase();
        let texte = q.is_empty()
            || l.dossier.raison_sociale.to_lowercase().contains(&q)
            || l.dossier.siren.contains(&q);
        let etat = match self.etat.as_str() {
            "preparer" => l.bilan.etat == EtatPaie::APreparer,
            "calculee" => l.bilan.etat == EtatPaie::Calculee,
            "validee" => l.bilan.etat == EtatPaie::Validee,
            "bloquee" => l.bilan.etat == EtatPaie::Bloquee,
            _ => true,
        };
        texte && etat
    }
}

fn action_suivante(l: &LigneDossier) -> Markup {
    let d = &l.dossier;
    match l.bilan.etat {
        EtatPaie::APreparer => html! { a href=(url_variables(d)) { "Saisir les variables" } },
        EtatPaie::Bloquee => html! { a href=(url_controle(d)) { "Lever le blocage" } },
        EtatPaie::Calculee | EtatPaie::Validee => {
            html! { a href=(url_controle(d)) { "Contrôler la paie" } }
        }
    }
}

fn premier_refus(bilan: &Bilan) -> Option<(String, &'static str, String)> {
    bilan.issues.iter().find_map(|(s, i)| match &**i {
        Issue::Refuse { etape, motif } => Some((s.nom.clone(), *etape, motif.clone())),
        Issue::Calcule(_) => None,
    })
}

/// La liste filtrée (fragment remplacé par htmx).
fn liste(lignes: &[LigneDossier], filtre: &Filtre) -> Markup {
    let retenues: Vec<&LigneDossier> = lignes.iter().filter(|l| filtre.retient(l)).collect();
    html! {
        div id="liste-dossiers" class="tableau-cadre" aria-live="polite" {
            table class="grille" {
                caption {
                    (retenues.len()) " dossier" (if retenues.len() > 1 { "s" } else { "" })
                    " sur " (lignes.len())
                }
                thead {
                    tr {
                        th scope="col" { "Dossier employeur" }
                        th scope="col" { "Période en cours" }
                        th scope="col" class="num" { "Salariés" }
                        th scope="col" { "État de la paie" }
                        th scope="col" { "Émission" }
                        th scope="col" { "Action suivante" }
                    }
                }
                tbody {
                    @for l in &retenues {
                        tr class=(if l.bilan.etat == EtatPaie::Bloquee { "ligne-bloquee" } else { "" }) {
                            th scope="row" {
                                a href=(url_dossier(&l.dossier)) { (l.dossier.raison_sociale) }
                                span class="secondaire chiffres" { "SIREN " (format::siren_siret(&l.dossier.siren)) }
                            }
                            td { (format::periode(l.dossier.periode)) }
                            td class="num" { (l.salaries) }
                            td { (pastille_etat(l.bilan.etat)) }
                            td {
                                @if l.bilan.non_emissibles > 0 {
                                    (pastille_non_emissible())
                                    span class="secondaire" { (l.bilan.non_emissibles) " bulletin" (if l.bilan.non_emissibles > 1 { "s" } else { "" }) }
                                } @else {
                                    span class="vide" { "Aucun bulletin" }
                                }
                            }
                            td { (action_suivante(l)) }
                        }
                    }
                    @if retenues.is_empty() {
                        tr { td colspan="6" { "Aucun dossier ne correspond à ces critères. Videz la recherche ou choisissez « Tous les états »." } }
                    }
                }
            }
        }
    }
}

/// Écran 01.
pub(crate) fn vue(ctx: &Contexte, lignes: &[LigneDossier], filtre: &Filtre) -> Markup {
    let compte = |e: EtatPaie| lignes.iter().filter(|l| l.bilan.etat == e).count();
    let non_emissibles: usize = lignes.iter().map(|l| l.bilan.non_emissibles).sum();
    let bloques: Vec<&LigneDossier> = lignes
        .iter()
        .filter(|l| l.bilan.etat == EtatPaie::Bloquee)
        .collect();
    let bandeau = Bandeau {
        fil: Vec::new(),
        titre: "Dossiers du cabinet".to_owned(),
        sous_titre: Some(format!(
            "{} dossiers employeurs, chacun à sa période en cours",
            lignes.len()
        )),
        actions: Some(html! {
            a class="bouton" href="/dossiers/nouveau" { "Nouveau dossier" }
        }),
        ..Bandeau::default()
    };
    let choix = [
        ("", "Tous les états"),
        ("preparer", "À préparer"),
        ("calculee", "Calculée"),
        ("validee", "Validée"),
        ("bloquee", "Bloquée"),
    ];
    let contenu = html! {
        section class="section" aria-labelledby="titre-synthese" {
            h2 id="titre-synthese" class="sr-only" { "Synthèse des états" }
            ul class="synthese" {
                @for e in [EtatPaie::APreparer, EtatPaie::Calculee, EtatPaie::Validee, EtatPaie::Bloquee] {
                    li class=(e.classe()) {
                        span class="synthese__nombre" { (compte(e)) }
                        span class="synthese__libelle" { span aria-hidden="true" { (e.picto()) " " } (e.libelle()) }
                    }
                }
                li class="non-emissible" {
                    span class="synthese__nombre" { (non_emissibles) }
                    span class="synthese__libelle" { span aria-hidden="true" { "⚠ " } "Bulletins non émissibles" }
                }
            }
        }
        @if !bloques.is_empty() {
            section class="section" aria-labelledby="titre-blocages" {
                div class="alerte alerte--bloquante" role="alert" {
                    h2 id="titre-blocages" class="alerte__titre" {
                        (bloques.len()) " dossier" (if bloques.len() > 1 { "s" } else { "" }) " bloqué" (if bloques.len() > 1 { "s" } else { "" })
                        " : le calcul est refusé plutôt que de prendre une valeur par défaut"
                    }
                    ul {
                        @for l in &bloques {
                            li {
                                strong { (l.dossier.raison_sociale) }
                                @if let Some((nom, etape, motif)) = premier_refus(&l.bilan) {
                                    " : bulletin de " (nom) " refusé à l'étape « " (etape) " ». " (motif) ". "
                                }
                                a href=(url_controle(&l.dossier)) { "Voir le contrôle" }
                            }
                        }
                    }
                }
            }
        }
        section class="section" aria-labelledby="titre-dossiers" {
            h2 id="titre-dossiers" { "Dossiers employeurs" }
            form class="filtres" method="get" action="/" role="search"
                hx-get="/" hx-trigger="input delay:250ms from:#q, change from:#etat"
                hx-target="#liste-dossiers" hx-select="#liste-dossiers" hx-swap="outerHTML" hx-push-url="true" {
                div class="champ" {
                    label for="q" { "Rechercher un dossier" }
                    input type="search" id="q" name="q" value=(filtre.q) placeholder="Raison sociale ou SIREN" autocomplete="off";
                }
                div class="champ" {
                    label for="etat" { "État de la paie" }
                    select id="etat" name="etat" {
                        @for (valeur, libelle) in choix {
                            option value=(valeur) selected[filtre.etat == valeur] { (libelle) }
                        }
                    }
                }
                button class="bouton bouton--second" type="submit" { "Filtrer" }
            }
            (liste(lignes, filtre))
        }
    };
    page("Dossiers du cabinet", ctx, &bandeau, &contenu)
}
