//! Écran 07 : DSN mensuelle **d'essai** du dossier, par établissement. Affichage seul : le
//! fichier, son rapport et ses avertissements viennent de `paie-dsn`.

use std::collections::BTreeMap;

use maud::{Html as Markup, html};
use paie_dsn::rapport::{MotifNonEvalue, Origine};

use super::{Bandeau, Contexte, cycle, fil_dossier, page, sous_titre_dossier, url_controle};
use crate::serveur::calcul::Bilan;
use crate::serveur::depot::{Cycle, Dossier};
use crate::serveur::dsn::{DsnEtablissement, IssueDsn, expliquer_avertissements, motif_non_evalue};
use crate::serveur::format;

/// Lien de l'écran DSN d'un dossier.
pub(crate) fn url_dsn(d: &Dossier) -> String {
    format!("/dossiers/{}/dsn", d.code)
}

fn url_fichier(d: &Dossier, etablissement: &str) -> String {
    format!("/dossiers/{}/dsn/{etablissement}/fichier", d.code)
}

fn origine(o: Origine) -> &'static str {
    match o {
        Origine::Physique => "format du fichier",
        Origine::Structure => "structure du message",
        Origine::Generique => "contrôle de rubrique",
        Origine::Catalogue => "contrôle du cahier technique",
    }
}

fn pastille(classe: &str, picto: &str, texte: &str) -> Markup {
    html! {
        span class={ "pastille " (classe) } {
            span class="pastille__picto" aria-hidden="true" { (picto) } (texte)
        }
    }
}

fn generee(d: &Dossier, x: &DsnEtablissement, g: &paie_dsn::DsnGeneree) -> Markup {
    let r = g.rapport();
    let bloquantes = r.bloquantes().count();
    let signalements = r.anomalies.len().saturating_sub(bloquantes);
    let mut non_evalues: BTreeMap<MotifNonEvalue, usize> = BTreeMap::new();
    for (_, m) in &r.non_evalues {
        let n = non_evalues.entry(*m).or_insert(0);
        *n = n.saturating_add(1);
    }
    let explications = expliquer_avertissements(g.avertissements(), &x.salaries);
    let id = &x.etablissement.code;
    html! {
        div class="alerte alerte--info" role="status" {
            p class="alerte__titre" {
                (pastille("statut-validee", "✓", "Fichier d'essai produit"))
            }
            p {
                (x.salaries.len()) " salarié" (if x.salaries.len() > 1 { "s" } else { "" }) " déclaré"
                (if x.salaries.len() > 1 { "s" } else { "" }) ". "
                "Validateur natif : " strong { (bloquantes) " anomalie" (if bloquantes > 1 { "s" } else { "" }) " bloquante" (if bloquantes > 1 { "s" } else { "" }) }
                ", " (signalements) " signalement" (if signalements > 1 { "s" } else { "" }) ", "
                (r.evalues.len()) " contrôles du cahier évalués."
            }
            p class="note" {
                "Un essai sans anomalie bloquante n'est pas un certificat de conformité : "
                "les contrôles non évalués ci-dessous n'ont pas été faits."
            }
            p {
                a class="bouton" href=(url_fichier(d, id)) download { "Télécharger le fichier d'essai" }
            }
            p class="secondaire" { "Empreinte SHA-256 : " code class="chiffres" { (g.empreinte()) } }
        }
        @if !explications.is_empty() {
            section class="section" aria-labelledby={ "titre-emissibilite-" (id) } {
                h4 id={ "titre-emissibilite-" (id) } { "Pourquoi cette DSN ne peut pas être envoyée pour de vrai" }
                @for e in &explications {
                    details class="section" {
                        summary { strong { (e.titre) } " (" (e.details.len()) ")" }
                        p { (e.texte) }
                        ul { @for m in &e.details { li { (m) } } }
                    }
                }
            }
        }
        @if !r.anomalies.is_empty() {
            div class="tableau-cadre" {
                table class="grille" {
                    caption { "Anomalies du validateur natif" }
                    thead {
                        tr {
                            th scope="col" { "Contrôle" }
                            th scope="col" { "Rubrique" }
                            th scope="col" class="num" { "Ligne" }
                            th scope="col" { "Gravité" }
                            th scope="col" { "Origine" }
                            th scope="col" { "Explication" }
                        }
                    }
                    tbody {
                        @for a in &r.anomalies {
                            tr {
                                th scope="row" class="chiffres" { (a.controle) }
                                td class="chiffres" { (a.rubrique.as_deref().unwrap_or("—")) }
                                td class="num" { (a.ligne) }
                                td { (if a.bloquant { "bloquante" } else { "signalement" }) }
                                td { (origine(a.origine)) }
                                td { (a.detail) }
                            }
                        }
                    }
                }
            }
        }
        @if !non_evalues.is_empty() {
            details class="section" {
                summary { "Contrôles du cahier non évalués : " (r.non_evalues.len()) }
                ul {
                    @for (m, n) in &non_evalues {
                        li { (n) " " (motif_non_evalue(*m)) }
                    }
                }
            }
        }
    }
}

