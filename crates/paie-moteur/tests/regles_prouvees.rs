//! Règles prouvées de `CONFORMITE.md` : chaque test cite la source primaire de la règle et compare
//! le moteur à un attendu **calculé à la main à partir de cette source**, jamais à partir du
//! référentiel ni du moteur. Les taux et plafonds écrits ici sont ceux du texte cité : si le
//! référentiel ou une règle s'en écarte, le test échoue.
//!
//! Sources primaires, relues le 2026-12-20 dans les données ouvertes de la DILA (bases JORF, LEGI
//! et KALI ; textes dans `fixtures/sources/regles/`) et sur les sites des organismes :
//! - plafond : arrêté du 22/12/2025 portant fixation du plafond de la sécurité sociale pour 2026
//!   (JORFTEXT000053143451, JO du 23/12/2025), art. 1 : valeur mensuelle 4 005 € ; CSS R. 242-2 ;
//! - maladie : CSS D. 242-3 (13 % employeur, totalité) ; L. 241-2-1 (taux réduit) abrogé au
//!   01/01/2026 ;
//! - vieillesse : CSS D. 242-4 (à compter du 01/01/2026 : 8,55 % et 6,9 % dans la limite du
//!   plafond, 2,11 % et 0,40 % sur la totalité) ;
//! - allocations familiales : CSS L. 241-6 1° et D. 241-3-1 (5,25 %) ; L. 241-6-1 (taux réduit)
//!   abrogé au 01/01/2026 ;
//! - CSG et CRDS : CSS L. 136-2 I (réduction de 1,75 % sous quatre plafonds), L. 136-8 I 1°
//!   (9,2 %) ; CGI 154 quinquies I (6,8 points déductibles) ; ordonnance n° 96-50 du 24/01/1996,
//!   art. 14 (mêmes conditions d'assiette que la CSG, CSS L. 136-1-1 à L. 136-4) et art. 19
//!   (0,5 %) ;
//! - assurance chômage : convention du 15/11/2024 relative à l'assurance chômage, art. 4, § 1er
//!   (4,00 %, quatre plafonds) et art. 11, § 3 (périodes d'emploi courant à compter du
//!   01/05/2025), et son règlement général, art. 49 (assiette) et 50-1 (taux), agréés par arrêté
//!   du 19/12/2024 ; AGS : C. trav. L. 3253-18 (même assiette) ;
//! - Agirc-Arrco : ANI du 17/11/2017, art. 32 (tranches), 35 à 38 (taux, appel, répartition),
//!   37 (CEG, CET), 44 (régularisation progressive) ; circulaire Agirc-Arrco 2025-16-SG-DRJ du
//!   30/10/2025 « Paramètres 2026 » (3,15 % et 4,72 % ; 8,64 % et 12,95 % ; CEG 0,86 % et
//!   1,29 %, puis 1,08 % et 1,62 % ; CET 0,14 % et 0,21 %) ;
//! - RGDU : CSS L. 241-13 II et III, D. 241-7 I à IV (version en vigueur depuis le 11/11/2026),
//!   D. 241-2-4 (accidents du travail : 0,49 % au plus) ; SMIC du 01/01/2026 : décret
//!   n° 2025-1228 du 17/12/2025 (JORFTEXT000053042520), art. 1 : 12,02 € l'heure.
//!
//! **L'arrondi au centime d'une ligne n'a pas de source** (question juridique « Arrondi au centime
//! des lignes du bulletin : aucun texte ne fixe la règle »). Ces tests ne s'appuient donc sur
//! aucun arrondi de ligne : un montant n'est attendu que si le produit de l'assiette par le taux
//! tombe juste au centime ; sinon seuls l'assiette et le taux sont vérifiés. Le seul arrondi
//! prouvé est celui du coefficient de la RGDU (dix-millième le plus proche, D. 241-7 II).
//!
//! Les cas partent des bulletins de référence 01 (cadre) et 02 (ETAM), en décembre 2026, pour un
//! salarié entré le 1er décembre : aucun cumul antérieur, donc aucune régularisation. Ils lisent
//! le **référentiel du dépôt seul** (sans le complément des bulletins de référence), tel que
//! connu le 2026-12-20 à 12 h UTC.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::{SurchargeAtMp, lire_cas, racine};
use paie_moteur::{
    Bulletin, CategorieEffectif, ContratsPsc, EntreesBulletin, Ligne, Nombre, besoins, calculer,
    resoudre_instantane,
};
use paie_referentiel::time::{Date, Month};
use paie_referentiel::{Entree, ErreurSurcharges, Portee, Referentiel, Surcharges, instant_exact};
use paie_types::Montant;

