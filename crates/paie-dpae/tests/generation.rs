//! Génération du signalement DPAE d'essai : cas de référence figés, déterminisme, échec fermé,
//! isolation de deux dossiers.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod commun;

use std::path::PathBuf;

use commun::*;
use paie_dpae::entree::*;
use paie_dpae::{ErreurGeneration, generer};

fn dossier_fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/dpae/generees")
}

/// Compare au fichier figé ; `LP_REGENERER_FIXTURES=1` le réécrit (à relire avant de commiter).
fn fige(nom: &str, octets: &[u8]) {
    let chemin = dossier_fixtures().join(nom);
    if std::env::var_os("LP_REGENERER_FIXTURES").is_some() {
        std::fs::create_dir_all(dossier_fixtures()).unwrap();
        std::fs::write(&chemin, octets).unwrap();
    }
    let attendu = std::fs::read(&chemin).unwrap_or_else(|_| panic!("fixture {nom} absente"));
    assert!(
        attendu == octets,
        "{nom} : le fichier produit diffère du fichier figé"
    );
}

fn refus(e: &Embauche, jours: u16) -> Vec<String> {
    match generer(&catalogue(), e, &parametres(jours)) {
        Err(ErreurGeneration::Refusee { anomalies }) => {
            anomalies.into_iter().map(|a| a.controle).collect()
        }
        Err(autre) => panic!("refus inattendu : {autre}"),
        Ok(_) => panic!("déclaration acceptée à tort"),
    }
}

fn texte(octets: &[u8]) -> String {
    octets.iter().map(|b| char::from(*b)).collect()
}

#[test]
fn dpae_generation_cdi_reference() {
    let d = generer(&catalogue(), &embauche(), &parametres(8)).unwrap();
    assert!(
        d.rapport().anomalies.is_empty(),
        "{:?}",
        d.rapport().anomalies
    );
    let t = texte(d.octets());
    assert!(
        t.contains("S10.G00.00.005,'01'\n"),
        "toujours un envoi d'essai"
    );
    assert!(t.contains("S20.G00.05.001,'10'\n"));
    assert!(t.contains("S21.G00.40.082,'120'\n"));
    fige("dpae_cdi.dsn", d.octets());
}

#[test]
fn dpae_generation_cdd_numero_technique_ne_a_l_etranger() {
    let mut e = embauche();
    e.salarie.identifiant = IdentifiantSalarie::NumeroTechniqueTemporaire(
        DonneePersonnelle::nouvelle("29999999800001"),
    );
    e.salarie.sexe = Sexe::Feminin;
    e.salarie.lieu_naissance = LieuNaissance::Etranger {
        code_pays: DonneePersonnelle::nouvelle("BE"),
        libelle_pays: DonneePersonnelle::nouvelle("BELGIQUE"),
        localite: DonneePersonnelle::nouvelle("BRUXELLES"),
    };
    e.contrat.nature = NatureContrat::CddPrive {
        fin_previsionnelle: date(30, 6, 2027),
    };
    e.contrat.periode_essai_jours = None;
    e.contrat.libelle_emploi = None;
    let d = generer(&catalogue(), &e, &parametres(8)).unwrap();
    assert!(
        d.rapport().anomalies.is_empty(),
        "{:?}",
        d.rapport().anomalies
    );
    let t = texte(d.octets());
    assert!(!t.contains("S21.G00.30.001"));
    assert!(t.contains("S21.G00.30.014,'99'\n"));
    assert!(t.contains("S21.G00.40.010,'30062027'\n"));
    fige("dpae_cdd_ntt_etranger.dsn", d.octets());
}

#[test]
fn dpae_generation_medecine_interne_contact_17() {
    let mut e = embauche();
    e.salarie.sante_travail = ServiceSanteTravail::Interne;
    e.contacts.autres.push(ContactDeclare {
        coordonnees: e.contacts.premier.coordonnees.clone(),
        objet: ObjetContact::MedecineInterne,
    });
    let d = generer(&catalogue(), &e, &parametres(8)).unwrap();
    assert!(
        d.rapport().anomalies.is_empty(),
        "{:?}",
        d.rapport().anomalies
    );
    fige("dpae_cdi_medecine_interne.dsn", d.octets());
    // Contrôle positif : sans le contact 17, refus.
    e.contacts.autres.clear();
    assert!(refus(&e, 8).contains(&"S20.G00.07.004/CCH-11".to_owned()));
}

#[test]
fn dpae_generation_deterministe() {
    let a = generer(&catalogue(), &embauche(), &parametres(8)).unwrap();
    let b = generer(&catalogue(), &embauche(), &parametres(8)).unwrap();
    assert_eq!(a.octets(), b.octets());
    assert_eq!(a.empreinte_hex(), b.empreinte_hex());
    assert_eq!(a.empreinte_hex().len(), 64);
}

#[test]
fn dpae_refus_periode_essai_cdi_absente() {
    let mut e = embauche();
    e.contrat.periode_essai_jours = None;
    assert!(refus(&e, 8).contains(&"S21.G00.40.082/CCH-11".to_owned()));
}

