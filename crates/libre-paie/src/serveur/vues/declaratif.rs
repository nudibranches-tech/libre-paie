//! Formulaires des données déclaratives (DSN, DPAE) et du paramétrage des congés (ADR-0022).
//!
//! Mêmes règles que les autres formulaires de saisie (`saisie.rs`) : validation par le serveur,
//! aucun choix présélectionné, erreurs sous chaque champ et récapitulatif en tête, jeton CSRF,
//! envoi sans htmx. Un code de la norme se choisit dans la liste des valeurs que la norme admet
//! (rubrique citée dans l'aide) ; le texte du cahier technique n'est pas repris.

use maud::{Html as Markup, html};

use super::saisie::{Attr, F, jeton, recapitulatif};
use super::{Bandeau, Contexte, page, url_dossier, url_salarie};
use crate::serveur::declaratif::{
    AFFILIATIONS, CODES_CONTRAT, JOURS, OBJETS_CONTACT, QUOTITES, Regles,
};
use crate::serveur::depot::{Dossier, Etablissement, Salarie};
use crate::serveur::format;
use crate::serveur::saisie::{Champs, Erreurs};

/// Libellés des champs de ces formulaires, pour le récapitulatif des erreurs.
pub(crate) const LIBELLES: &[(&str, &str)] = &[
    ("emetteur_siren", "SIREN de l'émetteur"),
    ("emetteur_nic", "NIC de l'émetteur"),
    ("emetteur_raison_sociale", "Raison sociale de l'émetteur"),
    ("emetteur_voie", "Voie (émetteur)"),
    ("emetteur_code_postal", "Code postal (émetteur)"),
    ("emetteur_localite", "Localité (émetteur)"),
    ("contact_nom", "Nom du contact"),
    ("contact_mel", "Adresse électronique du contact"),
    ("contact_telephone", "Téléphone du contact"),
    ("contact_objet_dpae", "Objet du contact (DPAE)"),
    ("siege_nic", "NIC du siège"),
    ("siege_voie", "Voie (siège)"),
    ("siege_code_postal", "Code postal (siège)"),
    ("siege_localite", "Localité (siège)"),
    ("point_depot", "Point de dépôt"),
    ("type_envoi", "Type de l'envoi"),
    ("numero_ordre", "Numéro d'ordre de la déclaration"),
    ("date_versement", "Date de versement des salaires"),
    ("voie", "Voie"),
    ("code_postal", "Code postal"),
    ("localite", "Localité"),
    ("urssaf_identifiant", "SIRET de l'Urssaf"),
    ("urssaf_entite", "Entité d'affectation (Urssaf)"),
    ("urssaf_mode_paiement", "Mode de paiement (Urssaf)"),
    (
        "retraite_identifiant",
        "Identifiant de la retraite complémentaire",
    ),
    (
        "retraite_entite",
        "Entité d'affectation (retraite complémentaire)",
    ),
    (
        "retraite_mode_paiement",
        "Mode de paiement (retraite complémentaire)",
    ),
    ("prevoyance_reference", "Référence du contrat de prévoyance"),
    ("prevoyance_organisme", "Organisme de prévoyance"),
    (
        "prevoyance_delegataire",
        "Délégataire de gestion (prévoyance)",
    ),
    ("sante_reference", "Référence du contrat de frais de santé"),
    ("sante_organisme", "Organisme de frais de santé"),
    (
        "sante_delegataire",
        "Délégataire de gestion (frais de santé)",
    ),
    ("prevoyance_option", "Option (prévoyance)"),
    ("prevoyance_population", "Population (prévoyance)"),
    ("sante_option", "Option (frais de santé)"),
    ("sante_population", "Population (frais de santé)"),
    ("date_naissance", "Date de naissance"),
    ("sexe", "Sexe"),
    ("nom_usage", "Nom d'usage"),
    ("lieu_naissance", "Localité de naissance"),
    ("departement_naissance", "Département de naissance"),
    ("pays_naissance", "Pays de naissance"),
    ("libelle_pays_naissance", "Libellé du pays de naissance"),
    ("codification_ue", "Codification UE"),
    ("numero_contrat", "Numéro du contrat"),
    ("statut_conventionnel", "Statut conventionnel"),
    ("statut_categoriel", "Statut catégoriel"),
    ("pcs_ese", "Code PCS-ESE"),
    ("libelle_emploi", "Libellé de l'emploi"),
    ("nature_contrat", "Nature du contrat"),
    ("dispositif", "Dispositif de politique publique"),
    ("quotite_reference", "Quotité de référence"),
    ("quotite", "Quotité du contrat"),
    ("modalite_temps", "Modalité du temps de travail"),
    ("complement_regime", "Complément de base"),
    ("regime_maladie", "Régime maladie"),
    ("lieu_travail", "Lieu de travail"),
    ("regime_vieillesse", "Régime vieillesse"),
    ("travailleur_etranger", "Travailleur à l'étranger"),
    ("statut_emploi", "Statut d'emploi"),
    ("emplois_multiples", "Emplois multiples"),
    ("employeurs_multiples", "Employeurs multiples"),
    ("regime_at", "Régime AT"),
    ("code_risque_at", "Code risque AT"),
    ("code_regime_retraite", "Régime de retraite complémentaire"),
    ("anciennete_type", "Type d'ancienneté"),
    ("anciennete_unite", "Unité de l'ancienneté"),
    ("anciennete_valeur", "Valeur de l'ancienneté"),
    ("identifiant_taux_pas", "Identifiant du taux PAS"),
    ("heures_remunerees", "Heures rémunérées"),
    ("heure_embauche", "Heure prévisible d'embauche"),
    ("periode_essai_jours", "Période d'essai"),
    ("sante_travail", "Service de santé au travail"),
    ("unite", "Unité de décompte"),
    ("politique_solde", "Solde insuffisant"),
    ("debut_periode", "Début de la période de référence"),
    ("stipulation_fractionnement", "Fractionnement stipulé"),
    ("annees_calendrier", "Années du calendrier"),
    ("feries_chomes", "Jours fériés chômés"),
    ("jour_lundi", "Jours décomptés"),
];