const ETAM: &str = "02-etam-35h-au-smic";
const CADRE: &str = "01-cadre-forfait-jours-au-dessus-du-plafond";

/// AT/MP de l'établissement fictif et contrats de protection sociale complémentaire du test.
struct Dossier {
    at_mp: SurchargeAtMp,
    contrats: ContratsPsc,
}

impl Surcharges for Dossier {
    fn entrees(&self, identifiant: &str, portee: Portee) -> Result<Vec<Entree>, ErreurSurcharges> {
        if portee == Portee::Tenant {
            self.contrats.entrees(identifiant, portee)
        } else {
            self.at_mp.entrees(identifiant, portee)
        }
    }
}

fn m(s: &str) -> Montant {
    s.parse().unwrap()
}

fn n(s: &str) -> Nombre {
    Nombre(paie_referentiel::rationnel(s).unwrap())
}

/// Contrats fictifs du dossier, choisis pour que les contributions patronales de protection
/// sociale complémentaire (qui entrent dans l'assiette de la CSG) tombent juste :
/// - non-cadre : prévoyance 0,5 % employeur et 0,5 % salarié sur la tranche 1, frais de santé
///   37,50 € employeur et 37,50 € salarié ;
/// - cadre : prévoyance 2 % employeur sur la tranche 1, 0,6 % et 0,6 % sur la tranche 2, frais de
///   santé 40,25 € et 40,25 €.
fn contrats() -> ContratsPsc {
    let mut c = commun::contrats_psc();
    let nc = c.non_cadre.as_mut().unwrap();
    nc.prevoyance_salarial_t1 = n("0.005");
    nc.prevoyance_patronal_t1 = n("0.005");
    nc.sante_salariale = m("37.50");
    nc.sante_patronale = m("37.50");
    c.cadre.as_mut().unwrap().prevoyance_patronal_t1 = n("0.02");
    c
}

/// Salarié du cas de référence `nom`, entré le 1er décembre 2026 au salaire `brut`, sans cumul.
fn entrees(nom: &str, brut: &str) -> EntreesBulletin {
    let mut e = lire_cas(nom).entrees;
    e.contrat.date_debut = Date::from_calendar_date(2026, Month::December, 1).unwrap();
    e.salarie.anciennete_annees = 0;
    e.contrat.salaire_base_mensuel = m(brut);
    e.cumuls = lire_cas(ETAM).entrees.cumuls;
    e
}

fn calcule(e: &EntreesBulletin) -> Bulletin {
    let cas = lire_cas(ETAM);
    let dossier = Dossier {
        at_mp: SurchargeAtMp(cas.at_mp.clone()),
        contrats: contrats(),
    };
    let referentiel = Referentiel::charge(&racine().join("referentiel")).unwrap();
    let inst = resoudre_instantane(
        &referentiel,
        &besoins(e),
        e.date_fait_generateur,
        instant_exact("2026-12-20T12:00:00Z").unwrap(),
        &dossier,
    )
    .unwrap();
    calculer(e, &inst).unwrap()
}

fn etam(brut: &str) -> Bulletin {
    let b = calcule(&entrees(ETAM, brut));
    assert_eq!(b.brut, m(brut), "brut");
    b
}

fn cadre(brut: &str) -> Bulletin {
    let b = calcule(&entrees(CADRE, brut));
    assert_eq!(b.brut, m(brut), "brut");
    b
}

fn ligne<'a>(b: &'a Bulletin, rubrique: &str) -> &'a Ligne {
    b.lignes
        .iter()
        .find(|l| l.rubrique == rubrique)
        .unwrap_or_else(|| panic!("ligne absente : {rubrique}"))
}

fn absente(b: &Bulletin, rubrique: &str) {
    assert!(
        b.lignes.iter().all(|l| l.rubrique != rubrique),
        "ligne inattendue : {rubrique}"
    );
}

/// Part salariale : assiette, taux et, si le produit tombe juste, montant.
fn salariale(b: &Bulletin, rubrique: &str, base: &str, taux: &str, montant: Option<&str>) {
    let l = ligne(b, rubrique);
    assert_eq!(l.base, Some(m(base)), "{rubrique} : assiette salariale");
    assert_eq!(l.taux_salarial, Some(n(taux)), "{rubrique} : taux salarial");
    if let Some(attendu) = montant {
        assert_eq!(
            l.retenue_salariale,
            Some(m(attendu)),
            "{rubrique} : retenue salariale"
        );
    }
}

