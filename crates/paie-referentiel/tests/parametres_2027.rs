//! Paramètres de janvier 2027 : valeurs publiées au 20/12/2026 et liste figée des valeurs encore
//! absentes (échec fermé).
//!
//! Chaque attendu est le chiffre **lu dans la source citée** (circulaire Agirc-Arrco, arrêté du
//! plafond, article du code), consultée le 2026-12-20, et non la valeur du fichier. Les valeurs
//! déduites refont le calcul écrit par le texte (D. 242-19 : produit, quotient, arrondi à l'euro)
//! en entiers, indépendamment du référentiel.
//!
//! Lecture à l'instant `2026-12-20T12:00:00Z`. Un texte publié ensuite (décret de revalorisation
//! du SMIC, loi de financement, arrêté de D. 241-6) arrivera par une nouvelle entrée, et le test
//! `parametres_absents_au_1er_janvier_2027` devra être mis à jour avec l'issue « Paramètres 2027 à
//! saisir à parution ».
#![allow(clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::path::Path;

use paie_referentiel::time::macros::{date, datetime};
use paie_referentiel::{
    Cle, Contenu, Entree, ErreurResolution, Portee, Rationnel, Referentiel, SansSurcharges,
    ValeurResolue,
};
use time::{Date, OffsetDateTime};

const INSTANT: OffsetDateTime = datetime!(2026-12-20 12:00:00 UTC);
const JANVIER_2027: [Date; 2] = [date!(2027 - 01 - 01), date!(2027 - 01 - 31)];

