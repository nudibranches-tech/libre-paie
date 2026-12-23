//! Génération de la DSN mensuelle à partir des bulletins de référence du moteur
//! (`tests/golden/cas/`), avec des salariés et un établissement FICTIFS (`tests/donnees/`).
//!
//! Les fichiers produits sont figés dans `fixtures/dsn/generees/` (comparaison octet pour octet) ;
//! `DSN_REGENERER=1 cargo test -p paie-dsn --test generation` les réécrit. Ils ont été passés à
//! DSN-Val en local (hors CI) : voir `fixtures/dsn/generees/README.md`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::cloned_ref_to_slice_refs
)]

mod commun;

use std::collections::BTreeMap;
use std::path::PathBuf;

use paie_dsn::generateur::{ErreurGeneration, SalarieEntree};
use paie_dsn::{Correspondance, DsnMensuelleEntree, Norme, generer};
use paie_moteur::BulletinScelle as Paie;
use paie_moteur::TempsTravail;
use paie_referentiel::Referentiel;
use paie_types::Periode;

fn donnees(nom: &str) -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/donnees")
            .join(nom),
    )
    .unwrap()
}

fn etablissement() -> DsnMensuelleEntree {
    toml::from_str(&donnees("etablissement.toml")).unwrap()
}

fn modeles() -> BTreeMap<String, SalarieEntree> {
    toml::from_str(&donnees("salaries.toml")).unwrap()
}

/// Écrit un nombre exact avec deux décimales (données de test, pas de calcul de paie).
fn deux_decimales(n: &paie_moteur::Nombre) -> String {
    let c = n.valeur() * num_rational::BigRational::from_integer(100.into());
    assert!(c.is_integer(), "{n} n'a pas deux décimales");
    let c = c.to_integer();
    format!("{}.{:0>2}", &c / 100, &c % 100)
}

/// Salarié fictif d'un cas : modèle cadre ou ETAM, contrat et heures tirés des entrées du cas.
fn salarie(p: &Paie, rang: usize) -> SalarieEntree {
    let m = modeles();
    let cadre = matches!(
        p.entrees().contrat.statut,
        paie_moteur::Statut::IngenieurCadre
    );
    let mut s = m[if cadre { "cadre" } else { "etam" }].clone();
    s.contrat.numero = format!("C{}-{rang:04}", p.entrees().contrat.date_debut.year());
    let mois = p.bulletin().periode;
    // Ancienneté dans l'entreprise en mois commencés (donnée déclarative fictive du test).
    let debut = p.entrees().contrat.date_debut;
    let mois_ecoules = (i32::from(mois.annee()) - debut.year()) * 12 + i32::from(mois.mois())
        - i32::from(u8::from(debut.month()))
        + 1;
    for a in &mut s.anciennetes {
        a.valeur = mois_ecoules.to_string();
    }
    s.date_versement = paie_referentiel::time::Date::from_calendar_date(
        i32::from(mois.annee()),
        paie_referentiel::time::Month::try_from(mois.mois()).unwrap(),
        mois.nombre_de_jours(),
    )
    .unwrap();
    // Identifiant du taux PAS (retour CRM, fictif) : seulement pour un taux transmis par la DGFiP.
    s.identifiant_taux_pas = (p.bulletin().pas.type_taux == "personnalise").then(|| {
        s.identifiant_taux_pas
            .clone()
            .unwrap_or_else(|| "100000002".to_owned())
    });
    if let TempsTravail::Heures {
        heures_mensuelles,
        temps_partiel,
        ..
    } = &p.entrees().contrat.temps_travail
    {
        s.contrat.quotite = deux_decimales(heures_mensuelles);
        s.contrat.quotite_reference = "151.67".to_owned();
        if *temps_partiel {
            s.contrat.modalite_temps = "20".to_owned();
        }
        // Heures rémunérées : unités du mois moins les absences (donnée déclarative du test).
        let v = &p.entrees().variables;
        let mut h = heures_mensuelles.valeur().clone();
        for a in &v.absences {
            h -= heures_mensuelles.valeur() * a.unites.valeur() / v.unites_theoriques_mois.valeur();
        }
        s.heures_remunerees = Some(deux_decimales(&paie_moteur::Nombre(h.round())));
    }
    s
}

fn entree(paies: &[Paie]) -> DsnMensuelleEntree {
    let mut e = etablissement();
    let mois = paies[0].bulletin().periode;
    e.declaration.mois = mois;
    let suivant = mois.suivante().unwrap();
    e.declaration.date_constitution = paie_referentiel::time::Date::from_calendar_date(
        i32::from(suivant.annee()),
        paie_referentiel::time::Month::try_from(suivant.mois()).unwrap(),
        5,
    )
    .unwrap();
    e.salaries = paies
        .iter()
        .enumerate()
        .map(|(i, p)| salarie(p, i + 1))
        .collect();
    e
}

fn generees() -> PathBuf {
    commun::racine().join("fixtures/dsn/generees")
}

fn referentiel() -> Referentiel {
    commun::referentiel_golden()
}

/// Génère et compare au fichier figé (ou le réécrit avec `DSN_REGENERER=1`).
fn verifier_fige(nom: &str, paies: &[Paie]) -> paie_dsn::DsnGeneree {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let e = entree(paies);
    let dsn = generer(&norme, &table, &r, &e, paies).unwrap_or_else(|err| panic!("{nom} : {err}"));
    assert!(dsn.essai());
    assert!(dsn.rapport().sans_anomalie_bloquante());
    // Déterminisme : deux générations, mêmes octets.
    let bis = generer(&norme, &table, &r, &e, paies).unwrap();
    assert_eq!(
        dsn.octets(),
        bis.octets(),
        "{nom} : génération non déterministe"
    );
    let chemin = generees().join(format!("{nom}.dsn"));
    if std::env::var_os("DSN_REGENERER").is_some() {
        std::fs::create_dir_all(generees()).unwrap();
        std::fs::write(&chemin, dsn.octets()).unwrap();
    }
    let fige = std::fs::read(&chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
    assert!(
        fige == dsn.octets(),
        "{nom} : différent du fichier figé {chemin:?}"
    );
    dsn
}

#[test]
fn dsn_generation_deux_salaries_decembre_2026() {
    let r = referentiel();
    let paies = vec![
        commun::paie_du_cas(&r, "01-cadre-forfait-jours-au-dessus-du-plafond"),
        commun::paie_du_cas(&r, "02-etam-35h-au-smic"),
    ];
    let dsn = verifier_fige("deux-salaries-2026-12", &paies);
    // Aucun bulletin n'est émissible aujourd'hui, et la table n'est pas validée : avertissements.
    assert!(
        dsn.avertissements()
            .iter()
            .any(|a| a.contains("non émissible"))
    );
    assert!(
        dsn.avertissements()
            .iter()
            .any(|a| a.contains("correspondance non validée"))
    );
}

#[test]
fn dsn_generation_cas_de_reference_declarables() {
    let r = referentiel();
    for nom in [
        "01-cadre-forfait-jours-au-dessus-du-plafond",
        "02-etam-35h-au-smic",
        "03-entree-en-cours-de-mois",
        "04-temps-partiel",
        "07-conges-dixieme",
        "08-conges-maintien",
        "10-cadre-au-dessus-de-4-plafonds",
    ] {
        verifier_fige(nom, &[commun::paie_du_cas(&r, nom)]);
    }
}

#[test]
fn dsn_generation_cas_non_pris_en_charge_echec_ferme() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    for (nom, motif) in [
        ("05-arret-maladie-maintien-syntec", "S21.G00.60"),
        ("06-heures-supplementaires", "heures supplémentaires"),
        ("09-sortie-solde-conges", "S21.G00.62"),
    ] {
        let paies = [commun::paie_du_cas(&r, nom)];
        match generer(&norme, &table, &r, &entree(&paies), &paies) {
            Err(ErreurGeneration::NonDeclarable { motif: m, .. }) => {
                assert!(m.contains(motif), "{nom} : {m}");
            }
            autre => panic!("{nom} : refus attendu, obtenu {autre:?}"),
        }
    }
}

#[test]
fn dsn_generation_envoi_reel_refuse_sans_emissibilite_ni_validation() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let paies = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    let mut e = entree(&paies);
    e.demande_envoi_reel = true;
    match generer(&norme, &table, &r, &e, &paies) {
        Err(ErreurGeneration::EnvoiReelRefuse { motifs }) => {
            assert!(motifs.iter().any(|m| m.contains("non émissible")));
        }
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
}

