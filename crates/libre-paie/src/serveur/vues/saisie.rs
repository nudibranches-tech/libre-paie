//! Formulaires de saisie : dossier employeur, établissement, salarié et contrat Syntec.
//!
//! La validation est faite par le serveur (`saisie.rs`) ; le formulaire renvoyé après un refus
//! garde les valeurs saisies (échappées par Maud) et place chaque erreur sous son champ, avec un
//! récapitulatif en tête qui renvoie vers les champs. Aucun choix n'est présélectionné : un choix
//! obligatoire laissé vide est une erreur, jamais une valeur par défaut.
//!
//! Les formulaires sont envoyés sans htmx (`hx-boost="false"`) : la réponse d'un refus (422)
//! remplace la page, comme un formulaire HTML ordinaire. Chaque formulaire porte le jeton CSRF.
//!
//! Classes sémantiques (la feuille de style les habille) : `formulaire`, `formulaire__groupe`,
//! `formulaire__actions`, `champ`, `champ__aide`, `champ__erreur`, `choix`, `choix__option`.

use maud::{Html as Markup, html};

use super::{Bandeau, Contexte, page, url_dossier, url_salarie};
use crate::serveur::depot::{Dossier, Etablissement, Salarie};
use crate::serveur::format;
use crate::serveur::saisie::{CUMULS, Champs, Erreurs, GARANTIES_PSC};

/// Libellé d'un champ, pour le récapitulatif des erreurs.
fn libelle(nom: &str) -> &str {
    LIBELLES
        .iter()
        .chain(super::declaratif::LIBELLES.iter())
        .find(|(k, _)| *k == nom)
        .map_or(nom, |(_, l)| l)
}

const LIBELLES: &[(&str, &str)] = &[
    ("raison_sociale", "Raison sociale"),
    ("siren", "SIREN"),
    ("adresse", "Adresse du siège"),
    ("periode", "Période de paie en cours"),
    ("categorie_effectif", "Effectif (FNAL, RGDU)"),
    ("categorie_effectif_hs", "Effectif (heures supplémentaires)"),
    ("regularisation_rgdu", "Régularisation de la RGDU"),
    (
        "assujetti_forfait_social",
        "Forfait social sur la prévoyance",
    ),
    ("categorie_prevoyance", "Catégorie de prévoyance"),
    ("reference", "Référence des contrats"),
    ("effet_debut", "Date d'effet"),
    ("cadre_couverte", "Catégorie cadre couverte"),
    ("non_cadre_couverte", "Catégorie non-cadre couverte"),
    ("siret", "SIRET"),
    ("nom", "Nom"),
    ("naf", "Code NAF"),
    ("commune", "Commune"),
    ("commune_insee", "Code INSEE de la commune"),
    ("territoire", "Territoire"),
    ("versement_mobilite", "Versement mobilité"),
    ("horaire_collectif", "Horaire collectif mensuel"),
    ("at_mp", "Taux AT/MP notifié"),
    ("at_mp_source", "Référence de la notification AT/MP"),
    ("prenoms", "Prénoms"),
    ("nir", "NIR"),
    ("matricule", "Matricule"),
    ("emploi", "Emploi"),
    ("etablissement", "Établissement"),
    ("statut", "Statut"),
    ("position", "Position"),
    ("coefficient", "Coefficient"),
    ("modalite", "Modalité Syntec"),
    ("date_debut", "Date d'entrée"),
    ("date_fin", "Date de fin"),
    ("nature_contrat", "Nature du contrat"),
    ("anciennete", "Ancienneté"),
    ("salaire_base", "Salaire de base"),
    ("temps", "Temps de travail"),
    ("heures_mensuelles", "Heures mensuelles"),
    ("temps_partiel", "Temps partiel"),
    ("heures_hebdomadaires", "Durée hebdomadaire"),
    ("proratiser_plafond", "Proratisation du plafond"),
    ("jours_annuels", "Jours du forfait"),
    ("assurance_chomage", "Assurance chômage"),
    ("contrat_court", "Contrat court"),
    ("pas", "Prélèvement à la source"),
    ("taux_pas", "Taux personnalisé"),
    ("unites_theoriques", "Unités théoriques du mois"),
    ("absence_non_remuneree", "Absence non rémunérée"),
    ("unites_hors_contrat", "Unités hors contrat"),
    ("prime_libelle", "Libellé de la prime"),
    ("prime_montant", "Montant de la prime"),
    ("versements_non_soumis", "Versements non soumis"),
    ("autres_retenues", "Autres retenues"),
    ("cumuls", "Cumuls de l'année"),
];

