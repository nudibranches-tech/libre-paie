//! Valeurs du référentiel des règles prouvées de `CONFORMITE.md` (ADR-0021) : chaque attendu est
//! le chiffre **lu dans la source primaire citée**, relue le 2026-12-20, et non la valeur du
//! fichier. Le test vérifie la valeur, ses dates d'effet (premier et dernier jour, changement
//! d'année) et son statut `validee`.
//!
//! Lecture à l'instant `2026-12-20T12:00:00Z` : ce que le référentiel sait à cette date. Un texte
//! publié ensuite (loi de financement, décret de fin d'année) arrivera par une nouvelle entrée.
#![allow(clippy::expect_used, clippy::panic)]

use std::path::Path;

use paie_referentiel::time::macros::{date, datetime};
use paie_referentiel::{
    Cle, Contenu, ErreurResolution, Rationnel, Referentiel, SansSurcharges, Statut, ValeurResolue,
};
use time::{Date, OffsetDateTime};

const INSTANT: OffsetDateTime = datetime!(2026-12-20 12:00:00 UTC);

fn referentiel() -> Referentiel {
    Referentiel::charge(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../referentiel"))
        .expect("le référentiel du dépôt est conforme")
}

fn cle(couples: &[(&str, &str)]) -> Cle {
    Cle::nouvelle(couples.iter().copied())
}

fn lit(r: &Referentiel, id: &str, c: &Cle, d: Date) -> Result<ValeurResolue, ErreurResolution> {
    r.resoudre(id, c, d, INSTANT, &SansSurcharges)
}

/// Forme canonique d'un nombre attendu (fraction irréductible).
fn attendu_canonique(s: &str) -> String {
    Contenu::Decimal(dec(s)).canonique()
}

fn dec(s: &str) -> Rationnel {
    paie_referentiel::rationnel(s).expect("rationnel de test")
}

/// La valeur lue à chacune des dates est `attendu`, et elle est `validee`.
fn vaut(r: &Referentiel, id: &str, c: &Cle, dates: &[Date], attendu: &str) {
    for d in dates {
        let v = lit(r, id, c, *d).unwrap_or_else(|e| panic!("{id} au {d} : {e}"));
        match v.contenu() {
            Contenu::Decimal(x) => assert_eq!(x, &dec(attendu), "{id} au {d}"),
            Contenu::Entier(x) => assert_eq!(x.to_string(), attendu, "{id} au {d}"),
            autre => panic!("{id} : nombre attendu, reçu {autre:?}"),
        }
        assert_eq!(v.statut(), Statut::Validee, "{id} au {d} ({})", v.valeur.id);
    }
}

/// Aucune valeur à cette date : échec fermé, jamais la valeur voisine.
fn absent(r: &Referentiel, id: &str, c: &Cle, d: Date) {
    let e = lit(r, id, c, d).expect_err("valeur absente attendue");
    assert!(
        matches!(e, ErreurResolution::ValeurAbsente { .. }),
        "{id} au {d} : {e}"
    );
}

const AN_2026: [Date; 2] = [date!(2026 - 01 - 01), date!(2026 - 12 - 31)];
const AN_2027: [Date; 2] = [date!(2027 - 01 - 01), date!(2027 - 12 - 31)];
const DE_2026_A_2027: [Date; 4] = [
    date!(2026 - 01 - 01),
    date!(2026 - 12 - 31),
    date!(2027 - 01 - 01),
    date!(2027 - 12 - 31),
];

/// Arrêté du 22/12/2025 (JORFTEXT000053143451, JO du 23/12/2025), art. 1 : 4 005 € par mois et
/// 220 € par jour pour les périodes courant à compter du 01/01/2026 ; arrêté
/// du 18/11/2026 (JORFTEXT000055159295, JO du 28/11/2026), art. 1 : 4 075 € et 224 € pour les
/// périodes courant à compter du 01/01/2027. Aucun plafond de 2025 n'est saisi.
#[test]
fn regle_plafond_2026_et_2027_valeurs_des_arretes() {
    let r = referentiel();
    let s = cle(&[]);
    vaut(&r, "pmss", &s, &AN_2026, "4005");
    vaut(&r, "pmss", &s, &AN_2027, "4075");
    vaut(&r, "plafond-journalier-ss", &s, &AN_2026, "220");
    vaut(&r, "plafond-journalier-ss", &s, &AN_2027, "224");
    absent(&r, "pmss", &s, date!(2025 - 12 - 31));
}

/// CSS D. 242-3 (maladie, 13 % employeur) ; D. 242-4, tableau « à compter du 1er janvier 2026 »
/// (8,55 % et 6,9 % dans la limite du plafond, 2,11 % et 0,40 % sur la totalité) ; D. 241-3-1
/// (allocations familiales, 5,25 %). Versions en vigueur, sans date de fin, dans la base LEGI ;
/// aucune modification de ces articles dans les mises à jour jusqu'au 19/12/2026.
#[test]
fn regle_taux_de_securite_sociale_valeurs_des_decrets() {
    let r = referentiel();
    let s = cle(&[]);
    for (id, taux) in [
        ("maladie-employeur", "0.13"),
        ("vieillesse-plafonnee-employeur", "0.0855"),
        ("vieillesse-plafonnee-salarie", "0.069"),
        ("vieillesse-deplafonnee-employeur", "0.0211"),
        ("vieillesse-deplafonnee-salarie", "0.004"),
        ("allocations-familiales-employeur", "0.0525"),
    ] {
        vaut(&r, id, &s, &DE_2026_A_2027, taux);
    }
}

/// CSS L. 136-2 I (réduction de 1,75 % sous quatre plafonds) ; L. 136-8 I 1° (9,2 %) et CGI
/// 154 quinquies I (6,8 points déductibles) : 9,2 − 6,8 = 2,4 points non déductibles ;
/// ordonnance n° 96-50 du 24/01/1996, art. 14 (même assiette) et art. 19 (CRDS, 0,5 %).
#[test]
fn regle_csg_crds_taux_et_reduction_valeurs_des_textes() {
    let r = referentiel();
    let s = cle(&[]);
    for (id, valeur) in [
        ("csg-deductible", "0.068"),
        ("csg-non-deductible", "0.024"),
        ("crds", "0.005"),
        ("csg-abattement", "0.0175"),
        ("csg-abattement-limite-pass", "4"),
    ] {
        vaut(&r, id, &s, &DE_2026_A_2027, valeur);
    }
}

/// Convention du 15/11/2024 relative à l'assurance chômage (agréée par arrêté du 19/12/2024),
/// art. 4, § 1er : 4,00 % à la charge des employeurs, sur les rémunérations dans la limite de
/// quatre fois le plafond ; art. 11, § 3 : périodes d'emploi courant à compter du 01/05/2025 ;
/// règlement général, art. 49 et 50-1. Le taux de l'AGS n'est pas dans cette preuve.
#[test]
fn regle_chomage_valeurs_de_la_convention_du_15_novembre_2024() {
    let r = referentiel();
    let s = cle(&[]);
    vaut(&r, "chomage-employeur", &s, &DE_2026_A_2027, "0.04");
    vaut(
        &r,
        "plafond-chomage-ags-multiple-pass",
        &s,
        &DE_2026_A_2027,
        "4",
    );
}

/// ANI du 17/11/2017, art. 32, 35 à 38 ; circulaires Agirc-Arrco 2025-16-SG-DRJ du 30/10/2025
/// (paramètres 2026) et 2026-4-SG-DRJ du 19/11/2026 (paramètres 2027) : mêmes taux les deux années. Tranche 1 jusqu'à un plafond,
/// tranche 2 jusqu'à huit plafonds ; taux de calcul des points 6,20 % et 17,00 %, appelés à
/// 127 %, répartis 60 % employeur et 40 % salarié (3,72 / 2,48 et 10,20 / 6,80).
#[test]
fn regle_agirc_arrco_valeurs_des_circulaires_2026_et_2027() {
    let r = referentiel();
    let s = cle(&[]);
    for (id, taux) in [
        ("aa-t1-salarie", "0.0315"),
        ("aa-t1-employeur", "0.0472"),
        ("aa-t2-salarie", "0.0864"),
        ("aa-t2-employeur", "0.1295"),
        ("aa-ceg-t1-salarie", "0.0086"),
        ("aa-ceg-t1-employeur", "0.0129"),
        ("aa-ceg-t2-salarie", "0.0108"),
        ("aa-ceg-t2-employeur", "0.0162"),
        ("aa-cet-salarie", "0.0014"),
        ("aa-cet-employeur", "0.0021"),
        ("aa-t1-limite-pass", "1"),
        ("aa-t2-limite-pass", "8"),
    ] {
        vaut(&r, id, &s, &DE_2026_A_2027, taux);
    }
    for (id, valeur) in [
        ("aa-taux-contractuel-t1", "0.062"),
        ("aa-taux-contractuel-t2", "0.17"),
        ("aa-taux-appel", "1.27"),
        ("aa-repartition-employeur", "0.6"),
    ] {
        vaut(&r, id, &s, &AN_2026, valeur);
    }
}

/// **Hors des règles prouvées** (le nom du test ne commence pas par `regle_`) : cotisation Apec
/// de 0,06 %, soit 0,036 % employeur et 0,024 % salarié, sur les salaires des cadres dans la
/// limite de quatre plafonds, en 2026 comme en 2027, d'après les circulaires Agirc-Arrco
/// 2025-16-SG-DRJ et 2026-4-SG-DRJ. L'Agirc-Arrco recouvre l'Apec, elle ne la fixe pas : ces
/// valeurs restent `non_validee` tant que le texte qui les fixe n'est pas lu (question juridique
/// « Apec : texte qui fixe le taux, la répartition et l'assiette de la cotisation »).
#[test]
fn apec_valeurs_des_circulaires_2026_et_2027() {
    let r = referentiel();
    let s = cle(&[]);
    for (id, attendu) in [
        ("apec-salarie", "0.00024"),
        ("apec-employeur", "0.00036"),
        ("apec-limite-pass", "4"),
    ] {
        for d in DE_2026_A_2027 {
            let v = lit(&r, id, &s, d).unwrap_or_else(|e| panic!("{id} au {d} : {e}"));
            assert_eq!(
                v.contenu().canonique(),
                attendu_canonique(attendu),
                "{id} au {d}"
            );
            assert_eq!(v.statut(), Statut::NonValidee, "{id} au {d}");
        }
    }
}

/// CSS D. 241-7 (mêmes valeurs dans ses trois versions de 2026 : 01/01, 15/06 et 11/11) : I, seuil de trois fois le SMIC ;
/// II, P = 1,75 ; III, Tmin = 0,0200, Tdelta = 0,3781 (FNAL à 0,1 %) ou 0,3821 (FNAL à 0,5 %) ;
/// IV, 1 820 heures et 218 jours ; D. 241-2-4 : accidents du travail imputables dans la limite de
/// 0,49 %. Le SMIC de référence est celui « applicable au 1er janvier 2026 », soit 12,02 € (décret
/// n° 2025-1228 du 17/12/2025, art. 1) : il n'existe aucune valeur pour 2027 (question juridique
/// « RGDU 2027 : SMIC de référence et dérogation de branche »), donc échec fermé.
#[test]
fn regle_rgdu_parametres_du_decret() {
    let r = referentiel();
    let s = cle(&[]);
    for (id, valeur) in [
        ("rgdu-tmin", "0.02"),
        ("rgdu-p", "1.75"),
        ("rgdu-seuil-sortie-multiple-smic", "3"),
        ("rgdu-heures-annuelles-reference", "1820"),
        ("rgdu-forfait-jours-reference", "218"),
        ("rgdu-at-mp-taux-imputable-max", "0.0049"),
    ] {
        vaut(&r, id, &s, &AN_2026, valeur);
    }
    let moins = cle(&[("categorie_effectif", "moins_de_50")]);
    let plus = cle(&[("categorie_effectif", "50_et_plus")]);
    vaut(&r, "rgdu-tdelta", &moins, &AN_2026, "0.3781");
    vaut(&r, "rgdu-tdelta", &plus, &AN_2026, "0.3821");
    vaut(&r, "rgdu-smic-reference-horaire", &s, &AN_2026, "12.02");
    absent(&r, "rgdu-smic-reference-horaire", &s, date!(2027 - 01 - 01));
}

/// SMIC horaire brut en métropole : 12,02 € au 01/01/2026 (décret n° 2025-1228 du 17/12/2025,
/// JORFTEXT000053042520, art. 1) ;
/// 12,31 € au 01/06/2026 (arrêté du 22/05/2026, JORFTEXT000054126589, art. 1) ; 12,51 € au
/// 01/12/2026 (décret n° 2026-1082 du 25/11/2026, JORFTEXT000055143987, art. 1). Aucun
/// relèvement de janvier 2027 n'est publié au 20/12/2026 pour la métropole. Mayotte, mêmes textes :
/// 9,33 €, 9,56 €, 9,71 €, puis 10,03 € au 01/01/2027 (décret n° 2026-1196 du 17/12/2026).
#[test]
fn regle_smic_horaire_valeurs_et_dates_des_textes() {
    let r = referentiel();
    let metropole = cle(&[("territoire", "metropole")]);
    for (debut, fin, taux) in [
        (date!(2026 - 01 - 01), date!(2026 - 05 - 31), "12.02"),
        (date!(2026 - 06 - 01), date!(2026 - 11 - 30), "12.31"),
        (date!(2026 - 12 - 01), date!(2027 - 01 - 31), "12.51"),
    ] {
        vaut(&r, "smic-horaire", &metropole, &[debut, fin], taux);
    }
    absent(&r, "smic-horaire", &metropole, date!(2025 - 12 - 31));
    let mayotte = cle(&[("territoire", "mayotte")]);
    for (debut, fin, taux) in [
        (date!(2026 - 01 - 01), date!(2026 - 05 - 31), "9.33"),
        (date!(2026 - 06 - 01), date!(2026 - 11 - 30), "9.56"),
        (date!(2026 - 12 - 01), date!(2026 - 12 - 31), "9.71"),
        (date!(2027 - 01 - 01), date!(2027 - 01 - 31), "10.03"),
    ] {
        vaut(&r, "smic-horaire", &mayotte, &[debut, fin], taux);
    }
}

/// Convention Syntec (IDCC 1486), accord du 26/06/2024 relatif aux salaires minimaux, annexe
/// (KALIARTI000050228718) : grille mensuelle brute. Art. 3 : effet le premier jour du mois
/// civil qui suit la publication de l'arrêté d'extension, au plus tôt le 01/01/2025 ; l'arrêté
/// du 08/11/2024 (JORFTEXT000050663556) est paru au JO du 27/11/2024, donc effet au 01/01/2025. Aucun accord ultérieur
/// sur les salaires minimaux dans la base KALI au 18/12/2026.
#[test]
fn regle_minima_syntec_grille_de_l_accord_du_26_juin_2024() {
    let r = referentiel();
    let dates = [
        date!(2025 - 01 - 01),
        date!(2026 - 12 - 31),
        date!(2027 - 01 - 31),
    ];
    for (categorie, position, coefficient, minimum) in [
        ("ETAM", "1.1", "240", "1815"),
        ("ETAM", "1.2", "250", "1845"),
        ("ETAM", "2.1", "275", "1875"),
        ("ETAM", "2.2", "310", "1905"),
        ("ETAM", "2.3", "355", "2045"),
        ("ETAM", "3.1", "400", "2185"),
        ("ETAM", "3.2", "450", "2340"),
        ("ETAM", "3.3", "500", "2490"),
        ("IC", "1.1", "95", "2135"),
        ("IC", "1.2", "100", "2240"),
        ("IC", "2.1", "105", "2315"),
        ("IC", "2.1", "115", "2530"),
        ("IC", "2.2", "130", "2850"),
        ("IC", "2.3", "150", "3275"),
        ("IC", "3.1", "170", "3650"),
        ("IC", "3.2", "210", "4495"),
        ("IC", "3.3", "270", "5755"),
    ] {
        let c = cle(&[
            ("idcc", "1486"),
            ("categorie", categorie),
            ("position", position),
            ("coefficient", coefficient),
        ]);
        vaut(&r, "minimum-conventionnel", &c, &dates, minimum);
        absent(&r, "minimum-conventionnel", &c, date!(2024 - 12 - 31));
    }
}