#[test]
fn dsn_generation_bulletin_incoherent_refuse() {
    // Falsifier un bulletin (entrées modifiées après coup, ligne ajoutée, émissibilité forcée) ne
    // compile plus : le générateur ne lit que des `BulletinScelle` (doctests `compile_fail` de
    // `generateur.rs`). Restent les incohérences entre la DSN et des paies authentiques.
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let base = commun::paie_du_cas(&r, "02-etam-35h-au-smic");
    assert!(base.verifier());
    // Contrôle positif : la paie intacte passe.
    let e = entree(std::slice::from_ref(&base));
    assert!(generer(&norme, &table, &r, &e, std::slice::from_ref(&base)).is_ok());
    // Bulletin d'un autre mois que la déclaration.
    let mut e2 = e.clone();
    e2.declaration.mois = Periode::new(2027, 1).unwrap();
    assert!(matches!(
        generer(&norme, &table, &r, &e2, std::slice::from_ref(&base)),
        Err(ErreurGeneration::NonDeclarable { .. })
    ));
    // IDCC absent du dossier (bulletin recalculé et scellé sans IDCC) : convention différente de
    // celle de l'établissement déclaré.
    let sans_idcc = commun::paie_du_cas_modifiee(&r, "02-etam-35h-au-smic", |x| {
        x.dossier.idcc = None;
    });
    match generer(&norme, &table, &r, &e, &[sans_idcc]) {
        Err(ErreurGeneration::NonDeclarable { motif, .. }) => assert!(motif.contains("convention")),
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
    // Valeur hors format : NIR sur 12 chiffres, refusé par le validateur natif.
    let mut e3 = e.clone();
    e3.salaries[0].identite.nir = "190037599900".to_owned();
    assert!(matches!(
        generer(&norme, &table, &r, &e3, std::slice::from_ref(&base)),
        Err(ErreurGeneration::ValidationNative { .. })
    ));
    // Lieu de naissance (S21.G00.30.007) donné sous forme de code commune : refus (la rubrique
    // attend le nom de la localité en toutes lettres, cahier CT2027.1.3 consulté le 2026-12-19).
    let mut e4 = e.clone();
    e4.salaries[0].identite.lieu_naissance = Some("75056".to_owned());
    match generer(&norme, &table, &r, &e4, std::slice::from_ref(&base)) {
        Err(ErreurGeneration::NonDeclarable { motif, .. }) => {
            assert!(motif.contains("lieu de naissance"), "{motif}");
        }
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
    let texte: String = generer(&norme, &table, &r, &e, std::slice::from_ref(&base))
        .unwrap()
        .octets()
        .iter()
        .map(|c| char::from(*c))
        .collect();
    assert!(texte.contains("S21.G00.30.007,'PARIS'"));
    // Autant de paies que de salariés.
    assert!(matches!(
        generer(&norme, &table, &r, &e, &[base.clone(), base]),
        Err(ErreurGeneration::Entree { .. })
    ));
}

/// Types des rémunérations (S21.G00.51.011) qui portent un bloc activité (S21.G00.53), dans
/// l'ordre du fichier.
fn parents_des_activites(octets: &[u8]) -> Vec<String> {
    let mut type_remuneration = String::new();
    let mut parents = Vec::new();
    for l in paie_dsn::physique::lire(octets).unwrap() {
        if l.rubrique == "S21.G00.51.011" {
            type_remuneration.clone_from(&l.valeur);
        }
        if l.rubrique == "S21.G00.53.001" {
            parents.push(type_remuneration.clone());
        }
    }
    parents
}

/// L'activité d'un contrat en heures se rattache à la rémunération de type 002 (cahier
/// CT2027.1.3, consulté le 2026-12-19 : définition du bloc S21.G00.53 et S21.G00.53.001/CCH-11 ;
/// seule l'unité 40 va sous le type 001). Attendu lu dans le cahier, pas dans le code.
#[test]
fn dsn_generation_activite_sous_la_remuneration_002() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    for nom in [
        "02-etam-35h-au-smic",
        "03-entree-en-cours-de-mois",
        "04-temps-partiel",
        "07-conges-dixieme",
        "08-conges-maintien",
    ] {
        let paies = [commun::paie_du_cas(&r, nom)];
        let dsn = generer(&norme, &table, &r, &entree(&paies), &paies).unwrap();
        assert_eq!(parents_des_activites(dsn.octets()), ["002"], "{nom}");
    }
    // Forfait jours : aucune activité déclarée.
    let paies = [commun::paie_du_cas(
        &r,
        "01-cadre-forfait-jours-au-dessus-du-plafond",
    )];
    let dsn = generer(&norme, &table, &r, &entree(&paies), &paies).unwrap();
    assert!(parents_des_activites(dsn.octets()).is_empty());
    // La table doit désigner exactement une rémunération porteuse de l'activité.
    assert!(table_mutee(&norme, "porte_activite = true\n", "").is_err());
    // Contrat en heures sans heures rémunérées : refus.
    let paies = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    let mut e = entree(&paies);
    e.salaries[0].heures_remunerees = None;
    assert!(matches!(
        generer(&norme, &table, &r, &e, &paies),
        Err(ErreurGeneration::NonDeclarable { .. })
    ));
}

/// La rémunération 002 est requise en DSN mensuelle pour tout contrat (S21.G00.51.011/CCH-11,
/// cahier CT2027.1.3 consulté le 2026-12-19), assujetti ou non à l'assurance chômage.
#[test]
fn dsn_generation_remuneration_002_sans_assurance_chomage() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    for nom in [
        "01-cadre-forfait-jours-au-dessus-du-plafond",
        "02-etam-35h-au-smic",
    ] {
        let paies = [commun::paie_du_cas_modifiee(&r, nom, |x| {
            x.contrat.assujetti_assurance_chomage = false;
        })];
        let dsn = generer(&norme, &table, &r, &entree(&paies), &paies)
            .unwrap_or_else(|err| panic!("{nom} : {err}"));
        let types: Vec<String> = paie_dsn::physique::lire(dsn.octets())
            .unwrap()
            .into_iter()
            .filter(|l| l.rubrique == "S21.G00.51.011")
            .map(|l| l.valeur)
            .collect();
        assert!(types.iter().any(|t| t == "002"), "{nom} : {types:?}");
    }
}

/// L'identifiant du taux PAS (S21.G00.50.008) n'accompagne que le type de taux « 01 - taux
/// transmis par la DGFiP », où il est obligatoire (S21.G00.50.008/CCH-11 et définition de la
/// rubrique, cahier CT2027.1.3 consulté le 2026-12-19).
#[test]
fn dsn_generation_identifiant_taux_pas_reserve_au_type_01() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let rubrique = |o: &[u8], id: &str| -> Vec<String> {
        paie_dsn::physique::lire(o)
            .unwrap()
            .into_iter()
            .filter(|l| l.rubrique == id)
            .map(|l| l.valeur)
            .collect()
    };
    // Taux personnalisé : type 01 et identifiant.
    let cadre = [commun::paie_du_cas(
        &r,
        "01-cadre-forfait-jours-au-dessus-du-plafond",
    )];
    let dsn = generer(&norme, &table, &r, &entree(&cadre), &cadre).unwrap();
    assert_eq!(rubrique(dsn.octets(), "S21.G00.50.007"), ["01"]);
    assert_eq!(rubrique(dsn.octets(), "S21.G00.50.008").len(), 1);
    let mut sans = entree(&cadre);
    sans.salaries[0].identifiant_taux_pas = None;
    assert!(matches!(
        generer(&norme, &table, &r, &sans, &cadre),
        Err(ErreurGeneration::NonDeclarable { .. })
    ));
    // Barème (type 13) : aucun identifiant ; en fournir un est refusé.
    let etam = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    let dsn = generer(&norme, &table, &r, &entree(&etam), &etam).unwrap();
    assert_eq!(rubrique(dsn.octets(), "S21.G00.50.007"), ["13"]);
    assert!(rubrique(dsn.octets(), "S21.G00.50.008").is_empty());
    let mut avec = entree(&etam);
    avec.salaries[0].identifiant_taux_pas = Some("100000002".to_owned());
    assert!(matches!(
        generer(&norme, &table, &r, &avec, &etam),
        Err(ErreurGeneration::NonDeclarable { .. })
    ));
}

