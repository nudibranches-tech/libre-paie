//! Validateur natif : format physique, structure, contrôles génériques de rubrique (cahier
//! §4.4.1) et contrôles explicites `deterministe` du catalogue implémentés dans
//! [`controles`]. Le rapport liste aussi les contrôles **non évalués** (FR-005).
//!
//! Fonction pure : ni disque, ni horloge, ni journal. Une date « du jour » éventuelle est un
//! paramètre (aucun contrôle implémenté n'en a besoin aujourd'hui).

pub mod controles;
pub(crate) mod outils;

use std::collections::BTreeSet;

use crate::message::{Message, structurer};
use crate::norme::{Classement, Nature, Norme, Usage};
use crate::physique::{self, Ligne};
use crate::rapport::{Anomalie, MotifNonEvalue, Origine, Rapport};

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

/// Contrôles génériques d'une rubrique : longueur, blancs en tête ou en fin, nature, format,
/// énumération, date calendaire (cahier §4.4.1). Les tables de référence externes ne sont pas
/// vérifiées (non capturées).
fn controler_rubrique(norme: &Norme, l: &Ligne, out: &mut Vec<Anomalie>) {
    let Some(r) = norme.rubrique(&l.rubrique) else {
        return;
    };
    let Some(t) = norme.type_de(r) else {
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
    if let Some(f) = &t.format
        && !f.is_match(&l.valeur)
    {
        out.push(generique(
            &l.rubrique,
            "GEN-FORMAT",
            l.numero,
            format!("valeur hors du format du type {}", t.id),
        ));
    }
    match r.nature {
        Nature::Enumeration => {
            if let Some(v) = &t.valeurs
                && !v.contains(&l.valeur)
            {
                out.push(generique(
                    &l.rubrique,
                    "GEN-ENUMERATION",
                    l.numero,
                    format!("code absent de l'énumération {}", t.id),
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
            if t.format.is_none() && !outils::numerique(&l.valeur) {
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

/// Usage des rubriques en DSN mensuelle : une rubrique `O` absente d'une occurrence de son bloc
/// lève `CST-03` (comme DSN-Val) ; une rubrique `I` présente est refusée.
fn controler_usages(norme: &Norme, m: &Message, out: &mut Vec<Anomalie>) {
    m.parcourir(&mut |n| {
        for r in norme.rubriques_du_bloc(&n.bloc) {
            let presente = n.ligne(&r.id);
            match (r.usage, presente) {
                (Some(Usage::Obligatoire), None) => out.push(Anomalie {
                    controle: "CST-03".to_owned(),
                    rubrique: Some(r.id.clone()),
                    ligne: n.premiere_ligne(),
                    bloquant: true,
                    origine: Origine::Structure,
                    detail: format!("rubrique obligatoire {} absente", r.id),
                }),
                (Some(Usage::Interdit), Some(l)) => out.push(generique(
                    &r.id,
                    "GEN-USAGE-INTERDIT",
                    l.numero,
                    "rubrique interdite en DSN mensuelle".to_owned(),
                )),
                _ => {}
            }
        }
    });
}

/// Total des rubriques (`S90.G00.90.001`) et nombre de déclarations (`S90.G00.90.002`).
/// Contrôle de structure du cahier (`CST-11`), absent de `controles.toml` qui ne porte pas le bloc
/// S90 ; identifiant relevé sur DSN-Val (`fixtures/dsn/synthetique/attendus.toml`).
fn controler_totaux(lignes: &[Ligne], m: &Message, out: &mut Vec<Anomalie>) {
    for pied in m.occurrences("S90.G00.90") {
        if let Some(l) = pied.ligne("001")
            && l.valeur.parse::<usize>().ok() != Some(lignes.len())
        {
            out.push(Anomalie {
                controle: "S90.G00.90.001/CST-11".to_owned(),
                rubrique: Some(l.rubrique.clone()),
                ligne: l.numero,
                bloquant: true,
                origine: Origine::Structure,
                detail: format!("le fichier compte {} rubriques", lignes.len()),
            });
        }
        let n = m.occurrences("S20.G00.05").len();
        if let Some(l) = pied.ligne("002")
            && l.valeur.parse::<usize>().ok() != Some(n)
        {
            out.push(Anomalie {
                controle: "S90.G00.90.002/GEN-TOTAL".to_owned(),
                rubrique: Some(l.rubrique.clone()),
                ligne: l.numero,
                bloquant: true,
                origine: Origine::Structure,
                detail: format!("le fichier compte {n} déclarations"),
            });
        }
    }
}

/// Valide un fichier DSN (octets bruts).
#[must_use]
pub fn valider(norme: &Norme, octets: &[u8]) -> Rapport {
    match physique::lire(octets) {
        Ok(lignes) => valider_lignes(norme, &lignes),
        Err(e) => {
            let mut r = rapport_vide(norme);
            r.anomalies.push(Anomalie {
                controle: "GEN-PHYSIQUE".to_owned(),
                rubrique: None,
                ligne: 0,
                bloquant: true,
                origine: Origine::Physique,
                detail: e.to_string(),
            });
            // Rien n'a été évalué : tous les contrôles du catalogue sont non évalués.
            r.non_evalues = norme
                .controles()
                .iter()
                .map(|c| (c.id.clone(), motif(c.classement)))
                .collect();
            r.evalues.clear();
            r
        }
    }
}

fn motif(c: Classement) -> MotifNonEvalue {
    match c {
        Classement::Deterministe => MotifNonEvalue::NonImplemente,
        Classement::TableExterne => MotifNonEvalue::TableExterne,
        Classement::Historique => MotifNonEvalue::Historique,
        Classement::NonAutomatisable => MotifNonEvalue::NonAutomatisable,
    }
}

fn rapport_vide(norme: &Norme) -> Rapport {
    let implementes: BTreeSet<&str> = controles::registre().iter().map(|c| c.id).collect();
    let mut evalues = BTreeSet::new();
    let mut non_evalues = Vec::new();
    for c in norme.controles() {
        if c.classement == Classement::Deterministe && implementes.contains(c.id.as_str()) {
            evalues.insert(c.id.clone());
        } else {
            non_evalues.push((c.id.clone(), motif(c.classement)));
        }
    }
    Rapport {
        anomalies: Vec::new(),
        evalues,
        non_evalues,
    }
}

/// Valide des enregistrements déjà lus.
#[must_use]
pub fn valider_lignes(norme: &Norme, lignes: &[Ligne]) -> Rapport {
    let mut rapport = rapport_vide(norme);
    let (message, mut anomalies) = structurer(norme, lignes);
    for l in lignes {
        controler_rubrique(norme, l, &mut anomalies);
    }
    controler_usages(norme, &message, &mut anomalies);
    controler_totaux(lignes, &message, &mut anomalies);
    anomalies.extend(controles::evaluer(norme, &message));
    anomalies.sort_by(|a, b| (a.ligne, &a.controle).cmp(&(b.ligne, &b.controle)));
    anomalies.dedup();
    rapport.anomalies = anomalies;
    rapport
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]
mod tests {
    use super::*;
    use crate::physique::lire;

    const FIXTURE: &[u8] =
        include_bytes!("../../../../fixtures/dsn/synthetique/dsn_mensuelle_syntec_minimale.dsn");

    fn avec(rubrique: &str, valeur: &str) -> Vec<Ligne> {
        let mut l = lire(FIXTURE).unwrap();
        let x = l.iter_mut().find(|x| x.rubrique == rubrique).unwrap();
        x.valeur = valeur.to_owned();
        l
    }

    fn leves(l: &[Ligne]) -> BTreeSet<String> {
        let n = Norme::p27v01().unwrap();
        valider_lignes(&n, l)
            .anomalies
            .into_iter()
            .map(|a| a.controle)
            .collect()
    }

    #[test]
    fn dsn_validation_fixture_valide_sans_anomalie() {
        let n = Norme::p27v01().unwrap();
        let r = valider(&n, FIXTURE);
        assert!(r.anomalies.is_empty(), "{:?}", r.anomalies);
        // Honnêteté : le rapport dit ce qu'il n'a pas évalué.
        assert!(!r.non_evalues.is_empty());
        assert_eq!(
            r.evalues.len() + r.non_evalues.len(),
            n.controles().len(),
            "chaque contrôle du catalogue est soit évalué, soit listé non évalué"
        );
    }

    #[test]
    fn dsn_validation_generique_longueur() {
        assert!(
            leves(&avec("S10.G00.00.001", &"A".repeat(21))).contains("S10.G00.00.001/GEN-LONGUEUR")
        );
        assert!(
            !leves(&avec("S10.G00.00.001", &"A".repeat(20)))
                .contains("S10.G00.00.001/GEN-LONGUEUR")
        );
    }

    #[test]
    fn dsn_validation_generique_enumeration() {
        assert!(leves(&avec("S10.G00.00.005", "03")).contains("S10.G00.00.005/GEN-ENUMERATION"));
        assert!(!leves(&avec("S10.G00.00.005", "02")).contains("S10.G00.00.005/GEN-ENUMERATION"));
    }

    #[test]
    fn dsn_validation_generique_format_et_date() {
        let l = leves(&avec("S21.G00.40.001", "31022019"));
        assert!(l.contains("S21.G00.40.001/GEN-DATE"), "{l:?}");
        assert!(!l.contains("S21.G00.40.001/GEN-FORMAT"));
        let l = leves(&avec("S21.G00.40.001", "2019-09-02"));
        assert!(l.contains("S21.G00.40.001/GEN-FORMAT"), "{l:?}");
        let l = leves(&avec("S21.G00.50.002", "3700.0"));
        assert!(l.contains("S21.G00.50.002/GEN-FORMAT"), "{l:?}");
    }

    #[test]
    fn dsn_validation_generique_blancs() {
        assert!(leves(&avec("S21.G00.30.002", "EXEMPLE ")).contains("S21.G00.30.002/GEN-BLANCS"));
    }

    #[test]
    fn dsn_validation_generique_usage_interdit() {
        let mut l = lire(FIXTURE).unwrap();
        let i = l
            .iter()
            .position(|x| x.rubrique == "S21.G00.40.081")
            .unwrap_or_else(|| {
                l.iter()
                    .position(|x| x.rubrique == "S21.G00.40.043")
                    .unwrap()
            });
        l.insert(
            i + 1,
            Ligne {
                numero: 0,
                rubrique: "S21.G00.40.082".to_owned(),
                valeur: "10".to_owned(),
            },
        );
        assert!(leves(&l).contains("S21.G00.40.082/GEN-USAGE-INTERDIT"));
    }

    #[test]
    fn dsn_validation_total_rubriques_cst11() {
        assert!(leves(&avec("S90.G00.90.001", "245")).contains("S90.G00.90.001/CST-11"));
        assert!(!leves(&lire(FIXTURE).unwrap()).contains("S90.G00.90.001/CST-11"));
    }

    #[test]
    fn dsn_validation_fichier_illisible() {
        let n = Norme::p27v01().unwrap();
        let r = valider(&n, b"pas une DSN\n");
        assert!(!r.sans_anomalie_bloquante());
        assert!(r.evalues.is_empty());
        assert_eq!(r.non_evalues.len(), n.controles().len());
    }
}
