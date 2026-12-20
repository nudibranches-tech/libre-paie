//! Écran 02 : le dossier employeur (identité, établissements, salariés).

use maud::{Html as Markup, html};
use paie_moteur::{Nombre, Statut, TempsTravail};
use paie_referentiel::rationnel;

use super::{
    Bandeau, Contexte, cycle, page, pastille_etat, url_controle, url_salarie, url_variables,
};
use crate::serveur::calcul::Bilan;
use crate::serveur::depot::{Dossier, Salarie};
use crate::serveur::format;

/// Où en est la saisie des données déclaratives et du paramétrage des congés d'un dossier saisi.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct EtatDeclaratif {
    /// Déclarant saisi.
    pub(crate) declarant: bool,
    /// Établissements déclarés, sur le nombre d'établissements saisis.
    pub(crate) etablissements: (usize, usize),
    /// Salariés déclarés, sur le nombre de salariés saisis.
    pub(crate) salaries: (usize, usize),
    /// Paramétrage des congés saisi.
    pub(crate) conges: bool,
}

fn etat_ligne(fait: bool, libelle: &str, detail: &str, lien: &str, texte_lien: &str) -> Markup {
    html! {
        li {
            @if fait {
                span class="pastille pastille--ok" { span class="pastille__picto" aria-hidden="true" { "✓" } "Saisi" }
            } @else {
                span class="pastille pastille--attention" { span class="pastille__picto" aria-hidden="true" { "!" } "À saisir" }
            }
            " " strong { (libelle) } " " span class="secondaire" { (detail) } " "
            a href=(lien) { (texte_lien) }
        }
    }
}

fn etat_declaratif(d: &Dossier, x: &EtatDeclaratif) -> Markup {
    let (ed, et) = x.etablissements;
    let (sd, st) = x.salaries;
    html! {
        section class="panneau" aria-labelledby="titre-declaratif" {
            h2 id="titre-declaratif" { "DSN, DPAE et congés : données à saisir" }
            div class="panneau__corps" {
                ul class="pile" {
                    (etat_ligne(x.declarant, "Déclarant et envoi", "émetteur, contact, siège, date de versement", &super::declaratif::url_declarant(d), "Saisir"))
                    (etat_ligne(et > 0 && ed == et, "Établissements", &format!("{ed} déclaré(s) sur {et}"), "#titre-etablissements", "Voir la liste"))
                    (etat_ligne(st > 0 && sd == st, "Salariés", &format!("{sd} déclaré(s) sur {st} (fiche de chaque salarié, « Déclarations »)"), "#titre-salaries", "Voir la liste"))
                    (etat_ligne(x.conges, "Paramétrage des congés", "unité, période de référence, jours fériés chômés", &super::declaratif::url_conges(d), "Saisir"))
                }
            }
        }
    }
}

/// Filtre des salariés.
#[derive(Debug, Default, Clone, serde::Deserialize)]
pub(crate) struct FiltreSalaries {
    /// `etam`, `ic` ou vide.
    #[serde(default)]
    pub(crate) statut: String,
}

/// Libellé d'un statut conventionnel.
pub(crate) fn statut(s: Statut) -> &'static str {
    match s {
        Statut::Etam => "ETAM",
        Statut::IngenieurCadre => "IC",
    }
}

/// Libellé de la modalité Syntec.
pub(crate) fn modalite(m: u8) -> &'static str {
    match m {
        1 => "1 (standard)",
        2 => "2 (réalisation de missions)",
        3 => "3 (forfait en jours)",
        _ => "inconnue",
    }
}

/// Temps de travail du contrat.
pub(crate) fn temps_travail(t: &TempsTravail) -> String {
    match t {
        TempsTravail::Heures {
            heures_mensuelles,
            temps_partiel,
            ..
        } => format!(
            "{} h par mois{}",
            format::quantite(heures_mensuelles),
            if *temps_partiel {
                ", temps partiel"
            } else {
                ""
            }
        ),
        TempsTravail::ForfaitJours { jours_annuels } => {
            format!(
                "forfait de {} jours par an",
                format::quantite(jours_annuels)
            )
        }
    }
}

/// Taux AT/MP d'un établissement (texte décimal) en pourcentage.
pub(crate) fn taux_at_mp(taux: &str) -> Option<String> {
    rationnel(taux).map(|r| format::pourcentage(&Nombre(r)))
}

fn contrat(s: &Salarie) -> String {
    let c = &s.entrees.contrat;
    match c.date_fin {
        Some(fin) => format!("du {} au {}", format::date(c.date_debut), format::date(fin)),
        None => format!("depuis le {}", format::date(c.date_debut)),
    }
}