/// Champ d'un code de la norme : liste des valeurs admises si la rubrique est énumérée, saisie
/// libre contrôlée par le serveur sinon.
fn code(
    f: &F<'_>,
    r: &Regles<'_>,
    nom: &str,
    rubrique: &str,
    etiquette: &str,
    aide: Option<&str>,
) -> Markup {
    code_ou_rien(f, r, nom, rubrique, etiquette, aide, false)
}

/// Comme [`code`] ; `facultatif` : vide signifie « aucun » (l'aide le dit).
fn code_ou_rien(
    f: &F<'_>,
    r: &Regles<'_>,
    nom: &str,
    rubrique: &str,
    etiquette: &str,
    aide: Option<&str>,
    facultatif: bool,
) -> Markup {
    let aide = match aide {
        Some(a) => format!("{a} Rubrique {rubrique}."),
        None => format!("Rubrique {rubrique}."),
    };
    match r.valeurs(rubrique) {
        Some(v) if facultatif => {
            let actuelle = f.c.valeur(nom);
            html! {
                div class="champ" {
                    label for=(nom) { (etiquette) span class="champ__aide" { " (facultatif)" } }
                    p class="champ__aide" id=(format!("{nom}-aide")) { (aide) }
                    select id=(nom) name=(nom)
                        aria-invalid=[f.e.de(nom).map(|_| "true")]
                        aria-describedby=[f.decrit(nom, true)] {
                        option value="" selected[actuelle.is_empty()] { "— aucun —" }
                        @for x in &v {
                            option value=(x) selected[actuelle == x] { (x) }
                        }
                    }
                    (f.erreur(nom))
                }
            }
        }
        Some(v) => {
            let options: Vec<(&str, &str)> = v.iter().map(|x| (x.as_str(), x.as_str())).collect();
            f.liste(nom, etiquette, &options, Some(&aide))
        }
        None => f.texte(
            nom,
            etiquette,
            Attr {
                aide: Some(&aide),
                facultatif,
                ..Attr::default()
            },
        ),
    }
}

