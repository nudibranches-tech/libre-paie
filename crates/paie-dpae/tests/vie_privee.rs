//! `Debug` masqué : chaque type qui porte une donnée personnelle est formaté seul et dans ses
//! parents ; aucune valeur n'apparaît, ni en clair ni sous forme d'octets.
#![allow(clippy::arithmetic_side_effects, clippy::unwrap_used, clippy::panic)]

mod commun;

use commun::*;
use paie_dpae::entree::*;
use paie_dpae::{ErreurGeneration, generer, valider};

/// Valeurs personnelles de l'embauche de référence.
const SECRETS: &[&str] = &[
    NIR,
    NOM,
    PRENOMS,
    COMMUNE,
    VOIE,
    "BORDEAUX",
    "33000",
    "15031985",
    "1985-03-15",
    "CONTACT RH",
    "CONTACT EMETTEUR",
    "contact@exemple.invalid",
    "0100000000",
    "BRUXELLES",
    "BELGIQUE",
    "29999999800001",
    "Masculin",
    "Feminin",
];

fn propre(rendu: &str) {
    for s in SECRETS {
        assert!(
            !rendu.contains(s),
            "valeur personnelle dans un Debug : {rendu}"
        );
        let octets = format!("{:?}", s.as_bytes());
        assert!(
            !rendu.contains(&octets),
            "valeur personnelle en octets dans un Debug"
        );
    }
}

#[test]
fn dpae_debug_masque_chaque_type() {
    let e = embauche();
    let s = &e.salarie;
    propre(&format!("{:?}", DonneePersonnelle::nouvelle(NIR)));
    propre(&format!("{:?}", s.identifiant));
    propre(&format!(
        "{:?}",
        IdentifiantSalarie::NumeroTechniqueTemporaire(DonneePersonnelle::nouvelle(
            "29999999800001"
        ))
    ));
    propre(&format!("{:?}", s.date_naissance));
    propre(&format!("{:?}", s.sexe));
    propre(&format!("{:?}", Sexe::Feminin));
    propre(&format!("{:?}", s.lieu_naissance));
    propre(&format!(
        "{:?}",
        LieuNaissance::Etranger {
            code_pays: DonneePersonnelle::nouvelle("BE"),
            libelle_pays: DonneePersonnelle::nouvelle("BELGIQUE"),
            localite: DonneePersonnelle::nouvelle("BRUXELLES"),
        }
    ));
    propre(&format!("{:?}", s.adresse));
    propre(&format!(
        "{:?}",
        AdresseSalarie::Etranger {
            voie: DonneePersonnelle::nouvelle(VOIE),
            localite: DonneePersonnelle::nouvelle("BRUXELLES"),
            code_pays: DonneePersonnelle::nouvelle("BE"),
            code_distribution: Some(DonneePersonnelle::nouvelle("BELGIQUE")),
        }
    ));
    propre(&format!("{s:?}"));
    propre(&format!("{:?}", e.emetteur.contact));
    propre(&format!("{:?}", e.emetteur));
    propre(&format!("{:?}", e.contacts.premier));
    propre(&format!("{:?}", e.contacts));
    propre(&format!("{e:?}"));
    propre(&format!("{e:#?}"));
}

#[test]
fn dpae_debug_masque_sortie_et_erreurs() {
    let d = generer(&catalogue(), &embauche(), &parametres(8)).unwrap();
    propre(&format!("{d:?}"));
    propre(&format!("{:?}", d.rapport()));
    // Contrôle positif : le fichier, lui, contient bien les valeurs.
    let t: String = d.octets().iter().map(|b| char::from(*b)).collect();
    assert!(t.contains(NIR) && t.contains(NOM));
    // Rapport d'un fichier invalide et erreur de génération.
    let r = valider(&catalogue(), d.octets(), None);
    propre(&format!("{r:?}"));
    let mut e = embauche();
    e.contrat.periode_essai_jours = None;
    let err = generer(&catalogue(), &e, &parametres(8)).unwrap_err();
    assert!(matches!(err, ErreurGeneration::Refusee { .. }));
    propre(&format!("{err:?} {err}"));
}

/// L'employeur peut être une personne physique : sa raison sociale et ses adresses sont masquées.
#[test]
fn dpae_debug_masque_employeur() {
    let e = embauche();
    let employeur = ["ENTREPRISE FICTIVE", "1 RUE DE L ESSAI", "75001", "PARIS"];
    for rendu in [
        format!("{:?}", e.emetteur.adresse),
        format!("{:?}", e.emetteur),
        format!("{:?}", e.entreprise),
        format!("{:?}", e.etablissement.adresse),
        format!("{:?}", e.etablissement),
        format!("{e:?}"),
        format!("{e:#?}"),
    ] {
        for v in employeur {
            assert!(
                !rendu.contains(v),
                "donnée de l'employeur dans un Debug : {rendu}"
            );
            assert!(!rendu.contains(&format!("{:?}", v.as_bytes())));
        }
    }
    // Contrôle positif : le SIREN, public, reste visible.
    assert!(format!("{:?}", e.entreprise).contains("999999980"));
}