/// Ce qu'il faut pour rendre un champ : valeurs et erreurs du formulaire.
pub(super) struct F<'a> {
    pub(super) c: &'a Champs,
    pub(super) e: &'a Erreurs,
}

/// Attributs d'un champ de saisie.
#[derive(Clone, Copy, Default)]
pub(super) struct Attr<'a> {
    pub(super) type_: &'a str,
    pub(super) aide: Option<&'a str>,
    pub(super) facultatif: bool,
    pub(super) lecture_seule: bool,
    pub(super) mode: Option<&'a str>,
}

impl F<'_> {
    pub(super) fn erreur(&self, nom: &str) -> Markup {
        html! {
            @if let Some(m) = self.e.de(nom) {
                p class="champ__erreur" id=(format!("{nom}-erreur")) { "Erreur : " (m) }
            }
        }
    }

    pub(super) fn decrit(&self, nom: &str, aide: bool) -> Option<String> {
        let mut ids = Vec::new();
        if aide {
            ids.push(format!("{nom}-aide"));
        }
        if self.e.de(nom).is_some() {
            ids.push(format!("{nom}-erreur"));
        }
        (!ids.is_empty()).then(|| ids.join(" "))
    }

    pub(super) fn texte(&self, nom: &str, etiquette: &str, a: Attr<'_>) -> Markup {
        let type_ = if a.type_.is_empty() { "text" } else { a.type_ };
        html! {
            div class="champ" {
                label for=(nom) {
                    (etiquette)
                    @if a.facultatif { span class="champ__aide" { " (facultatif)" } }
                }
                @if let Some(aide) = a.aide { p class="champ__aide" id=(format!("{nom}-aide")) { (aide) } }
                input type=(type_) id=(nom) name=(nom) value=(self.c.valeur(nom))
                    required[!a.facultatif && !a.lecture_seule] readonly[a.lecture_seule]
                    inputmode=[a.mode] autocomplete="off"
                    aria-invalid=[self.e.de(nom).map(|_| "true")]
                    aria-describedby=[self.decrit(nom, a.aide.is_some())];
                (self.erreur(nom))
            }
        }
    }

    pub(super) fn zone(&self, nom: &str, etiquette: &str, aide: &str) -> Markup {
        html! {
            div class="champ" {
                label for=(nom) { (etiquette) }
                p class="champ__aide" id=(format!("{nom}-aide")) { (aide) }
                textarea id=(nom) name=(nom) rows="3" required
                    aria-invalid=[self.e.de(nom).map(|_| "true")]
                    aria-describedby=[self.decrit(nom, true)] { (self.c.valeur(nom)) }
                (self.erreur(nom))
            }
        }
    }

    /// Liste déroulante sans valeur présélectionnée (« — choisir — »).
    pub(super) fn liste(
        &self,
        nom: &str,
        etiquette: &str,
        options: &[(&str, &str)],
        aide: Option<&str>,
    ) -> Markup {
        let actuelle = self.c.valeur(nom);
        html! {
            div class="champ" {
                label for=(nom) { (etiquette) }
                @if let Some(aide) = aide { p class="champ__aide" id=(format!("{nom}-aide")) { (aide) } }
                select id=(nom) name=(nom) required
                    aria-invalid=[self.e.de(nom).map(|_| "true")]
                    aria-describedby=[self.decrit(nom, aide.is_some())] {
                    option value="" selected[actuelle.is_empty()] { "— choisir —" }
                    @for (valeur, texte) in options {
                        option value=(valeur) selected[actuelle == *valeur] { (texte) }
                    }
                }
                (self.erreur(nom))
            }
        }
    }

    /// Boutons radio, aucun coché d'office.
    pub(super) fn radios(
        &self,
        nom: &str,
        legende: &str,
        options: &[(&str, &str)],
        aide: Option<&str>,
    ) -> Markup {
        let actuelle = self.c.valeur(nom);
        html! {
            fieldset class="choix" aria-describedby=[self.decrit(nom, aide.is_some())] {
                legend { (legende) }
                @if let Some(aide) = aide { p class="champ__aide" id=(format!("{nom}-aide")) { (aide) } }
                @for (valeur, texte) in options {
                    @let id = format!("{nom}-{valeur}");
                    div class="choix__option" {
                        input type="radio" id=(id) name=(nom) value=(valeur) checked[actuelle == *valeur]
                            aria-invalid=[self.e.de(nom).map(|_| "true")];
                        label for=(id) { (texte) }
                    }
                }
                (self.erreur(nom))
            }
        }
    }

    pub(super) fn oui_non(&self, nom: &str, legende: &str, aide: Option<&str>) -> Markup {
        self.radios(nom, legende, &[("oui", "Oui"), ("non", "Non")], aide)
    }
}

