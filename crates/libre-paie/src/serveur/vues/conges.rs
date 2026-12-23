//! Écrans 08 et 09 : congés du dossier et d'un salarié. Affichage seul : les compteurs, les
//! décomptes et les états viennent de `paie-conges` (par la bordure `serveur::conges`).

use maud::{Html as Markup, html};
use paie_conges::UniteJours;
use paie_conges::demande::Etat;
use paie_referentiel::time::Date;

use super::{Bandeau, Contexte, Miette, page, sous_titre_dossier, url_dossier, url_salarie};
use crate::serveur::conges::{
    self, LigneCompteur, compteurs, libelle_etat, libelle_geste, libelle_mouvement, libelle_role,
    type_fr,
};
use crate::serveur::depot::{
    CompteConges, DemandeConge, Dossier, OrigineRemuneration, ParametrageConges, Salarie,
};
use crate::serveur::format;

/// Ce que la session peut faire (calculé par le handler avec `Session::peut`).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Droits {
    /// Saisir une demande.
    pub(crate) demander: bool,
    /// Décider en qualité d'employeur (ou de manager).
    pub(crate) employeur: bool,
    /// Décider en qualité de gestionnaire.
    pub(crate) gestionnaire: bool,
    /// Annuler une demande.
    pub(crate) annuler: bool,
    /// Tenir le compte : date d'ancienneté, reprise d'une période de référence.
    pub(crate) compte: bool,
}