fn adresse(f: &F<'_>, prefixe: &str) -> Markup {
    html! {
        (f.texte(&format!("{prefixe}voie"), "Voie", Attr { aide: Some("Numéro, extension, nature et libellé de la voie."), ..Attr::default() }))
        (f.texte(&format!("{prefixe}code_postal"), "Code postal", Attr { mode: Some("numeric"), ..Attr::default() }))
        (f.texte(&format!("{prefixe}localite"), "Localité", Attr::default()))
    }
}

fn actions(retour: &str, libelle: &str) -> Markup {
    html! {
        div class="formulaire__actions" {
            button class="bouton" type="submit" { (libelle) }
            a class="bouton bouton--second" href=(retour) { "Annuler" }
        }
    }
}

fn fil(d: &Dossier, dernier: &str) -> Vec<(String, Option<String>)> {
    vec![
        ("Dossiers".to_owned(), Some("/".to_owned())),
        (d.raison_sociale.clone(), Some(url_dossier(d))),
        (dernier.to_owned(), None),
    ]
}

/// URL du formulaire du déclarant.
pub(crate) fn url_declarant(d: &Dossier) -> String {
    format!("{}/declarations", url_dossier(d))
}

/// URL du formulaire déclaratif d'un établissement.
pub(crate) fn url_etablissement(d: &Dossier, e: &str) -> String {
    format!("{}/etablissements/{e}/declarations", url_dossier(d))
}

/// URL du formulaire déclaratif d'un salarié.
pub(crate) fn url_salarie_dsn(d: &Dossier, s: &str) -> String {
    format!("{}/declarations", url_salarie(d, s))
}

/// URL du paramétrage des congés.
pub(crate) fn url_conges(d: &Dossier) -> String {
    format!("{}/conges/parametrage", url_dossier(d))
}

/// Formulaire du déclarant : émetteur, contact, siège, envoi.
pub(crate) fn declarant(
    ctx: &Contexte,
    d: &Dossier,
    r: &Regles<'_>,
    c: &Champs,
    e: &Erreurs,
) -> Markup {
    let f = F { c, e };
    let titre = "Déclarant et envoi".to_owned();
    let bandeau = Bandeau {
        fil: fil(d, &titre),
        titre: titre.clone(),
        sous_titre: Some(format!(
            "{}, SIREN {} : données de la DSN et de la DPAE",
            d.raison_sociale,
            format::siren_siret(&d.siren)
        )),
        ..Bandeau::default()
    };
    let objets: Vec<(&str, &str)> = OBJETS_CONTACT.to_vec();
    let contenu = html! {
        (recapitulatif(e))
        div class="alerte alerte--info" {
            p class="alerte__titre" { "Imposé par libre-paie, jamais saisi" }
            p {
                "SIREN de l'entreprise (celui du dossier), logiciel et éditeur, DSN mensuelle normale en une seule fraction, en euros : ce sont les seules formes de fichier que ce serveur produit, toujours en essai."
            }
        }
        form class="formulaire section" method="post" action=(url_declarant(d)) hx-boost="false" novalidate {
            (jeton(&ctx.csrf))
            fieldset class="formulaire__groupe panneau" {
                legend { "Émetteur de l'envoi" }
                p class="champ__aide" { "L'entreprise elle-même ou le cabinet qui dépose pour elle." }
                (f.texte("emetteur_siren", "SIREN de l'émetteur", Attr { aide: Some("9 chiffres ; la clé de contrôle est vérifiée."), mode: Some("numeric"), ..Attr::default() }))
                (f.texte("emetteur_nic", "NIC de l'émetteur", Attr { aide: Some("5 chiffres : le SIRET formé avec le SIREN doit avoir une clé valide."), mode: Some("numeric"), ..Attr::default() }))
                (f.texte("emetteur_raison_sociale", "Raison sociale de l'émetteur", Attr::default()))
                (adresse(&f, "emetteur_"))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Contact" }
                (f.texte("contact_nom", "Nom et prénom du contact", Attr::default()))
                (f.texte("contact_mel", "Adresse électronique", Attr { type_: "email", ..Attr::default() }))
                (f.texte("contact_telephone", "Téléphone", Attr { type_: "tel", mode: Some("tel"), ..Attr::default() }))
                (f.liste("contact_objet_dpae", "Objet du contact dans la DPAE", &objets, Some("Rubrique S20.G00.07.004.")))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Siège de l'entreprise" }
                (f.texte("siege_nic", "NIC du siège", Attr { aide: Some("Le SIRET du siège commence par le SIREN du dossier."), mode: Some("numeric"), ..Attr::default() }))
                (adresse(&f, "siege_"))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Envoi et déclaration du mois" }
                (code(&f, r, "point_depot", "S10.G00.00.007", "Point de dépôt", None))
                (code(&f, r, "type_envoi", "S10.G00.00.008", "Type de l'envoi", None))
                (f.texte("numero_ordre", "Numéro d'ordre de la déclaration", Attr { aide: Some("Attribué par l'émetteur. Rubrique S20.G00.05.004."), mode: Some("numeric"), ..Attr::default() }))
                (f.texte("date_versement", "Date de versement des salaires du mois en cours", Attr {
                    type_: "date",
                    aide: Some("À mettre à jour à chaque mois : elle vaut pour tous les salariés du dossier. Rubrique S21.G00.50.001."),
                    ..Attr::default()
                }))
            }
            (actions(&url_dossier(d), "Enregistrer le déclarant"))
        }
    };
    page(&titre, ctx, &bandeau, &contenu)
}