/// Au barème, un CDD court ou à terme imprécis appellerait la valeur convenue de S21.G00.50.008
/// (définition de la rubrique, cahier CT2027.1.3 consulté le 2026-12-19), dont l'usage hors du
/// type 01 n'est pas tranché : la DSN est refusée, jamais émise sans la rubrique. Contrôle
/// positif : le même salarié en CDI au barème passe.
#[test]
fn dsn_generation_contrat_court_au_bareme_refuse() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let etam = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    assert!(generer(&norme, &table, &r, &entree(&etam), &etam).is_ok());
    // Contrat court (deux mois au plus, dans ses deux premiers mois) au barème : refus.
    let court = [commun::paie_du_cas_modifiee(
        &r,
        "02-etam-35h-au-smic",
        |x| {
            x.contrat.contrat_court_premiers_mois = true;
        },
    )];
    assert_eq!(court[0].bulletin().pas.type_taux, "non_personnalise");
    let mut court_cdd = entree(&court);
    court_cdd.salaries[0].contrat.nature = "02".to_owned();
    let refus = generer(&norme, &table, &r, &court_cdd, &court);
    assert!(
        matches!(&refus, Err(ErreurGeneration::NonDeclarable { motif, .. }) if motif.contains("S21.G00.50.008")),
        "{refus:?}"
    );
    // CDD (02) au barème : terme initial inconnu de l'entrée, refus.
    let mut cdd = entree(&etam);
    cdd.salaries[0].contrat.nature = "02".to_owned();
    let refus = generer(&norme, &table, &r, &cdd, &etam);
    assert!(
        matches!(&refus, Err(ErreurGeneration::NonDeclarable { motif, .. }) if motif.contains("S21.G00.50.008")),
        "{refus:?}"
    );
    // Taux transmis par la DGFiP (type 01) : la nature du contrat ne déclenche pas ce refus ; le
    // CDD est arrêté plus loin par le validateur natif (date de fin prévisionnelle non émise).
    let cadre = [commun::paie_du_cas(
        &r,
        "01-cadre-forfait-jours-au-dessus-du-plafond",
    )];
    let mut cdd = entree(&cadre);
    cdd.salaries[0].contrat.nature = "02".to_owned();
    let suite = generer(&norme, &table, &r, &cdd, &cadre);
    assert!(
        matches!(&suite, Err(ErreurGeneration::ValidationNative { controles }) if controles == &["S21.G00.40.010/CCH-12"]),
        "{suite:?}"
    );
}

/// Valeur d'une rubrique, dans l'ordre du fichier.
fn valeurs(octets: &[u8], id: &str) -> Vec<String> {
    paie_dsn::physique::lire(octets)
        .unwrap()
        .into_iter()
        .filter(|l| l.rubrique == id)
        .map(|l| l.valeur)
        .collect()
}

/// Montant net versé (S21.G00.50.004). Source : cahier technique DSN CT2027.1.3 (norme P27V01,
/// daté du 2026-10-28), bloc S21.G00.50, définition de la rubrique, consultée le 2026-12-19 : la
/// rémunération nette fiscale (S21.G00.50.002), moins la CSG non déductible, moins la CRDS, moins
/// la part patronale « frais de santé » réintégrée dans la base fiscale ; le prélèvement à la
/// source n'est pas déduit.
///
/// Attendus calculés à la main, hors du moteur, à partir des taux 2026 (CSG non déductible
/// 2,40 % et CRDS 0,50 % ; arrondi au centime le plus proche par ligne), des contrats de
/// protection sociale fictifs du dossier (`tests/golden/contrats-psc.toml`) et du net fiscal
/// recalculé dans les cas de référence. L'assiette de la CSG et de la CRDS comprend les
/// contributions patronales de prévoyance et de santé, sans réduction pour frais professionnels
/// (CSS L. 136-1-1 I, L. 136-2 I 1°) ; la part patronale de santé est réintégrée au net fiscal
/// (CGI 83 1° quater) puis retirée du net versé :
/// - cadre au forfait jours, brut 5 500,00, taux PAS transmis 11,20 % : assiette CSG/CRDS
///   5 500,00 × 98,25 % = 5 403,75, plus prévoyance 60,08 + 8,97 et santé 40,25 patronales
///   (109,30) = 5 513,05 ; CSG non déductible 5 513,05 × 2,40 % = 132,3132, soit 132,31 ;
///   CRDS 5 513,05 × 0,50 % = 27,56525, soit 27,57 ; net fiscal 4 502,85 ; net versé
///   4 502,85 − 132,31 − 27,57 − santé patronale 40,25 = 4 302,72 (et non 4 302,72 − 504,32 de
///   PAS = 3 798,40) ;
/// - ETAM à 35 heures, brut 1 897,39, barème à taux nul : assiette 1 864,19 + prévoyance 8,54 et
///   santé 48,30 patronales (56,84) = 1 921,03 ; CSG non déductible 46,10472, soit 46,10 ; CRDS
///   9,60515, soit 9,61 ; net fiscal 1 560,67 ; net versé 1 560,67 − 46,10 − 9,61 − 48,30 =
///   1 456,66.
#[test]
fn regle_dsn_montant_net_verse_avant_pas() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    for (cas, net_fiscal, pas, net_verse) in [
        (
            "01-cadre-forfait-jours-au-dessus-du-plafond",
            "4502.85",
            "504.32",
            "4302.72",
        ),
        ("02-etam-35h-au-smic", "1560.67", "0.00", "1456.66"),
    ] {
        let paies = [commun::paie_du_cas(&r, cas)];
        let dsn = generer(&norme, &table, &r, &entree(&paies), &paies).unwrap();
        assert_eq!(
            valeurs(dsn.octets(), "S21.G00.50.002"),
            [net_fiscal],
            "{cas}"
        );
        assert_eq!(valeurs(dsn.octets(), "S21.G00.50.009"), [pas], "{cas}");
        assert_eq!(
            valeurs(dsn.octets(), "S21.G00.50.004"),
            [net_verse],
            "{cas}"
        );
    }
}

/// La part patronale de santé réintégrée au net fiscal est retirée du montant net versé
/// (définition de S21.G00.50.004, cahier CT2027.1.3, consultée le 2026-12-19) : une table qui
/// l'oublierait déclarerait 1 504,96 € au lieu de 1 456,66 € pour l'ETAM du cas 02 (48,30 € de
/// trop) ; le générateur la refuse, car le montant ne retombe plus sur le net à payer avant
/// impôt. Contrôle positif : la table du dépôt passe (test précédent).
#[test]
fn regle_dsn_net_verse_sans_la_part_patronale_de_sante_refuse() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let texte = paie_dsn::correspondance::P27V01.replace(r#", "-frais_sante.patronal"]"#, "]");
    assert_ne!(texte, paie_dsn::correspondance::P27V01, "terme introuvable");
    let table = Correspondance::charger(&texte, &norme).unwrap();
    let paies = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    match generer(&norme, &table, &r, &entree(&paies), &paies) {
        Err(ErreurGeneration::NonDeclarable { motif, .. }) => {
            assert!(motif.contains("S21.G00.50.004"), "{motif}");
        }
        autre => panic!("refus attendu, obtenu {:?}", autre.map(|_| ())),
    }
}

/// Valeurs d'un bloc du fichier produit, relu par le parseur (indépendamment du générateur).
fn blocs(dsn: &paie_dsn::DsnGeneree, bloc: &str) -> Vec<BTreeMap<String, String>> {
    let norme = Norme::p27v01().unwrap();
    let lignes = paie_dsn::physique::lire(dsn.octets()).unwrap();
    let (m, _) = paie_dsn::message::structurer(&norme, &lignes);
    m.occurrences(bloc)
        .iter()
        .map(|n| {
            [
                "001", "002", "003", "004", "005", "006", "007", "012", "013",
            ]
            .iter()
            .filter_map(|r| n.valeur(r).map(|v| ((*r).to_owned(), v.to_owned())))
            .collect()
        })
        .collect()
}

/// Bases 31 du fichier : (identifiant d'affiliation, montant 78.004, composants (type, montant),
/// cotisations (code, montant 81.004, une rubrique 81.002/003/005/007 présente)).
type Base31 = (
    String,
    String,
    Vec<(String, String)>,
    Vec<(String, String, bool)>,
);