/// Récapitulatif des erreurs, en tête du formulaire.
pub(super) fn recapitulatif(e: &Erreurs) -> Markup {
    html! {
        @if !e.vide() {
            div class="alerte alerte--bloquante" role="alert" tabindex="-1" id="erreurs" {
                p class="alerte__titre" {
                    "La saisie est refusée : " (e.0.len()) " point" (if e.0.len() > 1 { "s" } else { "" }) " à corriger."
                }
                ul {
                    @for (champ, message) in &e.0 {
                        li {
                            @if champ.is_empty() { (message) }
                            @else { a href=(format!("#{champ}")) { (libelle(champ)) } " : " (message) }
                        }
                    }
                }
            }
        }
    }
}

/// Jeton CSRF de la session, dans chaque formulaire `POST`.
pub(super) fn jeton(csrf: &str) -> Markup {
    html! { input type="hidden" name="_csrf" value=(csrf); }
}

// ---------- Dossier ----------

/// Formulaire de création (`existant` absent) ou de modification d'un dossier.
pub(crate) fn dossier(
    ctx: &Contexte,
    existant: Option<&Dossier>,
    c: &Champs,
    e: &Erreurs,
) -> Markup {
    let f = F { c, e };
    let (titre, action, retour) = match existant {
        Some(d) => (
            format!("Modifier le dossier {}", d.raison_sociale),
            format!("{}/modifier", url_dossier(d)),
            url_dossier(d),
        ),
        None => (
            "Nouveau dossier employeur".to_owned(),
            "/dossiers".to_owned(),
            "/".to_owned(),
        ),
    };
    let mut fil = vec![("Dossiers".to_owned(), Some("/".to_owned()))];
    if let Some(d) = existant {
        fil.push((d.raison_sociale.clone(), Some(url_dossier(d))));
    }
    fil.push((
        if existant.is_some() {
            "Modifier"
        } else {
            "Nouveau dossier"
        }
        .to_owned(),
        None,
    ));
    let bandeau = Bandeau {
        fil,
        titre: titre.clone(),
        sous_titre: Some("Convention collective Syntec (IDCC 1486)".to_owned()),
        ..Bandeau::default()
    };
    let contenu = html! {
        (recapitulatif(e))
        form class="formulaire section" method="post" action=(action) hx-boost="false" novalidate {
            (jeton(&ctx.csrf))
            fieldset class="formulaire__groupe panneau" {
                legend { "Employeur" }
                (f.texte("raison_sociale", "Raison sociale", Attr::default()))
                (f.texte("siren", "SIREN", Attr {
                    aide: Some(if existant.is_some() { "Le SIREN ne se modifie pas." } else { "9 chiffres ; la clé de contrôle est vérifiée. N'utilisez que des données fictives en démonstration." }),
                    lecture_seule: existant.is_some(),
                    mode: Some("numeric"),
                    ..Attr::default()
                }))
                (f.zone("adresse", "Adresse du siège", "Une à quatre lignes."))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Paie" }
                (f.texte("periode", "Période de paie en cours", Attr {
                    type_: "month",
                    aide: Some("Mois AAAA-MM. Changer de période remet la saisie du mois de chaque salarié « à confirmer »."),
                    ..Attr::default()
                }))
                (f.liste("categorie_effectif", "Effectif pour le FNAL et la RGDU",
                    &[("moins_de_50", "Moins de 50 salariés"), ("50_et_plus", "50 salariés et plus")],
                    Some("Effectif calculé hors de libre-paie (article L. 130-1 du Code de la sécurité sociale).")))
                (f.liste("categorie_effectif_hs", "Effectif pour la déduction des heures supplémentaires",
                    &[("moins_de_20", "Moins de 20 salariés"), ("20_et_plus", "20 salariés et plus")], None))
                (f.oui_non("assujetti_forfait_social", "Redevable du forfait social sur la prévoyance ?",
                    Some("Employeur d'au moins onze salariés (article L. 137-15 du Code de la sécurité sociale). Effectif calculé hors de libre-paie.")))
                (f.liste("regularisation_rgdu", "Régularisation de la RGDU",
                    &[("progressive", "Progressive, à chaque paie"), ("annuelle", "Annuelle")],
                    Some("Choix de l'employeur (article D. 241-9 du Code de la sécurité sociale).")))
            }
            div class="formulaire__actions" {
                button class="bouton" type="submit" { (if existant.is_some() { "Enregistrer" } else { "Créer le dossier" }) }
                a class="bouton bouton--second" href=(retour) { "Annuler" }
            }
        }
    };
    page(&titre, ctx, &bandeau, &contenu)
}