/// Rémunérations de la période de référence (L. 3141-24 I) et date d'ancienneté déclarée :
/// ce que le bulletin lit pour payer un congé ; formulaires de saisie pour le gestionnaire.
fn remunerations(
    ctx: &Contexte,
    d: &Dossier,
    s: &Salarie,
    c: &CompteConges,
    droits: &Droits,
) -> Markup {
    let base = url_conges_salarie(d, &s.code);
    html! {
        section class="panneau section" aria-labelledby="titre-remunerations" {
            div class="panneau__tete" { h2 id="titre-remunerations" { "Ancienneté et rémunérations de référence" } }
            div class="panneau__corps pile" {
                p class="aide" {
                    "Assiette de l'indemnité du dixième (C. trav. L. 3141-24 I) : reprise d'un ancien logiciel et brut des mois clos. "
                    "Un congé n'est payé par le bulletin que si chaque mois de sa période de référence est couvert."
                }
                dl class="fiche" {
                    dt { "Date d'ancienneté (congés d'ancienneté Syntec)" }
                    dd {
                        @match c.date_anciennete {
                            Some(x) => { (format::date(x)) }
                            None => { span class="pastille pastille--attention" { "⚠ non déclarée" } " : la clôture de mai refusera l'acquisition de mai (échec fermé) ; la déclarer ensuite la relance" }
                        }
                    }
                }
                @if c.remunerations.is_empty() {
                    p class="etat-vide" { "Aucune rémunération de référence. Saisissez la reprise de la période en cours ou précédente." }
                } @else {
                    div class="tableau-cadre" {
                        table class="grille grille--compacte" {
                            caption { "Par période de référence, montants en euros" }
                            thead { tr {
                                th scope="col" { "Période" }
                                th scope="col" { "Origine" }
                                th scope="col" class="num" { "Brut" }
                                th scope="col" class="num" { "Arrêts non professionnels" }
                            } }
                            tbody {
                                @for r in &c.remunerations {
                                    tr {
                                        td { (r.exercice.0) "–" (r.exercice.0.saturating_add(1)) }
                                        td {
                                            @match &r.origine {
                                                OrigineRemuneration::Reprise { jusqu_a, motif, .. } => {
                                                    "Reprise jusqu'en " (format::periode(*jusqu_a)) " : " (motif)
                                                }
                                                OrigineRemuneration::Cloture { mois, refus: None } => {
                                                    "Clôture de " (format::periode(*mois))
                                                }
                                                OrigineRemuneration::Cloture { mois, refus: Some(m) } => {
                                                    "Clôture de " (format::periode(*mois)) " : non cumulé (" (m) ")"
                                                }
                                            }
                                        }
                                        td class="num" { (format::montant(r.brut)) }
                                        td class="num" { (format::montant(r.arrets_non_professionnels)) }
                                    }
                                }
                            }
                        }
                    }
                }
                @if droits.compte {
                    form class="formulaire" method="post" action=(format!("{base}/anciennete")) {
                        (csrf(ctx))
                        fieldset class="groupe" {
                            legend { "Date d'ancienneté" }
                            div class="champ" {
                                label for="date_anciennete" class="obligatoire" { "Ancienneté comptée depuis le" }
                                input id="date_anciennete" name="date_anciennete" type="date" required aria-describedby="aide-anciennete";
                                p class="aide" id="aide-anciennete" {
                                    "Déclarez la date déjà corrigée selon l'article 3.7 de la convention Syntec : contrats antérieurs déduits ou non selon leur fin, "
                                    "arrêts de travail de plus de six mois ininterrompus non comptés. libre-paie compte ensuite les années révolues au 1er mai "
                                    "(article 5.1, 2. : congés d'ancienneté). Non modifiable après une attribution."
                                }
                            }
                            div class="actions" { button class="bouton" type="submit" { "Enregistrer la date d'ancienneté" } }
                        }
                    }
                    form class="formulaire formulaire--large" method="post" action=(format!("{base}/reprise")) {
                        (csrf(ctx))
                        fieldset class="groupe" {
                            legend { "Reprise d'une période de référence (ancien logiciel)" }
                            p class="aide" {
                                "Séparez les jours de droit (assiette du dixième), les jours supplémentaires déjà accordés (ancienneté, fractionnement) "
                                "et les jours déjà pris : un solde seul fausserait l'indemnité. Une reprise ne s'ajoute qu'à une période vide."
                            }
                            div class="formulaire__ligne" {
                                div class="champ" {
                                    label for="exercice" class="obligatoire" { "Période commençant en" }
                                    input id="exercice" name="exercice" class="num" inputmode="numeric" required placeholder="AAAA";
                                }
                                div class="champ" {
                                    label for="jusqu_a" class="obligatoire" { "Dernier mois repris" }
                                    input id="jusqu_a" name="jusqu_a" type="month" required;
                                }
                            }
                            div class="formulaire__ligne" {
                                div class="champ" {
                                    label for="droit" class="obligatoire" { "Jours de droit" }
                                    input id="droit" name="droit" class="num" inputmode="decimal" required aria-describedby="aide-droit";
                                }
                                div class="champ" {
                                    label for="supplementaires" class="obligatoire" { "Jours supplémentaires" }
                                    input id="supplementaires" name="supplementaires" class="num" inputmode="decimal" required value="0";
                                }
                                div class="champ" {
                                    label for="pris" class="obligatoire" { "Jours déjà pris" }
                                    input id="pris" name="pris" class="num" inputmode="decimal" required value="0";
                                }
                            }
                            p class="aide" id="aide-droit" {
                                "Jours de droit : le droit des mois repris, avant ou après l'arrondi à l'entier supérieur (L. 3141-7). "
                                "Il ne peut pas être inférieur au droit légal de ces mois (L. 3141-3) : sinon la saisie est refusée, et le message donne la valeur minimale. "
                                "Un logiciel précédent qui acquiert un nombre de jours par mois déjà arrondi, ou qui tronque le total, donne une valeur trop basse, par exemple 22,88 (11 × 2,08) ou 22,91 pour 11 mois en jours ouvrés, dont le minimum est 22,9167. "
                                "Ne recopiez pas cette valeur : saisissez le minimum du message arrondi au centième supérieur, par exemple 22,92 ; toute valeur jusqu'au maximum du message est acceptée."
                            }
                            div class="champ" {
                                label for="mois_acquis" class="obligatoire" { "Mois de travail effectif ou assimilés repris" }
                                input id="mois_acquis" name="mois_acquis" class="num" inputmode="decimal" required aria-describedby="aide-mois-acquis";
                                p class="aide" id="aide-mois-acquis" {
                                    "Nombre de mois de la période jusqu'au dernier mois repris : l'arrondi et le plafond légaux portent sur toute la période, reprise comprise. "
                                    "Le dernier mois repris précède la paie en cours ; les suivants s'acquièrent par la clôture."
                                }
                            }
                            div class="formulaire__ligne" {
                                div class="champ" {
                                    label for="remuneration" class="obligatoire" { "Rémunération brute de la période (€)" }
                                    input id="remuneration" name="remuneration" class="num" inputmode="decimal" required;
                                }
                                div class="champ" {
                                    label for="arrets_non_professionnels" class="obligatoire" { "Dont arrêts non professionnels (€)" }
                                    input id="arrets_non_professionnels" name="arrets_non_professionnels" class="num" inputmode="decimal" required value="0";
                                }
                            }
                            div class="champ" {
                                label for="motif" class="obligatoire" { "Motif" }
                                input id="motif" name="motif" required placeholder="Reprise du logiciel précédent";
                            }
                            div class="actions" { button class="bouton" type="submit" { "Enregistrer la reprise" } }
                        }
                    }
                }
            }
        }
    }
}