/// Formulaire déclaratif d'un établissement : adresse et organismes.
pub(crate) fn etablissement(
    ctx: &Contexte,
    d: &Dossier,
    x: &Etablissement,
    r: &Regles<'_>,
    c: &Champs,
    e: &Erreurs,
) -> Markup {
    let f = F { c, e };
    let titre = format!("Déclarations de l'établissement {}", x.nom);
    let bandeau = Bandeau {
        fil: fil(d, &titre),
        titre: titre.clone(),
        sous_titre: Some(format!(
            "SIRET {} : NIC et convention collective (IDCC 1486) imposés",
            format::siren_siret(&x.siret)
        )),
        ..Bandeau::default()
    };
    let contenu = html! {
        (recapitulatif(e))
        form class="formulaire section" method="post" action=(url_etablissement(d, &x.code)) hx-boost="false" novalidate {
            (jeton(&ctx.csrf))
            fieldset class="formulaire__groupe panneau" {
                legend { "Adresse de l'établissement" }
                (adresse(&f, ""))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Urssaf" }
                (f.texte("urssaf_identifiant", "SIRET de l'Urssaf", Attr { aide: Some("14 chiffres ; la clé de contrôle est vérifiée. Rubrique S21.G00.20.001."), mode: Some("numeric"), ..Attr::default() }))
                (f.texte("urssaf_entite", "Entité d'affectation", Attr { aide: Some("Laisser vide s'il n'y en a pas. Rubrique S21.G00.20.002."), facultatif: true, ..Attr::default() }))
                (code(&f, r, "urssaf_mode_paiement", "S21.G00.20.010", "Mode de paiement", Some("Le prélèvement (BIC, IBAN) ne se saisit pas encore.")))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Retraite complémentaire (Agirc-Arrco)" }
                p class="champ__aide" { "Laisser les trois champs vides s'il n'y a pas de groupe de protection sociale à déclarer pour cet établissement." }
                (f.texte("retraite_identifiant", "Identifiant du groupe de protection sociale", Attr { aide: Some("SIRET, 14 chiffres. Rubrique S21.G00.20.001."), facultatif: true, mode: Some("numeric"), ..Attr::default() }))
                (f.texte("retraite_entite", "Entité d'affectation", Attr { aide: Some("Laisser vide s'il n'y en a pas."), facultatif: true, ..Attr::default() }))
                (code_ou_rien(&f, r, "retraite_mode_paiement", "S21.G00.20.010", "Mode de paiement", Some("Obligatoire si un groupe est déclaré."), true))
            }
            @for (prefixe, titre_contrat) in [("prevoyance", "Contrat de prévoyance"), ("sante", "Contrat de frais de santé")] {
                fieldset class="formulaire__groupe panneau" {
                    legend { (titre_contrat) }
                    p class="champ__aide" { "Contrat collectif souscrit pour l'établissement. Sans lui, la DSN est refusée pour tout salarié qui y cotise. Laisser les trois champs vides tant qu'il n'est pas saisi." }
                    (f.texte(&format!("{prefixe}_reference"), "Référence du contrat", Attr { aide: Some("Telle que l'organisme l'a communiquée. Rubrique S21.G00.15.001."), facultatif: true, ..Attr::default() }))
                    (f.texte(&format!("{prefixe}_organisme"), "Code de l'organisme", Attr { aide: Some("Institution de prévoyance (Pnnnn), société d'assurance (Axxxxx), mutuelle (9 chiffres). Rubrique S21.G00.15.002."), facultatif: true, ..Attr::default() }))
                    (f.texte(&format!("{prefixe}_delegataire"), "Délégataire de gestion", Attr { aide: Some("Seulement sur instruction de l'organisme ; laisser vide sinon. Rubrique S21.G00.15.003."), facultatif: true, ..Attr::default() }))
                }
            }
            (actions(&url_dossier(d), "Enregistrer l'établissement"))
        }
    };
    page(&titre, ctx, &bandeau, &contenu)
}

