//! Validateur natif du signalement DPAE : format physique, structure du modèle DPAE, contrôles
//! génériques de chaque rubrique, usages de la nature 10, totaux, contrôles explicites du cahier
//! ([`controles`]) et règles du Code du travail ([`droit`]). Le rapport liste aussi les contrôles
//! du cahier **non évalués**, avec leur motif.
//!
//! Fonction pure : ni disque, ni horloge, ni réseau, ni journal. Le fichier lu est une entrée non
//! fiable (cible de fuzzing `fuzz_valider_dpae`) : aucune entrée ne fait paniquer le validateur.

pub(crate) mod controles;
pub(crate) use controles::NATURE_DPAE;
pub mod droit;
pub(crate) mod message;

use paie_dsn::physique::{self, Ligne};

use crate::catalogue::{Catalogue, Nature, Usage};
use crate::outils;
use crate::rapport::{Anomalie, Origine, Rapport};
use message::{Message, structurer};

pub use droit::ParametresDpae;

fn generique(rubrique: &str, suffixe: &str, ligne: usize, detail: String) -> Anomalie {
    Anomalie {
        controle: format!("{rubrique}/{suffixe}"),
        rubrique: Some(rubrique.to_owned()),
        ligne,
        bloquant: true,
        origine: Origine::Generique,
        detail,
    }
}

/// Contrôles génériques d'une rubrique : longueur, blancs en tête ou en fin, format, énumération,
/// date calendaire, nombre. Les tables de référence externes ne sont pas vérifiées.
fn controler_rubrique(catalogue: &Catalogue, l: &Ligne, out: &mut Vec<Anomalie>) {
    let Some(r) = catalogue.rubrique(&l.rubrique) else {
        return;
    };
    let n = l.valeur.chars().count();
    if n < r.longueur_min || n > r.longueur_max {
        out.push(generique(
            &l.rubrique,
            "GEN-LONGUEUR",
            l.numero,
            format!(
                "longueur {n} hors de [{}, {}]",
                r.longueur_min, r.longueur_max
            ),
        ));
    }
    if l.valeur.starts_with(' ') || l.valeur.ends_with(' ') {
        out.push(generique(
            &l.rubrique,
            "GEN-BLANCS",
            l.numero,
            "blanc en tête ou en fin de valeur".to_owned(),
        ));
    }
    if let Some(f) = &r.format
        && !f.is_match(&l.valeur)
    {
        out.push(generique(
            &l.rubrique,
            "GEN-FORMAT",
            l.numero,
            format!("valeur hors du format du type {}", r.type_id),
        ));
    }
    match r.nature {
        Nature::Enumeration => {
            if r.valeurs.as_ref().is_none_or(|v| !v.contains(&l.valeur)) {
                out.push(generique(
                    &l.rubrique,
                    "GEN-ENUMERATION",
                    l.numero,
                    format!("code absent de l'énumération {}", r.type_id),
                ));
            }
        }
        Nature::Date => {
            if outils::date(&l.valeur).is_none() {
                out.push(generique(
                    &l.rubrique,
                    "GEN-DATE",
                    l.numero,
                    "date JJMMAAAA impossible".to_owned(),
                ));
            }
        }
        Nature::Numeric => {
            if r.format.is_none() && !l.valeur.bytes().all(|b| b.is_ascii_digit()) {
                out.push(generique(
                    &l.rubrique,
                    "GEN-NUMERIQUE",
                    l.numero,
                    "nombre attendu".to_owned(),
                ));
            }
        }
        Nature::Alphanumeric | Nature::ExternalReferential => {}
    }
}

/// Usages de la nature 10 : une rubrique obligatoire absente d'une occurrence de son bloc, ou une
/// rubrique interdite présente, est refusée.
fn controler_usages(catalogue: &Catalogue, m: &Message<'_>, out: &mut Vec<Anomalie>) {
    for o in &m.occurrences {
        for r in catalogue.rubriques_du_bloc(o.bloc) {
            let numero = r.id.get(11..).unwrap_or("");
            match (r.usage, o.ligne(numero)) {
                (Usage::Obligatoire, None) => out.push(Anomalie {
                    controle: format!("{}/GEN-OBLIGATOIRE", r.id),
                    rubrique: Some(r.id.clone()),
                    ligne: o.ligne_de(numero),
                    bloquant: true,
                    origine: Origine::Structure,
                    detail: "rubrique obligatoire du signalement DPAE absente".to_owned(),
                }),
                (Usage::Interdit, Some(l)) => out.push(Anomalie {
                    controle: format!("{}/GEN-INTERDITE", r.id),
                    rubrique: Some(r.id.clone()),
                    ligne: l.numero,
                    bloquant: true,
                    origine: Origine::Structure,
                    detail: "rubrique interdite dans le signalement DPAE".to_owned(),
                }),
                _ => {}
            }
        }
    }
}