fn bases_31(dsn: &paie_dsn::DsnGeneree) -> Vec<Base31> {
    let norme = Norme::p27v01().unwrap();
    let lignes = paie_dsn::physique::lire(dsn.octets()).unwrap();
    let (m, _) = paie_dsn::message::structurer(&norme, &lignes);
    m.occurrences("S21.G00.78")
        .iter()
        .filter(|b| b.valeur("001") == Some("31"))
        .map(|b| {
            (
                b.valeur("005").unwrap_or_default().to_owned(),
                b.valeur("004").unwrap().to_owned(),
                b.enfants_de("S21.G00.79")
                    .map(|c| {
                        (
                            c.valeur("001").unwrap().to_owned(),
                            c.valeur("004").unwrap().to_owned(),
                        )
                    })
                    .collect(),
                b.enfants_de("S21.G00.81")
                    .map(|c| {
                        (
                            c.valeur("001").unwrap().to_owned(),
                            c.valeur("004").unwrap_or_default().to_owned(),
                            ["002", "003", "005", "007"]
                                .iter()
                                .any(|r| c.valeur(r).is_some()),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

/// Montants de la protection sociale complémentaire et du forfait social déclarés, attendus
/// recalculés depuis la définition des rubriques (cahier technique CT2027.1.3, blocs S21.G00.78,
/// 79 et 81, consulté le 2026-12-23 : base 31 toujours à zéro pour un organisme complémentaire ;
/// composant = paramètre du calcul de la cotisation ; cotisation 059 = montant TOTAL de la
/// cotisation du salarié pour l'affiliation, sans organisme, assiette ni taux) et du tableau
/// d'équivalence DI/DA de l'Urssaf (version 1.9, CTP 479 : base 05, code 071 avec assiette,
/// montant et taux ; cotisation agrégée 479, qualifiant 920, assiette seule arrondie à l'euro),
/// à partir des taux du contrat fictif (`tests/golden/contrats-psc.toml`) et du forfait social à
/// 8 % (CSS L. 137-15 et L. 137-16, `forfait-social-prevoyance`). Attendus recalculés à la main
/// par un relecteur indépendant, sans le moteur ni le générateur (2026-12-23). Chaque cas
/// distingue le montant déclaré de son voisin :
/// - cas 10 (cadre, 18 000 €, plafond 4 005 €) : tranche 1 = 4 005,00, tranche 2 = 13 995,00
///   (distinctes du brut) ; prévoyance 059 = 0 + arrondi(4 005 × 1,5 %) 60,08 +
///   arrondi(13 995 × 0,6 %) 83,97 × 2 = 228,02 (la seule part patronale ferait 144,05) ; santé
///   059 = 40,25 + 40,25 = 80,50 (part patronale seule : 40,25) ; forfait social : assiette
///   60,08 + 83,97 + 40,25 = 184,30 (contributions patronales seules), montant
///   arrondi(184,30 × 8 %) = 14,74, CTP 479 : 184,00 ;
/// - cas 02 (ETAM, brut 1 897,39 sous le plafond) : un seul composant, tranche 1 = 1 897,39 ;
///   prévoyance 059 = arrondi(1 897,39 × 0,40 %) 7,59 + arrondi(1 897,39 × 0,45 %) 8,54 = 16,13 ;
///   santé 059 = 32,20 + 48,30 = 80,50 ; forfait social : assiette 8,54 + 48,30 = 56,84, montant
///   4,55, CTP 479 : 57,00 ;
/// - cas 01 + 02 : CTP 479 sur la somme des assiettes, 109,30 + 56,84 = 166,14 → 166,00 (ces cas
///   ne distinguent pas « somme puis arrondi » de « arrondis puis somme » : l'arrondi du bordereau
///   est vérifié par `dsn_generation_invariants_du_fichier`).
#[test]
fn regle_dsn_protection_sociale_complementaire_et_forfait_social() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let cas = |nom: &str| {
        let paies = [commun::paie_du_cas(&r, nom)];
        generer(&norme, &table, &r, &entree(&paies), &paies).unwrap()
    };
    let c = |v: &[(&str, &str)]| -> Vec<(String, String)> {
        v.iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect()
    };
    let cotisation = |m: &str| vec![("059".to_owned(), m.to_owned(), false)];
    let d10 = cas("10-cadre-au-dessus-de-4-plafonds");
    assert_eq!(
        bases_31(&d10),
        vec![
            (
                "1".to_owned(),
                "0.00".to_owned(),
                c(&[("11", "4005.00"), ("24", "13995.00")]),
                cotisation("228.02"),
            ),
            (
                "2".to_owned(),
                "0.00".to_owned(),
                c(&[("20", "80.50")]),
                cotisation("80.50"),
            ),
        ]
    );
    let forfait = |d: &paie_dsn::DsnGeneree| -> [String; 5] {
        let base = blocs(d, "S21.G00.78")
            .into_iter()
            .find(|b| b["001"] == "05")
            .unwrap();
        let ind = blocs(d, "S21.G00.81")
            .into_iter()
            .find(|b| b["001"] == "071")
            .unwrap();
        assert_eq!(ind["002"], "78861779300013", "SIRET de l'Urssaf");
        let agr = blocs(d, "S21.G00.23")
            .into_iter()
            .find(|b| b["001"] == "479")
            .unwrap();
        assert_eq!(agr["002"], "920");
        assert!(!agr.contains_key("003") && !agr.contains_key("005"));
        [
            base["004"].clone(),
            ind["003"].clone(),
            ind["004"].clone(),
            ind["007"].clone(),
            agr["004"].clone(),
        ]
    };
    assert_eq!(
        forfait(&d10),
        ["184.30", "184.30", "14.74", "8.00", "184.00"].map(str::to_owned)
    );
    let d02 = cas("02-etam-35h-au-smic");
    assert_eq!(
        bases_31(&d02),
        vec![
            (
                "1".to_owned(),
                "0.00".to_owned(),
                c(&[("11", "1897.39")]),
                cotisation("16.13"),
            ),
            (
                "2".to_owned(),
                "0.00".to_owned(),
                c(&[("20", "80.50")]),
                cotisation("80.50"),
            ),
        ]
    );
    assert_eq!(
        forfait(&d02),
        ["56.84", "56.84", "4.55", "8.00", "57.00"].map(str::to_owned)
    );
    let paies = deux_salaries(&r);
    let d = generer(&norme, &table, &r, &entree(&paies), &paies).unwrap();
    let agr = blocs(&d, "S21.G00.23")
        .into_iter()
        .find(|b| b["001"] == "479")
        .unwrap();
    assert_eq!(agr["004"], "166.00");
}

/// Adhésions et affiliations : une adhésion par contrat (S21.G00.15, identifiants 1 et 2,
/// personnel couvert « 01 »), une affiliation par contrat et par salarié (S21.G00.70) qui la
/// référence, option et population recopiées seulement si l'entrée les donne, délégataire
/// recopié ; l'envoi réel est refusé tant que ces déclarations ne sont pas validées.
#[test]
fn dsn_protection_sociale_adhesions_et_affiliations() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let paies = deux_salaries(&r);
    let e = entree(&paies);
    let dsn = generer(&norme, &table, &r, &e, &paies).unwrap();
    let adhesions = blocs(&dsn, "S21.G00.15");
    assert_eq!(adhesions.len(), 2);
    for (a, (reference, organisme, id)) in adhesions.iter().zip([
        ("PREV-FICTIF-001", "A10101", "1"),
        ("SANTE-FICTIF-001", "A10102", "2"),
    ]) {
        assert_eq!(a["001"], reference);
        assert_eq!(a["002"], organisme);
        assert!(!a.contains_key("003"));
        assert_eq!(a["004"], "01");
        assert_eq!(a["005"], id);
    }
    let affiliations = blocs(&dsn, "S21.G00.70");
    assert_eq!(affiliations.len(), 4, "deux salariés, deux contrats");
    let attendu = [
        (None, "CADRES", "1", "1"),
        (Some("BASE"), "CADRES", "2", "2"),
        (None, "NONCADRES", "1", "1"),
        (Some("BASE"), "NONCADRES", "2", "2"),
    ];
    for (a, (option, population, id, adhesion)) in affiliations.iter().zip(attendu) {
        assert_eq!(a.get("004").map(String::as_str), option);
        assert_eq!(a["005"], population);
        assert_eq!(a["012"], id);
        assert_eq!(a["013"], adhesion);
    }
    let mut nue = e.clone();
    for s in &mut nue.salaries {
        for a in &mut s.affiliations {
            a.option = None;
            a.population = None;
        }
    }
    let d = generer(&norme, &table, &r, &nue, &paies).unwrap();
    assert!(
        blocs(&d, "S21.G00.70")
            .iter()
            .all(|a| !a.contains_key("004") && !a.contains_key("005"))
    );
    // Délégataire de gestion : recopié dans le modèle ; sa valeur est contrôlée par une table
    // externe que le validateur natif n'a pas, le fichier sort donc.
    let mut deleg = e.clone();
    deleg.adhesions[0].delegataire = Some("D00001".to_owned());
    let d = generer(&norme, &table, &r, &deleg, &paies).unwrap();
    assert_eq!(blocs(&d, "S21.G00.15")[0]["003"], "D00001");
    let mut reel = e;
    reel.demande_envoi_reel = true;
    match generer(&norme, &table, &r, &reel, &paies) {
        Err(ErreurGeneration::EnvoiReelRefuse { motifs }) => {
            for m in [
                "prévoyance 059",
                "frais de santé 059",
                "adhésion S21.G00.15.004",
            ] {
                assert!(motifs.iter().any(|x| x.contains(m)), "{m} : {motifs:?}");
            }
        }
        autre => panic!("refus du réel attendu, obtenu {:?}", autre.map(|_| ())),
    }
}

/// Échec fermé de la complémentaire : adhésion absente ou en double ; affiliation absente, en
/// double, sans cotisation ou sans déclaration dans la table. Contrôles positifs : l'entrée du
/// dépôt passe ; une adhésion sans salarié affilié sort avec le personnel couvert « 02 ».
#[test]
fn dsn_protection_sociale_donnee_manquante_refusee() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let paies = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    let e = entree(&paies);
    assert!(generer(&norme, &table, &r, &e, &paies).is_ok());
    let refus = |x: &DsnMensuelleEntree, t: &Correspondance, attendu: &str| match generer(
        &norme, t, &r, x, &paies,
    ) {
        Err(
            ErreurGeneration::NonDeclarable { motif, .. } | ErreurGeneration::Entree { motif, .. },
        ) => {
            assert!(motif.contains(attendu), "{attendu} : {motif}");
        }
        autre => panic!("{attendu} : refus attendu, obtenu {:?}", autre.map(|_| ())),
    };
    let mut x = e.clone();
    x.adhesions.remove(0);
    refus(&x, &table, "cotisation prévoyance sans adhésion");
    let mut x = e.clone();
    x.adhesions.push(x.adhesions[1].clone());
    refus(&x, &table, "adhésion frais de santé déclarée deux fois");
    let mut x = e.clone();
    x.salaries[0].affiliations.remove(1);
    refus(
        &x,
        &table,
        "cotisation frais de santé au bulletin sans affiliation",
    );
    let mut x = e.clone();
    let a = x.salaries[0].affiliations[0].clone();
    x.salaries[0].affiliations.push(a);
    refus(&x, &table, "affiliation prévoyance déclarée deux fois");
    // Table sans déclaration de la santé : une affiliation de santé est refusée.
    let texte = paie_dsn::correspondance::P27V01;
    let derniere = texte.rfind("[[complementaire]]").unwrap();
    let sans_sante = texte[..derniere].replace(
        "rubrique = \"frais_sante\"\norganisme = \"complementaire\"",
        "rubrique = \"frais_sante\"\norganisme = \"non_declaree\"\nmotif = \"essai\"",
    );
    let t = Correspondance::charger(&sans_sante, &norme).unwrap();
    refus(
        &e,
        &t,
        "affiliation frais de santé sans déclaration dans la table",
    );
    let mut x = e.clone();
    x.salaries[0].affiliations.remove(1);
    let d = generer(&norme, &t, &r, &x, &paies).unwrap();
    assert!(d.essai());
    assert_eq!(blocs(&d, "S21.G00.15")[1]["004"], "02");
    assert!(blocs(&d, "S21.G00.70").iter().all(|a| a["013"] != "2"));
    // Contrat dont la ligne manque au bulletin mais auquel le salarié est affilié : refusé.
    let fictive = texte
        .replace(
            "rubrique = \"frais_sante\"\norganisme = \"complementaire\"",
            "rubrique = \"frais_sante\"\norganisme = \"non_declaree\"\nmotif = \"essai\"\n[[ligne]]\nrubrique = \"sante_fictive\"\norganisme = \"complementaire\"",
        )
        .replace(
            "lignes = [\"frais_sante\"]\nmontant = [\"frais_sante.total\"]",
            "lignes = [\"sante_fictive\"]\nmontant = [\"sante_fictive.total\"]",
        );
    let t = Correspondance::charger(&fictive, &norme).unwrap();
    refus(
        &e,
        &t,
        "affiliation frais de santé sans cotisation au bulletin",
    );
}

/// Le CTP 479 et le code 071 sont ceux du forfait social à 8 % (table des CTP de l'Urssaf,
/// libellé « forfait social 8 % », consultée le 2026-12-19) : un taux du référentiel qui change
/// (ici 10 %) refuse la DSN au lieu de déclarer sous l'ancien code. Contrôle positif : au taux du
/// référentiel, la DSN sort.
#[test]
fn regle_dsn_forfait_social_taux_du_code_exige() {
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let r = referentiel();
    let paies = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    assert!(generer(&norme, &table, &r, &entree(&paies), &paies).is_ok());
    let r10 = commun::referentiel_golden_modifie(|chemin, texte| {
        if chemin.contains("forfait-social") {
            *texte = texte.replace("\"0.08\"", "\"0.10\"");
        }
    });
    let paies = [commun::paie_du_cas(&r10, "02-etam-35h-au-smic")];
    match generer(&norme, &table, &r10, &entree(&paies), &paies) {
        Err(ErreurGeneration::NonDeclarable { motif, .. }) => {
            assert!(motif.contains("071") && motif.contains("8.00"), "{motif}");
        }
        autre => panic!("refus attendu, obtenu {:?}", autre.map(|_| ())),
    }
}

/// Un versement non soumis ou une autre retenue modifie le net à payer sans que la définition
/// de S21.G00.50.004 dise où le placer : la DSN est refusée, jamais émise avec un montant choisi
/// par défaut. Contrôle positif : le même salarié sans ces éléments passe.
#[test]
fn dsn_net_verse_versement_non_soumis_ou_autre_retenue_refuse() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let etam = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    assert!(generer(&norme, &table, &r, &entree(&etam), &etam).is_ok());
    for (quoi, modifier) in [
        (
            "versement non soumis",
            (|x: &mut paie_moteur::EntreesBulletin| {
                x.variables.versements_non_soumis = paie_types::Montant::depuis_centimes(10_000);
            }) as fn(&mut paie_moteur::EntreesBulletin),
        ),
        ("autre retenue", |x: &mut paie_moteur::EntreesBulletin| {
            x.variables.autres_retenues = paie_types::Montant::depuis_centimes(10_000);
        }),
    ] {
        let paies = [commun::paie_du_cas_modifiee(
            &r,
            "02-etam-35h-au-smic",
            modifier,
        )];
        assert_ne!(
            paies[0].bulletin().net_a_payer,
            etam[0].bulletin().net_a_payer
        );
        let refus = generer(&norme, &table, &r, &entree(&paies), &paies);
        assert!(
            matches!(&refus, Err(ErreurGeneration::NonDeclarable { motif, .. }) if motif.contains("S21.G00.50.004")),
            "{quoi} : {refus:?}"
        );
    }
}

/// Un contrat marqué court (deux mois au plus) avec une nature à durée indéterminée
/// (S21.G00.40.007, énumération du cahier CT2027.1.3 consultée le 2026-12-19) est une entrée
/// contradictoire, refusée quel que soit le type de taux PAS. Contrôle positif : la même paie
/// non marquée passe.
#[test]
fn dsn_generation_cdi_marque_court_refuse() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    for cas in [
        "02-etam-35h-au-smic",
        "01-cadre-forfait-jours-au-dessus-du-plafond",
    ] {
        let normal = [commun::paie_du_cas(&r, cas)];
        assert!(generer(&norme, &table, &r, &entree(&normal), &normal).is_ok());
        let court = [commun::paie_du_cas_modifiee(&r, cas, |x| {
            x.contrat.contrat_court_premiers_mois = true;
        })];
        for nature in ["01", "07", "08", "09", "82"] {
            let mut e = entree(&court);
            e.salaries[0].contrat.nature = nature.to_owned();
            let refus = generer(&norme, &table, &r, &e, &court);
            assert!(
                matches!(&refus, Err(ErreurGeneration::NonDeclarable { motif, .. }) if motif.contains("contradictoire")),
                "{cas}, nature {nature} : {refus:?}"
            );
        }
    }
}

/// Barème hors métropole (types 23 et 33 de S21.G00.50.007) : aucune entrée de la table, la DSN
/// est refusée. Contrôle positif : le même salarié au barème de métropole passe.
#[test]
fn dsn_generation_bareme_hors_metropole_refuse() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let etam = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    assert!(generer(&norme, &table, &r, &entree(&etam), &etam).is_ok());
    for territoire in ["antilles_reunion", "guyane_mayotte"] {
        let paies = [commun::paie_du_cas_modifiee(
            &r,
            "02-etam-35h-au-smic",
            |x| {
                x.etablissement.territoire = territoire.to_owned();
            },
        )];
        assert_eq!(paies[0].bulletin().pas.type_taux, "non_personnalise");
        let refus = generer(&norme, &table, &r, &entree(&paies), &paies);
        assert!(
            matches!(&refus, Err(ErreurGeneration::NonDeclarable { motif, .. }) if motif.contains("type de taux PAS")),
            "{territoire} : {refus:?}"
        );
    }
}

/// Toute entrée de barème (type de taux sans identifiant) doit porter sa liste fermée de natures
/// de contrat : sans elle, la table est refusée au chargement. Contrôle positif : la table
/// livrée se charge.
#[test]
fn dsn_table_bareme_sans_natures_contrat_refusee() {
    let norme = Norme::p27v01().unwrap();
    assert!(Correspondance::p27v01(&norme).is_ok());
    let refus = table_mutee(&norme, "natures_contrat = [\"01\"]\n", "").unwrap_err();
    assert!(refus.contains("natures_contrat"), "{refus}");
    let refus =
        table_mutee(&norme, "natures_contrat = [\"01\"]", "natures_contrat = []").unwrap_err();
    assert!(refus.contains("natures_contrat"), "{refus}");
}

/// Valeur ajoutée à un paramètre du référentiel des tests (nouvelle entrée datée, connue avant
/// l'instant de lecture de la déclaration).
fn nouvelle_valeur(id: &str, effet: &str, valeur: &str) -> String {
    format!(
        "\n[[valeur]]\nid = \"{id}-test\"\ncle = {{}}\neffet_debut = {effet}\npublie_le = 2026-11-01\n\
         saisi_le = 2026-12-19T17:50:00Z\nsaisi_par = \"test:ventilation\"\nvaleur = \"{valeur}\"\n\
         [valeur.source]\nreference = \"Répartition fictive (test)\"\nurl = \"https://exemple.invalid/\"\n\
         consulte_le = 2026-12-19\n"
    )
}

fn referentiel_avec(ajouts: &[(&str, &str)]) -> Referentiel {
    commun::referentiel_golden_modifie(|rel, texte| {
        for (id, ajout) in ajouts {
            if rel.ends_with(&format!("/{id}.toml")) {
                texte.push_str(ajout);
            }
        }
    })
}

/// Les taux de ventilation (part sous le CTP 100, complément sous les CTP 635 et 430) sont des
/// paramètres datés du référentiel, lus à la date du fait générateur : un changement de
/// répartition fait d'un seul côté est refusé, une répartition complète est suivie, une date
/// sans valeur ou une valeur pas encore connue refuse la DSN.
#[test]
fn dsn_generation_ventilation_lue_dans_le_referentiel() {
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let r = referentiel();
    let paies = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    let e = entree(&paies);
    // Contrôle positif : le référentiel livré passe, avec l'avertissement « non validée ».
    let reference = generer(&norme, &table, &r, &e, &paies).unwrap();
    assert!(
        reference
            .avertissements()
            .iter()
            .any(|a| a.contains("maladie-employeur-part-ctp-100"))
    );
    // Répartition changée d'un seul côté au 01/12/2026, taux total du bulletin inchangé : refus.
    let un_cote = referentiel_avec(&[(
        "maladie-employeur-part-ctp-100",
        &nouvelle_valeur("maladie-employeur-part-ctp-100", "2026-12-01", "0.075"),
    )]);
    match generer(&norme, &table, &un_cote, &e, &paies) {
        Err(ErreurGeneration::Correspondance { source }) => {
            assert!(
                source.to_string().contains("ventilation de maladie"),
                "{source}"
            );
        }
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
    // Répartition changée des deux côtés (7,50 + 5,50 = 13) : acceptée et suivie.
    let deux_cotes = referentiel_avec(&[
        (
            "maladie-employeur-part-ctp-100",
            &nouvelle_valeur("maladie-employeur-part-ctp-100", "2026-12-01", "0.075"),
        ),
        (
            "maladie-employeur-complement-ctp-635",
            &nouvelle_valeur(
                "maladie-employeur-complement-ctp-635",
                "2026-12-01",
                "0.055",
            ),
        ),
    ]);
    let suivie = generer(&norme, &table, &deux_cotes, &e, &paies).unwrap();
    assert_ne!(suivie.octets(), reference.octets());
    // Taux du code 907 (complément maladie, S21.G00.81.007) : 6,00 puis 5,50.
    let taux_907 = |o: &[u8]| -> String {
        let l = paie_dsn::physique::lire(o).unwrap();
        let i = l
            .iter()
            .position(|x| x.rubrique == "S21.G00.81.001" && x.valeur == "907")
            .unwrap();
        l[i..]
            .iter()
            .find(|x| x.rubrique == "S21.G00.81.007")
            .unwrap()
            .valeur
            .clone()
    };
    assert_eq!(taux_907(reference.octets()), "6.00");
    assert_eq!(taux_907(suivie.octets()), "5.50");
    // Nouvelle répartition datée après le mois déclaré : sans effet sur décembre 2026.
    let plus_tard = referentiel_avec(&[
        (
            "maladie-employeur-part-ctp-100",
            &nouvelle_valeur("maladie-employeur-part-ctp-100", "2027-01-01", "0.075"),
        ),
        (
            "maladie-employeur-complement-ctp-635",
            &nouvelle_valeur(
                "maladie-employeur-complement-ctp-635",
                "2027-01-01",
                "0.055",
            ),
        ),
    ]);
    let inchange = generer(&norme, &table, &plus_tard, &e, &paies).unwrap();
    assert_eq!(inchange.octets(), reference.octets());
    // Aucune valeur à la date du fait générateur : refus (échec fermé).
    let sans_valeur = commun::referentiel_golden_modifie(|rel, texte| {
        if rel.ends_with("/allocations-familiales-employeur-complement-ctp-430.toml") {
            *texte = texte.replace("effet_debut = 2026-01-01", "effet_debut = 2027-01-01");
        }
    });
    assert!(matches!(
        generer(&norme, &table, &sans_valeur, &e, &paies),
        Err(ErreurGeneration::Correspondance { .. })
    ));
    // Valeur saisie après l'instant de lecture de la déclaration : inconnue, refus.
    let mut tot = e.clone();
    tot.declaration.referentiel_connu_a = "2026-12-19T12:00:00Z".to_owned();
    assert!(matches!(
        generer(&norme, &table, &r, &tot, &paies),
        Err(ErreurGeneration::Correspondance { .. })
    ));
    // Instant illisible : refus.
    let mut illisible = e.clone();
    illisible.declaration.referentiel_connu_a = "hier".to_owned();
    assert!(matches!(
        generer(&norme, &table, &r, &illisible, &paies),
        Err(ErreurGeneration::Entree { .. })
    ));
}

/// Les taux de ventilation du référentiel somment, à chaque date de leurs entrées, le taux
/// patronal de la cotisation du bulletin (même référentiel), et aucun n'est écrit dans la table.
#[test]
fn dsn_ventilation_referentiel_coherent_avec_les_taux_du_bulletin() {
    use paie_referentiel::{Cle, Contenu, SansSurcharges, instant_exact};
    let r = referentiel();
    let connu = instant_exact("2026-12-19T18:00:00Z").unwrap();
    let taux = |id: &str, d| match r
        .resoudre(id, &Cle::default(), d, connu, &SansSurcharges)
        .unwrap()
        .contenu()
    {
        Contenu::Decimal(x) => x.clone(),
        _ => panic!("{id} : décimal attendu"),
    };
    for jour in ["2026-01-01", "2026-12-31", "2027-01-31"] {
        let d = paie_referentiel::time::Date::parse(
            jour,
            &paie_referentiel::time::format_description::well_known::Iso8601::DATE,
        )
        .unwrap();
        for (total, principal, complement) in [
            (
                "maladie-employeur",
                "maladie-employeur-part-ctp-100",
                "maladie-employeur-complement-ctp-635",
            ),
            (
                "allocations-familiales-employeur",
                "allocations-familiales-employeur-part-ctp-100",
                "allocations-familiales-employeur-complement-ctp-430",
            ),
        ] {
            assert_eq!(
                taux(principal, d) + taux(complement, d),
                taux(total, d),
                "{total} {jour}"
            );
        }
    }
    assert!(!paie_dsn::correspondance::P27V01.contains("taux_principal ="));
    assert!(!paie_dsn::correspondance::P27V01.contains("taux_complement ="));
}

/// Chaque taux de ventilation cite la source où il se lit : la table Urssaf des codes types de
/// personnel pour les compléments (CTP 635 et 430) ; pour les parts sous le CTP 100, écrites dans
/// aucune source, la déduction. Recoupement de la déduction : le taux déplafonné du CTP 100 lu
/// dans la même table (13,26 % depuis le 2026-01-01, jeu `histocodestypescsv` mis à jour le
/// 2026-12-07, téléchargé le 2026-12-19) égale la somme des composantes du référentiel.
#[test]
fn dsn_ventilation_source_citee() {
    use paie_referentiel::{Cle, Contenu, SansSurcharges, instant_exact};
    let r = referentiel();
    let connu = instant_exact("2026-12-19T18:00:00Z").unwrap();
    let d = paie_referentiel::time::Date::parse(
        "2026-12-31",
        &paie_referentiel::time::format_description::well_known::Iso8601::DATE,
    )
    .unwrap();
    let resolu = |id: &str| {
        r.resoudre(id, &Cle::default(), d, connu, &SansSurcharges)
            .unwrap()
    };
    let taux = |id: &str| match resolu(id).contenu() {
        Contenu::Decimal(x) => x.clone(),
        _ => panic!("{id} : décimal attendu"),
    };
    for (id, ligne) in [
        ("maladie-employeur-complement-ctp-635", "ligne CTP 635"),
        (
            "allocations-familiales-employeur-complement-ctp-430",
            "ligne CTP 430",
        ),
    ] {
        let source = resolu(id).valeur.source;
        assert!(source.reference.contains("histocodestypescsv"), "{id}");
        assert!(source.reference.contains(ligne), "{id}");
        assert!(!source.reference.contains("guide"), "{id}");
        assert!(source.url.starts_with("https://open.urssaf.fr/"), "{id}");
    }
    for id in [
        "maladie-employeur-part-ctp-100",
        "allocations-familiales-employeur-part-ctp-100",
    ] {
        let source = resolu(id).valeur.source;
        assert!(source.reference.starts_with("Valeur déduite"), "{id}");
        assert!(source.reference.contains("ligne CTP 100"), "{id}");
        assert!(!source.reference.contains("guide"), "{id}");
    }
    let ctp_100 = num_rational::BigRational::new(1326.into(), 10_000.into());
    assert_eq!(
        taux("maladie-employeur-part-ctp-100")
            + taux("allocations-familiales-employeur-part-ctp-100")
            + taux("vieillesse-deplafonnee-employeur")
            + taux("vieillesse-deplafonnee-salarie")
            + taux("csa-employeur"),
        ctp_100
    );
}

/// Deux dossiers générés en parallèle ne partagent rien : chaque fichier est identique à sa
/// génération seule. Contrôle positif : les deux fichiers diffèrent bien (SIREN différent).
#[test]
fn tenant_dsn_deux_dossiers_en_parallele() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let p1 = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    let p2 = [commun::paie_du_cas(
        &r,
        "01-cadre-forfait-jours-au-dessus-du-plafond",
    )];
    let e1 = entree(&p1);
    let mut e2 = entree(&p2);
    // Second dossier FICTIF : SIREN 999999964 absent de l'annuaire public (requête du 2026-12-19).
    e2.emetteur.siren = "999999964".to_owned();
    e2.emetteur.nic = "00011".to_owned();
    e2.entreprise.siren = "999999964".to_owned();
    e2.entreprise.nic_siege = "00011".to_owned();
    e2.etablissement.nic = "00011".to_owned();
    e2.salaries[0].contrat.lieu_travail = "99999996400011".to_owned();
    let seul1 = generer(&norme, &table, &r, &e1, &p1)
        .unwrap()
        .octets()
        .to_vec();
    let seul2 = generer(&norme, &table, &r, &e2, &p2)
        .unwrap()
        .octets()
        .to_vec();
    let (a, b) = std::thread::scope(|s| {
        let h1 = s.spawn(|| {
            generer(&norme, &table, &r, &e1, &p1)
                .unwrap()
                .octets()
                .to_vec()
        });
        let h2 = s.spawn(|| {
            generer(&norme, &table, &r, &e2, &p2)
                .unwrap()
                .octets()
                .to_vec()
        });
        (h1.join().unwrap(), h2.join().unwrap())
    });
    assert_eq!(a, seul1);
    assert_eq!(b, seul2);
    assert_ne!(a, b);
    let texte = |o: &[u8]| o.iter().map(|c| char::from(*c)).collect::<String>();
    assert!(texte(&a).contains("999999980") && !texte(&a).contains("999999964"));
    assert!(texte(&b).contains("999999964") && !texte(&b).contains("999999980"));
}

/// Table de correspondance modifiée à la volée (texte remplacé une fois, qui doit exister).
fn table_mutee(norme: &Norme, de: &str, vers: &str) -> Result<Correspondance, String> {
    let texte = paie_dsn::correspondance::P27V01;
    assert!(texte.contains(de), "motif absent de la table : {de}");
    Correspondance::charger(&texte.replacen(de, vers, 1), norme).map_err(|e| e.to_string())
}

fn deux_salaries(r: &Referentiel) -> Vec<Paie> {
    vec![
        commun::paie_du_cas(r, "01-cadre-forfait-jours-au-dessus-du-plafond"),
        commun::paie_du_cas(r, "02-etam-35h-au-smic"),
    ]
}

/// Les égalités Σ81 = Σ23 = 22.005 = 20.005 sont vérifiées par le générateur, pas seulement par la
/// comparaison aux fichiers figés : chaque mutation de la table qui rompt l'équilibre (ou qui
/// rend une réduction positive) est refusée, avant toute écriture.
#[test]
fn dsn_generation_reconciliation_refuse_les_tables_desequilibrees() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let paies = deux_salaries(&r);
    let e = entree(&paies);
    // Contrôle positif : la table livrée passe.
    let t = Correspondance::p27v01(&norme).unwrap();
    assert!(generer(&norme, &t, &r, &e, &paies).is_ok());
    let mutations = [
        // CTP 260 sans la CRDS.
        (
            r#"montant = ["csg_deductible.total", "csg_non_deductible.total", "crds.total"]"#,
            r#"montant = ["csg_deductible.total", "csg_non_deductible.total"]"#,
        ),
        // CSA retirée du CTP 100/920.
        (
            r#""accidents_du_travail.total", "csa.total"]"#,
            r#""accidents_du_travail.total"]"#,
        ),
        // Signe de la réduction 018 inversé.
        (
            r#"montant = ["rgdu_urssaf.total"]
organisme"#,
            r#"montant = ["-rgdu_urssaf.total"]
organisme"#,
        ),
        // Complément maladie compté deux fois dans le CTP 100.
        (
            r#"montant = ["maladie.principal", "vieillesse"#,
            r#"montant = ["maladie.total", "vieillesse"#,
        ),
        // Cotisation individuelle Urssaf sans organisme (comptée dans un autre versement).
        (
            r#"montant = ["dialogue_social.total"]
taux = ["dialogue_social.taux_patronal"]
organisme = "urssaf""#,
            r#"montant = ["dialogue_social.total"]
taux = ["dialogue_social.taux_patronal"]"#,
        ),
    ];
    for (de, vers) in mutations {
        let t = table_mutee(&norme, de, vers).unwrap();
        match generer(&norme, &t, &r, &e, &paies) {
            Err(ErreurGeneration::Reconciliation { .. }) => {}
            autre => {
                panic!("mutation {vers:?} : refus de réconciliation attendu, obtenu {autre:?}")
            }
        }
    }
    // Une « réduction » de signe positif est refusée.
    let t = table_mutee(
        &norme,
        r#"montant = ["dialogue_social.total"]
statut"#,
        r#"montant = ["dialogue_social.total"]
sens = "deduction"
statut"#,
    )
    .unwrap();
    assert!(matches!(
        generer(&norme, &t, &r, &e, &paies),
        Err(ErreurGeneration::NonDeclarable { .. })
    ));
    // Une ligne Urssaf sans cotisation agrégée rend la table invalide (bordereau sans 668).
    assert!(
        table_mutee(
            &norme,
            r#"ctp = "668"
qualifiant = "921"
lignes = ["rgdu_urssaf"]"#,
            r#"ctp = "668"
qualifiant = "921"
lignes = ["rgdu_retraite_complementaire"]"#,
        )
        .is_err()
    );
}

