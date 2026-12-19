//! Écran 04 : les variables du mois (absences, heures supplémentaires, primes, congés, arrêts).
//! Rien n'est calculé ici ; le calcul se lance quand chaque salarié est confirmé.

use maud::{Html as Markup, html};
use paie_moteur::{NatureAbsence, OrigineArret};

use super::{
    Bandeau, Contexte, cycle, fil_dossier, page, sous_titre_dossier, url_controle, url_salarie,
};
use crate::serveur::calcul::Bilan;
use crate::serveur::depot::{Cycle, Dossier, Salarie};
use crate::serveur::format;

fn nature(n: NatureAbsence) -> &'static str {
    match n {
        NatureAbsence::NonRemuneree => "Absence non rémunérée",
        NatureAbsence::HorsContrat => "Hors contrat (entrée ou sortie dans le mois)",
        NatureAbsence::Maladie => "Arrêt de travail",
    }
}

fn origine(o: OrigineArret) -> &'static str {
    match o {
        OrigineArret::AccidentDuTravailOuMaladieProfessionnelle => {
            "accident du travail ou maladie professionnelle"
        }
        OrigineArret::AccidentDeTrajet => "accident de trajet",
        OrigineArret::MaladieOuAccidentNonProfessionnel => "maladie ou accident non professionnel",
    }
}

fn resume(s: &Salarie) -> Vec<String> {
    let v = &s.entrees.variables;
    let mut r = Vec::new();
    for a in &v.absences {
        r.push(format!(
            "{} : {} unités",
            nature(a.nature),
            format::quantite(&a.unites)
        ));
    }
    for h in &v.heures_supplementaires {
        r.push(format!(
            "{} h supplémentaires majorées de {}",
            format::quantite(&h.heures),
            format::pourcentage(&h.majoration)
        ));
    }
    for p in &v.primes {
        r.push(format!("{} : {}", p.libelle, format::euros(p.montant)));
    }
    if let Some(c) = &v.conges_pris {
        r.push(format!(
            "Congés payés : {} jours",
            format::quantite(&c.jours)
        ));
    }
    if let Some(i) = &v.indemnite_compensatrice {
        r.push(format!(
            "Indemnité compensatrice de congés : {} jours",
            format::quantite(&i.jours)
        ));
    }
    if let Some(a) = &v.arret_maladie {
        r.push(format!(
            "Arrêt ({}) : {} jours dans le mois",
            origine(a.origine),
            a.jours_arret_periode
        ));
    }
    r
}

/// Ligne d'un salarié (remplacée par htmx après confirmation).
pub(crate) fn ligne(csrf: &str, d: &Dossier, s: &Salarie) -> Markup {
    let elements = resume(s);
    let id = format!("variables-{}", s.code);
    html! {
        tr id=(id) {
            th scope="row" {
                a href=(url_salarie(d, &s.code)) { (s.nom) }
                span class="secondaire" { "Matricule " (s.matricule) }
            }
            td {
                @if elements.is_empty() { span class="vide" { "Rien à signaler" } }
                @else { ul class="liste-compacte" { @for e in &elements { li class="chiffres" { (e) } } } }
            }
            td class="num" { (format::quantite(&s.entrees.variables.unites_theoriques_mois)) }
            td {
                @if s.variables_confirmees {
                    span class="pastille etat-validee" { span class="pastille__picto" aria-hidden="true" { "✓" } "Confirmée" }
                } @else if d.cycle == Cycle::Saisie {
                    form method="post" action=(format!("/dossiers/{}/variables/{}/confirmer", d.code, s.code))
                        hx-post=(format!("/dossiers/{}/variables/{}/confirmer", d.code, s.code))
                        hx-target=(format!("#{id}")) hx-select=(format!("#{id}")) hx-swap="outerHTML" {
                        input type="hidden" name="_csrf" value=(csrf);
                        button class="bouton bouton--petit" type="submit" {
                            "Confirmer la saisie" span class="sr-only" { " de " (s.nom) }
                        }
                    }
                } @else {
                    "non confirmée"
                }
            }
        }
    }
}

