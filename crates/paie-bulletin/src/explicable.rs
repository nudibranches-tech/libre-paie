//! Les lignes du bulletin **telles qu'elles sont imprimées**, avec ce qui les justifie : la matière
//! de l'explication du bulletin. Rien n'est recalculé ni reformaté : chaque valeur est la cellule
//! même du document commun aux rendus HTML et PDF ([`crate::document`]), et chaque source est la
//! mention de l'article R. 3243-1 (ou de l'arrêté du 25/02/2016) et la justification du moteur.
//!
//! Aucune donnée d'identité n'y figure : ni nom, ni matricule, ni employeur, ni adresse, ni SIRET.
//! Les encarts d'identité du document ne sont jamais lus ici.

use paie_moteur::Origine;

use crate::document::{self, Bloc, Detail, Entete, Genre, Tableau};
use crate::erreur::Resultat;
use crate::libelles;
use crate::modele::{BulletinClarifie, Composant};
use crate::sources::Mention;

/// Une valeur imprimée sur une ligne du bulletin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValeurAffichee {
    /// Clé stable du champ (`base`, `part_salariale_taux`, `montant`…), tirée de l'en-tête.
    pub champ: String,
    /// Intitulé de la colonne, tel qu'imprimé (`Part salariale, taux`).
    pub intitule: String,
    /// Texte imprimé dans la cellule (`3 200,00`, `6,90 %`).
    pub texte: String,
}

/// Une ligne du bulletin à expliquer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneExplicable {
    /// Clé stable : code de rubrique du moteur quand la ligne en porte une seule, sinon le
    /// libellé réduit en identifiant (`total_des_cotisations_et_contributions_obligatoires`).
    /// Jamais un rang de ligne.
    pub cle: String,
    /// Section du bulletin (légende du tableau).
    pub section: String,
    /// Libellé imprimé.
    pub libelle: String,
    /// Valeurs imprimées sur la ligne, cellules vides omises.
    pub valeurs: Vec<ValeurAffichee>,
    /// Note de calcul imprimée dans la justification de la ligne, s'il y en a une.
    pub note: Option<String>,
    /// Sources : mention obligatoire (article, identifiant LEGI, date de lecture), puis règle ou
    /// étape du moteur de chaque composant, avec ses paramètres du référentiel.
    pub sources: Vec<String>,
    /// Codes des rubriques du moteur regroupées sur la ligne (vide pour un total sans composant).
    pub rubriques: Vec<String>,
}

/// Réduit un libellé en identifiant : minuscules ASCII, chiffres, `_` entre les mots.
fn identifiant(libelle: &str) -> String {
    let mut s = String::new();
    for c in libelle.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.is_empty() && !s.ends_with('_') {
            s.push('_');
        }
    }
    while s.ends_with('_') {
        s.pop();
    }
    s
}

/// Intitulés des colonnes de valeurs (sans la première, le libellé), à plat : une colonne
/// regroupée (`Part salariale` sur deux colonnes) donne `Part salariale, taux`.
fn intitules(entete: &[Vec<Entete>]) -> Vec<String> {
    let mut sous = entete.get(1).map(|r| r.iter()).into_iter().flatten();
    let mut plat = Vec::new();
    for e in entete.first().map(Vec::as_slice).unwrap_or_default() {
        if e.colonnes > 1 {
            for _ in 0..e.colonnes {
                let s = sous.next().map_or("", |x| x.texte);
                plat.push(format!("{}, {}", e.texte, s.to_lowercase()));
            }
        } else {
            plat.push(e.texte.to_owned());
        }
    }
    plat.into_iter().skip(1).collect()
}

fn mention(m: Mention) -> String {
    let s = m.source();
    format!("{} ({}, lu le {})", s.texte, s.legi, s.consulte_le)
}

fn source_composant(c: &Composant) -> Vec<String> {
    let j = &c.justification;
    let mut v = vec![match &j.origine {
        Origine::Regle(r) => {
            format!(
                "{} ({}) : règle Catala {} → {}, {}, ligne {}",
                c.libelle, c.rubrique, r.scope, r.variable, r.fichier, r.ligne
            ) + &format!(" ; article : {}", r.article)
        }
        Origine::Moteur(m) => format!(
            "{} ({}) : étape du moteur {}, {}",
            c.libelle, c.rubrique, m.fonction, m.methode
        ),
    }];
    for p in &j.parametres {
        v.push(format!(
            "paramètre du référentiel {} {} (valeur {}, {})",
            p.identifiant, p.cle, p.valeur_id, p.statut
        ));
    }
    if let Some(a) = j.arrondi {
        v.push(format!("arrondi : {a}"));
    }
    v
}