/// Deux salariés d'un même établissement avec des taux AT différents : refusé (le CTP 100/920 ne
/// porte qu'un taux). Contrôle positif : mêmes taux, accepté.
#[test]
fn dsn_generation_taux_agreges_differents_refuses() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let t = Correspondance::p27v01(&norme).unwrap();
    let paies = vec![
        commun::paie_du_cas(&r, "01-cadre-forfait-jours-au-dessus-du-plafond"),
        commun::paie_du_cas_complete(&r, "02-etam-35h-au-smic", |_| {}, Some("0.012")),
    ];
    match generer(&norme, &t, &r, &entree(&paies), &paies) {
        Err(ErreurGeneration::NonDeclarable { motif, .. }) => assert!(motif.contains("taux")),
        autre => panic!("refus attendu, obtenu {autre:?}"),
    }
    let ok = deux_salaries(&r);
    assert!(generer(&norme, &t, &r, &entree(&ok), &ok).is_ok());
}

/// Effectifs mêlés et même paie déclarée deux fois : refusés.
#[test]
fn dsn_generation_ensemble_incoherent_refuse() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let t = Correspondance::p27v01(&norme).unwrap();
    let mut paies = deux_salaries(&r);
    paies[1] = commun::paie_du_cas_modifiee(&r, "02-etam-35h-au-smic", |x| {
        x.dossier.categorie_effectif = paie_moteur::CategorieEffectif::CinquanteEtPlus;
    });
    assert!(matches!(
        generer(&norme, &t, &r, &entree(&paies), &paies),
        Err(ErreurGeneration::NonDeclarable { .. })
    ));
    let p = commun::paie_du_cas(&r, "02-etam-35h-au-smic");
    let doublon = vec![p.clone(), p];
    let mut e = entree(&doublon);
    e.salaries[1].identite.nir = "1900375999001".to_owned();
    assert!(matches!(
        generer(&norme, &t, &r, &e, &doublon),
        Err(ErreurGeneration::NonDeclarable { .. })
    ));
}

