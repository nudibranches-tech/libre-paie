//! Écran 03 : la fiche d'un salarié (identité, contrat, situation du mois).

use maud::{Html as Markup, html};

use super::dossier::{modalite, statut, temps_travail};
use super::{
    Bandeau, Contexte, cycle, page, sous_titre_dossier, url_bulletin, url_dossier, url_salarie,
    url_variables,
};
use crate::serveur::calcul::Bilan;
use crate::serveur::depot::{Dossier, Salarie};
use crate::serveur::format;

/// Écran 03.
pub(crate) fn vue(ctx: &Contexte, d: &Dossier, s: &Salarie, bilan: &Bilan) -> Markup {
    let e = &s.entrees;
    let c = &e.contrat;
    let bandeau = Bandeau {
        fil: vec![
            ("Dossiers".to_owned(), Some("/".to_owned())),
            (d.raison_sociale.clone(), Some(url_dossier(d))),
            (s.nom.clone(), None),
        ],
        titre: s.nom.clone(),
        sous_titre: Some(sous_titre_dossier(d)),
        actions: Some(html! {
            @if s.saisie.is_some() {
                a class="bouton bouton--second" href=(format!("{}/modifier", url_salarie(d, &s.code))) { "Modifier la fiche" }
                a class="bouton bouton--second" href=(super::declaratif::url_salarie_dsn(d, &s.code)) { "Déclarations (DSN, DPAE)" }
                a class="bouton bouton--second" href=(super::dpae::url_dpae(d, &s.code)) { "DPAE d'essai" }
            }
            a class="bouton bouton--second" href=(url_variables(d)) { "Variables du mois" }
            a class="bouton bouton--second" href=(super::conges::url_conges_salarie(d, &s.code)) { "Congés" }
            a class="bouton" href=(url_bulletin(d, &s.code)) { "Bulletin du mois" }
        }),
        cycle: Some(cycle(d, bilan, "salarie")),
    };
    let pas = match (&e.salarie.taux_pas, e.salarie.option_taux_non_personnalise) {
        (Some(t), false) => format!(
            "taux personnalisé transmis par la DGFiP : {}",
            format::pourcentage(t)
        ),
        (_, true) => {
            "taux non personnalisé, sur option du salarié (grille du référentiel)".to_owned()
        }
        (None, false) => {
            "aucun taux transmis : grille du taux non personnalisé (référentiel)".to_owned()
        }
    };
    let contenu = html! {
        div class="colonnes section" {
            section class="panneau" aria-labelledby="titre-identite" {
                h2 id="titre-identite" { "Identité" }
                div class="panneau__corps" {
                    dl class="fiche" {
                        dt { "Nom" } dd { (s.nom) @if s.saisie.is_none() { " (fictif)" } }
                        dt { "Matricule" } dd { (s.matricule) }
                        dt { "Emploi" } dd { (s.emploi) }
                        dt { "Classification" } dd { (s.classification.as_deref().unwrap_or("non renseignée")) }
                        dt { "Établissement" } dd { (d.etablissement(&s.etablissement).map_or("inconnu", |x| x.nom.as_str())) }
                        dt { "Ancienneté" } dd class="chiffres" { (e.salarie.anciennete_annees) " an" (if e.salarie.anciennete_annees > 1 { "s" } else { "" }) }
                        dt { "NIR, IBAN" } dd { span class="vide" {
                            @if s.saisie.is_some() { "NIR jamais affiché : chiffré avec la clé du dossier dans le stockage PostgreSQL (le dépôt de démonstration en mémoire le garde dans la mémoire du processus) ; IBAN non saisi." }
                            @else { "Non affichés : démonstration sans NIR ni IBAN." }
                        } }
                    }
                }
            }
            section class="panneau" aria-labelledby="titre-contrat" {
                h2 id="titre-contrat" { "Contrat" }
                div class="panneau__corps" {
                    dl class="fiche" {
                        dt { "Statut" } dd { (statut(c.statut)) }
                        dt { "Modalité Syntec" } dd { (modalite(c.modalite)) }
                        dt { "Début" } dd class="chiffres" { (format::date(c.date_debut)) }
                        dt { "Fin" } dd class="chiffres" { (c.date_fin.map_or_else(|| "indéterminée".to_owned(), format::date)) }
                        dt { "Salaire de base" } dd class="chiffres" { (format::euros(c.salaire_base_mensuel)) " brut par mois" }
                        dt { "Temps de travail" } dd class="chiffres" { (temps_travail(&c.temps_travail)) }
                        dt { "Assurance chômage" } dd { (if c.assujetti_assurance_chomage { "assujetti" } else { "non assujetti" }) }
                        dt { "Prélèvement à la source" } dd { (pas) }
                    }
                }
            }
        }
        section class="section panneau" aria-labelledby="titre-mois" {
            h2 id="titre-mois" { "Mois en cours" }
            div class="panneau__corps" {
                p {
                    "Paie de " (format::periode(e.periode)) ", fait générateur le " (format::date(e.date_fait_generateur)) ". "
                    @if s.variables_confirmees { "Saisie du mois confirmée." } @else { "Saisie du mois à confirmer." }
                }
                @if let Some(cas) = &s.cas_reference {
                    p class="note" {
                        "Démonstration : les entrées de ce salarié sont celles du bulletin de référence "
                        code { "tests/golden/cas/" (cas) ".toml" } ", calculé à la main indépendamment du moteur."
                    }
                }
                p class="note" {
                    "Pas encore à l'écran : historique daté du contrat (avenants), compteurs de congés payés "
                    "(crate paie-conges), historique des absences de l'année."
                }
            }
        }
    };
    page(&s.nom, ctx, &bandeau, &contenu)
}
