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
    verifier_fige_avec(nom, paies, |_| {})
}

/// Comme [`verifier_fige`], avec des données déclaratives retouchées par `modifier`.
fn verifier_fige_avec(
    nom: &str,
    paies: &[Paie],
    modifier: impl Fn(&mut DsnMensuelleEntree),
) -> paie_dsn::DsnGeneree {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let mut e = entree(paies);
    modifier(&mut e);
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
    en_cdd(&mut court_cdd, "2027-01-31", "02");
    let refus = generer(&norme, &table, &r, &court_cdd, &court);
    assert!(
        matches!(&refus, Err(ErreurGeneration::NonDeclarable { motif, .. }) if motif.contains("S21.G00.50.008")),
        "{refus:?}"
    );
    // CDD (02) complet (fin prévisionnelle et motif) au barème, hors contrat court : refus.
    let mut cdd = entree(&etam);
    en_cdd(&mut cdd, "2027-05-31", "02");
    let refus = generer(&norme, &table, &r, &cdd, &etam);
    assert!(
        matches!(&refus, Err(ErreurGeneration::NonDeclarable { motif, .. }) if motif.contains("S21.G00.50.008")),
        "{refus:?}"
    );
}

/// Passe le premier salarié en CDD de droit privé (nature 02), avec sa date de fin prévisionnelle
/// (`AAAA-MM-JJ`) et son motif de recours.
fn en_cdd(e: &mut DsnMensuelleEntree, fin: &str, motif: &str) {
    let c = &mut e.salaries[0].contrat;
    c.nature = "02".to_owned();
    c.fin_previsionnelle = paie_moteur::nombre::lire_date(fin);
    assert!(c.fin_previsionnelle.is_some(), "{fin}");
    c.motif_recours = Some(motif.to_owned());
}

/// Contrat du cas 03 (ETAM entré le 16/11/2026, taux PAS transmis par la DGFiP) passé en CDD
/// jusqu'au 15/05/2027 pour accroissement temporaire d'activité.
const CDD_FIN: &str = "2027-05-15";
const CDD_MOTIF: &str = "02";

/// Un CDD de droit privé est déclaré dans la DSN mensuelle : nature 02, date de fin
/// prévisionnelle et motif de recours émis dans le bloc contrat, aux places que fixe la norme.
///
/// Attendus écrits depuis le cahier technique DSN CT2027.1.3 (norme P27V01, daté du 2026-10-28,
/// consulté le 2026-12-23), bloc S21.G00.40, indépendamment du générateur :
/// - S21.G00.40.010 « Date de fin prévisionnelle du contrat », type date `JJMMAAAA` (8
///   caractères) : 15/05/2027 s'écrit `15052027` ; rubrique obligatoire pour la nature 02
///   (`S21.G00.40.010/CCH-12`) et postérieure ou égale au début du contrat (`CCH-11`) ;
/// - S21.G00.40.021 « Motif de recours », énumération à deux caractères : `02` (accroissement
///   temporaire de l'activité), exigé pour la nature 02 sans dispositif (`SIG-11`) ;
/// - rubriques d'un bloc dans l'ordre croissant des numéros : .009, .010, .011 puis .020, .021,
///   .024.
///
/// Le fichier figé `03-entree-en-cours-de-mois-cdd.dsn` a été relu par DSN-Val 2027.1.0.6 en
/// local, sans anomalie (relevé hors CI, voir `fixtures/dsn/generees/README.md`).
#[test]
fn regle_dsn_cdd_fin_previsionnelle_et_motif_de_recours() {
    let r = referentiel();
    let paies = [commun::paie_du_cas(&r, "03-entree-en-cours-de-mois")];
    assert_eq!(paies[0].bulletin().pas.type_taux, "personnalise");
    let dsn = verifier_fige_avec("03-entree-en-cours-de-mois-cdd", &paies, |e| {
        en_cdd(e, CDD_FIN, CDD_MOTIF);
    });
    assert!(
        dsn.avertissements().iter().any(|a| a.contains("L5422-12")),
        "question de la contribution chômage signalée"
    );
    assert!(dsn.essai());
    let o = dsn.octets();
    assert_eq!(valeurs(o, "S21.G00.40.007"), ["02"]);
    assert_eq!(valeurs(o, "S21.G00.40.010"), ["15052027"]);
    assert_eq!(valeurs(o, "S21.G00.40.021"), ["02"]);
    let contrat: Vec<String> = paie_dsn::physique::lire(o)
        .unwrap()
        .into_iter()
        .map(|l| l.rubrique)
        .filter(|x| x.starts_with("S21.G00.40."))
        .collect();
    let place = |id: &str| contrat.iter().position(|x| x == id).unwrap();
    assert!(place("S21.G00.40.009") + 1 == place("S21.G00.40.010"));
    assert!(place("S21.G00.40.010") + 1 == place("S21.G00.40.011"));
    assert!(place("S21.G00.40.020") + 1 == place("S21.G00.40.021"));
    assert!(place("S21.G00.40.021") + 1 == place("S21.G00.40.024"));
    // Le CDI du même cas n'a ni l'une ni l'autre rubrique (contrôle positif de l'émission).
    let cdi = verifier_fige("03-entree-en-cours-de-mois", &paies);
    assert!(valeurs(cdi.octets(), "S21.G00.40.010").is_empty());
    assert!(valeurs(cdi.octets(), "S21.G00.40.021").is_empty());
}