/// Invariants vérifiés sur le **fichier** produit (relu par le parseur, indépendamment du
/// générateur et des fichiers figés), pour chaque cas déclarable : Σ81 Urssaf hors 142, arrondie
/// à l'euro, = S21.G00.22.005 ; aucun bloc 20 Urssaf en virement ; versement Agirc-Arrco = Σ81
/// sans organisme hors 059 ; une base 31 de montant nul par affiliation, avec un composant au
/// moins et une seule cotisation 059 sans organisme ; S21.G00.23.005 seulement pour le CTP 668 ; montants des blocs 22 et 23 à
/// l'euro ; un taux (81.007) pour chaque cotisation Urssaf hors réduction 018.
#[test]
fn dsn_generation_invariants_du_fichier() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let t = Correspondance::p27v01(&norme).unwrap();
    let mut jeux: Vec<Vec<Paie>> = [
        "01-cadre-forfait-jours-au-dessus-du-plafond",
        "02-etam-35h-au-smic",
        "03-entree-en-cours-de-mois",
        "04-temps-partiel",
        "07-conges-dixieme",
        "08-conges-maintien",
        "10-cadre-au-dessus-de-4-plafonds",
    ]
    .iter()
    .map(|n| vec![commun::paie_du_cas(&r, n)])
    .collect();
    jeux.push(deux_salaries(&r));
    let centimes = |v: &str| v.parse::<paie_types::Montant>().unwrap().centimes();
    for paies in jeux {
        let e = entree(&paies);
        let dsn = generer(&norme, &t, &r, &e, &paies).unwrap();
        let lignes = paie_dsn::physique::lire(dsn.octets()).unwrap();
        let (m, _) = paie_dsn::message::structurer(&norme, &lignes);
        let mut s81_urssaf = 0i64;
        let mut s81_aa = 0i64;
        let adhesions: Vec<&str> = m
            .occurrences("S21.G00.15")
            .iter()
            .map(|a| a.valeur("005").unwrap())
            .collect();
        for individu in m.occurrences("S21.G00.30") {
            let affiliations: Vec<&str> = individu
                .enfants_de("S21.G00.40")
                .flat_map(|c| c.enfants_de("S21.G00.70"))
                .map(|a| {
                    assert!(adhesions.contains(&a.valeur("013").unwrap()));
                    a.valeur("012").unwrap()
                })
                .collect();
            let bases: Vec<_> = individu
                .enfants_de("S21.G00.50")
                .flat_map(|v| v.enfants_de("S21.G00.78"))
                .filter(|b| b.valeur("001") == Some("31"))
                .collect();
            assert_eq!(
                bases.len(),
                affiliations.len(),
                "une base 31 par affiliation"
            );
            for b in bases {
                assert_eq!(b.valeur("004"), Some("0.00"));
                assert!(affiliations.contains(&b.valeur("005").unwrap()));
                assert!(b.enfants_de("S21.G00.79").count() >= 1);
                let c: Vec<_> = b.enfants_de("S21.G00.81").collect();
                assert_eq!(c.len(), 1);
                assert_eq!(c[0].valeur("001"), Some("059"));
            }
        }
        for c in m.occurrences("S21.G00.81") {
            let code = c.valeur("001").unwrap();
            let montant = centimes(c.valeur("004").unwrap());
            if code == "059" {
                assert!(c.valeur("002").is_none());
                continue;
            }
            match c.valeur("002") {
                Some(o) if o == e.urssaf.identifiant => {
                    if code != "142" {
                        s81_urssaf += montant;
                    }
                    if code != "018" {
                        assert!(c.valeur("007").is_some(), "{code} sans taux");
                    }
                }
                Some(_) => panic!("organisme inattendu"),
                None => s81_aa += montant,
            }
        }
        let euro = |c: i64| {
            let (q, r) = (c.div_euclid(100), c.rem_euclid(100));
            (if r >= 50 { q + 1 } else { q }) * 100
        };
        let b22 = m.occurrences("S21.G00.22")[0];
        assert_eq!(centimes(b22.valeur("005").unwrap()), euro(s81_urssaf));
        for c in m.occurrences("S21.G00.23") {
            assert_eq!(
                c.valeur("005").is_some(),
                c.valeur("001") == Some("668"),
                "23.005 réservé aux réductions"
            );
            for r in ["004", "005"] {
                if let Some(v) = c.valeur(r) {
                    assert!(v.ends_with(".00"), "bloc 23 à l'euro");
                }
            }
        }
        let versements = m.occurrences("S21.G00.20");
        assert!(
            versements
                .iter()
                .all(|v| v.valeur("001") != Some(e.urssaf.identifiant.as_str()))
        );
        let aa = versements
            .iter()
            .find(|v| {
                v.valeur("001")
                    == Some(
                        e.retraite_complementaire
                            .as_ref()
                            .unwrap()
                            .identifiant
                            .as_str(),
                    )
            })
            .unwrap();
        assert_eq!(centimes(aa.valeur("005").unwrap()), s81_aa);
    }
}