/// Mention obligatoire qui impose la ligne.
fn mention_de(section: &str, libelle: &str) -> Mention {
    match libelle {
        libelles::MONTANT_BRUT => Mention::Brut,
        libelles::TOTAL_COTISATIONS => Mention::Cotisations,
        libelles::EXONERATIONS => Mention::Exonerations,
        libelles::NET_SOCIAL => Mention::NetSocial,
        libelles::NET_AVANT_IMPOT | libelles::NET_A_PAYER => Mention::NetAPayer,
        libelles::NET_IMPOSABLE => Mention::NetImposable,
        libelles::HEURES_EXONEREES => Mention::HeuresExonerees,
        libelles::PAS => Mention::PrelevementALaSource,
        _ if section.starts_with("Rémunération") => Mention::Accessoires,
        _ if section.starts_with("Cotisations") => Mention::Cotisations,
        _ => Mention::VersementsEtRetenues,
    }
}

fn ligne(
    section: &str,
    libelle: &str,
    valeurs: Vec<ValeurAffichee>,
    detail: &Detail,
) -> LigneExplicable {
    let rubriques: Vec<String> = detail
        .composants
        .iter()
        .map(|c| c.rubrique.clone())
        .collect();
    let cle = match rubriques.as_slice() {
        [seule] if seule != "pas" => seule.clone(),
        _ => identifiant(libelle),
    };
    let mut sources = vec![mention(mention_de(section, libelle))];
    sources.extend(detail.composants.iter().flat_map(source_composant));
    LigneExplicable {
        cle,
        section: section.to_owned(),
        libelle: libelle.to_owned(),
        valeurs,
        note: detail.note.clone(),
        sources,
        rubriques,
    }
}

fn lignes_du_tableau(t: &Tableau, sortie: &mut Vec<LigneExplicable>) {
    let noms = intitules(&t.entete);
    for r in &t.rangees {
        if r.genre == Genre::Groupe {
            continue;
        }
        let Some(detail) = &r.detail else { continue };
        let mut cellules = r.cellules.iter();
        let Some(libelle) = cellules.next() else {
            continue;
        };
        let valeurs = noms
            .iter()
            .zip(cellules)
            .filter(|(_, texte)| !texte.is_empty())
            .map(|(nom, texte)| ValeurAffichee {
                champ: identifiant(nom),
                intitule: nom.clone(),
                texte: texte.clone(),
            })
            .collect();
        sortie.push(ligne(t.legende, libelle, valeurs, detail));
    }
}

impl BulletinClarifie {
    /// Les lignes du bulletin à expliquer, dans l'ordre du bulletin : rémunération, cotisations,
    /// totaux, nets, impôt, net à payer. Les valeurs sont les cellules imprimées.
    ///
    /// # Errors
    /// [`crate::ErreurBulletin`] si le document du bulletin ne peut pas être construit.
    pub fn lignes_explicables(&self) -> Resultat<Vec<LigneExplicable>> {
        let doc = document::construire(self)?;
        let mut sortie = Vec::new();
        for bloc in &doc.blocs {
            match bloc {
                Bloc::Tableau(t) if t.justifiable => lignes_du_tableau(t, &mut sortie),
                Bloc::Net {
                    libelle,
                    valeur,
                    detail,
                } => sortie.push(ligne(
                    "Net à payer",
                    libelle,
                    vec![ValeurAffichee {
                        champ: "montant".to_owned(),
                        intitule: "Montant".to_owned(),
                        texte: valeur.clone(),
                    }],
                    detail,
                )),
                _ => {}
            }
        }
        Ok(sortie)
    }
}

#[cfg(test)]
mod tests {
    use super::identifiant;

    #[test]
    fn identifiant_stable_sans_accent_ni_ponctuation() {
        assert_eq!(
            identifiant("CSG/ CRDS non déductible de l'impôt sur le revenu"),
            "csg_crds_non_deductible_de_l_impot_sur_le_revenu"
        );
        assert_eq!(identifiant("Part salariale, taux"), "part_salariale_taux");
        assert_eq!(
            identifiant("  MONTANT NET A PAYER (en Euros) "),
            "montant_net_a_payer_en_euros"
        );
    }
}
