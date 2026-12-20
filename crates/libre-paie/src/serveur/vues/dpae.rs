//! Écran 10 : DPAE **d'essai** d'un salarié. Affichage seul : le fichier, son rapport et le délai
//! viennent de `paie-dpae` ; rien n'est transmis.

use std::collections::BTreeMap;

use maud::{Html as Markup, html};
use paie_dpae::{Anomalie, Delai, MotifNonEvalue, Origine};

use super::declaratif::{url_declarant, url_etablissement, url_salarie_dsn};
use super::{Bandeau, Contexte, page, sous_titre_dossier, url_dossier, url_salarie};
use crate::serveur::depot::{Dossier, Salarie};
use crate::serveur::dpae::{IssueDpae, PreparationDpae};
use crate::serveur::format;

/// Titre de la question juridique ouverte sur les mentions absentes du format.
pub(crate) const QUESTION_R1221_1: &str = "DPAE en DSN : mentions du R. 1221-1, 1° (code APE, dénomination, adresse de l'employeur) absentes du signalement de nature 10";

/// Lien de l'écran DPAE d'un salarié.
pub(crate) fn url_dpae(d: &Dossier, s: &str) -> String {
    format!("{}/dpae", url_salarie(d, s))
}

fn url_fichier(d: &Dossier, s: &str) -> String {
    format!("{}/dpae/fichier", url_salarie(d, s))
}

fn pastille(classe: &str, picto: &str, texte: &str) -> Markup {
    html! {
        span class={ "pastille " (classe) } {
            span class="pastille__picto" aria-hidden="true" { (picto) } (texte)
        }
    }
}

fn origine(o: Origine) -> &'static str {
    match o {
        Origine::Physique => "format du fichier",
        Origine::Structure => "structure du message",
        Origine::Generique => "contrôle de rubrique",
        Origine::Catalogue => "contrôle du cahier technique",
        Origine::Droit => "Code du travail (délai)",
    }
}

fn motif(m: MotifNonEvalue) -> &'static str {
    match m {
        MotifNonEvalue::NonImplemente => "portent sur des rubriques que libre-paie n'émet pas",
        MotifNonEvalue::TableExterne => {
            "exigent une table de référence externe ou le répertoire SIRENE"
        }
        MotifNonEvalue::Historique => "exigent les déclarations antérieures",
        MotifNonEvalue::NonAutomatisable => "règles éditoriales, à vérifier à la main",
        MotifNonEvalue::SansObjet => "sans objet dans le modèle de la DPAE",
    }
}

fn delai(d: Delai) -> Markup {
    match d {
        Delai::Respecte => pastille("pastille--ok", "✓", "Dans le délai légal"),
        Delai::MemeJour => pastille(
            "pastille--attention",
            "!",
            "Le jour même : conforme seulement avant l'heure prévisible d'embauche",
        ),
        Delai::Tardive => pastille(
            "pastille--erreur",
            "✕",
            "Tardive : l'embauche est passée ; la DPAE reste due, à faire à la main",
        ),
        Delai::Prematuree => pastille(
            "pastille--erreur",
            "✕",
            "Prématurée : trop tôt avant la date prévisible d'embauche",
        ),
    }
}

fn anomalies(titre: &str, v: &[&Anomalie]) -> Markup {
    html! {
        div class="tableau-cadre" {
            table class="grille grille--compacte" {
                caption { (titre) }
                thead { tr {
                    th scope="col" { "Contrôle" }
                    th scope="col" { "Rubrique" }
                    th scope="col" { "Origine" }
                    th scope="col" { "Explication" }
                } }
                tbody {
                    @for a in v {
                        tr {
                            td { code { (a.controle) } }
                            td { (a.rubrique.as_deref().unwrap_or("—")) }
                            td { (origine(a.origine)) }
                            td { (a.detail) }
                        }
                    }
                }
            }
        }
    }
}

fn compter(v: &[(String, MotifNonEvalue)]) -> BTreeMap<MotifNonEvalue, usize> {
    let mut n: BTreeMap<MotifNonEvalue, usize> = BTreeMap::new();
    for (_, m) in v {
        let x = n.entry(*m).or_insert(0);
        *x = x.saturating_add(1);
    }
    n
}