/// Part patronale : assiette, taux et, si le produit tombe juste, montant.
fn patronale(b: &Bulletin, rubrique: &str, base: &str, taux: &str, montant: Option<&str>) {
    let l = ligne(b, rubrique);
    assert_eq!(
        l.base_patronale,
        Some(m(base)),
        "{rubrique} : assiette patronale"
    );
    assert_eq!(l.taux_patronal, Some(n(taux)), "{rubrique} : taux patronal");
    if let Some(attendu) = montant {
        assert_eq!(
            l.part_patronale,
            Some(m(attendu)),
            "{rubrique} : part patronale"
        );
    }
}

/// Arrêté du 22/12/2025, art. 1 : valeur mensuelle du plafond 4 005 € en 2026. CSS R. 242-2 I : les cotisations
/// plafonnées sont calculées « dans la limite de la valeur mensuelle du plafond » ; le salarié
/// est employé tout le mois, à temps plein : aucune réduction.
#[test]
fn regle_plafond_mensuel_2026_mois_complet() {
    assert_eq!(etam("3000.00").plafond_periode, m("4005.00"));
    assert_eq!(cadre("10000.00").plafond_periode, m("4005.00"));
}

/// CSS D. 242-3 : 13 % à la charge de l'employeur, sur la totalité de la rémunération ; aucune
/// part salariale, aucun plafond.
/// - 3 000,00 × 13 % = 390,00 ; 10 000,00 × 13 % = 1 300,00 ; 40 000,00 × 13 % = 5 200,00.
#[test]
fn regle_maladie_13_pour_cent_sur_la_totalite() {
    for (b, base, montant) in [
        (etam("3000.00"), "3000.00", "390.00"),
        (cadre("10000.00"), "10000.00", "1300.00"),
        (cadre("40000.00"), "40000.00", "5200.00"),
    ] {
        patronale(&b, "maladie", base, "0.13", Some(montant));
        assert_eq!(ligne(&b, "maladie").retenue_salariale, None);
    }
}

/// CSS D. 242-4 : dans la limite du plafond, 6,9 % salarié et 8,55 % employeur.
/// - sous le plafond : 3 000,00 × 6,9 % = 207,00 ; 3 000,00 × 8,55 % = 256,50 ;
/// - au plafond pile (4 005,00), un centime au-dessus (4 005,01) et bien au-dessus (10 000,00) :
///   l'assiette reste 4 005,00 (4 005 × 6,9 % = 276,345 : pas de montant attendu) ;
/// - un centime sous le plafond : l'assiette est la rémunération, 4 004,99.
#[test]
fn regle_vieillesse_plafonnee_dans_la_limite_du_plafond() {
    let b = etam("3000.00");
    salariale(
        &b,
        "vieillesse_plafonnee",
        "3000.00",
        "0.069",
        Some("207.00"),
    );
    patronale(
        &b,
        "vieillesse_plafonnee",
        "3000.00",
        "0.0855",
        Some("256.50"),
    );
    for brut in ["4005.00", "4005.01", "10000.00"] {
        let b = cadre(brut);
        salariale(&b, "vieillesse_plafonnee", "4005.00", "0.069", None);
        patronale(&b, "vieillesse_plafonnee", "4005.00", "0.0855", None);
    }
    let b = cadre("4004.99");
    salariale(&b, "vieillesse_plafonnee", "4004.99", "0.069", None);
    patronale(&b, "vieillesse_plafonnee", "4004.99", "0.0855", None);
}

/// CSS D. 242-4 : sur la totalité, 0,40 % salarié et 2,11 % employeur.
/// - 3 000,00 : 12,00 et 63,30 ; 10 000,00 (au-dessus du plafond) : 40,00 et 211,00 ;
///   40 000,00 (au-dessus de huit plafonds) : 160,00 et 844,00.
#[test]
fn regle_vieillesse_deplafonnee_sur_la_totalite() {
    for (b, base, s, p) in [
        (etam("3000.00"), "3000.00", "12.00", "63.30"),
        (cadre("10000.00"), "10000.00", "40.00", "211.00"),
        (cadre("40000.00"), "40000.00", "160.00", "844.00"),
    ] {
        salariale(&b, "vieillesse_deplafonnee", base, "0.004", Some(s));
        patronale(&b, "vieillesse_deplafonnee", base, "0.0211", Some(p));
    }
}