// ---------- Établissement ----------

/// Formulaire d'un établissement du dossier `d`.
pub(crate) fn etablissement(
    ctx: &Contexte,
    d: &Dossier,
    existant: Option<&Etablissement>,
    territoires: &[String],
    c: &Champs,
    e: &Erreurs,
) -> Markup {
    let f = F { c, e };
    let (titre, action) = match existant {
        Some(x) => (
            format!("Modifier l'établissement {}", x.nom),
            format!("{}/etablissements/{}/modifier", url_dossier(d), x.code),
        ),
        None => (
            "Nouvel établissement".to_owned(),
            format!("{}/etablissements", url_dossier(d)),
        ),
    };
    let bandeau = Bandeau {
        fil: vec![
            ("Dossiers".to_owned(), Some("/".to_owned())),
            (d.raison_sociale.clone(), Some(url_dossier(d))),
            (titre.clone(), None),
        ],
        titre: titre.clone(),
        sous_titre: Some(format!(
            "{}, SIREN {}",
            d.raison_sociale,
            format::siren_siret(&d.siren)
        )),
        ..Bandeau::default()
    };
    let options: Vec<(&str, &str)> = territoires
        .iter()
        .map(|t| (t.as_str(), t.as_str()))
        .collect();
    let contenu = html! {
        (recapitulatif(e))
        form class="formulaire section" method="post" action=(action) hx-boost="false" novalidate {
            (jeton(&ctx.csrf))
            fieldset class="formulaire__groupe panneau" {
                legend { "Identification" }
                (f.texte("siret", "SIRET", Attr {
                    aide: Some(if existant.is_some() { "Le SIRET ne se modifie pas." } else { "14 chiffres, commençant par le SIREN du dossier ; la clé de contrôle est vérifiée." }),
                    lecture_seule: existant.is_some(),
                    mode: Some("numeric"),
                    ..Attr::default()
                }))
                (f.texte("nom", "Nom de l'établissement", Attr::default()))
                (f.texte("naf", "Code NAF", Attr { aide: Some("Par exemple 6202A."), ..Attr::default() }))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Lieu et paramètres de paie" }
                (f.texte("commune", "Commune (affichée)", Attr::default()))
                (f.texte("commune_insee", "Code INSEE de la commune", Attr {
                    aide: Some("Code de la commune ou de l'arrondissement (75108 pour Paris 8e) : il désigne le taux du versement mobilité dans le référentiel. Une commune absente du référentiel fait refuser le calcul."),
                    ..Attr::default()
                }))
                (f.liste("territoire", "Territoire du prélèvement à la source", &options,
                    Some("Territoires connus du référentiel (grille du taux non personnalisé).")))
                (f.oui_non("versement_mobilite", "Assujetti au versement mobilité (11 salariés et plus) ?", None))
                (f.texte("horaire_collectif", "Horaire collectif mensuel, en heures", Attr {
                    aide: Some("Laisser vide s'il n'existe pas d'horaire collectif ni de durée conventionnelle : la durée légale s'applique."),
                    facultatif: true,
                    mode: Some("decimal"),
                    ..Attr::default()
                }))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Taux AT/MP notifié" }
                p class="champ__aide" {
                    "Le taux vient de la notification de la caisse. Sans taux, le calcul des salariés de cet établissement est refusé : jamais de valeur par défaut."
                }
                (f.texte("at_mp", "Taux AT/MP, en pourcentage", Attr {
                    aide: Some("Par exemple 0,90 pour 0,90 %."),
                    facultatif: true,
                    mode: Some("decimal"),
                    ..Attr::default()
                }))
                (f.texte("at_mp_source", "Référence de la notification", Attr { facultatif: true, ..Attr::default() }))
            }
            div class="formulaire__actions" {
                button class="bouton" type="submit" { (if existant.is_some() { "Enregistrer" } else { "Ajouter l'établissement" }) }
                a class="bouton bouton--second" href=(url_dossier(d)) { "Annuler" }
            }
        }
    };
    page(&titre, ctx, &bandeau, &contenu)
}