/// Nature de la déclaration : ce validateur ne connaît que le signalement DPAE (nature 10).
fn controler_nature(m: &Message<'_>, out: &mut Vec<Anomalie>) {
    if let Some(v) = m.valeur("S20.G00.05.001")
        && v != controles::NATURE_DPAE
    {
        out.push(Anomalie {
            controle: "S20.G00.05.001/DPAE-NATURE".to_owned(),
            rubrique: Some("S20.G00.05.001".to_owned()),
            ligne: m.ligne_de("S20.G00.05.001"),
            bloquant: true,
            origine: Origine::Structure,
            detail: "nature de déclaration autre que le signalement DPAE".to_owned(),
        });
    }
}

/// Nombre total de rubriques (`S90.G00.90.001`) et nombre de déclarations (`S90.G00.90.002`).
fn controler_totaux(lignes: &[Ligne], m: &Message<'_>, out: &mut Vec<Anomalie>) {
    let Some(pied) = m.premier("S90.G00.90") else {
        return;
    };
    if let Some(l) = pied.ligne("001")
        && l.valeur.parse::<usize>().ok() != Some(lignes.len())
    {
        out.push(Anomalie {
            controle: "S90.G00.90.001/GEN-TOTAL".to_owned(),
            rubrique: Some(l.rubrique.clone()),
            ligne: l.numero,
            bloquant: true,
            origine: Origine::Structure,
            detail: format!("le fichier compte {} rubriques", lignes.len()),
        });
    }
    let n = m.occurrences("S20.G00.05").count();
    if let Some(l) = pied.ligne("002")
        && l.valeur.parse::<usize>().ok() != Some(n)
    {
        out.push(Anomalie {
            controle: "S90.G00.90.002/GEN-TOTAL".to_owned(),
            rubrique: Some(l.rubrique.clone()),
            ligne: l.numero,
            bloquant: true,
            origine: Origine::Structure,
            detail: format!("le fichier compte {n} déclaration(s)"),
        });
    }
}

fn rapport_vide(catalogue: &Catalogue) -> Rapport {
    let mut r = Rapport {
        anomalies: Vec::new(),
        evalues: Default::default(),
        non_evalues: Vec::new(),
    };
    for c in catalogue.controles() {
        match c.non_evalue {
            None => {
                r.evalues.insert(c.id.clone());
            }
            Some(m) => r.non_evalues.push((c.id.clone(), m)),
        }
    }
    r
}

/// Valide un signalement DPAE (octets bruts).
///
/// `parametres` porte le délai légal lu dans le référentiel à la date de l'embauche ; sans lui, la
/// règle du délai n'est pas évaluée et le rapport le dit par une anomalie bloquante (échec fermé).
#[must_use]
pub fn valider(
    catalogue: &Catalogue,
    octets: &[u8],
    parametres: Option<&ParametresDpae>,
) -> Rapport {
    match physique::lire(octets) {
        Ok(lignes) => valider_lignes(catalogue, &lignes, parametres),
        Err(e) => {
            let mut r = rapport_vide(catalogue);
            r.anomalies.push(Anomalie {
                controle: "GEN-PHYSIQUE".to_owned(),
                rubrique: None,
                ligne: 0,
                bloquant: true,
                origine: Origine::Physique,
                detail: e.to_string(),
            });
            // Rien n'a été évalué.
            let evalues = std::mem::take(&mut r.evalues);
            r.non_evalues.extend(
                evalues
                    .into_iter()
                    .map(|id| (id, crate::rapport::MotifNonEvalue::NonImplemente)),
            );
            r.non_evalues.sort();
            r
        }
    }
}

/// Valide des enregistrements déjà lus.
#[must_use]
pub fn valider_lignes(
    catalogue: &Catalogue,
    lignes: &[Ligne],
    parametres: Option<&ParametresDpae>,
) -> Rapport {
    let mut rapport = rapport_vide(catalogue);
    let (message, mut anomalies) = structurer(catalogue, lignes);
    for l in lignes {
        controler_rubrique(catalogue, l, &mut anomalies);
    }
    controler_nature(&message, &mut anomalies);
    controler_usages(catalogue, &message, &mut anomalies);
    controler_totaux(lignes, &message, &mut anomalies);
    anomalies.extend(controles::evaluer(catalogue, &message));
    anomalies.extend(droit::evaluer(&message, parametres));
    anomalies.sort_by(|a, b| (a.ligne, &a.controle).cmp(&(b.ligne, &b.controle)));
    anomalies.dedup();
    rapport.anomalies = anomalies;
    rapport
}