/// CSS L. 241-6 1° (cotisations intégralement à la charge de l'employeur) et D. 241-3-1 :
/// 5,25 % sur la totalité. Le taux réduit de L. 241-6-1 est abrogé depuis le 01/01/2026 : le
/// même taux s'applique au salaire proche du SMIC et au-delà de 3,3 SMIC.
/// - 2 000,00 × 5,25 % = 105,00 ; 3 000,00 → 157,50 ; 10 000,00 → 525,00.
#[test]
fn regle_allocations_familiales_5_25_pour_cent_sans_taux_reduit() {
    for (b, base, montant) in [
        (etam("2000.00"), "2000.00", "105.00"),
        (etam("3000.00"), "3000.00", "157.50"),
        (cadre("10000.00"), "10000.00", "525.00"),
    ] {
        patronale(&b, "allocations_familiales", base, "0.0525", Some(montant));
        assert_eq!(ligne(&b, "allocations_familiales").retenue_salariale, None);
    }
}

/// Règlement général annexé à la convention du 15/11/2024 relative à l'assurance chômage :
/// art. 50-1, § 1er, « Sous réserve des dispositions prévues aux articles 50-2 à 51, le taux de la
/// contribution à la charge des employeurs est fixé à 4 % » (le taux modulé des articles 50-2 à
/// 51, dit bonus-malus, est hors de cette preuve : le moteur ne le calcule pas) ;
/// art. 49, rémunérations comprises dans l'assiette « dans la limite d'un plafond fixé à quatre
/// fois le plafond mentionné à l'article L. 241-3 » (4 × 4 005 = 16 020 € pour un mois). C. trav.
/// L. 3253-18 : la cotisation AGS est assise sur les mêmes rémunérations. Le **taux** de l'AGS
/// (décision de son conseil d'administration, non lue) est hors de cette preuve.
/// - 3 000,00 : 3 000,00 × 4 % = 120,00 ;
/// - quatre plafonds pile (16 020,00) : 16 020,00 × 4 % = 640,80 ;
/// - un centime au-dessus (16 020,01) et 20 000,00 : l'assiette reste 16 020,00, même montant ;
/// - un centime en dessous : assiette 16 019,99.
#[test]
fn regle_chomage_4_pour_cent_et_assiette_ags_sous_quatre_plafonds() {
    let b = etam("3000.00");
    patronale(&b, "chomage", "3000.00", "0.04", Some("120.00"));
    assert_eq!(ligne(&b, "ags").base_patronale, Some(m("3000.00")));
    for brut in ["16020.00", "16020.01", "20000.00"] {
        let b = cadre(brut);
        patronale(&b, "chomage", "16020.00", "0.04", Some("640.80"));
        assert_eq!(ligne(&b, "chomage").retenue_salariale, None);
        assert_eq!(ligne(&b, "ags").base_patronale, Some(m("16020.00")));
    }
    let b = cadre("16019.99");
    patronale(&b, "chomage", "16019.99", "0.04", None);
    assert_eq!(ligne(&b, "ags").base_patronale, Some(m("16019.99")));
}

/// ANI du 17/11/2017, art. 32 (tranche 1 : jusqu'au plafond), 35 et 36 (6,20 % appelé à 127 %,
/// arrondi au centième : 7,87 %), 37 (CEG 2,15 %), 38 (60 % employeur, 40 % salarié) ; circulaire
/// Agirc-Arrco 2025-16-SG-DRJ : 3,15 % salarié et 4,72 % employeur ; CEG 0,86 % et 1,29 %.
/// - 3 000,00 : 94,50 et 141,60 ; CEG 25,80 et 38,70 ; ni tranche 2 ni CET ;
/// - au plafond pile et au-dessus : assiette 4 005,00.
#[test]
fn regle_agirc_arrco_tranche_1_et_ceg() {
    let b = etam("3000.00");
    salariale(&b, "retraite_t1", "3000.00", "0.0315", Some("94.50"));
    patronale(&b, "retraite_t1", "3000.00", "0.0472", Some("141.60"));
    salariale(&b, "ceg_t1", "3000.00", "0.0086", Some("25.80"));
    patronale(&b, "ceg_t1", "3000.00", "0.0129", Some("38.70"));
    for r in ["retraite_t2", "ceg_t2", "cet", "apec"] {
        absente(&b, r);
    }
    for brut in ["4005.00", "6005.00", "40000.00"] {
        let b = cadre(brut);
        salariale(&b, "retraite_t1", "4005.00", "0.0315", None);
        patronale(&b, "retraite_t1", "4005.00", "0.0472", None);
        salariale(&b, "ceg_t1", "4005.00", "0.0086", None);
        patronale(&b, "ceg_t1", "4005.00", "0.0129", None);
    }
}

