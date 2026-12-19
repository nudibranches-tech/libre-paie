//! Rendu HTML du bulletin : sobre, accessible (RGAA), sans JavaScript, rendu côté serveur.
//!
//! - Une seule page, des points de repère (`header`, `main`, `footer`), un lien d'évitement, des
//!   tableaux avec légende et en-têtes associés (`scope`), aucune information portée par la seule
//!   couleur, un contraste élevé, un focus visible.
//! - Chaque montant se justifie par des `<details>` imbriqués : ligne du moteur, règle, article,
//!   paramètres du référentiel, arrondi. Les justifications ne s'impriment pas.
//! - Bulletin non émissible : bandeau d'alerte avec les motifs **et** filigrane répété.

use maud::{DOCTYPE, Html as Markup, html};
use paie_moteur::{Origine, ParametreUtilise};

use crate::FILIGRANE;
use crate::document::{
    Bloc, Colonne, Detail, Document, Encart, Entete, Genre, MentionFinale, Rangee, Tableau,
};
use crate::modele::Composant;
use crate::sources::Mention;

const STYLE: &str = "\
:root{color-scheme:light}\
body{font-family:Arial,Helvetica,sans-serif;font-size:1rem;line-height:1.45;color:#111;background:#fff;margin:0}\
.passer{position:absolute;left:-999px}.passer:focus{left:.5rem;top:.5rem;background:#fff;padding:.5rem;z-index:3}\
main{max-width:64rem;margin:0 auto;padding:1rem}\
h1{font-size:1.5rem;margin:.5rem 0}h2{font-size:1.15rem;margin:1.5rem 0 .5rem;border-bottom:2px solid #111}\
table{border-collapse:collapse;width:100%;margin:.5rem 0}\
caption{text-align:left;font-weight:bold;padding:.25rem 0}\
th,td{border:1px solid #555;padding:.25rem .4rem;vertical-align:top;text-align:left}\
.num{text-align:right;white-space:nowrap}\
thead th{background:#e6e6e6}tr.groupe th{background:#f0f0f0;font-style:italic}tr.total th,tr.total td{font-weight:bold;background:#f0f0f0}\
.encarts{display:flex;flex-wrap:wrap;gap:1rem}.encart{flex:1 1 20rem;border:1px solid #555;padding:.5rem}\
.encart h2{border:0;margin:0 0 .25rem}.encart p{margin:.1rem 0}\
.net{border:3px solid #111;padding:.5rem 1rem;margin:1rem 0;display:flex;justify-content:space-between;font-size:1.25rem;font-weight:bold}\
.alerte{border:3px solid #8a0000;background:#fff0f0;color:#600000;padding:.75rem 1rem;margin:1rem 0;font-weight:bold}\
.alerte ul{font-weight:normal;margin:.25rem 0 0 1.25rem}\
.filigrane{position:fixed;top:40%;left:0;right:0;text-align:center;font-size:4rem;font-weight:bold;color:rgba(138,0,0,.18);transform:rotate(-25deg);pointer-events:none;z-index:2}\
details.justification{font-size:.9rem}details.justification summary{cursor:pointer;color:#00356b;text-decoration:underline}\
details.justification details{margin:.25rem 0 .25rem 1rem}\
summary:focus-visible,a:focus-visible{outline:3px solid #00356b;outline-offset:2px}\
a{color:#00356b}code{font-size:.85rem}\
.tracabilite{font-size:.8rem;color:#333}\
@media print{.hors-impression,.justification,.passer{display:none}main{max-width:none}}\
@media(max-width:40rem){.num{white-space:normal}}";

fn parametre(p: &ParametreUtilise) -> Markup {
    html! {
        li {
            code { (p.identifiant) } " " (p.cle) " : " (p.valeur)
            " — valeur " code { (p.valeur_id) } ", statut " strong { (p.statut) }
        }
    }
}

fn composant(c: &Composant) -> Markup {
    let j = &c.justification;
    html! {
        details {
            summary { (c.libelle) " (" code { (c.rubrique) } ")" }
            @match &j.origine {
                Origine::Regle(r) => {
                    details {
                        summary { "Règle de calcul : " (r.scope) " → " (r.variable) }
                        p { "Fichier " code { (r.fichier) ":" (r.ligne) } " (règle Catala)." }
                        details {
                            summary { "Article" }
                            p { (r.article) }
                        }
                    }
                }
                Origine::Moteur(m) => {
                    details {
                        summary { "Étape du moteur : " code { (m.fonction) } }
                        p { (m.methode) }
                    }
                }
            }
            @if !j.parametres.is_empty() {
                details {
                    summary { "Paramètres du référentiel (" (j.parametres.len()) ")" }
                    ul { @for p in &j.parametres { (parametre(p)) } }
                }
            }
            @if let Some(a) = j.arrondi {
                p { "Arrondi : " (a) }
            }
        }
    }
}

fn detail(d: &Detail) -> Markup {
    html! {
        details class="justification" {
            summary { "Pourquoi ce montant ?" }
            @if let Some(n) = &d.note { p { (n) } }
            @for c in &d.composants { (composant(c)) }
        }
    }
}

