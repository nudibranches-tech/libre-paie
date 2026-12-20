//! `referentiel/README.md` dit l'état réel du référentiel : son index (une ligne par paramètre,
//! nombre de valeurs, nombre de valeurs validées, période d'effet, relecteurs) est engendré à
//! partir des fichiers, et ce test échoue dès qu'il s'en écarte.
//!
//! Pour réécrire l'index après une saisie ou une validation :
//! `LP_ECRIRE_INDEX=1 cargo test -p paie-referentiel --test readme`.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects
)]

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use paie_referentiel::{Entree, Referentiel, Statut};

const DEBUT: &str = "<!-- index:debut -->";
const FIN: &str = "<!-- index:fin -->";

fn racine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../referentiel")
}

/// Index attendu, entre les deux marqueurs.
fn index(referentiel: &Referentiel) -> String {
    let mut parametres: Vec<_> = referentiel.parametres().collect();
    parametres.sort_by(|a, b| (&a.domaine, &a.identifiant).cmp(&(&b.domaine, &b.identifiant)));
    let (mut total, mut validees) = (0_usize, 0_usize);
    let mut lignes = String::new();
    for p in parametres {
        let valeurs: Vec<_> = p
            .entrees
            .iter()
            .filter_map(|e| match e {
                Entree::Valeur(v) => Some(v),
                Entree::Annulation(_) => None,
            })
            .collect();
        let ok = valeurs
            .iter()
            .filter(|v| v.statut() == Statut::Validee)
            .count();
        total += valeurs.len();
        validees += ok;
        let periode = match valeurs.iter().map(|v| v.effet_debut).min() {
            None => "aucune valeur (paramètre du dossier ou de l'établissement)".to_owned(),
            Some(debut) => {
                let fin = if valeurs.iter().any(|v| v.effet_fin.is_none()) {
                    "ouvert".to_owned()
                } else {
                    valeurs
                        .iter()
                        .filter_map(|v| v.effet_fin)
                        .max()
                        .map_or_else(String::new, |d| d.to_string())
                };
                format!("{debut} → {fin}")
            }
        };
        let relecteurs: BTreeSet<&str> = valeurs
            .iter()
            .flat_map(|v| v.validations.iter().map(|x| x.relu_par.as_str()))
            .collect();
        let relecteurs = if relecteurs.is_empty() {
            "—".to_owned()
        } else {
            relecteurs.into_iter().collect::<Vec<_>>().join(", ")
        };
        writeln!(
            lignes,
            "| {d} | [`{i}`]({d}/{i}.toml) | {n} | {ok} | {periode} | {relecteurs} |",
            d = p.domaine,
            i = p.identifiant,
            n = valeurs.len(),
        )
        .expect("écriture en mémoire");
    }
    format!(
        "{DEBUT}\n**{total} valeurs, dont {validees} `validee` et {} `non_validee`.**\n\n\
         | Domaine | Paramètre | Valeurs | Validées | Période d'effet | Relecteurs |\n\
         |---|---|---|---|---|---|\n{lignes}{FIN}",
        total - validees
    )
}

#[test]
fn index_du_readme_egal_a_l_etat_du_referentiel() {
    let referentiel = Referentiel::charge(&racine()).expect("le référentiel du dépôt est conforme");
    let attendu = index(&referentiel);
    let chemin = racine().join("README.md");
    let texte = std::fs::read_to_string(&chemin).expect("referentiel/README.md");
    let (debut, fin) = (
        texte.find(DEBUT).expect("marqueur de début de l'index"),
        texte.find(FIN).expect("marqueur de fin de l'index") + FIN.len(),
    );
    if std::env::var_os("LP_ECRIRE_INDEX").is_some() {
        let nouveau = format!("{}{attendu}{}", &texte[..debut], &texte[fin..]);
        std::fs::write(&chemin, nouveau).expect("écriture de referentiel/README.md");
        return;
    }
    assert!(
        texte[debut..fin] == attendu,
        "l'index de referentiel/README.md ne dit pas l'état du référentiel ; pour le réécrire : \
         LP_ECRIRE_INDEX=1 cargo test -p paie-referentiel --test readme"
    );
}

/// Le texte du README ne redit pas l'ancienne affirmation, fausse, qu'aucune valeur n'est
/// validée.
#[test]
fn le_readme_ne_dit_pas_qu_aucune_valeur_n_est_validee() {
    let texte = std::fs::read_to_string(racine().join("README.md")).expect("README");
    assert!(!texte.contains("Aucune valeur n'est `validee`"));
    assert!(!texte.contains("non_validee` partout"));
}