/// ANI du 17/11/2017, art. 32 (tranche 2 : entre le plafond et huit fois ce plafond, soit de
/// 4 005 € à 32 040 € par mois), 35 et 36 (17 % appelé à 127 % : 21,59 %), 37 (CEG 2,70 %) ;
/// circulaire Agirc-Arrco 2025-16-SG-DRJ : 8,64 % salarié et 12,95 % employeur ; CEG 1,08 % et
/// 1,62 %.
/// - 6 005,00 : tranche 2 = 2 000,00 ; 172,80 et 259,00 ; CEG 21,60 et 32,40 ;
/// - au plafond pile (4 005,00) : pas de tranche 2 ; un centime au-dessus : assiette 0,01 ;
/// - huit plafonds pile (32 040,00), un centime au-dessus et 40 000,00 : la tranche 2 est bornée
///   à 32 040,00 − 4 005,00 = 28 035,00.
#[test]
fn regle_agirc_arrco_tranche_2_de_un_a_huit_plafonds() {
    let b = cadre("6005.00");
    salariale(&b, "retraite_t2", "2000.00", "0.0864", Some("172.80"));
    patronale(&b, "retraite_t2", "2000.00", "0.1295", Some("259.00"));
    salariale(&b, "ceg_t2", "2000.00", "0.0108", Some("21.60"));
    patronale(&b, "ceg_t2", "2000.00", "0.0162", Some("32.40"));
    let b = cadre("4005.00");
    absente(&b, "retraite_t2");
    absente(&b, "ceg_t2");
    let b = cadre("4005.01");
    salariale(&b, "retraite_t2", "0.01", "0.0864", None);
    for brut in ["32040.00", "32040.01", "40000.00"] {
        let b = cadre(brut);
        salariale(&b, "retraite_t2", "28035.00", "0.0864", None);
        patronale(&b, "retraite_t2", "28035.00", "0.1295", None);
        salariale(&b, "ceg_t2", "28035.00", "0.0108", None);
        patronale(&b, "ceg_t2", "28035.00", "0.0162", None);
    }
}

/// ANI du 17/11/2017, art. 37 : « pour les participants dont la rémunération excède le plafond
/// », contribution d'équilibre technique de 0,35 % « applicable sur les tranches 1 et 2 » ;
/// circulaire Agirc-Arrco 2025-16-SG-DRJ : 0,14 % salarié et 0,21 % employeur.
/// - plafond pile (4 005,00) : pas de CET ; un centime au-dessus : assiette 4 005,01 ;
/// - 10 000,00 : 14,00 et 21,00 ; 20 000,00 : 28,00 et 42,00 ;
/// - au-dessus de huit plafonds (40 000,00) : assiette bornée à 32 040,00.
#[test]
fn regle_agirc_arrco_cet_si_le_salaire_excede_la_tranche_1() {
    absente(&etam("3000.00"), "cet");
    absente(&cadre("4005.00"), "cet");
    let b = cadre("4005.01");
    salariale(&b, "cet", "4005.01", "0.0014", None);
    patronale(&b, "cet", "4005.01", "0.0021", None);
    let b = cadre("10000.00");
    salariale(&b, "cet", "10000.00", "0.0014", Some("14.00"));
    patronale(&b, "cet", "10000.00", "0.0021", Some("21.00"));
    let b = cadre("20000.00");
    salariale(&b, "cet", "20000.00", "0.0014", Some("28.00"));
    patronale(&b, "cet", "20000.00", "0.0021", Some("42.00"));
    let b = cadre("40000.00");
    salariale(&b, "cet", "32040.00", "0.0014", None);
    patronale(&b, "cet", "32040.00", "0.0021", None);
}

/// **Hors des règles prouvées** (le nom du test ne commence pas par `regle_`) : l'Agirc-Arrco
/// recouvre l'Apec, elle ne la fixe pas, et le texte qui la fixe n'est pas lu (question juridique
/// « Apec : texte qui fixe le taux, la répartition et l'assiette de la cotisation »). Vérification
/// sur cas, d'après la circulaire.
///
/// Circulaire Agirc-Arrco 2025-16-SG-DRJ : Apec, « salaires des cadres dans la limite de
/// 4 PSS » (16 020 € par mois en 2026), 0,024 % salarié et 0,036 % employeur.
/// - 10 000,00 : 2,40 et 3,60 ; un non-cadre n'a pas de ligne ;
/// - quatre plafonds pile, un centime au-dessus et 20 000,00 : assiette 16 020,00.
#[test]
fn apec_cadres_dans_la_limite_de_quatre_plafonds() {
    absente(&etam("3000.00"), "apec");
    let b = cadre("10000.00");
    salariale(&b, "apec", "10000.00", "0.00024", Some("2.40"));
    patronale(&b, "apec", "10000.00", "0.00036", Some("3.60"));
    for brut in ["16020.00", "16020.01", "20000.00"] {
        let b = cadre(brut);
        salariale(&b, "apec", "16020.00", "0.00024", None);
        patronale(&b, "apec", "16020.00", "0.00036", None);
    }
}

