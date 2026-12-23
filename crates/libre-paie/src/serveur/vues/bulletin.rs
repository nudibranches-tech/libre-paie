//! Écran 06 : le bulletin clarifié (arrêté du 25/02/2016), projeté par `paie-bulletin`.
//! Un bulletin non émissible porte le filigrane et la liste de ses motifs : il n'y a pas d'aperçu
//! sans eux.

use maud::{Html as Markup, html};
use paie_bulletin::{BulletinClarifie, Convention, FILIGRANE, MENTIONS_FINALES};
use paie_ia::{Explication, Issue as IssueIa, MENTION_IA, MENTION_SANS_IA, MotifRepli};

use super::{
    Bandeau, Contexte, cycle, page, pastille_non_emissible, sous_titre_dossier, url_controle,
    url_dossier,
};
use crate::serveur::calcul::Bilan;
use crate::serveur::depot::{Dossier, Salarie};
use crate::serveur::format;

fn opt_taux(t: Option<&paie_moteur::Nombre>) -> String {
    t.map(format::pourcentage).unwrap_or_default()
}

fn feuille(b: &BulletinClarifie) -> Markup {
    let e = b.entete();
    let motifs = b.motifs();
    html! {
        article class=(if motifs.is_empty() { "feuille" } else { "feuille feuille--non-emissible" }) aria-labelledby="titre-feuille" {
            @if !motifs.is_empty() {
                div class="filigrane" aria-hidden="true" { span { (FILIGRANE) } }
            }
            div class="feuille__entete" {
                div class="feuille__titre" {
                    h2 id="titre-feuille" class="sr-only" { "Bulletin de paie" }
                    strong { "Bulletin de paie" }
                    span class="chiffres" { "Période du " (format::date(e.debut)) " au " (format::date(e.fin)) ", payée le " (format::date(e.date_paiement)) }
                }
                div {
                    h3 { "Employeur" }
                    p { strong { (e.employeur_nom) } }
                    @for l in &e.employeur_adresse { p { (l) } }
                    @if let Some(et) = &e.etablissement_designation { p { "Établissement : " (et) } }
                    p class="chiffres" { "SIRET " (format::siren_siret(&e.siret)) ", code APE " (e.code_activite) }
                    p {
                        @match &e.convention {
                            Convention::Branche { intitule, idcc } => { "Convention collective : " (intitule) " (IDCC " (idcc) ")" }
                            Convention::CodeDuTravail => { "Aucune convention collective : code du travail" }
                        }
                    }
                }
                div {
                    h3 { "Salarié" }
                    p { strong { (e.salarie_nom) } }
                    @if let Some(m) = &e.matricule { p { "Matricule " (m) } }
                    p { "Emploi : " (e.emploi) }
                    @if let Some(c) = &e.classification { p { "Classification : " (c) } }
                    @if let Some(f) = b.forfait() { p class="chiffres" { (f.nature) " : " (format::quantite(&f.volume)) " " (f.unite) } }
                }
            }
            @if !b.heures().is_empty() {
                table class="bulletin" {
                    caption { "Heures" }
                    thead { tr { th scope="col" { "Nature" } th scope="col" class="num" { "Heures" } th scope="col" class="num" { "Majoration" } th scope="col" class="num" { "Taux horaire" } } }
                    tbody {
                        @for h in b.heures() {
                            tr {
                                th scope="row" { (h.libelle) }
                                td class="num" { (format::quantite(&h.heures)) }
                                td class="num" { (opt_taux(h.majoration.as_ref())) }
                                td class="num" { (format::montant_opt(h.taux_horaire)) }
                            }
                        }
                    }
                }
            }
            table class="bulletin" {
                caption { "Rémunération" }
                thead { tr { th scope="col" { "Élément" } th scope="col" class="num" { "Quantité" } th scope="col" class="num" { "Taux horaire" } th scope="col" class="num" { "Montant" } } }
                tbody {
                    @for l in b.remuneration() {
                        tr {
                            th scope="row" { (l.libelle) }
                            td class="num" { (l.quantite.as_ref().map(format::quantite).unwrap_or_default()) }
                            td class="num" { (format::montant_opt(l.taux_horaire)) }
                            td class="num" { (format::montant(l.montant)) }
                        }
                    }
                    tr class="total" { th scope="row" colspan="3" { "Salaire brut" } td class="num" { (format::montant(b.brut())) } }
                }
            }
            table class="bulletin" {
                caption { "Cotisations et contributions sociales obligatoires" }
                thead {
                    tr {
                        th scope="col" { "Libellé" }
                        th scope="col" class="num" { "Base" }
                        th scope="col" class="num" { "Taux salarié" }
                        th scope="col" class="num" { "Part salarié" }
                        th scope="col" class="num" { "Taux employeur" }
                        th scope="col" class="num" { "Part employeur" }
                    }
                }
                tbody {
                    @for g in b.cotisations() {
                        @if let Some(t) = g.titre {
                            tr class="groupe" { th scope="rowgroup" colspan="6" { (t) } }
                        }
                        @for l in &g.lignes {
                            tr {
                                th scope="row" class=(if g.titre.is_some() { "retrait" } else { "" }) { (l.libelle) }
                                td class="num" { (format::montant_opt(l.base.or(l.base_employeur))) }
                                td class="num" { (opt_taux(l.taux_salarie.as_ref())) }
                                td class="num" { (format::montant_opt(l.montant_salarie)) }
                                td class="num" { (opt_taux(l.taux_employeur.as_ref())) }
                                td class="num" { (format::montant_opt(l.montant_employeur)) }
                            }
                        }
                    }
                    tr class="total" {
                        th scope="row" colspan="3" { "Total des cotisations et contributions" }
                        td class="num" { (format::montant(b.total_cotisations().salarie)) }
                        td {}
                        td class="num" { (format::montant(b.total_cotisations().employeur)) }
                    }
                    tr {
                        th scope="row" colspan="3" { "Exonérations et allègements de cotisations" }
                        td class="num" { (format::montant(b.exonerations().salarie)) }
                        td {}
                        td class="num" { (format::montant(b.exonerations().employeur)) }
                    }
                }
            }
            @if !b.divers().is_empty() {
                table class="bulletin" {
                    caption { "Remboursements et déductions diverses" }
                    thead { tr { th scope="col" { "Libellé" } th scope="col" class="num" { "Montant" } } }
                    tbody { @for d in b.divers() { tr { th scope="row" { (d.libelle) } td class="num" { (format::montant(d.montant)) } } } }
                }
            }
            dl class="nets" {
                div { dt { "Net à payer avant impôt sur le revenu" } dd { (format::euros(b.net_avant_impot())) } }
                div { dt { "Montant net social" } dd { (format::euros(b.net_social())) } }
                div { dt { "Net imposable (cumul de l'année)" } dd { (format::euros(b.net_imposable().mois)) " " span class="secondaire" { "(" (format::montant(b.net_imposable().cumul)) ")" } } }
                div { dt { "Heures supplémentaires exonérées (cumul)" } dd { (format::euros(b.heures_exonerees().mois)) " " span class="secondaire" { "(" (format::montant(b.heures_exonerees().cumul)) ")" } } }
            }
            table class="bulletin" {
                caption { "Impôt sur le revenu prélevé à la source" }
                thead { tr { th scope="col" { "Type de taux" } th scope="col" class="num" { "Base" } th scope="col" class="num" { "Taux" } th scope="col" class="num" { "Montant" } th scope="col" class="num" { "Cumul de l'année" } } }
                tbody {
                    tr {
                        th scope="row" { "Taux " (b.pas().type_taux) }
                        td class="num" { (format::montant(b.pas().base)) }
                        td class="num" { (format::pourcentage(&b.pas().taux)) }
                        td class="num" { (format::montant(b.pas().montant)) }
                        td class="num" { (format::montant(b.pas().cumul)) }
                    }
                }
            }
            p class="note chiffres" { "Somme qui aurait été versée en l'absence de retenue à la source : " (format::euros(b.somme_sans_retenue())) }
            div class="net-a-payer" { span { "Net à payer au salarié" } strong { (format::euros(b.net_a_payer())) } }
            p class="note chiffres" { "Total versé par l'employeur (brut, cotisations employeur, moins les exonérations) : " (format::euros(b.total_verse_employeur())) }
            @if let Some(c) = b.conge() {
                p class="chiffres" { "Congé du " (format::date(c.du)) " au " (format::date(c.au)) " : indemnité de congés payés de " (format::euros(c.indemnite)) }
            }
            div class="mentions-finales" {
                @for (texte, _) in MENTIONS_FINALES { p { (texte) } }
            }
        }
    }
}