fn liste_salaries(d: &Dossier, salaries: &[Salarie], filtre: &FiltreSalaries) -> Markup {
    let retenus: Vec<&Salarie> = salaries
        .iter()
        .filter(|s| match filtre.statut.as_str() {
            "etam" => s.entrees.contrat.statut == Statut::Etam,
            "ic" => s.entrees.contrat.statut == Statut::IngenieurCadre,
            _ => true,
        })
        .collect();
    html! {
        div id="liste-salaries" class="tableau-cadre" aria-live="polite" {
            table class="grille" {
                caption { (retenus.len()) " salarié" (if retenus.len() > 1 { "s" } else { "" }) " sur " (salaries.len()) }
                thead {
                    tr {
                        th scope="col" { "Salarié" }
                        th scope="col" { "Statut" }
                        th scope="col" { "Classification" }
                        th scope="col" { "Modalité" }
                        th scope="col" { "Établissement" }
                        th scope="col" { "Contrat" }
                        th scope="col" { "Saisie du mois" }
                    }
                }
                tbody {
                    @for s in &retenus {
                        tr {
                            th scope="row" {
                                a href=(url_salarie(d, &s.code)) { (s.nom) }
                                span class="secondaire" { "Matricule " (s.matricule) }
                            }
                            td { (statut(s.entrees.contrat.statut)) }
                            td { (s.classification.as_deref().unwrap_or("non renseignée")) }
                            td { (modalite(s.entrees.contrat.modalite)) }
                            td { (d.etablissement(&s.etablissement).map_or("inconnu", |e| e.nom.as_str())) }
                            td class="chiffres" { (contrat(s)) }
                            td {
                                @if s.variables_confirmees { "✓ confirmée" }
                                @else { a href=(url_variables(d)) { "à confirmer" } }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Écran 02.
pub(crate) fn vue(
    ctx: &Contexte,
    d: &Dossier,
    salaries: &[Salarie],
    bilan: &Bilan,
    filtre: &FiltreSalaries,
    declaratif: Option<&EtatDeclaratif>,
) -> Markup {
    let bandeau = Bandeau {
        fil: vec![
            ("Dossiers".to_owned(), Some("/".to_owned())),
            (d.raison_sociale.clone(), None),
        ],
        titre: d.raison_sociale.clone(),
        sous_titre: Some(format!("Paie de {}", format::periode(d.periode))),
        actions: Some(html! {
            (pastille_etat(bilan.etat))
            @if d.paie.is_some() {
                a class="bouton bouton--second" href=(format!("/dossiers/{}/modifier", d.code)) { "Modifier le dossier" }
                a class="bouton bouton--second" href=(format!("/dossiers/{}/protection-sociale", d.code)) {
                    @if d.contrats_psc.is_some() { "Prévoyance et santé" } @else { "Prévoyance et santé (à saisir)" }
                }
                a class="bouton bouton--second" href=(super::declaratif::url_declarant(d)) { "Déclarant et envoi" }
                a class="bouton bouton--second" href=(super::declaratif::url_conges(d)) { "Paramétrage des congés" }
            }
            a class="bouton bouton--second" href=(url_variables(d)) { "Variables du mois" }
            a class="bouton bouton--second" href=(super::conges::url_conges_dossier(d)) { "Congés" }
            a class="bouton bouton--second" href=(super::dsn::url_dsn(d)) { "DSN d'essai" }
            a class="bouton" href=(url_controle(d)) { "Contrôle de la paie" }
        }),
        cycle: Some(cycle(d, bilan, "dossier")),
    };
    let idcc = d
        .paie
        .as_ref()
        .and_then(|p| p.idcc.clone())
        .or_else(|| {
            salaries
                .first()
                .and_then(|s| s.entrees.dossier.idcc.clone())
        })
        .unwrap_or_else(|| "aucune".to_owned());
    let choix = [("", "Tous"), ("etam", "ETAM"), ("ic", "IC")];
    let contenu = html! {
        div class="colonnes section" {
            section class="panneau" aria-labelledby="titre-identite" {
                h2 id="titre-identite" { "Employeur" }
                div class="panneau__corps" {
                    dl class="fiche" {
                        dt { "Raison sociale" } dd { (d.raison_sociale) }
                        dt { "SIREN" } dd class="chiffres" { (format::siren_siret(&d.siren)) @if d.paie.is_none() { " (fictif)" } }
                        dt { "Adresse" } dd { @for l in &d.adresse { (l) br; } }
                        dt { "Convention collective" } dd { (d.convention) ", IDCC " (idcc) }
                        dt { "Période en cours" } dd { (format::periode(d.periode)) }
                    }
                }
            }
            section class="panneau" aria-labelledby="titre-parametrage" {
                h2 id="titre-parametrage" { "Paramétrage" }
                div class="panneau__corps" {
                    p class="note" {
                        "Les taux, plafonds et barèmes viennent du référentiel daté, jamais d'une saisie : "
                        "chaque montant du contrôle cite la valeur utilisée et sa source. "
                        "Seul le taux AT/MP notifié se saisit par établissement ; s'il manque, le calcul est refusé."
                    }
                    @if d.paie.is_none() {
                        p class="note" {
                            "Dossier de démonstration en lecture seule : ses entrées sont celles des bulletins de référence. "
                            a href="/dossiers/nouveau" { "Créer un dossier" } " pour saisir."
                        }
                    }
                    p class="note" {
                        "Pas encore à l'écran : modalité par défaut des IC."
                    }
                }
            }
            @if let Some(x) = declaratif { (etat_declaratif(d, x)) }
        }
        section class="section" aria-labelledby="titre-etablissements" {
            h2 id="titre-etablissements" { "Établissements" }
            @if d.paie.is_some() {
                p { a class="bouton bouton--second" href=(format!("/dossiers/{}/etablissements/nouveau", d.code)) { "Ajouter un établissement" } }
            }
            div class="tableau-cadre" {
                table class="grille" {
                    caption class="sr-only" { "Établissements du dossier" }
                    thead {
                        tr {
                            th scope="col" { "Établissement" }
                            th scope="col" { "SIRET" }
                            th scope="col" { "NAF" }
                            th scope="col" { "Commune" }
                            th scope="col" class="num" { "Salariés" }
                            th scope="col" { "Taux AT/MP notifié" }
                            @if d.paie.is_some() { th scope="col" { span class="sr-only" { "Actions" } } }
                        }
                    }
                    tbody {
                        @for e in &d.etablissements {
                            @let effectif = salaries.iter().filter(|s| s.etablissement == e.code).count();
                            tr class=(if e.at_mp.is_none() { "ligne-bloquee" } else { "" }) {
                                th scope="row" { (e.nom) }
                                td class="chiffres" { (format::siren_siret(&e.siret)) }
                                td { (e.naf) }
                                td { (e.commune) }
                                td class="num" { (effectif) }
                                td {
                                    @match e.at_mp.as_deref().and_then(taux_at_mp) {
                                        Some(t) => {
                                            span class="chiffres" { (t) }
                                            @if let Some(src) = &e.at_mp_source { span class="secondaire" { (src) } }
                                        }
                                        None => {
                                            span class="pastille etat-bloquee" { span class="pastille__picto" aria-hidden="true" { "✕" } "Manquant" }
                                            span class="secondaire" {
                                                "Calcul refusé pour les salariés de cet établissement."
                                                @if e.paie.is_none() && d.paie.is_none() { " Dossier de démonstration : lecture seule." }
                                            }
                                        }
                                    }
                                }
                                @if d.paie.is_some() {
                                    td {
                                        @if e.paie.is_some() {
                                            a href=(format!("/dossiers/{}/etablissements/{}/modifier", d.code, e.code)) { "Modifier" span class="sr-only" { " " (e.nom) } }
                                            " · "
                                            a href=(super::declaratif::url_etablissement(d, &e.code)) { "Déclarations" span class="sr-only" { " " (e.nom) } }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        section class="section" aria-labelledby="titre-salaries" {
            h2 id="titre-salaries" { "Salariés" }
            @if d.paie.is_some() {
                p { a class="bouton bouton--second" href=(format!("/dossiers/{}/salaries/nouveau", d.code)) { "Ajouter un salarié" } }
            }
            form class="filtres" method="get" action=(format!("/dossiers/{}", d.code))
                hx-get=(format!("/dossiers/{}", d.code)) hx-trigger="change"
                hx-target="#liste-salaries" hx-select="#liste-salaries" hx-swap="outerHTML" hx-push-url="true" {
                div class="champ" {
                    label for="statut" { "Statut" }
                    select id="statut" name="statut" {
                        @for (valeur, libelle) in choix {
                            option value=(valeur) selected[filtre.statut == valeur] { (libelle) }
                        }
                    }
                }
                button class="bouton bouton--second" type="submit" { "Filtrer" }
            }
            (liste_salaries(d, salaries, filtre))
        }
    };
    page(&d.raison_sociale, ctx, &bandeau, &contenu)
}