/// CSS L. 136-2 I : réduction de 1,75 % des revenus d'activité « pour leur montant inférieur à
/// quatre fois la valeur du plafond » ; L. 136-8 I 1° : CSG 9,2 %, dont 6,8 points déductibles
/// (CGI 154 quinquies I), donc 2,4 points non déductibles ; ordonnance n° 96-50, art. 14 (CRDS
/// « soumise aux conditions prévues aux articles L. 136-1-1 à L. 136-4 » : même assiette) et
/// art. 19 (0,5 %). Les contributions patronales de prévoyance et de santé entrent dans l'assiette
/// sans réduction (règle `ProtectionSocialeComplementaire`, non validée, hors de cette preuve).
/// - ETAM 3 000,00 : 3 000,00 − 1,75 % × 3 000,00 = 2 947,50 ; contributions patronales
///   0,5 % × 3 000,00 + 37,50 = 52,50 ; assiette 3 000,00 ; CSG déductible 204,00, non
///   déductible 72,00, CRDS 15,00.
/// - cadre à quatre plafonds pile (16 020,00) : réduction 1,75 % × 16 020,00 = 280,35 ;
///   contributions patronales 2 % × 4 005,00 + 0,6 % × 12 015,00 + 40,25 = 192,44 ; assiette
///   16 020,00 − 280,35 + 192,44 = 15 932,09.
/// - cadre à 20 000,00 : la réduction reste 280,35 (rien au-delà de quatre plafonds) ;
///   contributions patronales 80,10 + 0,6 % × 15 995,00 + 40,25 = 216,32 ; assiette
///   20 000,00 − 280,35 + 216,32 = 19 935,97.
#[test]
fn regle_csg_crds_reduction_de_1_75_pour_cent_sous_quatre_plafonds() {
    let b = etam("3000.00");
    salariale(&b, "csg_deductible", "3000.00", "0.068", Some("204.00"));
    salariale(&b, "csg_non_deductible", "3000.00", "0.024", Some("72.00"));
    salariale(&b, "crds", "3000.00", "0.005", Some("15.00"));
    for (brut, assiette) in [("16020.00", "15932.09"), ("20000.00", "19935.97")] {
        let b = cadre(brut);
        salariale(&b, "csg_deductible", assiette, "0.068", None);
        salariale(&b, "csg_non_deductible", assiette, "0.024", None);
        salariale(&b, "crds", assiette, "0.005", None);
    }
}

fn etam_effectif(brut: &str, effectif: CategorieEffectif) -> Bulletin {
    let mut e = entrees(ETAM, brut);
    e.dossier.categorie_effectif = effectif;
    calcule(&e)
}