/// Retouche des données déclaratives d'un cas de test.
type Modification = Box<dyn Fn(&mut DsnMensuelleEntree)>;

/// Échec fermé : un CDD incomplet ou hors périmètre, ou une date ou un motif fournis pour une
/// nature sans terme, sont refusés avant toute écriture, chacun avec son motif. Contrôle positif :
/// le CDD complet passe.
#[test]
fn dsn_generation_cdd_refus_explicites() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let paies = [commun::paie_du_cas(&r, "03-entree-en-cours-de-mois")];
    let base = || {
        let mut e = entree(&paies);
        en_cdd(&mut e, CDD_FIN, CDD_MOTIF);
        e
    };
    assert!(generer(&norme, &table, &r, &base(), &paies).is_ok());
    let cas: Vec<(&str, Modification, &str)> = vec![
        (
            "sans date de fin",
            Box::new(|e| e.salaries[0].contrat.fin_previsionnelle = None),
            "S21.G00.40.010) absente",
        ),
        (
            "sans motif",
            Box::new(|e| e.salaries[0].contrat.motif_recours = None),
            "S21.G00.40.021) absent",
        ),
        (
            "fin dans le mois déclaré",
            Box::new(|e| en_cdd(e, "2026-11-30", CDD_MOTIF)),
            "S21.G00.62",
        ),
        (
            "fin le lendemain du mois déclaré",
            Box::new(|e| en_cdd(e, "2026-12-01", CDD_MOTIF)),
            "",
        ),
        (
            "fin avant le début",
            Box::new(|e| en_cdd(e, "2026-11-15", CDD_MOTIF)),
            "antérieure au début",
        ),
        (
            "motif d'usage",
            Box::new(|e| en_cdd(e, CDD_FIN, "05")),
            "motif de recours 05 non pris en charge",
        ),
        (
            "motif saisonnier",
            Box::new(|e| en_cdd(e, CDD_FIN, "03")),
            "motif de recours 03 non pris en charge",
        ),
        (
            "contrat de mission",
            Box::new(|e| e.salaries[0].contrat.nature = "03".to_owned()),
            "nature de contrat 03 non prise en charge",
        ),
        (
            "CDD de droit public",
            Box::new(|e| e.salaries[0].contrat.nature = "10".to_owned()),
            "nature de contrat 10 non prise en charge",
        ),
        (
            "CDI avec date de fin",
            Box::new(|e| {
                e.salaries[0].contrat.nature = "01".to_owned();
                e.salaries[0].contrat.motif_recours = None;
            }),
            "fournie pour la nature de contrat 01",
        ),
        (
            "CDI avec motif",
            Box::new(|e| {
                e.salaries[0].contrat.nature = "01".to_owned();
                e.salaries[0].contrat.fin_previsionnelle = None;
            }),
            "S21.G00.40.021) fourni pour la nature de contrat 01",
        ),
    ];
    for (quoi, modifier, attendu) in cas {
        let mut e = base();
        modifier(&mut e);
        let resultat = generer(&norme, &table, &r, &e, &paies);
        if attendu.is_empty() {
            assert!(resultat.is_ok(), "{quoi} : {resultat:?}");
            continue;
        }
        assert!(
            matches!(&resultat, Err(ErreurGeneration::NonDeclarable { motif, .. }) if motif.contains(attendu)),
            "{quoi} : {resultat:?}"
        );
    }
    // Motifs admis (remplacement, accroissement temporaire, temps partiel, attente de
    // suppression du poste) : tous passent.
    for motif in ["01", "02", "12", "13"] {
        let mut e = base();
        en_cdd(&mut e, CDD_FIN, motif);
        assert!(
            generer(&norme, &table, &r, &e, &paies).is_ok(),
            "motif {motif}"
        );
    }
}

