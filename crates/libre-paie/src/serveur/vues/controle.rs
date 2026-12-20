//! Écran 05 : le contrôle de la paie, et le différenciateur : chaque montant se déplie jusqu'au
//! texte qui le fonde. Quatre maillons, dans l'ordre où l'on remonte la preuve :
//!
//! 1. **Calcul** : base, taux et montant tels que le moteur les a produits, arrondi nommé ;
//! 2. **Paramètres** : valeurs du référentiel daté (identifiant, valeur, `id`, statut) ;
//! 3. **§ Texte applicable** : article cité par la règle et sources des paramètres ;
//! 4. **Règle et test** : fichier et ligne de la règle Catala, bulletin de référence qui la rejoue.
//!
//! Éléments `<details>` natifs : clavier et lecteurs d'écran sans script.

use std::collections::BTreeSet;

use maud::{Html as Markup, html};
use paie_moteur::{Justification, Ligne, Nature, Nombre, Origine, ParametreUtilise};
use paie_referentiel::{Entree, Referentiel};
use paie_types::Montant;

use super::{
    Bandeau, Contexte, cycle, fil_dossier, page, pastille_etat, pastille_non_emissible,
    pastille_statut_valeur, sous_titre_dossier, url_bulletin, url_controle, url_variables,
};
use crate::serveur::calcul::{Bilan, Calcul, EtatPaie, Issue};
use crate::serveur::depot::{Cloture, Cycle, Dossier, Salarie};
use crate::serveur::format;

/// Choix du salarié dont on déplie les montants.
#[derive(Debug, Default, Clone, serde::Deserialize)]
pub(crate) struct Choix {
    /// Code du salarié.
    #[serde(default)]
    pub(crate) salarie: Option<String>,
    /// Rubrique dont la justification est ouverte d'emblée (lien direct vers une preuve).
    #[serde(default)]
    pub(crate) deplier: Option<String>,
}

/// Nom du test `regle_golden_*` qui rejoue un bulletin de référence.
pub(crate) fn test_golden(cas: &str) -> String {
    let sans_numero = cas.split_once('-').map_or(cas, |(_, reste)| reste);
    format!("regle_golden_{}", sans_numero.replace('-', "_"))
}

fn libelle_parametre<'a>(r: &'a Referentiel, p: &ParametreUtilise) -> Option<&'a str> {
    r.parametre(&p.identifiant).map(|x| x.libelle.as_str())
}

fn source_parametre<'a>(
    r: &'a Referentiel,
    p: &ParametreUtilise,
) -> Option<&'a paie_referentiel::Source> {
    r.parametre(&p.identifiant)?
        .entrees
        .iter()
        .find_map(|e| match e {
            Entree::Valeur(v) if v.id == p.valeur_id => Some(&v.source),
            _ => None,
        })
}

fn formule(base: Option<Montant>, taux: Option<&Nombre>, montant: Option<Montant>) -> Markup {
    html! {
        @match (base, taux, montant) {
            (Some(b), Some(t), Some(m)) => {
                span class="formule" {
                    (format::euros(b)) span class="operateur" { "×" } (format::pourcentage(t))
                    span class="operateur" { "=" } span class="resultat" { (format::euros(m)) }
                }
            }
            (_, _, Some(m)) => { span class="formule" { span class="resultat" { (format::euros(m)) } } }
            _ => {}
        }
    }
}

fn maillon(numero: &str, nom: &str, loi: bool, contenu: &Markup) -> Markup {
    html! {
        li class=(if loi { "maillon maillon--loi" } else { "maillon" }) {
            span class="maillon__noeud" aria-hidden="true" { (numero) }
            span class="maillon__nom" { (nom) }
            div class="maillon__contenu" { (contenu) }
        }
    }
}