/// `AAAA-MM`, la valeur d'un champ `month`.
fn mois_iso(p: paie_types::Periode) -> String {
    format!("{:04}-{:02}", p.annee(), p.mois())
}

/// Mois dont la clôture a refusé l'acquisition : alerte et formulaires de régularisation pour
/// ceux qui sont ouverts, historique des régularisations. Rien n'est calculé ici : les parts sont
/// saisies, les jours viennent de `paie-conges`.
fn refus_acquisition(
    ctx: &Contexte,
    d: &Dossier,
    s: &Salarie,
    c: &CompteConges,
    droits: &Droits,
) -> Markup {
    let base = url_conges_salarie(d, &s.code);
    let regularises: Vec<_> = c
        .acquisitions_refusees
        .iter()
        .filter_map(|r| r.regularisation.as_ref().map(|g| (r, g)))
        .collect();
    html! {
        @for r in c.refus_ouverts() {
            div class="alerte alerte--bloquante" role="alert" {
                p class="alerte__titre" {
                    "Compteur incomplet pour la période " (r.exercice.0) "–" (r.exercice.0.saturating_add(1))
                    " : " (format::periode(r.mois)) " non acquis"
                }
                p { (r.motif) }
                p class="note" {
                    "Un congé payé pris sur cette période ne peut être ni demandé, ni validé, ni payé tant que le mois n'est pas régularisé. "
                    "Les autres périodes de référence ne sont pas bloquées."
                }
                @if let Some(x) = &r.parts {
                    p class="note" {
                        "Parts établies par la clôture : " (format::quantite(&x.travail_effectif)) " mois de travail effectif. "
                        "Le refus vient d'ailleurs (voir le motif) : une fois la cause corrigée, relancez l'acquisition."
                    }
                }
            }
            @if droits.compte {
                @let id = mois_iso(r.mois);
                form class="formulaire formulaire--large" method="post" action=(format!("{base}/regularisation")) {
                    (csrf(ctx))
                    input type="hidden" name="mois" value=(id);
                    input type="hidden" name="mode" value="declarer";
                    fieldset class="groupe" {
                        legend { "Régulariser " (format::periode(r.mois)) " : parts du mois" }
                        p class="aide" id=(format!("aide-parts-{id}")) {
                            "Part du mois de 0 à 1 (virgule décimale) : quatre semaines ou vingt-quatre jours de travail valent un mois (C. trav. L. 3141-4), "
                            "par exemple 0,75 pour trois semaines sur quatre. Les congés payés et les arrêts pour accident du travail ou maladie professionnelle "
                            "comptent en travail effectif (L. 3141-5) ; un arrêt non professionnel acquiert deux jours par mois au plus (L. 3141-5-1), "
                            "et la part avec maintien de salaire conventionnel compte comme du travail (convention Syntec, art. 5.5). "
                            "Saisissez 0 partout pour un mois sans aucun droit. libre-paie calcule les jours."
                        }
                        div class="formulaire__ligne" {
                            div class="champ" {
                                label for=(format!("travail-{id}")) class="obligatoire" { "Travail effectif ou assimilé" }
                                input id=(format!("travail-{id}")) name="travail_effectif" class="num" inputmode="decimal" required aria-describedby=(format!("aide-parts-{id}"));
                            }
                            div class="champ" {
                                label for=(format!("arret-{id}")) class="obligatoire" { "Arrêt non professionnel" }
                                input id=(format!("arret-{id}")) name="arret_non_professionnel" class="num" inputmode="decimal" required aria-describedby=(format!("aide-parts-{id}"));
                            }
                            div class="champ" {
                                label for=(format!("maintien-{id}")) class="obligatoire" { "Dont maintien conventionnel" }
                                input id=(format!("maintien-{id}")) name="arret_avec_maintien" class="num" inputmode="decimal" required aria-describedby=(format!("aide-parts-{id}"));
                            }
                        }
                        div class="champ" {
                            label for=(format!("motif-regul-{id}")) class="obligatoire" { "Motif" }
                            input id=(format!("motif-regul-{id}")) name="motif" required maxlength="200" placeholder="Absence du 14 au 18 : trois semaines de travail sur quatre";
                        }
                        div class="actions" { button class="bouton" type="submit" { "Régulariser " (format::periode(r.mois)) } }
                    }
                }
                @if r.parts.is_some() {
                    form class="formulaire" method="post" action=(format!("{base}/regularisation")) {
                        (csrf(ctx))
                        input type="hidden" name="mois" value=(id);
                        input type="hidden" name="mode" value="relancer";
                        fieldset class="groupe" {
                            legend { "Relancer " (format::periode(r.mois)) " avec les parts de la clôture" }
                            div class="champ" {
                                label for=(format!("motif-relance-{id}")) class="obligatoire" { "Motif" }
                                input id=(format!("motif-relance-{id}")) name="motif" required maxlength="200" placeholder="Date d'ancienneté déclarée";
                            }
                            div class="actions" { button class="bouton bouton--second" type="submit" { "Relancer l'acquisition" } }
                        }
                    }
                }
            }
        }
        @if !regularises.is_empty() {
            details class="section" {
                summary { "Mois régularisés : " (regularises.len()) }
                div class="tableau-cadre" {
                    table class="grille grille--compacte" {
                        caption { "Refus de la clôture et leur régularisation (jamais effacés)" }
                        thead { tr {
                            th scope="col" { "Mois" }
                            th scope="col" { "Refus" }
                            th scope="col" { "Régularisation" }
                            th scope="col" class="num" { "Travail effectif" }
                            th scope="col" class="num" { "Arrêt (dont maintien)" }
                            th scope="col" class="num" { "Jours" }
                        } }
                        tbody {
                            @for (r, g) in &regularises {
                                tr {
                                    th scope="row" { (format::periode(r.mois)) }
                                    td { (r.motif) }
                                    td {
                                        span class="chiffres" { (format::date(g.le)) } " : " (g.motif)
                                        " (" code { (g.par) } ")"
                                    }
                                    td class="num chiffres" { (format::quantite(&g.parts.travail_effectif)) }
                                    td class="num chiffres" {
                                        (format::quantite(&g.parts.arret_non_professionnel)) " (" (format::quantite(&g.parts.arret_avec_maintien)) ")"
                                    }
                                    td class="num chiffres" { (format::quantite(&g.jours)) }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Lien de l'écran des congés du dossier.
pub(crate) fn url_conges_dossier(d: &Dossier) -> String {
    format!("/dossiers/{}/conges", d.code)
}

/// Lien de l'écran des congés d'un salarié.
pub(crate) fn url_conges_salarie(d: &Dossier, s: &str) -> String {
    format!("/dossiers/{}/salaries/{s}/conges", d.code)
}

fn unite(p: &ParametrageConges) -> &'static str {
    match p.config.unite {
        UniteJours::Ouvres => "jours ouvrés",
        UniteJours::Ouvrables => "jours ouvrables",
    }
}

fn parametrage(p: &ParametrageConges, aujourdhui: Date) -> Markup {
    let reference = conges::periode_de_reference(p, aujourdhui).ok();
    let annees: Vec<String> = p.annees_calendrier.iter().map(i32::to_string).collect();
    html! {
        dl class="fiche" {
            dt { "Unité" } dd { (unite(p)) }
            dt { "Période de référence en cours" }
            dd {
                @match reference {
                    Some((du, au)) => { "du " (format::date(du)) " au " (format::date(au)) }
                    None => { "illisible" }
                }
            }
            dt { "Solde insuffisant" }
            dd {
                (match p.config.politique_solde {
                    paie_conges::PolitiqueSolde::Signaler => "accepté et signalé au décideur",
                    paie_conges::PolitiqueSolde::Bloquer => "demande refusée",
                })
            }
            dt { "Convention Syntec" } dd { (if p.config.convention_syntec { "oui (IDCC 1486)" } else { "non" }) }
            dt { "Jours fériés chômés déclarés" }
            dd { (p.feries_chomes.len()) " jours, années " (annees.join(", ")) ". Une demande hors de ces années est refusée." }
        }
    }
}

fn en_attente(c: &CompteConges) -> usize {
    c.demandes
        .iter()
        .filter(|d| {
            matches!(
                d.demande.etat,
                Etat::EnAttenteManager | Etat::EnAttenteGestionnaire
            )
        })
        .count()
}

/// Écran 08 : congés du dossier.
pub(crate) fn vue_dossier(
    ctx: &Contexte,
    d: &Dossier,
    p: Option<&ParametrageConges>,
    lignes: &[(Salarie, CompteConges)],
    aujourdhui: Date,
) -> Markup {
    let bandeau = Bandeau {
        fil: vec![
            ("Dossiers".to_owned(), Some("/".to_owned())),
            (d.raison_sociale.clone(), Some(url_dossier(d))),
            ("Congés".to_owned(), None),
        ],
        titre: "Congés du dossier".to_owned(),
        sous_titre: Some(sous_titre_dossier(d)),
        ..Bandeau::default()
    };
    let contenu = html! {
        @match p {
            None => {
                div class="alerte alerte--bloquante" role="alert" {
                    p class="alerte__titre" { "Paramétrage des congés non saisi" }
                    p { "Unité, période de référence et calendrier des jours fériés chômés : sans eux, ni compteur ni demande." }
                }
            }
            Some(p) => {
                section class="panneau section" aria-labelledby="titre-parametrage-conges" {
                    h2 id="titre-parametrage-conges" { "Paramétrage du dossier" }
                    div class="panneau__corps" { (parametrage(p, aujourdhui)) }
                }
                section class="section" aria-labelledby="titre-compteurs" {
                    h2 id="titre-compteurs" { "Compteurs de congés payés" }
                    div class="tableau-cadre" {
                        table class="grille" {
                            caption { "Disponible au " (format::date(aujourdhui)) ", en " (unite(p)) }
                            thead {
                                tr {
                                    th scope="col" { "Salarié" }
                                    th scope="col" class="num" { "Disponible" }
                                    th scope="col" { "Périodes de référence (acquis / pris / solde)" }
                                    th scope="col" class="num" { "Demandes en attente" }
                                    th scope="col" { "Compteur" }
                                }
                            }
                            tbody {
                                @for (s, c) in lignes {
                                    tr {
                                        th scope="row" { a href=(url_conges_salarie(d, &s.code)) { (s.nom) } }
                                        @match compteurs(c, p, aujourdhui) {
                                            Ok((v, disponible)) => {
                                                td class="num chiffres" { (disponible) }
                                                td {
                                                    @if v.is_empty() { span class="secondaire" { "aucun mouvement" } }
                                                    @for l in &v {
                                                        span class="chiffres" {
                                                            (format::date(l.du)) "–" (format::date(l.au)) " : "
                                                            (l.acquis) " / " (l.pris) " / " (l.solde)
                                                        }
                                                        br;
                                                    }
                                                }
                                            }
                                            Err(e) => {
                                                td class="num" { "—" }
                                                td { "illisible : " (e.to_string()) }
                                            }
                                        }
                                        td class="num" { (en_attente(c)) }
                                        td {
                                            @if c.incomplet() {
                                                span class="pastille etat-bloquee" { span class="pastille__picto" aria-hidden="true" { "✕" } "Incomplet" }
                                            } @else {
                                                span class="pastille etat-calculee" { span class="pastille__picto" aria-hidden="true" { "∑" } "À jour" }
                                            }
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
    page("Congés du dossier", ctx, &bandeau, &contenu)
}

fn table_compteurs(p: &ParametrageConges, lignes: &[LigneCompteur]) -> Markup {
    html! {
        div class="tableau-cadre" {
            table class="grille" {
                caption { "Compteurs par période de référence, en " (unite(p)) }
                thead {
                    tr {
                        th scope="col" { "Période de référence" }
                        th scope="col" class="num" { "Acquis" }
                        th scope="col" class="num" { "Pris" }
                        th scope="col" class="num" { "Solde" }
                        th scope="col" { "À prendre avant le" }
                    }
                }
                tbody {
                    @for l in lignes {
                        tr {
                            th scope="row" { "du " (format::date(l.du)) " au " (format::date(l.au)) }
                            td class="num chiffres" { (l.acquis) }
                            td class="num chiffres" { (l.pris) }
                            td class="num chiffres" { (l.solde) }
                            td class="chiffres" { (format::date(l.echeance)) }
                        }
                    }
                }
            }
        }
    }
}

fn csrf(ctx: &Contexte) -> Markup {
    html! { input type="hidden" name="_csrf" value=(ctx.csrf); }
}

fn actions(
    ctx: &Contexte,
    d: &Dossier,
    s: &Salarie,
    dem: &DemandeConge,
    droits: &Droits,
) -> Markup {
    let id = dem.demande.id;
    let base = format!("{}/demandes/{id}", url_conges_salarie(d, &s.code));
    let refus = |qui: &str, libelle: &str| {
        let champ = format!("motif-{qui}-{id}");
        html! {
            form method="post" action=(format!("{base}/refuser-{qui}")) class="filtres" {
                (csrf(ctx))
                div class="champ" {
                    label for=(champ) { "Motif du refus" }
                    input id=(champ) name="motif" type="text" required maxlength="200";
                }
                button class="bouton bouton--second bouton--petit" type="submit" { (libelle) }
            }
        }
    };
    let valider = |chemin: &str, libelle: &str| {
        html! {
            form method="post" action=(format!("{base}/{chemin}")) {
                (csrf(ctx))
                button class="bouton bouton--petit" type="submit" { (libelle) }
            }
        }
    };
    html! {
        @match dem.demande.etat {
            Etat::EnAttenteManager if droits.employeur => {
                (valider("valider-employeur", "Valider (employeur)"))
                (refus("employeur", "Refuser (employeur)"))
            }
            Etat::EnAttenteGestionnaire if droits.gestionnaire => {
                (valider("valider-gestionnaire", "Valider (gestionnaire)"))
                (refus("gestionnaire", "Refuser (gestionnaire)"))
            }
            _ => {}
        }
        @if droits.annuler && matches!(dem.demande.etat, Etat::EnAttenteManager | Etat::EnAttenteGestionnaire | Etat::Validee) {
            form method="post" action=(format!("{base}/annuler")) {
                (csrf(ctx))
                button class="bouton bouton--second bouton--petit" type="submit" { "Annuler la demande" }
            }
        }
    }
}

fn formulaire(ctx: &Contexte, d: &Dossier, s: &Salarie) -> Markup {
    html! {
        section class="panneau section" aria-labelledby="titre-nouvelle-demande" {
            h2 id="titre-nouvelle-demande" { "Nouvelle demande" }
            div class="panneau__corps" {
                form method="post" action=(format!("{}/demandes", url_conges_salarie(d, &s.code))) class="filtres" {
                    (csrf(ctx))
                    div class="champ" {
                        label for="type_conge" { "Type" }
                        select id="type_conge" name="type_conge" {
                            option value="conges_payes" { "Congés payés" }
                            option value="conge_sans_solde" { "Congé sans solde" }
                            option value="evenement_familial" { "Événement familial" }
                        }
                    }
                    div class="champ" {
                        label for="du" { "Premier jour" }
                        input id="du" name="du" type="date" required;
                    }
                    div class="champ champ--case" {
                        label for="demi_debut" { "Premier jour : après-midi seulement" }
                        input id="demi_debut" name="demi_debut" type="checkbox";
                    }
                    div class="champ" {
                        label for="au" { "Dernier jour" }
                        input id="au" name="au" type="date" required;
                    }
                    div class="champ champ--case" {
                        label for="demi_fin" { "Dernier jour : matin seulement" }
                        input id="demi_fin" name="demi_fin" type="checkbox";
                    }
                    button class="bouton" type="submit" { "Envoyer la demande" }
                }
                p class="note" {
                    "Le nombre de jours est décompté par libre-paie (jours du dossier, fériés chômés exclus). "
                    "La demande part chez l'employeur, puis chez le gestionnaire ; la prise n'est inscrite au compteur "
                    "qu'à la validation du gestionnaire."
                }
            }
        }
    }
}

fn demandes(ctx: &Contexte, d: &Dossier, s: &Salarie, c: &CompteConges, droits: &Droits) -> Markup {
    html! {
        section class="section" aria-labelledby="titre-demandes" {
            h2 id="titre-demandes" { "Demandes" }
            @if c.demandes.is_empty() {
                p class="vide" { "Aucune demande." }
            } @else {
                div class="tableau-cadre" {
                    table class="grille" {
                        caption { (c.demandes.len()) " demande" (if c.demandes.len() > 1 { "s" } else { "" }) }
                        thead {
                            tr {
                                th scope="col" { "N°" }
                                th scope="col" { "Type" }
                                th scope="col" { "Période" }
                                th scope="col" class="num" { "Jours" }
                                th scope="col" { "État" }
                                th scope="col" { "Historique" }
                                th scope="col" { "Actions" }
                            }
                        }
                        tbody {
                            @for dem in c.demandes.iter().rev() {
                                tr {
                                    th scope="row" class="num" { (dem.demande.id) }
                                    td { (type_fr(dem.demande.type_conge)) }
                                    td class="chiffres" {
                                        (format::date(dem.demande.periode.debut))
                                        @if dem.demande.periode.demi_debut { " (après-midi)" }
                                        " – " (format::date(dem.demande.periode.fin))
                                        @if dem.demande.periode.demi_fin { " (matin)" }
                                    }
                                    td class="num chiffres" { (conges::jours(&dem.demande.jours)) }
                                    td { span class=(classe_etat(&dem.demande.etat)) { (libelle_etat(&dem.demande.etat)) } }
                                    td {
                                        details {
                                            summary { (dem.historique.len()) " étape" (if dem.historique.len() > 1 { "s" } else { "" }) }
                                            ol {
                                                @for h in &dem.historique {
                                                    li {
                                                        span class="chiffres" { (format::date(h.date)) } " : " (libelle_geste(h.geste))
                                                        " (" (libelle_role(h.role)) ", " code { (h.utilisateur) } ")"
                                                        @if let Some(a) = &h.avertissement { br; span class="secondaire" { "⚠ " (a) } }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    td { (actions(ctx, d, s, dem, droits)) }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn journal(p: &ParametrageConges, c: &CompteConges) -> Markup {
    html! {
        details class="section" {
            summary { "Journal du compteur : " (c.journal.mouvements().len()) " mouvements" }
            div class="tableau-cadre" {
                table class="grille" {
                    caption { "Mouvements, dans l'ordre d'inscription, en " (unite(p)) }
                    thead {
                        tr {
                            th scope="col" { "Date" }
                            th scope="col" { "Période de référence" }
                            th scope="col" { "Mouvement" }
                            th scope="col" class="num" { "Jours" }
                        }
                    }
                    tbody {
                        @for m in c.journal.mouvements() {
                            tr {
                                th scope="row" class="chiffres" { (format::date(m.date)) }
                                td class="chiffres" {
                                    @match (p.config.debut_exercice(m.exercice), p.config.fin_exercice(m.exercice)) {
                                        (Ok(du), Ok(au)) => { (format::date(du)) "–" (format::date(au)) }
                                        _ => { (m.exercice.0) }
                                    }
                                }
                                td { (libelle_mouvement(m.nature, &m.source)) }
                                td class="num chiffres" { (format::quantite(&m.jours)) }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Écran 09 : congés d'un salarié.
#[allow(clippy::too_many_arguments)]
pub(crate) fn vue_salarie(
    ctx: &Contexte,
    d: &Dossier,
    s: &Salarie,
    donnees: Option<(&ParametrageConges, &CompteConges)>,
    aujourdhui: Date,
    droits: &Droits,
    refus: Option<&str>,
) -> Markup {
    let fil: Vec<Miette> = vec![
        ("Dossiers".to_owned(), Some("/".to_owned())),
        (d.raison_sociale.clone(), Some(url_dossier(d))),
        ("Congés".to_owned(), Some(url_conges_dossier(d))),
        (s.nom.clone(), None),
    ];
    let bandeau = Bandeau {
        fil,
        titre: format!("Congés de {}", s.nom),
        sous_titre: Some(sous_titre_dossier(d)),
        actions: Some(html! {
            a class="bouton bouton--second" href=(url_salarie(d, &s.code)) { "Fiche du salarié" }
        }),
        ..Bandeau::default()
    };
    let contenu = html! {
        @if let Some(m) = refus {
            div class="alerte alerte--bloquante" role="alert" {
                p class="alerte__titre" { "Action refusée, rien n'a été enregistré" }
                p { (m) }
            }
        }
        @match donnees {
            None => {
                div class="alerte alerte--bloquante" role="alert" {
                    p class="alerte__titre" { "Paramétrage des congés non saisi" }
                    p { "Sans unité, période de référence ni calendrier des fériés, ni compteur ni demande." }
                }
            }
            Some((p, c)) => {
                (refus_acquisition(ctx, d, s, c, droits))
                section class="section" aria-labelledby="titre-compteurs-salarie" {
                    h2 id="titre-compteurs-salarie" { "Compteurs" }
                    @match compteurs(c, p, aujourdhui) {
                        Ok((lignes, disponible)) => {
                            p {
                                "Disponible au " (format::date(aujourdhui)) " : "
                                strong class="chiffres" { (disponible) " " (unite(p)) }
                                " (périodes dont l'échéance n'est pas passée, mouvements datés jusqu'à ce jour)."
                            }
                            @if lignes.is_empty() { p class="vide" { "Aucun mouvement." } }
                            @else { (table_compteurs(p, &lignes)) }
                        }
                        Err(e) => {
                            div class="alerte alerte--bloquante" role="alert" {
                                p class="alerte__titre" { "Compteur illisible" }
                                p { (e.to_string()) }
                            }
                        }
                    }
                    (journal(p, c))
                }
                (remunerations(ctx, d, s, c, droits))
                (demandes(ctx, d, s, c, droits))
                @if droits.demander { (formulaire(ctx, d, s)) }
            }
        }
    };
    page(&format!("Congés de {}", s.nom), ctx, &bandeau, &contenu)
}

/// Classes de la pastille de l'état d'une demande (le texte vient de `libelle_etat`).
fn classe_etat(e: &Etat) -> &'static str {
    match e {
        Etat::Validee => "pastille pastille--ok",
        Etat::EnAttenteManager | Etat::EnAttenteGestionnaire => "pastille pastille--attention",
        Etat::Refusee { .. } => "pastille pastille--erreur",
        _ => "pastille etat-preparer",
    }
}