// ---------- Salarié ----------

/// Formulaire d'un salarié du dossier `d` (création avec l'identité, ou modification de la fiche).
pub(crate) fn salarie(
    ctx: &Contexte,
    d: &Dossier,
    existant: Option<&Salarie>,
    c: &Champs,
    e: &Erreurs,
) -> Markup {
    let f = F { c, e };
    let (titre, action, retour) = match existant {
        Some(s) => (
            format!("Modifier la fiche de {}", s.nom),
            format!("{}/modifier", url_salarie(d, &s.code)),
            url_salarie(d, &s.code),
        ),
        None => (
            "Nouveau salarié".to_owned(),
            format!("{}/salaries", url_dossier(d)),
            url_dossier(d),
        ),
    };
    let bandeau = Bandeau {
        fil: vec![
            ("Dossiers".to_owned(), Some("/".to_owned())),
            (d.raison_sociale.clone(), Some(url_dossier(d))),
            (titre.clone(), None),
        ],
        titre: titre.clone(),
        sous_titre: Some(format!("Paie de {}", format::periode(d.periode))),
        ..Bandeau::default()
    };
    let etablissements: Vec<(&str, &str)> = d
        .etablissements
        .iter()
        .filter(|x| x.paie.is_some())
        .map(|x| (x.code.as_str(), x.nom.as_str()))
        .collect();
    let num = |aide: &'static str| Attr {
        aide: Some(aide),
        mode: Some("decimal"),
        ..Attr::default()
    };
    let facultatif = |aide: &'static str| Attr {
        aide: Some(aide),
        facultatif: true,
        mode: Some("decimal"),
        ..Attr::default()
    };
    let contenu = html! {
        (recapitulatif(e))
        @if etablissements.is_empty() {
            div class="alerte alerte--bloquante" role="alert" {
                p { "Ajoutez d'abord un établissement au dossier : tout salarié y est affecté." }
            }
        }
        form class="formulaire section" method="post" action=(action) hx-boost="false" novalidate {
            (jeton(&ctx.csrf))
            @if let Some(s) = existant {
                section class="formulaire__groupe panneau" aria-labelledby="titre-identite" {
                    h2 id="titre-identite" { "Identité" }
                    p { strong { (s.nom) } }
                    p class="champ__aide" { "Nom, prénoms et NIR sont chiffrés et ne se modifient pas ici." }
                }
            } @else {
                fieldset class="formulaire__groupe panneau" {
                    legend { "Identité" }
                    p class="champ__aide" { "Chiffrés avec la clé du dossier dans le stockage PostgreSQL. N'utilisez que des données fictives en démonstration." }
                    (f.texte("nom", "Nom de famille", Attr::default()))
                    (f.texte("prenoms", "Prénoms", Attr::default()))
                    (f.texte("nir", "NIR (numéro de sécurité sociale)", Attr {
                        aide: Some("15 caractères, clé comprise ; la clé de contrôle est vérifiée."),
                        ..Attr::default()
                    }))
                }
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Emploi et classification Syntec" }
                (f.texte("matricule", "Matricule", Attr { aide: Some("Lettres, chiffres, tiret ; unique dans le dossier."), ..Attr::default() }))
                (f.texte("emploi", "Emploi occupé", Attr::default()))
                (f.liste("etablissement", "Établissement d'affectation", &etablissements, None))
                (f.radios("statut", "Statut", &[("etam", "ETAM (employés, techniciens, agents de maîtrise)"), ("ingenieur_cadre", "Ingénieur ou cadre (IC)")], None))
                (f.radios("categorie_prevoyance", "Catégorie de prévoyance et de frais de santé", &[("cadre", "Cadre ou assimilé"), ("non_cadre", "Non-cadre")],
                    Some("Catégorie objective du contrat de prévoyance (ANI du 17/11/2017). Un ingénieur ou cadre Syntec est cadre.")))
                (f.texte("position", "Position", Attr { aide: Some("Par exemple 2.1."), mode: Some("decimal"), ..Attr::default() }))
                (f.texte("coefficient", "Coefficient", Attr { mode: Some("numeric"), ..Attr::default() }))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Contrat de travail" }
                (f.texte("date_debut", "Date d'entrée", Attr { type_: "date", ..Attr::default() }))
                (f.radios("nature_contrat", "Nature du contrat", &[("cdi", "Contrat à durée indéterminée (CDI)"), ("cdd", "Contrat à durée déterminée (CDD)")],
                    Some("Un CDD de trois mois au plus relève du versement santé, que le logiciel ne calcule pas encore : son bulletin est refusé.")))
                (f.texte("date_fin", "Date de fin du contrat", Attr { type_: "date", aide: Some("CDD : terme prévu au contrat (vide s'il est sans terme précis). CDI : date de sortie, si elle est connue."), facultatif: true, ..Attr::default() }))
                (f.texte("anciennete", "Ancienneté, en années révolues", Attr { aide: Some("Sert au maintien de salaire en cas d'arrêt."), mode: Some("numeric"), ..Attr::default() }))
                (f.texte("salaire_base", "Salaire de base mensuel brut, en euros", num("Pour un mois complet ; par exemple 2 500,00.")))
                (f.liste("modalite", "Modalité Syntec du temps de travail", &[("1", "1 (standard)"), ("2", "2 (réalisation de missions)"), ("3", "3 (forfait en jours)")], None))
                (f.radios("temps", "Décompte du temps de travail", &[("heures", "En heures par mois"), ("forfait_jours", "Forfait annuel en jours")], None))
                (f.texte("heures_mensuelles", "Heures mensuelles du contrat", facultatif("Décompte en heures seulement ; par exemple 130,5.")))
                (f.oui_non("temps_partiel", "Temps partiel ? (décompte en heures)", None))
                (f.texte("heures_hebdomadaires", "Durée hebdomadaire prévue au contrat, en heures", facultatif("Exigée pour un temps partiel ; par exemple 24. Quinze heures ou moins relèvent du versement santé, que le logiciel ne calcule pas encore : le bulletin est refusé.")))
                (f.oui_non("proratiser_plafond", "Proratiser le plafond de sécurité sociale ? (temps partiel)", Some("Option de l'employeur (article R. 242-2 du Code de la sécurité sociale). « Non » hors temps partiel.")))
                (f.texte("jours_annuels", "Jours du forfait annuel", facultatif("Forfait en jours seulement ; par exemple 218.")))
                (f.oui_non("assurance_chomage", "Soumis à l'assurance chômage ?", None))
                (f.oui_non("contrat_court", "Contrat de deux mois au plus, dans ses deux premiers mois ?", Some("Abattement du prélèvement à la source des contrats courts.")))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Prélèvement à la source" }
                (f.radios("pas", "Taux appliqué", &[
                    ("personnalise", "Taux personnalisé transmis par l'administration"),
                    ("grille", "Aucun taux transmis : grille du taux non personnalisé"),
                    ("option", "Option du salarié pour le taux non personnalisé"),
                ], None))
                (f.texte("taux_pas", "Taux personnalisé, en pourcentage", facultatif("Avec le choix « taux personnalisé » seulement ; par exemple 7,5.")))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Variables du mois (" (format::periode(d.periode)) ")" }
                (f.texte("unites_theoriques", "Unités théoriques du mois", num("Heures (ou jours pour un forfait) qui auraient été rémunérées sur le mois complet : dénominateur de la valorisation des absences.")))
                (f.texte("absence_non_remuneree", "Absence non rémunérée, en unités", facultatif("Laisser vide s'il n'y en a pas.")))
                (f.texte("unites_hors_contrat", "Unités hors contrat (entrée ou sortie en cours de mois)", facultatif("Laisser vide s'il n'y en a pas.")))
                (f.texte("prime_libelle", "Libellé d'une prime soumise à cotisations", Attr { aide: Some("Laisser vide s'il n'y en a pas."), facultatif: true, ..Attr::default() }))
                (f.texte("prime_montant", "Montant brut de la prime, en euros", facultatif("Avec son libellé.")))
                (f.texte("versements_non_soumis", "Versements non soumis (remboursements de frais…), en euros", facultatif("Laisser vide s'il n'y en a pas.")))
                (f.texte("autres_retenues", "Autres retenues sur le net (acomptes…), en euros", facultatif("Laisser vide s'il n'y en a pas.")))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Cumuls de l'année, arrêtés au mois précédent" }
                (f.radios("cumuls", "Cumuls", &[
                    ("nuls", "Nuls : premier bulletin de l'année civile pour ce salarié"),
                    ("saisis", "Saisis ci-dessous"),
                ], Some("Refusés « nuls » si le salarié était sous contrat avant ce mois dans la même année.")))
                @for (nom, etiquette) in CUMULS {
                    (f.texte(nom, &format!("{etiquette}, en euros"), Attr { facultatif: true, mode: Some("decimal"), ..Attr::default() }))
                }
            }
            div class="formulaire__actions" {
                button class="bouton" type="submit" disabled[etablissements.is_empty()] {
                    (if existant.is_some() { "Enregistrer" } else { "Ajouter le salarié" })
                }
                a class="bouton bouton--second" href=(retour) { "Annuler" }
            }
        }
    };
    page(&titre, ctx, &bandeau, &contenu)
}