/// La chaîne de preuve d'un montant.
fn chaine(r: &Referentiel, j: &Justification, calcul: &Markup, cas: Option<&str>) -> Markup {
    let sources: Vec<(String, &paie_referentiel::Source)> = j
        .parametres
        .iter()
        .filter_map(|p| source_parametre(r, p).map(|s| (p.identifiant.clone(), s)))
        .collect();
    html! {
        ol class="chaine" {
            (maillon("1", "Calcul", false, &html! {
                (calcul)
                @if let Some(a) = j.arrondi { p class="note" { "Arrondi : " (a) } }
            }))
            (maillon("2", "Paramètres", false, &html! {
                @if j.parametres.is_empty() {
                    p class="note" { "Aucun paramètre du référentiel : le montant vient des entrées du mois." }
                } @else {
                    ul class="parametres" {
                        @for p in &j.parametres {
                            li {
                                span {
                                    strong { (libelle_parametre(r, p).unwrap_or(p.identifiant.as_str())) }
                                    " " code { (p.identifiant) }
                                    @if p.cle != "{}" { " " code { (p.cle) } }
                                }
                                span class="chiffres" { (format::valeur_canonique(&p.valeur)) }
                                span { (pastille_statut_valeur(p.statut)) " " code { (p.valeur_id) } }
                            }
                        }
                    }
                }
            }))
            (maillon("§", "Texte applicable", true, &html! {
                @match &j.origine {
                    Origine::Regle(regle) => {
                        p class="citation" { (regle.article) }
                    }
                    Origine::Moteur(m) => {
                        p class="citation" { (m.methode) }
                    }
                }
                @if !sources.is_empty() {
                    ul class="parametres" {
                        @for (id, s) in &sources {
                            li {
                                span class="parametre__source" {
                                    (s.reference)
                                }
                                span class="citation__ref" {
                                    "Source de " code { (id) } ", consultée le " (format::date(s.consulte_le))
                                }
                            }
                        }
                    }
                }
            }))
            (maillon("4", "Règle et test", false, &html! {
                @match &j.origine {
                    Origine::Regle(regle) => {
                        p { "Règle Catala " code { (regle.fichier) ":" (regle.ligne) } ", champ d'application " code { (regle.scope) } ", variable " code { (regle.variable) } "." }
                    }
                    Origine::Moteur(m) => {
                        p { "Étape du moteur " code { (m.fonction) } " (Rust, crate paie-moteur)." }
                    }
                }
                @if let Some(c) = cas {
                    p class="note" { "Rejoué par le test " code { (test_golden(c)) } " sur le bulletin de référence " code { "tests/golden/cas/" (c) ".toml" } ", calculé à la main." }
                }
            }))
        }
    }
}

fn libelle_nature(n: Nature) -> &'static str {
    match n {
        Nature::Remuneration => "Rémunération",
        Nature::Cotisation => "Cotisations et contributions",
        Nature::Allegement => "Allègements",
    }
}

fn ligne_preuve(r: &Referentiel, l: &Ligne, cas: Option<&str>, ouvert: bool) -> Markup {
    let salarie = l.gain.or(l.retenue_salariale);
    let calcul = html! {
        @if l.gain.is_some() {
            p { "Gain : " (formule(l.base, l.taux_salarial.as_ref(), l.gain)) }
        }
        @if l.retenue_salariale.is_some() {
            p { "Part salariale : " (formule(l.base, l.taux_salarial.as_ref(), l.retenue_salariale)) }
        }
        @if l.part_patronale.is_some() {
            p { "Part employeur : " (formule(l.base_patronale.or(l.base), l.taux_patronal.as_ref(), l.part_patronale)) }
        }
    };
    let taux = l.taux_salarial.as_ref().or(l.taux_patronal.as_ref());
    html! {
        details class="preuve" id=(format!("preuve-{}", l.rubrique)) open[ouvert] {
            summary {
                span class="preuve__libelle" { (l.libelle) span class="secondaire" { (l.rubrique) } }
                span class="num" { (format::montant_opt(l.base.or(l.base_patronale))) }
                span class="num" { (taux.map(format::pourcentage).unwrap_or_default()) }
                span class="num" { (format::montant_opt(salarie)) }
                span class="num" { (format::montant_opt(l.part_patronale)) }
                span class="preuve__bascule" aria-hidden="true" { "§" }
                span class="sr-only" { ", pourquoi ce montant ?" }
            }
            (chaine(r, &l.justification, &calcul, cas))
        }
    }
}

/// Montant hors lignes du moteur (nets, impôt) : base et taux s'il y en a.
type Montre<'a> = (Option<Montant>, Option<&'a Nombre>, Montant);