/// Contexte partagé du test de propriété : norme, référentiel, paies, entrée, fichier de référence.
type Contexte = (Norme, Referentiel, Vec<Paie>, DsnMensuelleEntree, Vec<u8>);

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(256))]
    /// Retirer n'importe quel terme de montant d'une cotisation (individuelle ou agrégée, Urssaf
    /// ou Agirc-Arrco, ventilations comprises) soit fait refuser la DSN, soit ne change rien
    /// (terme nul pour ces bulletins) : aucune DSN déséquilibrée ne sort.
    #[test]
    fn dsn_generation_proptest_aucun_desequilibre_ne_sort(choix in 0usize..10_000) {
        use std::sync::OnceLock;
        static CONTEXTE: OnceLock<Contexte> = OnceLock::new();
        let (norme, r, paies, e, reference) = CONTEXTE.get_or_init(|| {
            let r = referentiel();
            let norme = Norme::p27v01().unwrap();
            let paies = deux_salaries(&r);
            let e = entree(&paies);
            let t = Correspondance::p27v01(&norme).unwrap();
            let reference = generer(&norme, &t, &r, &e, &paies).unwrap().octets().to_vec();
            (norme, r, paies, e, reference)
        });
        let mut table: toml::Table = toml::from_str(paie_dsn::correspondance::P27V01).unwrap();
        let mut cibles = Vec::new();
        for section in ["individuelle", "agregee", "complementaire"] {
            let entrees = table[section].as_array().unwrap();
            for (i, x) in entrees.iter().enumerate() {
                let n = x["montant"].as_array().unwrap().len();
                for k in 0..n {
                    cibles.push((section, i, k));
                }
            }
        }
        let (section, i, k) = cibles[choix % cibles.len()];
        table.get_mut(section).unwrap().as_array_mut().unwrap()[i]
            .get_mut("montant").unwrap().as_array_mut().unwrap().remove(k);
        let texte = toml::to_string(&table).unwrap();
        let Ok(t) = Correspondance::charger(&texte, norme) else {
            return Ok(());
        };
        match generer(norme, &t, r, e, paies) {
            Err(_) => {}
            Ok(d) => proptest::prop_assert_eq!(d.octets(), reference.as_slice(), "{} {} {}", section, i, k),
        }
    }
}