/// CSS D. 241-7 II et III : coefficient = Tmin + Tdelta × [(1/2) × (3 × SMIC / rémunération − 1)]
/// puissance 1,75, arrondi au dix-millième le plus proche ; Tmin = 0,0200 ; Tdelta = 0,3781
/// (FNAL à 0,1 %, moins de 50 salariés) ou 0,3821 (FNAL à 0,5 %). SMIC du 01/01/2026 : 12,02 €
/// l'heure ; fraction mensuelle (D. 241-7 IV) 12,02 × 35 × 52 / 12 = 1 823,0333… €. Les
/// attendus sont les mêmes que cette fraction soit arrondie au centime (1 823,03) ou non.
/// - 2 000,00, moins de 50 salariés : (3 × 1 823,03 / 2 000 − 1) / 2 = 0,8672725 ;
///   0,8672725^1,75 = 0,779421… ; 0,02 + 0,3781 × 0,779421… = 0,314699… → 0,3147 (une
///   troncature donnerait 0,3146) ; réduction 2 000,00 × 0,3147 = 629,40 ;
/// - 2 000,00, 50 salariés et plus : 0,02 + 0,3821 × 0,779421… = 0,317816… → 0,3178 ; 635,60 ;
/// - 3 000,00, moins de 50 : (3 × 1 823,03 / 3 000 − 1) / 2 = 0,411515 ; puissance 1,75 :
///   0,211434… ; 0,02 + 0,3781 × 0,211434… = 0,099943… → 0,0999 ; 3 000,00 × 0,0999 = 299,70 ;
/// - 3 000,00, 50 et plus : 0,02 + 0,3821 × 0,211434… = 0,100788… → 0,1008 (une troncature
///   donnerait 0,1007) ; 302,40.
///
/// Hypothèse des cas, hors de la preuve : la somme des taux à la charge de l'employeur atteint
/// Tmin + Tdelta, donc Tdelta n'est pas réduit (D. 241-7 III, dernier alinéa). Elle l'atteint
/// avec 13 + 8,55 + 2,11 + 5,25 + 0,10 (ou 0,50) + 0,30 + 0,49 (accidents du travail, D. 241-2-4 ;
/// le taux de l'établissement fictif, 0,9 %, le dépasse) + 4,00 + 6,01 de retraite
/// complémentaire (4,72 + 1,29 de CEG) = 39,81 % (ou 40,21 %). Aucun texte lu ne détaille cette
/// somme (question juridique « RGDU : cotisations de retraite complémentaire dans la somme des
/// taux de l'employeur »).
#[test]
fn regle_rgdu_coefficient_et_montant() {
    for (brut, effectif, coefficient, reduction) in [
        ("2000.00", CategorieEffectif::MoinsDe50, "0.3147", "629.40"),
        (
            "2000.00",
            CategorieEffectif::CinquanteEtPlus,
            "0.3178",
            "635.60",
        ),
        ("3000.00", CategorieEffectif::MoinsDe50, "0.0999", "299.70"),
        (
            "3000.00",
            CategorieEffectif::CinquanteEtPlus,
            "0.1008",
            "302.40",
        ),
    ] {
        let b = etam_effectif(brut, effectif);
        assert_eq!(b.rgdu.coefficient, n(coefficient), "{brut} {effectif:?}");
        assert_eq!(b.rgdu.montant, m(reduction), "{brut} {effectif:?}");
        let imputee = Montant::somme([
            ligne(&b, "rgdu_urssaf").part_patronale.unwrap(),
            ligne(&b, "rgdu_retraite_complementaire")
                .part_patronale
                .unwrap(),
        ])
        .unwrap();
        assert_eq!(
            imputee,
            m(reduction).oppose().unwrap(),
            "la réduction imputée (Urssaf et retraite complémentaire) égale la réduction"
        );
    }
}

/// CSS D. 241-7 II : « la valeur maximale du coefficient est égale à la somme des valeurs Tmin
/// et Tdelta » ; le résultat de la formule « est pris en compte pour les valeurs maximales […]
/// s'il est supérieur à celles-ci ». Maximum : 0,02 + 0,3781 = 0,3981 (moins de 50 salariés),
/// 0,02 + 0,3821 = 0,4021 (50 et plus).
/// - 1 823,03 (le SMIC mensuel de référence) : (3 × 1 823,03 / 1 823,03 − 1) / 2 = 1, la formule
///   donne juste le maximum (un rien au-dessus si la fraction mensuelle du SMIC n'est pas
///   arrondie : même résultat) ;
/// - 1 800,00 (sous le SMIC de référence) : (3 × 1 823,03 / 1 800 − 1) / 2 = 1,019191… ;
///   puissance 1,75 : 1,033827… ; 0,02 + 0,3781 × 1,033827… = 0,410890… (0,415025… avec 0,3821),
///   au-dessus du maximum : le coefficient est ramené à 0,3981 (0,4021).
///
/// Ces salaires sont des cas de calcul : en décembre 2026 ils sont inférieurs au SMIC en vigueur
/// (12,51 € l'heure), que le moteur ne contrôle pas.
#[test]
fn regle_rgdu_valeur_maximale_au_smic() {
    for brut in ["1823.03", "1800.00"] {
        for (effectif, coefficient) in [
            (CategorieEffectif::MoinsDe50, "0.3981"),
            (CategorieEffectif::CinquanteEtPlus, "0.4021"),
        ] {
            let b = etam_effectif(brut, effectif);
            assert_eq!(b.rgdu.coefficient, n(coefficient), "{brut} {effectif:?}");
        }
    }
}