fn ligne_simple(
    r: &Referentiel,
    (libelle, code): (&str, &str),
    (base, taux, montant): Montre<'_>,
    j: &Justification,
    cas: Option<&str>,
) -> Markup {
    let calcul = html! { p { (formule(base, taux, Some(montant))) } };
    html! {
        details class="preuve" {
            summary {
                span class="preuve__libelle" { (libelle) span class="secondaire" { (code) } }
                span class="num" { (format::montant_opt(base)) }
                span class="num" { (taux.map(format::pourcentage).unwrap_or_default()) }
                span class="num" { (format::montant(montant)) }
                span class="num" {}
                span class="preuve__bascule" aria-hidden="true" { "§" }
                span class="sr-only" { ", pourquoi ce montant ?" }
            }
            (chaine(r, j, &calcul, cas))
        }
    }
}

fn preuves(r: &Referentiel, s: &Salarie, c: &Calcul, deplier: Option<&str>) -> Markup {
    let m = c.scelle.bulletin();
    let cas = s.cas_reference.as_deref();
    let natures = [Nature::Remuneration, Nature::Cotisation, Nature::Allegement];
    html! {
        section id="preuves" class="preuves section" aria-labelledby="titre-preuves" {
            div class="preuves__tete" {
                h2 id="titre-preuves" { "Pourquoi ces montants ? " (s.nom) }
                span class="note" { "Dépliez une ligne : calcul, paramètres, texte applicable, règle et test. Taux et quantités : " (format::ARRONDI_AFFICHAGE) "." }
            }
            div class="preuves__colonnes" aria-hidden="true" {
                span { "Ligne" } span class="num" { "Base" } span class="num" { "Taux" }
                span class="num" { "Salarié" } span class="num" { "Employeur" } span {}
            }
            @for n in natures {
                @let lignes: Vec<&Ligne> = m.lignes.iter().filter(|l| l.nature == n).collect();
                @if !lignes.is_empty() {
                    h3 class="preuves__groupe" { (libelle_nature(n)) }
                    @for l in lignes { (ligne_preuve(r, l, cas, deplier == Some(l.rubrique.as_str()))) }
                }
            }
            h3 class="preuves__groupe" { "Nets et impôt" }
            (ligne_simple(r, ("Net à payer avant impôt sur le revenu", "nets"), (None, None, m.net_a_payer_avant_impot), &m.justification_nets, cas))
            (ligne_simple(r, ("Montant net social", "nets"), (None, None, m.montant_net_social), &m.justification_nets, cas))
            (ligne_simple(r, ("Net imposable", "nets"), (None, None, m.net_imposable), &m.justification_nets, cas))
            (ligne_simple(r, (&format!("Impôt sur le revenu prélevé à la source (taux {})", m.pas.type_taux), "pas"), (Some(m.pas.base), Some(&m.pas.taux), m.pas.montant), &m.pas.justification, cas))
            (ligne_simple(r, ("Net à payer", "nets"), (None, None, m.net_a_payer), &m.justification_nets, cas))
            dl class="rejeu" {
                div { dt { "Moteur" } dd { code { (m.rejeu.version_moteur) } } }
                div { dt { "Entrées" } dd { code { (m.rejeu.empreinte_entrees) } } }
                div { dt { "Référentiel" } dd { code { (m.rejeu.empreinte_instantane) } } }
                div { dt { "Effet" } dd { (m.rejeu.date_effet) } }
                div { dt { "Connu le" } dd { (m.rejeu.connu_a) } }
            }
        }
    }
}