fn referentiel() -> Referentiel {
    Referentiel::charge(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../referentiel"))
        .expect("le référentiel du dépôt est conforme")
}

fn sans_cle() -> Cle {
    Cle::nouvelle(Vec::<(&str, &str)>::new())
}

fn lit(r: &Referentiel, id: &str, d: Date) -> Result<ValeurResolue, ErreurResolution> {
    r.resoudre(id, &sans_cle(), d, INSTANT, &SansSurcharges)
}

fn dec(s: &str) -> Rationnel {
    paie_referentiel::rationnel(s).expect("rationnel de test")
}

fn nombre(r: &Referentiel, id: &str, d: Date) -> Rationnel {
    let v = lit(r, id, d).unwrap_or_else(|e| panic!("{id} au {d} : {e}"));
    match v.contenu() {
        Contenu::Decimal(x) => x.clone(),
        autre => panic!("{id} : décimal attendu, reçu {autre:?}"),
    }
}

/// La valeur lue en janvier 2027 est `attendu`, et vient de l'entrée `id_valeur`.
fn vaut_en_janvier_2027(r: &Referentiel, id: &str, attendu: &str, id_valeur: &str) {
    for d in JANVIER_2027 {
        assert_eq!(nombre(r, id, d), dec(attendu), "{id} au {d}");
        let v = lit(r, id, d).expect("valeur lue");
        assert_eq!(v.valeur.id, id_valeur, "{id} au {d} : entrée retenue");
    }
}

/// Circulaire Agirc-Arrco 2026-4-SG-DRJ du 19/11/2026, « Paramètres 2027 », annexe « Paramètres
/// Agirc-Arrco au 1er janvier 2027 », tableau « Taux sur les tranches 1 et 2 des salaires » :
/// taux de calcul des points 6,20 % (part patronale 3,72 %, salariale 2,48 %) en tranche 1 et
/// 17,00 % (10,20 % et 6,80 %) en tranche 2 ; note 1 : le taux de cotisation « correspond à
/// 127 % du taux de calcul des points ». La répartition patronale se déduit des deux tranches :
/// 3,72 / 6,20 = 10,20 / 17,00 = 0,6.
#[test]
fn regle_agirc_arrco_2027_taux_de_calcul_des_points_appel_et_repartition() {
    let r = referentiel();
    vaut_en_janvier_2027(&r, "aa-taux-appel", "1.27", "aa-taux-appel-0002");
    vaut_en_janvier_2027(
        &r,
        "aa-taux-contractuel-t1",
        "0.062",
        "aa-taux-contractuel-t1-0002",
    );
    vaut_en_janvier_2027(
        &r,
        "aa-taux-contractuel-t2",
        "0.17",
        "aa-taux-contractuel-t2-0002",
    );
    vaut_en_janvier_2027(
        &r,
        "aa-repartition-employeur",
        "0.6",
        "aa-repartition-employeur-0002",
    );
    assert_eq!(dec("372") / dec("620"), dec("0.6"));
    assert_eq!(dec("1020") / dec("1700"), dec("0.6"));
}

/// Même circulaire, colonne « Taux de cotisations » : tranche 1, 4,72 % patronal et 3,15 %
/// salarial ; tranche 2, 12,95 % et 8,64 %. Chacun est le taux de calcul des points × 127 % ×
/// part, arrondi au centième de point : 6,20 × 1,27 × 0,6 = 4,7244 ; × 0,4 = 3,1496 ;
/// 17,00 × 1,27 × 0,6 = 12,954 ; × 0,4 = 8,636. Le test vérifie que les taux effectifs 2027 du
/// référentiel sont ceux de la circulaire **et** qu'ils se retrouvent à partir des paramètres
/// saisis (taux, appel, répartition), au centième de point près.
#[test]
fn regle_agirc_arrco_2027_taux_effectifs_concordent_avec_appel_et_repartition() {
    let r = referentiel();
    let d = date!(2027 - 01 - 31);
    let appel = nombre(&r, "aa-taux-appel", d);
    let part_patronale = nombre(&r, "aa-repartition-employeur", d);
    let part_salariale = dec("1") - part_patronale.clone();
    for (id, contractuel, part, circulaire) in [
        (
            "aa-t1-employeur",
            "aa-taux-contractuel-t1",
            &part_patronale,
            "0.0472",
        ),
        (
            "aa-t1-salarie",
            "aa-taux-contractuel-t1",
            &part_salariale,
            "0.0315",
        ),
        (
            "aa-t2-employeur",
            "aa-taux-contractuel-t2",
            &part_patronale,
            "0.1295",
        ),
        (
            "aa-t2-salarie",
            "aa-taux-contractuel-t2",
            &part_salariale,
            "0.0864",
        ),
    ] {
        let effectif = nombre(&r, id, d);
        assert_eq!(effectif, dec(circulaire), "{id} : taux de la circulaire");
        let calcule = nombre(&r, contractuel, d) * appel.clone() * part.clone();
        let ecart = if calcule > effectif {
            calcule - effectif
        } else {
            effectif - calcule
        };
        assert!(
            ecart <= dec("0.00005"),
            "{id} : {contractuel} × appel × part s'écarte de plus d'un demi-centième de point"
        );
    }
}

/// CSS D. 242-19 (LEGIARTI000033516173, en vigueur depuis le 01/01/2017, inchangé dans les mises
/// à jour LEGI jusqu'au 19/12/2026) : la valeur annuelle est la valeur mensuelle × 12 ; la valeur
/// horaire est la valeur mensuelle × 12 divisée par la durée annuelle du troisième alinéa de
/// C. trav. L. 3121-41 (1 607 heures) ; « dans tous les cas, la valeur obtenue est arrondie à
/// l'euro le plus proche ». Valeur mensuelle 2027 : 4 075 € (arrêté du 18/11/2026,
/// JORFTEXT000055159295, JO du 28/11/2026, art. 1). Calcul en entiers : 4 075 × 12 = 48 900 ;
/// 48 900 / 1 607 = 30 reste 690, et 2 × 690 < 1 607, donc 30 €.
#[test]
fn regle_plafond_annuel_et_horaire_2027_deduits_de_d_242_19() {
    let r = referentiel();
    let mensuel: i64 = 4_075;
    let annuel = mensuel * 12;
    let (quotient, reste) = (annuel / 1_607, annuel % 1_607);
    let horaire = if 2 * reste >= 1_607 {
        quotient + 1
    } else {
        quotient
    };
    assert_eq!((annuel, horaire), (48_900, 30));
    for d in JANVIER_2027 {
        assert_eq!(
            nombre(&r, "pmss", d),
            dec(&mensuel.to_string()),
            "pmss au {d}"
        );
    }
    vaut_en_janvier_2027(&r, "pass", &annuel.to_string(), "pass-0003");
    vaut_en_janvier_2027(
        &r,
        "plafond-horaire-ss",
        &horaire.to_string(),
        "plafond-horaire-ss-0002",
    );
}

/// Inventaire du 20/12/2026 : les paramètres nationaux ou conventionnels du dépôt qui n'ont
/// **aucune** valeur au 01/01/2027 ou au 31/01/2027, pour au moins une de leurs clés : valeur 2027
/// non publiée (JORF lu jusqu'au JO du 20/12/2026) ou lecture ambiguë ; ils restent sans valeur,
/// jamais la valeur 2026 reconduite par défaut. Les paramètres de portée tenant ou établissement sans valeur
/// par défaut (taux AT/MP, contrats de prévoyance et de santé) se saisissent par dossier et ne
/// sont pas comptés.
///
/// - `rgdu-smic-reference-horaire` : **ambigu**. La rédaction de D. 241-7 applicable aux périodes
///   de 2027 (décret n° 2026-1037, art. 1er, II, 1° et art. 3, II) vise le SMIC « applicable au
///   1er janvier 2026 » ; le décret n° 2026-509, art. 2, applique ces mots « au titre de l'année
///   2026 ». Décision du mainteneur attendue (question « RGDU 2027 : SMIC de référence et
///   dérogation de branche ») ;
/// - `titre-restaurant-exoneration-max` : CGI 81, 19°, revalorisation annuelle publiée par
///   l'administration ;
/// - `avantage-nature-repas-forfait`, `avantage-nature-logement-1-piece`,
///   `avantage-nature-logement-piece-supplementaire` : valeurs 2027 non publiées.
#[test]
fn parametres_absents_au_1er_janvier_2027() {
    let r = referentiel();
    let mut absents = BTreeSet::new();
    for p in r.parametres() {
        if matches!(p.portee, Portee::Tenant | Portee::Etablissement)
            && !p.entrees.iter().any(|e| matches!(e, Entree::Valeur(_)))
        {
            continue;
        }
        let cles: BTreeSet<&Cle> = p
            .entrees
            .iter()
            .filter_map(|e| match e {
                Entree::Valeur(v) => Some(&v.cle),
                Entree::Annulation(_) => None,
            })
            .collect();
        for cle in cles {
            for d in JANVIER_2027 {
                match r.resoudre(&p.identifiant, cle, d, INSTANT, &SansSurcharges) {
                    Ok(_) => {}
                    Err(ErreurResolution::ValeurAbsente { .. }) => {
                        absents.insert(p.identifiant.clone());
                    }
                    Err(e) => panic!("{} {cle} au {d} : {e}", p.identifiant),
                }
            }
        }
    }
    let attendus: BTreeSet<String> = [
        "avantage-nature-logement-1-piece",
        "avantage-nature-logement-piece-supplementaire",
        "avantage-nature-repas-forfait",
        "rgdu-smic-reference-horaire",
        "titre-restaurant-exoneration-max",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(absents, attendus);
}

/// Le SMIC de référence de la réduction générale n'a pas de valeur en 2027 (lecture ambiguë, non
/// tranchée) : la lecture échoue,
/// elle ne retombe ni sur la valeur gelée de 2026 (12,02 €) ni sur le SMIC en vigueur (12,51 €).
#[test]
fn regle_rgdu_2027_smic_de_reference_absent_echec_ferme() {
    let r = referentiel();
    assert_eq!(
        nombre(&r, "rgdu-smic-reference-horaire", date!(2026 - 12 - 31)),
        dec("12.02")
    );
    for d in JANVIER_2027 {
        let e = lit(&r, "rgdu-smic-reference-horaire", d).expect_err("échec fermé attendu");
        assert!(
            matches!(e, ErreurResolution::ValeurAbsente { .. }),
            "rgdu-smic-reference-horaire au {d} : {e}"
        );
    }
}