#[test]
fn dpae_refus_periode_essai_cdd_de_plus_de_six_mois() {
    let mut e = embauche();
    e.contrat.periode_essai_jours = None;
    // 11/01/2027 + 6 mois = 11/07/2027 : le 11/07 est accepté, le 12/07 exige la période d'essai.
    e.contrat.nature = NatureContrat::CddPrive {
        fin_previsionnelle: date(11, 7, 2027),
    };
    assert!(generer(&catalogue(), &e, &parametres(8)).is_ok());
    e.contrat.nature = NatureContrat::CddPrive {
        fin_previsionnelle: date(12, 7, 2027),
    };
    assert!(refus(&e, 8).contains(&"S21.G00.40.082/CCH-12".to_owned()));
}

#[test]
fn dpae_refus_cdd_fin_avant_debut() {
    let mut e = embauche();
    e.contrat.nature = NatureContrat::CddPrive {
        fin_previsionnelle: date(10, 1, 2027),
    };
    assert!(refus(&e, 8).contains(&"S21.G00.40.010/CCH-11".to_owned()));
}

#[test]
fn dpae_refus_identifiants_invalides() {
    let mut e = embauche();
    e.entreprise.siren = "999999981".to_owned();
    let l = refus(&e, 8);
    assert!(l.contains(&"S21.G00.06.001/CSL-11".to_owned()), "{l:?}");
    let mut e = embauche();
    e.etablissement.nic = "00018".to_owned();
    assert!(refus(&e, 8).contains(&"S21.G00.11.001/CSL-12".to_owned()));
    let mut e = embauche();
    e.salarie.identifiant = IdentifiantSalarie::Nir(DonneePersonnelle::nouvelle("1860375999001"));
    assert!(refus(&e, 8).contains(&"S21.G00.30.006/CCH-11".to_owned()));
}

#[test]
fn dpae_refus_dispositif_interdit_en_dpae() {
    let mut e = embauche();
    e.contrat.dispositif_politique_publique = Some("99".to_owned());
    assert!(refus(&e, 8).contains(&"S21.G00.40.008/CCH-17".to_owned()));
    e.contrat.dispositif_politique_publique = Some("61".to_owned());
    assert!(generer(&catalogue(), &e, &parametres(8)).is_ok());
}

#[test]
fn dpae_refus_champ_vide_ou_trop_long() {
    let mut e = embauche();
    e.salarie.nom_famille = DonneePersonnelle::nouvelle("");
    assert!(matches!(
        generer(&catalogue(), &e, &parametres(8)),
        Err(ErreurGeneration::Ecriture { .. })
    ));
    let mut e = embauche();
    e.salarie.prenoms = DonneePersonnelle::nouvelle("A".repeat(81));
    assert!(refus(&e, 8).contains(&"S21.G00.30.004/GEN-LONGUEUR".to_owned()));
    let mut e = embauche();
    e.salarie.nom_famille = DonneePersonnelle::nouvelle("ÉLÈVE\u{2019}");
    assert!(matches!(
        generer(&catalogue(), &e, &parametres(8)),
        Err(ErreurGeneration::Ecriture { .. })
    ));
}

#[test]
fn dpae_refus_ne_divulgue_aucune_valeur() {
    let mut e = embauche();
    e.salarie.identifiant = IdentifiantSalarie::Nir(DonneePersonnelle::nouvelle("1860375999001"));
    let err = generer(&catalogue(), &e, &parametres(8)).unwrap_err();
    let rendu = format!("{err} {err:?}");
    for v in ["1860375999001", NOM, PRENOMS, VOIE, "15031985"] {
        assert!(!rendu.contains(v), "valeur divulguée dans l'erreur");
    }
}

/// Deux dossiers employeurs générés en parallèle : chaque fichier ne porte que les identifiants
/// de son dossier.
#[test]
fn tenant_dpae_deux_dossiers_en_parallele() {
    let a = embauche();
    let mut b = embauche();
    b.entreprise.siren = "999999964".to_owned();
    b.emetteur.siren = "999999964".to_owned();
    b.etablissement.nic = "00011".to_owned();
    b.emetteur.nic = "00011".to_owned();
    b.salarie.identifiant = IdentifiantSalarie::Nir(DonneePersonnelle::nouvelle("2850375999002"));
    b.salarie.sexe = Sexe::Feminin;
    let (fa, fb) = std::thread::scope(|s| {
        let ha = s.spawn(|| generer(&catalogue(), &a, &parametres(8)).unwrap());
        let hb = s.spawn(|| generer(&catalogue(), &b, &parametres(8)).unwrap());
        (ha.join().unwrap(), hb.join().unwrap())
    });
    let (ta, tb) = (texte(fa.octets()), texte(fb.octets()));
    assert!(ta.contains("999999980") && !ta.contains("999999964") && !ta.contains("2850375999002"));
    assert!(tb.contains("999999964") && !tb.contains("999999980") && !tb.contains(NIR));
    // Contrôle positif : le test détecte bien un mélange.
    let melange = format!("{ta}{tb}");
    assert!(melange.contains("999999980") && melange.contains("999999964"));
}