/// Formulaire déclaratif d'un salarié : identité au sens DSN, contrat au sens DSN, embauche.
pub(crate) fn salarie(
    ctx: &Contexte,
    d: &Dossier,
    s: &Salarie,
    r: &Regles<'_>,
    c: &Champs,
    e: &Erreurs,
) -> Markup {
    let f = F { c, e };
    let titre = format!("Déclarations de {}", s.nom);
    let bandeau = Bandeau {
        fil: vec![
            ("Dossiers".to_owned(), Some("/".to_owned())),
            (d.raison_sociale.clone(), Some(url_dossier(d))),
            (s.nom.clone(), Some(url_salarie(d, &s.code))),
            ("Déclarations".to_owned(), None),
        ],
        titre: titre.clone(),
        sous_titre: Some(format!("Matricule {} : DSN mensuelle et DPAE", s.matricule)),
        ..Bandeau::default()
    };
    let contenu = html! {
        (recapitulatif(e))
        div class="alerte alerte--info" {
            p class="alerte__titre" { "Nom, prénoms et NIR" }
            p { "Ils viennent de l'identité saisie à la création du salarié, chiffrée avec la clé du dossier : ils ne se saisissent pas ici et ne sont jamais affichés." }
        }
        form class="formulaire section" method="post" action=(url_salarie_dsn(d, &s.code)) hx-boost="false" novalidate {
            (jeton(&ctx.csrf))
            fieldset class="formulaire__groupe panneau" {
                legend { "Naissance et état civil" }
                (f.texte("date_naissance", "Date de naissance", Attr { type_: "date", ..Attr::default() }))
                (code(&f, r, "sexe", "S21.G00.30.005", "Sexe", Some("01 : masculin, 02 : féminin. Exigé par la DPAE.")))
                (f.texte("nom_usage", "Nom d'usage", Attr { aide: Some("Laisser vide s'il n'y en a pas."), facultatif: true, ..Attr::default() }))
                (f.texte("lieu_naissance", "Localité de naissance", Attr { aide: Some("En toutes lettres, comme à l'état civil ; jamais un code commune. Rubrique S21.G00.30.007."), ..Attr::default() }))
                (f.texte("departement_naissance", "Département de naissance", Attr { aide: Some("Code du département ; 99 pour une naissance à l'étranger. Rubrique S21.G00.30.014."), ..Attr::default() }))
                (f.texte("pays_naissance", "Pays de naissance", Attr { aide: Some("Code ISO à deux lettres (FR pour la France). Rubrique S21.G00.30.015."), ..Attr::default() }))
                (f.texte("libelle_pays_naissance", "Libellé du pays de naissance", Attr { aide: Some("Obligatoire pour une naissance hors de France (DPAE) ; laisser vide sinon. Rubrique S21.G00.30.029."), facultatif: true, ..Attr::default() }))
                (code(&f, r, "codification_ue", "S21.G00.30.013", "Codification UE", None))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Adresse du salarié" }
                (adresse(&f, ""))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Contrat au sens de la DSN" }
                p class="champ__aide" { "Les dates du contrat sont celles de la fiche de paie." }
                @for (nom, rubrique, etiquette) in CODES_CONTRAT {
                    (code(&f, r, nom, rubrique, etiquette, None))
                }
                @for (nom, rubrique, etiquette) in QUOTITES {
                    (f.texte(nom, etiquette, Attr { aide: Some(&format!("Deux décimales, par exemple 151,67. Rubrique {rubrique}.")), mode: Some("decimal"), ..Attr::default() }))
                }
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Ancienneté et paie du mois" }
                p class="champ__aide" { "Ancienneté : laisser les trois champs vides s'il n'y en a pas à déclarer." }
                (code_ou_rien(&f, r, "anciennete_type", "S21.G00.86.001", "Type d'ancienneté", None, true))
                (code_ou_rien(&f, r, "anciennete_unite", "S21.G00.86.002", "Unité", None, true))
                (f.texte("anciennete_valeur", "Valeur de l'ancienneté", Attr { aide: Some("Rubrique S21.G00.86.003."), facultatif: true, mode: Some("numeric"), ..Attr::default() }))
                (f.texte("identifiant_taux_pas", "Identifiant du taux de prélèvement à la source", Attr { aide: Some("Transmis par la DGFiP avec un taux personnalisé ; laisser vide sinon. Rubrique S21.G00.50.008."), facultatif: true, ..Attr::default() }))
                (f.texte("heures_remunerees", "Heures rémunérées du mois", Attr { aide: Some("Pour un contrat en heures ; laisser vide sinon. Rubrique S21.G00.53.002."), facultatif: true, mode: Some("decimal"), ..Attr::default() }))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Protection sociale complémentaire" }
                p class="champ__aide" { "Le salarié est affilié aux contrats de prévoyance et de frais de santé de son établissement. L'option et la population ne se déclarent que si l'organisme les a fournies ; laisser vide sinon." }
                @for (nom, rubrique, etiquette) in AFFILIATIONS {
                    (f.texte(nom, etiquette, Attr { aide: Some(&format!("Code fourni par l'organisme. Rubrique {rubrique}.")), facultatif: true, ..Attr::default() }))
                }
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Embauche (DPAE)" }
                (f.texte("heure_embauche", "Heure prévisible d'embauche", Attr { type_: "time", aide: Some("HH:MM, heure légale de métropole. Rubrique S21.G00.40.083."), ..Attr::default() }))
                (f.texte("periode_essai_jours", "Période d'essai, en jours", Attr { aide: Some("Laisser vide s'il n'y a pas de période d'essai. Rubrique S21.G00.40.082."), facultatif: true, mode: Some("numeric"), ..Attr::default() }))
                (f.texte("sante_travail", "Service de prévention et de santé au travail", Attr { aide: Some("Identifiant du service interentreprises. La médecine du travail interne ne se déclare pas encore à l'écran. Rubrique S21.G00.30.030."), ..Attr::default() }))
            }
            (actions(&url_salarie(d, &s.code), "Enregistrer les déclarations du salarié"))
        }
    };
    page(&titre, ctx, &bandeau, &contenu)
}