// ---------- Protection sociale complémentaire ----------

/// Formulaire des contrats de prévoyance et de frais de santé du dossier `d`.
pub(crate) fn contrats_psc(ctx: &Contexte, d: &Dossier, c: &Champs, e: &Erreurs) -> Markup {
    let f = F { c, e };
    let titre = "Prévoyance et frais de santé".to_owned();
    let action = format!("{}/protection-sociale", url_dossier(d));
    let bandeau = Bandeau {
        fil: vec![
            ("Dossiers".to_owned(), Some("/".to_owned())),
            (d.raison_sociale.clone(), Some(url_dossier(d))),
            (titre.clone(), None),
        ],
        titre: titre.clone(),
        sous_titre: Some(d.raison_sociale.clone()),
        ..Bandeau::default()
    };
    let num = |aide: &'static str| Attr {
        aide: Some(aide),
        facultatif: true,
        mode: Some("decimal"),
        ..Attr::default()
    };
    let contenu = html! {
        (recapitulatif(e))
        p class="note" {
            "Les taux et cotisations viennent des contrats du dossier (organisme, avenant). Sans eux, le calcul des bulletins est refusé : jamais de valeur par défaut. "
            "Enregistrer les contrats remet la saisie du mois de chaque salarié « à confirmer »."
        }
        form class="formulaire section" method="post" action=(action) hx-boost="false" novalidate {
            (jeton(&ctx.csrf))
            fieldset class="formulaire__groupe panneau" {
                legend { "Contrats" }
                (f.texte("reference", "Référence des contrats (organisme, numéro, avenant)", Attr::default()))
                (f.texte("effet_debut", "Date d'effet des taux", Attr { type_: "date", ..Attr::default() }))
            }
            @for (cat, nom) in [("cadre", "Cadres et assimilés"), ("non_cadre", "Non-cadres")] {
                fieldset class="formulaire__groupe panneau" {
                    legend { (nom) }
                    (f.oui_non(&format!("{cat}_couverte"), &format!("Catégorie couverte par les contrats ? ({nom})"), None))
                    @for (g, libelle, _) in GARANTIES_PSC {
                        (f.texte(&format!("{cat}_{g}"), &format!("{libelle}, {nom}"), num("Avec « catégorie couverte » seulement.")))
                    }
                }
            }
            div class="formulaire__actions" {
                button class="bouton" type="submit" { "Enregistrer les contrats" }
                a class="bouton bouton--second" href=(url_dossier(d)) { "Annuler" }
            }
        }
    };
    page(&titre, ctx, &bandeau, &contenu)
}