fn etablissement(d: &Dossier, x: &DsnEtablissement) -> Markup {
    let id = &x.etablissement.code;
    html! {
        section class="panneau section" aria-labelledby={ "titre-dsn-" (id) } {
            div class="panneau__tete" {
                h3 id={ "titre-dsn-" (id) } {
                    (x.etablissement.nom) " "
                    span class="secondaire chiffres" { "SIRET " (format::siren_siret(&x.etablissement.siret)) }
                }
            }
            div class="panneau__corps" {
                @match &x.issue {
                    IssueDsn::SansSalarie => {
                        p class="vide" { "Aucun salarié rattaché à cet établissement ce mois-ci : rien à déclarer ici." }
                    }
                    IssueDsn::DonneesManquantes(m) => {
                        div class="alerte alerte--bloquante" role="alert" {
                            p class="alerte__titre" { "Données déclaratives manquantes : pas de DSN" }
                            ul { @for x in m { li { (x) } } }
                            @if d.paie.is_some() {
                                p {
                                    a href=(super::declaratif::url_etablissement(d, id)) { "Déclarations de l'établissement" }
                                    " ; chaque salarié se déclare depuis sa fiche (« Déclarations (DSN, DPAE) »)."
                                }
                            }
                        }
                    }
                    IssueDsn::BulletinsRefuses(v) => {
                        div class="alerte alerte--bloquante" role="alert" {
                            p class="alerte__titre" { "Pas de DSN : des bulletins de cet établissement ne sont pas calculés" }
                            ul { @for (nom, motif) in v { li { strong { (nom) } " : " (motif) } } }
                            p { a href=(url_controle(d)) { "Voir le contrôle de la paie" } }
                        }
                    }
                    IssueDsn::Refusee { motif, salarie } => {
                        div class="alerte alerte--bloquante" role="alert" {
                            p class="alerte__titre" { "DSN refusée par le générateur" }
                            p {
                                @if let Some(s) = salarie { strong { (s) } " : " }
                                (motif)
                            }
                            p class="note" { "Aucun fichier partiel n'est produit." }
                        }
                    }
                    IssueDsn::Generee(g) => { (generee(d, x, g)) }
                }
            }
        }
    }
}

/// Écran 07.
pub(crate) fn vue(
    ctx: &Contexte,
    d: &Dossier,
    bilan: &Bilan,
    configure: bool,
    dsn: Option<&[DsnEtablissement]>,
) -> Markup {
    let bandeau = Bandeau {
        fil: fil_dossier(d, "DSN mensuelle d'essai"),
        titre: "DSN mensuelle d'essai".to_owned(),
        sous_titre: Some(sous_titre_dossier(d)),
        actions: None,
        cycle: Some(cycle(d, bilan, "dsn")),
    };
    let contenu = html! {
        div class="alerte alerte--emission" role="note" {
            p class="alerte__titre" { "Essai uniquement : rien n'est transmis" }
            p {
                "libre-paie produit ici un fichier DSN d'" strong { "essai" } " (code d'envoi « essai ») et le contrôle avec son "
                "validateur natif. Ce serveur n'envoie rien à aucun organisme et ne propose aucun mode réel : "
                "le dépôt sur net-entreprises.fr reste une action humaine."
            }
        }
        @if d.cycle == Cycle::Saisie {
            div class="alerte alerte--bloquante" role="alert" {
                p class="alerte__titre" { "La paie du mois n'est pas calculée" }
                p { "Terminez la saisie des variables et lancez le calcul : la DSN se construit à partir des bulletins scellés par le moteur." }
            }
        } @else if !configure {
            div class="alerte alerte--bloquante" role="alert" {
                p class="alerte__titre" { "Données déclaratives non saisies" }
                p { "Identifiants de l'émetteur, organismes destinataires, NIR et contrats au sens DSN : sans elles, aucune DSN." }
                @if d.paie.is_some() {
                    p { a href=(super::declaratif::url_declarant(d)) { "Saisir le déclarant et l'envoi" } ", puis les déclarations de chaque établissement et de chaque salarié depuis l'écran du dossier." }
                }
            }
        }
        @if let Some(v) = dsn {
            section class="section" aria-labelledby="titre-etablissements-dsn" {
                h2 id="titre-etablissements-dsn" { "Une DSN par établissement, " (format::periode(d.periode)) }
                @for x in v { (etablissement(d, x)) }
            }
        }
    };
    page("DSN mensuelle d'essai", ctx, &bandeau, &contenu)
}