fn case(f: &F<'_>, nom: &str, etiquette: &str) -> Markup {
    html! {
        div class="champ champ--case" {
            input type="checkbox" id=(nom) name=(nom) value="oui" checked[f.c.valeur(nom) == "oui"]
                aria-invalid=[f.e.de(nom).map(|_| "true")]
                aria-describedby=[f.e.de(nom).map(|_| format!("{nom}-erreur"))];
            label for=(nom) { (etiquette) }
        }
    }
}

/// Formulaire du paramétrage des congés du dossier. `comptes` : des comptes de congés existent
/// (l'unité, la période de référence et les jours décomptés ne se modifient plus).
pub(crate) fn conges(
    ctx: &Contexte,
    d: &Dossier,
    comptes: bool,
    c: &Champs,
    e: &Erreurs,
) -> Markup {
    let f = F { c, e };
    let titre = "Paramétrage des congés".to_owned();
    let bandeau = Bandeau {
        fil: fil(d, &titre),
        titre: titre.clone(),
        sous_titre: Some(format!(
            "{} : convention Syntec (IDCC 1486)",
            d.raison_sociale
        )),
        ..Bandeau::default()
    };
    let contenu = html! {
        (recapitulatif(e))
        @if comptes {
            div class="alerte alerte--avertissement" {
                p class="alerte__titre" { "Des comptes de congés existent" }
                p { "Le compteur est tenu dans l'unité, la période de référence et les jours décomptés actuels : les changer est refusé. La politique de solde et le calendrier des jours fériés restent modifiables." }
            }
        }
        form class="formulaire section" method="post" action=(url_conges(d)) hx-boost="false" novalidate {
            (jeton(&ctx.csrf))
            fieldset class="formulaire__groupe panneau" {
                legend { "Tenue du compteur" }
                (f.radios("unite", "Unité de décompte", &[("ouvrables", "Jours ouvrables"), ("ouvres", "Jours ouvrés")],
                    Some("Choix du dossier (accord d'entreprise ou usage). En jours ouvrés, l'équivalence Syntec vient du référentiel.")))
                (f.texte("debut_periode", "Début de la période de référence", Attr {
                    aide: Some("Jour et mois JJ/MM (accord d'entreprise ou, à défaut, la loi)."),
                    ..Attr::default()
                }))
                fieldset class="choix" aria-describedby=[f.decrit("jour_lundi", true)] {
                    legend { "Jours décomptés comme jours de congé" }
                    p class="champ__aide" id="jour_lundi-aide" { "Cochez chaque jour. Jours ouvrables : tous sauf le repos hebdomadaire ; jours ouvrés : les jours habituellement travaillés." }
                    @for (nom, _, etiquette) in JOURS {
                        (case(&f, nom, etiquette))
                    }
                    (f.erreur("jour_lundi"))
                }
                (f.oui_non("stipulation_fractionnement", "Une convention ou un accord stipule-t-il son propre fractionnement ?",
                    Some("Oui : la règle légale du fractionnement (L. 3141-23) n'est pas calculée.")))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Demandes" }
                (f.radios("politique_solde", "Demande au-delà du solde", &[("signaler", "Accepter et signaler le dépassement"), ("bloquer", "Refuser la demande")], None))
            }
            fieldset class="formulaire__groupe panneau" {
                legend { "Calendrier des jours fériés chômés" }
                (f.texte("annees_calendrier", "Années couvertes", Attr {
                    aide: Some("AAAA, séparées par des virgules (par exemple 2026, 2027). Une demande de congé hors de ces années est refusée."),
                    ..Attr::default()
                }))
                div class="champ" {
                    label for="feries_chomes" { "Jours fériés chômés" span class="champ__aide" { " (facultatif)" } }
                    p class="champ__aide" id="feries_chomes-aide" { "Une date AAAA-MM-JJ par ligne, dans les années couvertes. Le chômage des jours fériés (hors 1er mai) relève de l'accord ou de l'employeur : libre-paie n'en propose aucun. Laisser vide si aucun jour férié n'est chômé." }
                    textarea id="feries_chomes" name="feries_chomes" rows="8"
                        aria-invalid=[e.de("feries_chomes").map(|_| "true")]
                        aria-describedby=[f.decrit("feries_chomes", true)] { (c.valeur("feries_chomes")) }
                    (f.erreur("feries_chomes"))
                }
            }
            (actions(&url_dossier(d), "Enregistrer le paramétrage"))
        }
    };
    page(&titre, ctx, &bandeau, &contenu)
}