/// Pourquoi l'explication affichée est celle du logiciel alors que l'IA était demandée.
fn motif_repli(m: MotifRepli) -> &'static str {
    match m {
        MotifRepli::Transport | MotifRepli::Delai | MotifRepli::Statut | MotifRepli::Taille => {
            "L'IA locale n'a pas répondu à temps : l'explication ci-dessous est celle du logiciel."
        }
        MotifRepli::EntreeRefusee => {
            "Ce bulletin contient un nom ou un identifiant qui ne doit pas être transmis à l'IA : l'explication ci-dessous est celle du logiciel."
        }
        MotifRepli::RienATransmettre => {
            "Aucune ligne de ce bulletin n'est transmise à l'IA : l'explication ci-dessous est celle du logiciel."
        }
        MotifRepli::ReponseIllisible
        | MotifRepli::ModeleInattendu
        | MotifRepli::CleInvalide
        | MotifRepli::Garde(_) => {
            "La réponse de l'IA a été écartée par le contrôle automatique : l'explication ci-dessous est celle du logiciel."
        }
    }
}

/// Zone de l'explication du bulletin (ADR-0024) : vide tant qu'elle n'est pas demandée. Un
/// texte généré porte toujours la mention [`MENTION_IA`] ; chaque ligne garde ses sources,
/// affichées par le logiciel.
fn zone_explication(x: Option<&Explication>) -> Markup {
    let Some(x) = x else {
        return html! { div id="explication" {} };
    };
    html! {
        section id="explication" class="panneau section" aria-labelledby="titre-explication" {
            div class="panneau__tete" { h2 id="titre-explication" { "Explication du bulletin" } }
            div class="panneau__corps" {
                @if x.contient_texte_genere() {
                    div class="alerte alerte--info" role="note" {
                        p class="alerte__titre" { (MENTION_IA) }
                        p { "Les lignes marquées « IA » sont reformulées par le modèle ; les autres sont établies par le logiciel. Aucun nombre n'est écrit par le modèle : chaque valeur citée est reprise du bulletin." }
                    }
                } @else {
                    p class="note" { (MENTION_SANS_IA) }
                }
                @if let IssueIa::Repli(m) = x.issue {
                    p class="note" { (motif_repli(m)) }
                }
                ol class="explication" {
                    @for l in &x.lignes {
                        li {
                            p {
                                strong { (l.libelle) }
                                @if l.generee { " " span class="pastille pastille--info" { "IA" } }
                            }
                            p { (l.texte) }
                            @if !l.sources.is_empty() {
                                details {
                                    summary { "Sources" }
                                    ul class="note" { @for src in &l.sources { li { (src) } } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Écran 06. `explication` : l'explication demandée par « Expliquer ce bulletin ».
pub(crate) fn vue(
    ctx: &Contexte,
    d: &Dossier,
    s: &Salarie,
    bilan: &Bilan,
    b: &BulletinClarifie,
    explication: Option<&Explication>,
) -> Markup {
    let pdf = format!("/dossiers/{}/salaries/{}/bulletin.pdf", d.code, s.code);
    let expliquer = format!(
        "/dossiers/{}/salaries/{}/bulletin/explication",
        d.code, s.code
    );
    let bandeau = Bandeau {
        fil: vec![
            ("Dossiers".to_owned(), Some("/".to_owned())),
            (d.raison_sociale.clone(), Some(url_dossier(d))),
            ("Contrôle de la paie".to_owned(), Some(url_controle(d))),
            (format!("Bulletin de {}", s.nom), None),
        ],
        titre: format!("Bulletin de {}", s.nom),
        sous_titre: Some(sous_titre_dossier(d)),
        actions: Some(html! {
            a class="bouton bouton--second" href=(format!("{}?salarie={}#preuves", url_controle(d), s.code)) { "Pourquoi ces montants ?" }
            form class="actions" method="post" action=(expliquer) hx-post=(expliquer) hx-target="#explication" hx-select="#explication" hx-swap="outerHTML" {
                input type="hidden" name="_csrf" value=(ctx.csrf);
                button class="bouton bouton--second" type="submit" { "Expliquer ce bulletin" }
            }
            a class="bouton" href=(pdf) download hx-boost="false" { "Télécharger le PDF" }
        }),
        cycle: Some(cycle(d, bilan, "bulletin")),
    };
    let motifs = b.motifs();
    let t = b.tracabilite();
    let contenu = html! {
        @if !motifs.is_empty() {
            div class="alerte alerte--emission" role="alert" {
                h2 class="alerte__titre" { (pastille_non_emissible()) " Ce bulletin ne peut pas être remis au salarié" }
                p { "Aperçu de contrôle. Le PDF porte le même filigrane sur chaque page." }
                details {
                    summary { (motifs.len()) " motif" (if motifs.len() > 1 { "s" } else { "" }) }
                    ul { @for m in motifs { li { (m) } } }
                }
            }
        }
        (zone_explication(explication))
        (feuille(b))
        dl class="rejeu ecran-seulement" {
            div { dt { "Moteur" } dd { code { (t.version_moteur) } } }
            div { dt { "Entrées" } dd { code { (t.empreinte_entrees) } } }
            div { dt { "Référentiel" } dd { code { (t.empreinte_instantane) } } }
            div { dt { "Effet" } dd { (t.date_effet) } }
            div { dt { "Connu le" } dd { (t.connu_a) } }
        }
    };
    page(&format!("Bulletin de {}", s.nom), ctx, &bandeau, &contenu)
}