/// Écran 05.
/// Section « Clôture du mois » : état de la clôture, ou le formulaire qui la déclenche.
fn section_cloture(
    ctx: &Contexte,
    d: &Dossier,
    bilan: &Bilan,
    cloture: Option<&Cloture>,
    peut_cloturer: bool,
) -> Markup {
    let nom = |code: &str| {
        bilan
            .issues
            .iter()
            .find(|(s, _)| s.code == code)
            .map_or_else(|| code.to_owned(), |(s, _)| s.nom.clone())
    };
    let modifie = |code: &str, empreinte: &str| {
        bilan.issues.iter().any(|(s, i)| {
            s.code == code
                && match &**i {
                    Issue::Calcule(c) => c.scelle.empreinte() != empreinte,
                    Issue::Refuse { .. } => true,
                }
        })
    };
    html! {
        section class="section" aria-labelledby="titre-cloture" {
            div class="titre" { h2 id="titre-cloture" { "Clôture de " (format::periode(d.periode)) } }
            @match cloture {
                Some(c) => {
                    div class="alerte alerte--succes" role="status" {
                        p class="alerte__titre" { "Période close le " (format::date(c.le)) }
                        p { "La paie de ce mois est figée : un congé qui la touche ne peut plus être saisi, validé ni annulé. Une clôture ne se rouvre pas ; une erreur se corrige par une régularisation motivée du compteur." }
                    }
                    ul {
                        @for x in &c.salaries {
                            li {
                                strong { (nom(&x.salarie)) }
                                @if modifie(&x.salarie, &x.empreinte_bulletin) {
                                    " " span class="pastille etat-bloquee" { span class="pastille__picto" aria-hidden="true" { "✕" } "Bulletin différent de celui clos" }
                                }
                                ul { @for ligne in &x.compte_rendu { li { (ligne) } } }
                            }
                        }
                    }
                }
                None if d.cycle == Cycle::Calcule => {
                    p { "La clôture fige la paie du mois, acquiert les congés payés du mois (C. trav. L. 3141-3), attribue en mai les congés d'ancienneté de la convention Syntec et cumule le brut dans les rémunérations de la période de référence (L. 3141-24). Elle est définitive." }
                    @if !peut_cloturer {
                        p class="raison" { "Votre rôle ne permet pas de clôturer." }
                    } @else if bilan.etat == EtatPaie::Bloquee {
                        button class="bouton" type="button" aria-disabled="true" aria-describedby="raison-cloture" { "Clôturer " (format::periode(d.periode)) }
                        span class="raison" id="raison-cloture" { "Indisponible : au moins un calcul est refusé ; on ne fige pas une paie incomplète." }
                    } @else {
                        form class="actions" method="post" action=(format!("/dossiers/{}/cloture", d.code)) {
                            input type="hidden" name="_csrf" value=(ctx.csrf);
                            button class="bouton" type="submit" { "Clôturer " (format::periode(d.periode)) }
                        }
                    }
                }
                None => {}
            }
        }
    }
}