/// Écran 04.
pub(crate) fn vue(ctx: &Contexte, d: &Dossier, salaries: &[Salarie], bilan: &Bilan) -> Markup {
    let confirmes = salaries.iter().filter(|s| s.variables_confirmees).count();
    let manquants = salaries.len().saturating_sub(confirmes);
    let bandeau = Bandeau {
        fil: fil_dossier(d, "Variables du mois"),
        titre: "Variables du mois".to_owned(),
        sous_titre: Some(sous_titre_dossier(d)),
        actions: None,
        cycle: Some(cycle(d, bilan, "variables")),
    };
    let absences: Vec<(&Salarie, &paie_moteur::Absence)> = salaries
        .iter()
        .flat_map(|s| s.entrees.variables.absences.iter().map(move |a| (s, a)))
        .collect();
    let heures: Vec<(&Salarie, &paie_moteur::LotHeuresSupplementaires)> = salaries
        .iter()
        .flat_map(|s| {
            s.entrees
                .variables
                .heures_supplementaires
                .iter()
                .map(move |h| (s, h))
        })
        .collect();
    let primes: Vec<(&Salarie, &paie_moteur::Prime)> = salaries
        .iter()
        .flat_map(|s| s.entrees.variables.primes.iter().map(move |p| (s, p)))
        .collect();
    let conges: Vec<(&Salarie, &paie_moteur::CongesPris)> = salaries
        .iter()
        .filter_map(|s| s.entrees.variables.conges_pris.as_ref().map(|c| (s, c)))
        .collect();
    let contenu = html! {
        @if d.cycle == Cycle::Saisie {
            div class=(if manquants > 0 { "alerte" } else { "alerte alerte--info" }) role="status" aria-live="polite" id="etat-saisie" {
                p class="alerte__titre" {
                    (confirmes) " salarié" (if confirmes > 1 { "s" } else { "" }) " confirmé" (if confirmes > 1 { "s" } else { "" }) " sur " (salaries.len())
                }
                @if manquants > 0 {
                    p { "Le calcul exige une confirmation explicite de chaque salarié, même sans variable : rien n'est supposé." }
                }
            }
        } @else {
            div class="alerte alerte--info" role="status" {
                p class="alerte__titre" { "Saisie close, paie calculée" }
                p { "Pour corriger une variable, il faudra rouvrir la saisie (pas encore possible à l'écran). " a href=(url_controle(d)) { "Aller au contrôle" } }
            }
        }
        section class="section" aria-labelledby="titre-saisie" {
            h2 id="titre-saisie" { "Saisie par salarié" }
            div class="tableau-cadre" {
                table class="grille" {
                    caption class="sr-only" { "Variables du mois par salarié" }
                    thead {
                        tr {
                            th scope="col" { "Salarié" }
                            th scope="col" { "Éléments du mois" }
                            th scope="col" class="num" { "Unités du mois complet" }
                            th scope="col" { "Saisie" }
                        }
                    }
                    tbody { @for s in salaries { (ligne(&ctx.csrf, d, s)) } }
                }
            }
            p class="note" { "Ajout et modification des variables : pas encore à l'écran. Les éléments affichés sont ceux des bulletins de référence." }
        }
        @if !absences.is_empty() {
            section class="section" aria-labelledby="titre-absences" {
                h2 id="titre-absences" { "Absences" }
                div class="tableau-cadre" {
                    table class="grille" {
                        caption class="sr-only" { "Absences du mois" }
                        thead { tr { th scope="col" { "Salarié" } th scope="col" { "Nature" } th scope="col" class="num" { "Unités" } } }
                        tbody { @for (s, a) in &absences { tr { th scope="row" { (s.nom) } td { (nature(a.nature)) } td class="num" { (format::quantite(&a.unites)) } } } }
                    }
                }
            }
        }
        @if !heures.is_empty() {
            section class="section" aria-labelledby="titre-heures" {
                h2 id="titre-heures" { "Heures supplémentaires" }
                div class="tableau-cadre" {
                    table class="grille" {
                        caption class="sr-only" { "Heures supplémentaires du mois" }
                        thead { tr { th scope="col" { "Salarié" } th scope="col" class="num" { "Heures" } th scope="col" class="num" { "Taux horaire" } th scope="col" class="num" { "Majoration" } } }
                        tbody { @for (s, h) in &heures { tr { th scope="row" { (s.nom) } td class="num" { (format::quantite(&h.heures)) } td class="num" { (format::euros(h.taux_horaire)) } td class="num" { (format::pourcentage(&h.majoration)) } } } }
                    }
                }
            }
        }
        @if !primes.is_empty() {
            section class="section" aria-labelledby="titre-primes" {
                h2 id="titre-primes" { "Primes" }
                div class="tableau-cadre" {
                    table class="grille" {
                        caption class="sr-only" { "Primes du mois" }
                        thead { tr { th scope="col" { "Salarié" } th scope="col" { "Libellé" } th scope="col" class="num" { "Montant brut" } } }
                        tbody { @for (s, p) in &primes { tr { th scope="row" { (s.nom) } td { (p.libelle) } td class="num" { (format::euros(p.montant)) } } } }
                    }
                }
            }
        }
        @if !conges.is_empty() {
            section class="section" aria-labelledby="titre-conges" {
                h2 id="titre-conges" { "Congés payés pris" }
                div class="tableau-cadre" {
                    table class="grille" {
                        caption class="sr-only" { "Congés payés pris dans le mois" }
                        thead { tr {
                            th scope="col" { "Salarié" }
                            th scope="col" class="num" { "Jours pris" }
                            th scope="col" class="num" { "Jours de droit" }
                            th scope="col" class="num" { "Rémunération de référence" }
                            th scope="col" class="num" { "Salaire maintenu" }
                        } }
                        tbody { @for (s, c) in &conges { tr {
                            th scope="row" { (s.nom) }
                            td class="num" { (format::quantite(&c.jours)) }
                            td class="num" { (format::quantite(&c.jours_droit)) }
                            td class="num" { (format::euros(c.remuneration_reference)) }
                            td class="num" { (format::euros(c.remuneration_maintien)) }
                        } } }
                    }
                }
            }
        }
        @if d.cycle == Cycle::Saisie {
            section class="section" aria-labelledby="titre-calcul" {
                h2 id="titre-calcul" { "Lancer le calcul" }
                form method="post" action=(format!("/dossiers/{}/calcul", d.code)) {
                    input type="hidden" name="_csrf" value=(ctx.csrf);
                    @if manquants > 0 {
                        button class="bouton" type="submit" aria-disabled="true" aria-describedby="raison-calcul" {
                            "Calculer la paie de " (format::periode(d.periode))
                        }
                        span class="raison" id="raison-calcul" {
                            "Indisponible : " (manquants) " salarié" (if manquants > 1 { "s" } else { "" }) " à confirmer. Le serveur refuse aussi le calcul tant que la saisie n'est pas complète."
                        }
                    } @else {
                        button class="bouton" type="submit" { "Calculer la paie de " (format::periode(d.periode)) }
                    }
                }
            }
        }
    };
    page("Variables du mois", ctx, &bandeau, &contenu)
}