/// CSS L. 241-13 II (la réduction s'applique aux revenus « inférieurs » au montant fixé par
/// décret) et D. 241-7 I (trois fois le SMIC applicable au 1er janvier 2026). Seuil mensuel :
/// 3 × 1 823,03 = 5 469,09 € (5 469,10 € si la fraction mensuelle du SMIC n'est pas arrondie).
/// - 5 469,08 (sous le seuil dans les deux lectures) : (3 × 1 823,03 / 5 469,08 − 1) / 2 est de
///   l'ordre de 10⁻⁶, sa puissance 1,75 est négligeable : coefficient 0,0200 (Tmin) ;
/// - 5 469,11 (au-dessus du seuil dans les deux lectures) : aucune réduction.
#[test]
fn regle_rgdu_nulle_a_partir_de_trois_smic() {
    let b = etam("5469.08");
    assert_eq!(b.rgdu.coefficient, n("0.02"));
    let b = etam("5469.11");
    assert_eq!(b.rgdu.coefficient, n("0"));
    assert_eq!(b.rgdu.montant, Montant::ZERO);
    absente(&b, "rgdu_urssaf");
    absente(&b, "rgdu_retraite_complementaire");
}

/// CSS R. 242-2 II : les cotisations plafonnées « sont régularisées chaque mois » ; l'employeur
/// « fait masse » des sommes dues depuis l'embauche et calcule les cotisations « sur la partie
/// de cette masse qui ne dépasse pas la somme des plafonds périodiques ». ANI du 17/11/2017,
/// art. 44 : même régularisation progressive pour la retraite complémentaire.
///
/// Salarié entré le 1er novembre 2026 : 3 000,00 en novembre, 5 010,00 en décembre.
/// - novembre : masse 3 000,00 ≤ un plafond (4 005,00) : assiette plafonnée 3 000,00 ;
/// - décembre : masse 8 010,00 = deux plafonds pile (2 × 4 005,00) : la part plafonnée de la
///   masse est 8 010,00, dont 3 000,00 déjà soumis ; assiette du mois 5 010,00, **au-dessus** de
///   la valeur mensuelle du plafond. Part salariale : 8 010,00 × 6,9 % − 3 000,00 × 6,9 % =
///   552,69 − 207,00 = 345,69 (c'est aussi 5 010,00 × 6,9 %). Rien en tranche 2 : la masse
///   n'excède pas la somme des plafonds ;
/// - un centime de plus en décembre (5 010,01) : la tranche 1 reste 5 010,00, la tranche 2 reçoit
///   0,01.
///
/// Hors de cette preuve : la CET quand la rémunération franchit le plafond en cours d'année
/// (question juridique « CET Agirc-Arrco : assiette quand la rémunération cumulée franchit le
/// plafond en cours d'année »).
#[test]
fn regle_regularisation_progressive_des_tranches() {
    let mut novembre = entrees(ETAM, "3000.00");
    novembre.periode = "2026-11".parse().unwrap();
    novembre.date_fait_generateur = Date::from_calendar_date(2026, Month::November, 30).unwrap();
    novembre.contrat.date_debut = Date::from_calendar_date(2026, Month::November, 1).unwrap();
    let b = calcule(&novembre);
    salariale(
        &b,
        "vieillesse_plafonnee",
        "3000.00",
        "0.069",
        Some("207.00"),
    );
    assert_eq!(b.cumuls.remuneration, m("3000.00"));
    assert_eq!(b.cumuls.plafond, m("4005.00"));
    assert_eq!(b.cumuls.tranche_1, m("3000.00"));
    assert_eq!(b.cumuls.tranche_2, m("0.00"));

    let decembre = |brut: &str| {
        let mut e = entrees(ETAM, brut);
        e.contrat.date_debut = novembre.contrat.date_debut;
        e.cumuls = b.cumuls.clone();
        calcule(&e)
    };
    let d = decembre("5010.00");
    assert_eq!(d.plafond_periode, m("4005.00"));
    salariale(
        &d,
        "vieillesse_plafonnee",
        "5010.00",
        "0.069",
        Some("345.69"),
    );
    patronale(&d, "vieillesse_plafonnee", "5010.00", "0.0855", None);
    salariale(&d, "retraite_t1", "5010.00", "0.0315", None);
    for r in ["retraite_t2", "ceg_t2"] {
        absente(&d, r);
    }
    assert_eq!(d.cumuls.tranche_1, m("8010.00"));

    let d = decembre("5010.01");
    salariale(
        &d,
        "vieillesse_plafonnee",
        "5010.00",
        "0.069",
        Some("345.69"),
    );
    salariale(&d, "retraite_t1", "5010.00", "0.0315", None);
    salariale(&d, "retraite_t2", "0.01", "0.0864", None);
}