/// La table refuse au chargement des règles de contrat incohérentes.
#[test]
fn dsn_table_contrat_a_terme_incoherente_refusee() {
    let norme = Norme::p27v01().unwrap();
    for (de, vers, attendu) in [
        (
            "natures_a_terme_admises = [\"02\"]",
            "natures_a_terme_admises = [\"02\", \"20\"]",
            "absente des natures à fin prévisionnelle",
        ),
        (
            "natures_a_terme_admises = [\"02\"]",
            "natures_a_terme_admises = []",
            "vide",
        ),
        (
            "motifs_recours_admis = [\"01\", \"02\", \"12\", \"13\"]",
            "motifs_recours_admis = [\"01\", \"99\"]",
            "motif de recours 99 hors énumération",
        ),
        (
            "natures_fin_previsionnelle = [\"02\",",
            "natures_fin_previsionnelle = [\"01\", \"02\",",
            "à la fois sans terme et à terme",
        ),
        (
            "natures_fin_previsionnelle = [\"02\",",
            "natures_fin_previsionnelle = [\"77\", \"02\",",
            "nature 77 hors énumération",
        ),
    ] {
        let refus = table_mutee(&norme, de, vers).unwrap_err();
        assert!(refus.contains(attendu), "{vers} : {refus}");
    }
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

/// Les lignes de protection sociale complémentaire et le forfait social sont calculés mais pas
/// encore déclarés (blocs S21.G00.15, 70, 78 base 31, 81 et code du bordereau non sourcés) : la
/// DSN n'est produite qu'en essai, avec un avertissement par ligne ; un envoi réel est refusé
/// avec ces motifs.
#[test]
fn dsn_protection_sociale_non_declaree_essai_seulement() {
    let r = referentiel();
    let norme = Norme::p27v01().unwrap();
    let table = Correspondance::p27v01(&norme).unwrap();
    let paies = [commun::paie_du_cas(&r, "02-etam-35h-au-smic")];
    let dsn = generer(&norme, &table, &r, &entree(&paies), &paies).unwrap();
    assert!(dsn.essai());
    for rubrique in ["prevoyance_t1", "frais_sante", "forfait_social"] {
        assert!(
            dsn.avertissements()
                .iter()
                .any(|a| a.contains(&format!("ligne {rubrique} non déclarée"))),
            "{rubrique} : {:?}",
            dsn.avertissements()
        );
    }
    let mut reel = entree(&paies);
    reel.demande_envoi_reel = true;
    match generer(&norme, &table, &r, &reel, &paies) {
        Err(ErreurGeneration::EnvoiReelRefuse { motifs }) => {
            assert!(
                motifs
                    .iter()
                    .any(|m| m.contains("frais_sante non déclarée")),
                "{motifs:?}"
            );
        }
        autre => panic!("refus du réel attendu, obtenu {:?}", autre.map(|_| ())),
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
/// sans organisme ; S21.G00.23.005 seulement pour le CTP 668 ; montants des blocs 22 et 23 à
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
        for c in m.occurrences("S21.G00.81") {
            let code = c.valeur("001").unwrap();
            let montant = centimes(c.valeur("004").unwrap());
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
        for section in ["individuelle", "agregee"] {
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