/// L'écran 05.
pub(crate) fn vue(
    ctx: &Contexte,
    r: &Referentiel,
    d: &Dossier,
    bilan: &Bilan,
    choix: &Choix,
    cloture: Option<&Cloture>,
    peut_cloturer: bool,
) -> Markup {
    let bandeau = Bandeau {
        fil: fil_dossier(d, "Contrôle de la paie"),
        titre: "Contrôle de la paie".to_owned(),
        sous_titre: Some(sous_titre_dossier(d)),
        actions: Some(pastille_etat(bilan.etat)),
        cycle: Some(cycle(d, bilan, "controle")),
    };
    let refus: Vec<(&Salarie, &'static str, &String)> = bilan
        .issues
        .iter()
        .filter_map(|(s, i)| match &**i {
            Issue::Refuse { etape, motif } => Some((s, *etape, motif)),
            Issue::Calcule(_) => None,
        })
        .collect();
    let motifs: BTreeSet<&String> = bilan
        .issues
        .iter()
        .filter_map(|(_, i)| match &**i {
            Issue::Calcule(c) => Some(c.clarifie.motifs()),
            Issue::Refuse { .. } => None,
        })
        .flatten()
        .collect();
    let selection = choix
        .salarie
        .as_deref()
        .and_then(|code| {
            bilan
                .issues
                .iter()
                .find(|(s, i)| s.code == code && matches!(**i, Issue::Calcule(_)))
        })
        .or_else(|| {
            bilan
                .issues
                .iter()
                .find(|(_, i)| matches!(**i, Issue::Calcule(_)))
        });
    let contenu = html! {
        @if d.cycle == Cycle::Saisie {
            div class="alerte" role="status" {
                p class="alerte__titre" { "Rien à contrôler : la paie n'est pas calculée" }
                p { a href=(url_variables(d)) { "Terminer la saisie des variables" } " puis lancez le calcul." }
            }
        }
        @if !refus.is_empty() {
            div class="alerte alerte--bloquante" role="alert" {
                h2 class="alerte__titre" {
                    "Validation impossible : calcul refusé pour " (refus.len()) " salarié" (if refus.len() > 1 { "s" } else { "" })
                }
                p { "Le moteur refuse de calculer plutôt que d'utiliser une valeur par défaut." }
                ul {
                    @for (s, etape, motif) in &refus {
                        li { strong { (s.nom) } ", étape « " (etape) " » : " (motif) }
                    }
                }
            }
        }
        @if !motifs.is_empty() {
            div class="alerte alerte--emission" role="status" {
                h2 class="alerte__titre" { "Bulletins calculés mais non émissibles" }
                p { "Ils servent au contrôle ; ils ne peuvent être ni validés ni remis au salarié." }
                details {
                    summary { (motifs.len()) " motif" (if motifs.len() > 1 { "s" } else { "" }) " de non-émission" }
                    ul { @for m in &motifs { li { (m) } } }
                }
            }
        }
        @if d.cycle == Cycle::Calcule {
            section class="section" aria-labelledby="titre-bulletins" {
                div class="titre" {
                    h2 id="titre-bulletins" { "Bulletins de " (format::periode(d.periode)) }
                    div class="titre__actions" {
                        button class="bouton" type="button" aria-disabled="true" aria-describedby="raison-validation" { "Valider les bulletins" }
                    }
                }
                span class="raison" id="raison-validation" {
                    @if bilan.etat == EtatPaie::Bloquee { "Indisponible : au moins un calcul est refusé, et aucun bulletin n'est émissible." }
                    @else { "Indisponible : aucun bulletin n'est émissible." }
                }
                div class="tableau-cadre" {
                    table class="grille" {
                        caption { "Montants en euros, tels que calculés par le moteur" span class="note" { "Écart avec le mois précédent : pas encore, faute d'historique (stockage à venir)." } }
                        thead {
                            tr {
                                th scope="col" { "Salarié" }
                                th scope="col" class="num" { "Brut" }
                                th scope="col" class="num" { "Retenues salariales" }
                                th scope="col" class="num" { "Net avant impôt" }
                                th scope="col" class="num" { "Impôt prélevé" }
                                th scope="col" class="num" { "Net à payer" }
                                th scope="col" class="num" { "Coût employeur" }
                                th scope="col" { "Émission" }
                                th scope="col" { span class="sr-only" { "Détail" } }
                            }
                        }
                        tbody {
                            @for (s, i) in &bilan.issues {
                                @let choisi = selection.is_some_and(|(x, _)| x.code == s.code);
                                @match &**i {
                                    Issue::Calcule(c) => {
                                        tr class=(if choisi { "selection" } else { "" }) {
                                            th scope="row" { a href=(url_bulletin(d, &s.code)) { (s.nom) } span class="secondaire" { (s.matricule) } }
                                            td class="num" { (format::montant(c.scelle.bulletin().brut)) }
                                            td class="num" { (format::montant(c.scelle.bulletin().total_retenues_salariales)) }
                                            td class="num" { (format::montant(c.scelle.bulletin().net_a_payer_avant_impot)) }
                                            td class="num" { (format::montant(c.scelle.bulletin().pas.montant)) }
                                            td class="num" { strong { (format::montant(c.scelle.bulletin().net_a_payer)) } }
                                            td class="num" { (format::montant(c.scelle.bulletin().cout_employeur)) }
                                            td { @if c.clarifie.motifs().is_empty() { "émissible" } @else { (pastille_non_emissible()) } }
                                            td {
                                                a href=(format!("{}?salarie={}#preuves", url_controle(d), s.code))
                                                    hx-get=(format!("{}?salarie={}", url_controle(d), s.code))
                                                    hx-target="#zone-controle" hx-select="#zone-controle" hx-swap="outerHTML show:#preuves:top" hx-push-url="true"
                                                    aria-current=[choisi.then_some("true")] {
                                                    "Justifier" span class="sr-only" { " les montants de " (s.nom) }
                                                }
                                            }
                                        }
                                    }
                                    Issue::Refuse { .. } => {
                                        tr class="ligne-bloquee" {
                                            th scope="row" { (s.nom) span class="secondaire" { (s.matricule) } }
                                            td colspan="6" { span class="pastille etat-bloquee" { span class="pastille__picto" aria-hidden="true" { "✕" } "Calcul refusé" } " voir l'anomalie ci-dessus" }
                                            td {} td {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    let zone = html! {
        div id="zone-controle" {
            (contenu)
            (section_cloture(ctx, d, bilan, cloture, peut_cloturer))
            @if let Some((s, i)) = selection { @if let Issue::Calcule(c) = &**i { (preuves(r, s, c, choix.deplier.as_deref())) } }
        }
    };
    page("Contrôle de la paie", ctx, &bandeau, &zone)
}