fn entete_tableau(t: &Tableau) -> Markup {
    let hauteur = t.entete.len();
    html! {
        thead {
            @for (i, ligne) in t.entete.iter().enumerate() {
                tr {
                    @for c in ligne { (cellule_entete(c)) }
                    @if t.justifiable && i == 0 {
                        th scope="col" rowspan=(hauteur) class="hors-impression" { "Justification" }
                    }
                }
            }
        }
    }
}

fn cellule_entete(c: &Entete) -> Markup {
    let portee = if c.colonnes > 1 { "colgroup" } else { "col" };
    html! { th scope=(portee) colspan=(c.colonnes) rowspan=(c.lignes) { (c.texte) } }
}

fn rangee(r: &Rangee, colonnes: &[Colonne], justifiable: bool) -> Markup {
    let classe = match r.genre {
        Genre::Total => "total",
        Genre::Ligne => "",
        Genre::Groupe => "groupe",
    };
    let largeur = colonnes.len();
    html! {
        tr class=(classe) {
            @if r.genre == Genre::Groupe {
                th scope="rowgroup" colspan=(largeur) { (r.cellules.first().map_or("", String::as_str)) }
                @if justifiable { td class="hors-impression" {} }
            } @else {
                @for (i, texte) in r.cellules.iter().enumerate() {
                    @let droite = colonnes.get(i).is_some_and(|c| c.a_droite);
                    @if i == 0 {
                        th scope="row" { (texte) }
                    } @else if droite {
                        td class="num" { (texte) }
                    } @else {
                        td { (texte) }
                    }
                }
                @if justifiable {
                    td class="hors-impression" {
                        @if let Some(d) = &r.detail { (detail(d)) }
                    }
                }
            }
        }
    }
}

fn tableau(t: &Tableau) -> Markup {
    // Un `tbody` par groupe : « Santé », « Retraite »…
    let mut corps: Vec<Vec<&Rangee>> = Vec::new();
    for r in &t.rangees {
        if r.genre == Genre::Groupe || corps.is_empty() {
            corps.push(vec![r]);
        } else if let Some(dernier) = corps.last_mut() {
            dernier.push(r);
        }
    }
    html! {
        table {
            caption { (t.legende) }
            (entete_tableau(t))
            @for groupe in &corps {
                tbody {
                    @for r in groupe { (rangee(r, &t.colonnes, t.justifiable)) }
                }
            }
        }
    }
}

fn encart(e: &Encart) -> Markup {
    html! {
        section class="encart" {
            h2 { (e.titre) }
            @for (i, l) in e.lignes.iter().enumerate() {
                @if i == 0 { p { strong { (l) } } } @else { p { (l) } }
            }
        }
    }
}

fn mention(m: &MentionFinale) -> Markup {
    html! {
        p {
            (m.texte)
            @if let Some(url) = m.lien { " " a href=(url) { (url) } }
        }
    }
}

fn bloc(b: &Bloc) -> Markup {
    match b {
        Bloc::Encarts(e) => html! { div class="encarts" { @for x in e { (encart(x)) } } },
        Bloc::Section(titre) => html! { h2 { (titre) } },
        Bloc::Lignes(l) => html! { @for x in l { p { (x) } } },
        Bloc::Tableau(t) => tableau(t),
        Bloc::Net {
            libelle,
            valeur,
            detail: d,
        } => html! {
            div class="net" {
                span { (libelle) }
                span { (valeur) " €" }
            }
            (detail(d))
        },
        Bloc::Mentions(m) => html! { @for x in m { (mention(x)) } },
    }
}

fn sources() -> Markup {
    html! {
        details class="justification hors-impression" {
            summary { "Mentions de ce bulletin et leurs sources" }
            ul {
                @for m in Mention::TOUTES {
                    @let s = m.source();
                    li { (s.texte) " — " code { (s.legi) } ", lu le " (s.consulte_le) }
                }
            }
        }
    }
}

pub(crate) fn rendre(d: &Document) -> String {
    let titre_page = match &d.non_emissible {
        Some(_) => format!("{FILIGRANE} — {}", d.titre),
        None => d.titre.clone(),
    };
    let page = html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="robots" content="noindex";
                title { (titre_page) }
                style { (Markup::from_already_escaped(STYLE.to_owned())) }
            }
            body {
                a class="passer" href="#contenu" { "Aller au contenu" }
                @if d.non_emissible.is_some() {
                    div class="filigrane" aria-hidden="true" { (FILIGRANE) }
                }
                main id="contenu" {
                    @if let Some(motifs) = &d.non_emissible {
                        div class="alerte" role="alert" {
                            p { (FILIGRANE) }
                            p { "Ce bulletin ne peut pas être remis au salarié. Motifs :" }
                            ul { @for m in motifs { li { (m) } } }
                        }
                    }
                    article aria-labelledby="titre" {
                        header {
                            h1 id="titre" { (d.titre) }
                        }
                        @for b in &d.blocs { (bloc(b)) }
                    }
                    (sources())
                }
                footer class="tracabilite hors-impression" {
                    @for l in &d.tracabilite { p { (l) } }
                }
            }
        }
    };
    page.into_string()
}