/// Écran 10.
pub(crate) fn vue(ctx: &Contexte, d: &Dossier, s: &Salarie, p: &PreparationDpae) -> Markup {
    let titre = format!("DPAE d'essai de {}", s.nom);
    let generee = matches!(p.issue, IssueDpae::Generee(_));
    let bandeau = Bandeau {
        fil: vec![
            ("Dossiers".to_owned(), Some("/".to_owned())),
            (d.raison_sociale.clone(), Some(url_dossier(d))),
            (s.nom.clone(), Some(url_salarie(d, &s.code))),
            ("DPAE d'essai".to_owned(), None),
        ],
        titre: titre.clone(),
        sous_titre: Some(sous_titre_dossier(d)),
        actions: Some(html! {
            @if s.saisie.is_some() {
                a class="bouton bouton--second" href=(url_salarie_dsn(d, &s.code)) { "Données d'embauche" }
            }
            @if generee {
                a class="bouton" href=(url_fichier(d, &s.code)) download { "Télécharger le fichier d'essai" }
            }
        }),
        cycle: None,
    };
    let contenu = html! {
        div class="alerte alerte--info" role="note" {
            p class="alerte__titre" { "Essai seulement : rien n'est transmis" }
            p {
                "Ce fichier est un signalement DPAE de la DSN (nature 10), toujours marqué essai. "
                "Le service DPAE en DSN de net-entreprises n'ouvre qu'à la fin du premier semestre 2027 "
                "(fiche n° 3300 de net-entreprises, modifiée le 15/10/2026) : "
                strong { "d'ici là, la DPAE se fait à la main auprès de l'Urssaf" } ". "
                "Ce fichier sert à préparer et vérifier les données."
            }
        }
        div class="alerte alerte--avertissement" role="note" {
            p class="alerte__titre" { "Écart connu : mentions absentes du format" }
            p {
                "Le code APE, la dénomination et la voie de l'adresse de l'employeur, que le R. 1221-1, 1° du Code du travail fait figurer dans la déclaration, n'ont pas de rubrique dans le signalement de nature 10. "
                "Question juridique ouverte : « " (QUESTION_R1221_1) " ». "
                "Tant qu'elle n'est pas tranchée, ce fichier ne vaut pas déclaration complète."
            }
        }
        @if let Some(c) = &p.calendrier {
            section class="section panneau" aria-labelledby="titre-calendrier" {
                h2 id="titre-calendrier" { "Délai de la déclaration" }
                div class="panneau__corps" {
                    dl class="fiche" {
                        dt { "Déclaration constituée le" }
                        dd class="chiffres" { (format::date(c.declaree_le.date())) " à " (format!("{:02}:{:02}", c.declaree_le.hour(), c.declaree_le.minute())) " (heure légale de métropole)" }
                        dt { "Embauche prévue le" }
                        dd class="chiffres" { (format::date(c.embauche_le)) }
                        dt { "Délai légal" }
                        dd {
                            @match &c.parametres {
                                Some(q) => {
                                    "Au plus tôt " (q.delai_anticipation_max_jours) " jours avant l'embauche, et avant elle (C. trav., R. 1221-4 et L. 1221-10). "
                                    span class="secondaire" { "Valeur " code { (q.valeur_id) } (if matches!(q.statut, paie_referentiel::Statut::Validee) { "" } else { ", non validée : à relire sur la source primaire" }) "." }
                                }
                                None => { "inconnu du référentiel à cette date : rien n'est produit" }
                            }
                        }
                        @if let Some(v) = c.delai {
                            dt { "Verdict" }
                            dd { (delai(v)) }
                        }
                    }
                }
            }
        }
        section class="section" aria-labelledby="titre-fichier" {
            h2 id="titre-fichier" { "Fichier d'essai" }
            @match &p.issue {
                IssueDpae::DonneesManquantes(m) => {
                    div class="alerte alerte--bloquante" role="alert" {
                        p class="alerte__titre" { "Données à saisir avant la DPAE" }
                        ul { @for x in m { li { (x) } } }
                        p {
                            a href=(url_declarant(d)) { "Déclarant du dossier" } " · "
                            a href=(url_etablissement(d, &s.etablissement)) { "Établissement d'affectation" } " · "
                            a href=(url_salarie_dsn(d, &s.code)) { "Données du salarié" }
                        }
                    }
                }
                IssueDpae::Refusee(m) => {
                    div class="alerte alerte--bloquante" role="alert" {
                        p class="alerte__titre" { "Pas de fichier" }
                        p { (m) }
                    }
                }
                IssueDpae::Anomalies(v) => {
                    div class="alerte alerte--bloquante" role="alert" {
                        p class="alerte__titre" { "Pas de fichier : le validateur natif lève " (v.len()) " anomalie" (if v.len() > 1 { "s" } else { "" }) " bloquante" (if v.len() > 1 { "s" } else { "" }) }
                        p { "Corrigez les données d'embauche ou du dossier, puis rechargez la page. Les explications ne citent que des rubriques, jamais une valeur." }
                    }
                    (anomalies("Anomalies bloquantes", &v.iter().collect::<Vec<_>>()))
                }
                IssueDpae::Generee(g) => {
                    @let r = g.rapport();
                    @let signalements: Vec<&Anomalie> = r.anomalies.iter().filter(|a| !a.bloquant).collect();
                    @let non_evalues = compter(&r.non_evalues);
                    div class="alerte alerte--succes" role="status" {
                        p class="alerte__titre" { (pastille("pastille--ok", "✓", "Fichier d'essai produit et relu")) }
                        p {
                            "Validateur natif : " strong { "0 anomalie bloquante" } ", "
                            (signalements.len()) " signalement" (if signalements.len() > 1 { "s" } else { "" }) ", "
                            (r.evalues.len()) " contrôles du cahier évalués, "
                            (r.non_evalues.len()) " non évalués."
                        }
                        p class="note" { "Un essai sans anomalie bloquante n'est pas un certificat de conformité : les contrôles non évalués ci-dessous n'ont pas été faits." }
                        p { a class="bouton" href=(url_fichier(d, &s.code)) download { "Télécharger le fichier d'essai" } }
                        p class="secondaire" { "Empreinte SHA-256 : " code class="chiffres" { (g.empreinte_hex()) } }
                    }
                    @if !signalements.is_empty() {
                        (anomalies("Signalements (non bloquants)", &signalements))
                    }
                    details class="section" {
                        summary { strong { "Contrôles non évalués" } " (" (r.non_evalues.len()) ")" }
                        ul {
                            @for (m, n) in &non_evalues {
                                li { (n) " " (motif(*m)) }
                            }
                        }
                    }
                }
            }
        }
    };
    page(&titre, ctx, &bandeau, &contenu)
}
