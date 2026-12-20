//! Protection sociale complémentaire de bout en bout : planchers des contrats du dossier refusés
//! (échec fermé), catégorie des cadres contrôlée, effets sur les nets. Les cas partent du bulletin
//! de référence 02 (ETAM) ou 01 (cadre) ; seul le contrat du dossier change.
//!
//! Sources (consultées le 2026-12-20, textes dans `fixtures/sources/regles/`) : CSS L. 911-7
//! (part de l'employeur en santé) ; accord Syntec du 27/03/1997, annexe, art. 2.3 (part
//! salariale de prévoyance au plus 50 %) ; ANI du 17/11/2017, art. 1er (1,50 % de la tranche 1 à
//! la charge exclusive de l'employeur pour les cadres et assimilés) et art. 2.1 ; CGI 83
//! 1° quater (réintégration de la part patronale de santé).
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::{SurchargeAtMp, lire_cas, referentiel_golden};
use paie_moteur::{
    CategoriePrevoyance, ContratsPsc, EntreesBulletin, ErreurCalcul, Nombre, besoins, calculer,
    resoudre_instantane,
};
use paie_referentiel::{Entree, ErreurSurcharges, Portee, Surcharges};

/// AT/MP de l'établissement fictif et contrat du dossier modifié.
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

fn n(s: &str) -> Nombre {
    Nombre(paie_referentiel::rationnel(s).unwrap())
}

fn calcule_avec(
    e: &EntreesBulletin,
    nom: &str,
    modifier: impl FnOnce(&mut ContratsPsc),
) -> Result<paie_moteur::Bulletin, ErreurCalcul> {
    let cas = lire_cas(nom);
    let mut contrats = commun::contrats_psc();
    modifier(&mut contrats);
    let surcharges = Dossier {
        at_mp: SurchargeAtMp(cas.at_mp.clone()),
        contrats,
    };
    let inst = resoudre_instantane(
        &referentiel_golden(),
        &besoins(e),
        e.date_fait_generateur,
        cas.connu_a,
        &surcharges,
    )?;
    calculer(e, &inst)
}

fn refus(r: Result<paie_moteur::Bulletin, ErreurCalcul>, extrait: &str) {
    match r {
        Err(ErreurCalcul::NonPrisEnCharge { quoi }) => {
            assert!(quoi.contains(extrait), "{quoi}");
        }
        autre => panic!("refus attendu ({extrait}), obtenu {:?}", autre.map(|_| ())),
    }
}

const ETAM: &str = "02-etam-35h-au-smic";
const CADRE: &str = "01-cadre-forfait-jours-au-dessus-du-plafond";

/// L. 911-7 et Syntec (accord du 07/10/2015, art. 1.1.5, puis accord du 27/05/2026, art. 4.1) :
/// la part de l'employeur ne descend pas sous la moitié. 40,24 € sur 80,50 € est refusé ; 40,25 €
/// (la moitié pile) passe.
#[test]
fn regle_psc_sante_part_employeur_sous_le_minimum_refusee() {
    let e = lire_cas(ETAM).entrees;
    let avec = |salariale: &str, patronale: &str| {
        let (s, p) = (salariale.to_owned(), patronale.to_owned());
        calcule_avec(&e, ETAM, move |c| {
            let g = c.non_cadre.as_mut().unwrap();
            g.sante_salariale = s.parse().unwrap();
            g.sante_patronale = p.parse().unwrap();
        })
    };
    refus(
        avec("40.26", "40.24"),
        "part de l'employeur sous le minimum",
    );
    assert!(avec("40.25", "40.25").is_ok());
}

/// L'accord Syntec du 27/05/2026 relatif à la complémentaire santé remplace celui du 07/10/2015
/// sans changer le plancher. Sources, consultées le 2026-12-20 :
/// - accord, art. 4.1 : « au moins 50 % à la charge de l'employeur » ; art. 10 : effet « le
///   premier jour du mois civil suivant la date de publication de l'arrêté d'extension au Journal
///   officiel » (BOCC n° 2026/27, `fixtures/sources/regles/bocc-syntec-sante-2026.txt`) ;
/// - arrêté d'extension du 11/12/2026, JORF n° 0297 du 20/12/2026 (JORFTEXT000055298517,
///   `fixtures/sources/regles/jorf-textes.txt`).
///
/// Attendu, tiré des textes : publication le 20/12/2026, donc effet le 01/01/2027 ; 50 % la veille
/// (accord de 2015, CSS L. 911-7 III) et 50 % ce jour-là. Le moteur lit un seul plancher, celui de
/// L. 911-7 III : il doit valoir la moitié aux deux dates, et le refus doit citer les deux accords.
#[test]
fn regle_psc_sante_plancher_inchange_par_l_accord_syntec_du_27_05_2026() {
    use paie_referentiel::time::{Date, Month};
    let lire = |nom: &str| {
        std::fs::read_to_string(commun::racine().join("fixtures/sources/regles").join(nom)).unwrap()
    };
    let accord = lire("bocc-syntec-sante-2026.txt");
    assert!(accord.contains(
        "selon des taux d’au moins 50 % à la charge de l’employeur et au plus 50 % à la charge du salarié"
    ));
    assert!(accord.contains(
        "Il prend effet le premier jour du mois civil suivant la date de publication de l’arrêté d’extension au Journal officiel."
    ));
    assert!(accord.contains("se substitue à l’accord du 7 octobre 2015"));
    let jorf = lire("jorf-textes.txt");
    assert!(jorf.contains("| JORFTEXT000055298517 | JORF n°0297 du 20 décembre 2026 |"));
    assert!(
        jorf.contains(
            "les stipulations de l'accord du 27 mai 2026 relatif à la complémentaire santé"
        )
    );

    let publication = Date::from_calendar_date(2026, Month::December, 20).unwrap();
    let effet = {
        let mois = publication.month().next();
        let annee = publication.year() + i32::from(mois == Month::January);
        Date::from_calendar_date(annee, mois, 1).unwrap()
    };
    assert_eq!(effet.to_string(), "2027-01-01");

    let cas = lire_cas(ETAM);
    let referentiel = referentiel_golden();
    let plancher = |date: Date| {
        let v = referentiel
            .resoudre(
                "psc-sante-part-employeur-min",
                &paie_referentiel::Cle::nouvelle(std::iter::empty::<(&str, &str)>()),
                date,
                paie_referentiel::instant_exact("2026-12-21T00:00:00Z").unwrap(),
                &paie_referentiel::SansSurcharges,
            )
            .unwrap();
        (v.valeur.id.clone(), v.valeur.contenu.clone())
    };
    let moitie = paie_referentiel::Contenu::Decimal(paie_referentiel::rationnel("0.5").unwrap());
    let veille = plancher(effet.previous_day().unwrap());
    assert_eq!(veille.1, moitie);
    assert_eq!(plancher(effet), veille);

    let e = cas.entrees.clone();
    let sous_le_plancher = calcule_avec(&e, ETAM, |c| {
        let g = c.non_cadre.as_mut().unwrap();
        g.sante_salariale = "40.26".parse().unwrap();
        g.sante_patronale = "40.24".parse().unwrap();
    });
    refus(
        sous_le_plancher,
        "accord du 07/10/2015, art. 1.1.5, puis accord du 27/05/2026 relatif à la complémentaire santé",
    );
}

/// Syntec, annexe de l'accord du 27/03/1997, art. 2.3 : la part salariale ne dépasse pas 50 % du
/// total. 0,45 % salarié et 0,40 % employeur sur la tranche 1 : refusé ; contrôle positif : le
/// même contrat hors Syntec passe (aucune part maximale conventionnelle).
#[test]
fn regle_psc_prevoyance_part_salariale_syntec_refusee() {
    let mut e = lire_cas(ETAM).entrees;
    let contrat = |c: &mut ContratsPsc| {
        let g = c.non_cadre.as_mut().unwrap();
        g.prevoyance_salarial_t1 = n("0.0045");
        g.prevoyance_patronal_t1 = n("0.004");
    };
    refus(calcule_avec(&e, ETAM, contrat), "part salariale");
    e.dossier.idcc = None;
    assert!(calcule_avec(&e, ETAM, contrat).is_ok());
}

/// ANI du 17/11/2017, art. 1er : 1,50 % de la tranche 1 à la charge exclusive de l'employeur pour
/// un cadre. 1,49 % est refusé ; 1,50 % (contrat de référence) passe.
#[test]
fn regle_psc_cadre_sous_un_virgule_cinq_pour_cent_refuse() {
    let e = lire_cas(CADRE).entrees;
    refus(
        calcule_avec(&e, CADRE, |c| {
            c.cadre.as_mut().unwrap().prevoyance_patronal_t1 = n("0.0149");
        }),
        "prévoyance des cadres",
    );
    assert!(calcule_avec(&e, CADRE, |_| {}).is_ok());
}

/// Accord Syntec du 27/03/1997, art. 1er : régime obligatoire pour tout le personnel. Un contrat
/// sans cotisation sur la tranche 1 est refusé.
#[test]
fn regle_psc_syntec_sans_prevoyance_refuse() {
    let e = lire_cas(ETAM).entrees;
    refus(
        calcule_avec(&e, ETAM, |c| {
            let g = c.non_cadre.as_mut().unwrap();
            g.prevoyance_salarial_t1 = n("0");
            g.prevoyance_patronal_t1 = n("0");
        }),
        "aucune cotisation sur la tranche 1",
    );
}

/// CSS L. 911-7 I : couverture de frais de santé obligatoire. Un contrat sans cotisation est
/// refusé ; un contrat qui ne couvre pas la catégorie du salarié n'a pas de valeur (échec fermé à
/// la résolution).
#[test]
fn regle_psc_sante_absente_refusee() {
    let e = lire_cas(ETAM).entrees;
    refus(
        calcule_avec(&e, ETAM, |c| {
            let g = c.non_cadre.as_mut().unwrap();
            g.sante_salariale = "0".parse().unwrap();
            g.sante_patronale = "0".parse().unwrap();
        }),
        "aucune cotisation au contrat",
    );
    match calcule_avec(&e, ETAM, |c| c.non_cadre = None) {
        Err(ErreurCalcul::ParametresAbsents { identifiants, .. }) => assert_eq!(
            identifiants,
            [
                "psc-prevoyance-taux-patronal",
                "psc-prevoyance-taux-salarial",
                "psc-sante-cotisation-patronale",
                "psc-sante-cotisation-salariale"
            ]
        ),
        autre => panic!(
            "paramètres absents attendus, obtenu {:?}",
            autre.map(|_| ())
        ),
    }
}

/// CSS D. 242-1 : contributions patronales exclues de l'assiette dans la limite de 6 % du plafond
/// et 1,5 % de la rémunération (au plus 12 % du plafond) ; au-delà, refus (réintégration non
/// formalisée). Cas 02 : limite min(240,30 + 28,46, 480,60) = 268,76 € ; prévoyance patronale
/// 8,54 € ; santé patronale 260,22 € (total 268,76) passe, 260,23 € (268,77) est refusé.
#[test]
fn regle_psc_limite_d_exclusion_d_assiette() {
    let e = lire_cas(ETAM).entrees;
    let avec = |patronale: &str| {
        let p = patronale.to_owned();
        calcule_avec(&e, ETAM, move |c| {
            let g = c.non_cadre.as_mut().unwrap();
            g.sante_salariale = "0".parse().unwrap();
            g.sante_patronale = p.parse().unwrap();
        })
    };
    assert!(avec("260.22").is_ok());
    refus(avec("260.23"), "limite d'exclusion");
}

/// ANI art. 2.1 : un ingénieur ou cadre relève de la catégorie « cadre » ; l'entrée contraire est
/// refusée avant tout calcul.
#[test]
fn regle_psc_ingenieur_cadre_hors_categorie_cadre_refuse() {
    let mut e = lire_cas(CADRE).entrees;
    e.contrat.categorie_prevoyance = CategoriePrevoyance::NonCadre;
    match calcule_avec(&e, CADRE, |_| {}) {
        Err(ErreurCalcul::EntreeInvalide { champ, .. }) => {
            assert_eq!(champ, "contrat.categorie_prevoyance");
        }
        autre => panic!("entrée invalide attendue, obtenu {:?}", autre.map(|_| ())),
    }
}

/// Forfait social (CSS L. 137-15) : dû par l'employeur d'au moins onze salariés seulement. Cas
/// 02 hors assujettissement : aucune ligne, coût employeur diminué de 4,55 € (2 104,43 € →
/// 2 099,88 €) ; les nets ne changent pas.
#[test]
fn regle_psc_forfait_social_selon_l_effectif() {
    let mut e = lire_cas(ETAM).entrees;
    let avec = calcule_avec(&e, ETAM, |_| {}).unwrap();
    e.dossier.assujetti_forfait_social = false;
    let sans = calcule_avec(&e, ETAM, |_| {}).unwrap();
    assert!(sans.lignes.iter().all(|l| l.rubrique != "forfait_social"));
    assert_eq!(avec.cout_employeur.to_string(), "2104,43");
    assert_eq!(sans.cout_employeur.to_string(), "2099,88");
    assert_eq!(sans.net_a_payer, avec.net_a_payer);
}

/// CGI 83 1° quater : la part patronale de santé est ajoutée au net imposable. Cas 02 : un euro
/// de plus à la charge de l'employeur (48,30 € → 49,30 €) ajoute 1,00 € au net imposable, moins
/// la CSG déductible sur cet euro (6,8 % de 1,00 = 0,07 € d'écart d'arrondi au plus) :
/// 1 560,67 € → 1 561,60 € (assiette CSG 1 922,03 ; CSG déductible 130,70).
#[test]
fn regle_psc_part_patronale_sante_au_net_imposable() {
    let e = lire_cas(ETAM).entrees;
    let b = calcule_avec(&e, ETAM, |c| {
        c.non_cadre.as_mut().unwrap().sante_patronale = "49.30".parse().unwrap();
    })
    .unwrap();
    assert_eq!(b.net_imposable.to_string(), "1561,60");
}

/// CGI 83 1° quater, quatrième alinéa : cotisations salariales et part patronale de prévoyance
/// déductibles dans la limite de 5 % du plafond et 2 % de la rémunération (au plus 2 % de huit
/// plafonds) ; au-delà, refus (réintégration de l'excédent non formalisée). Cas 02 : limite
/// min(200,25 + 37,9478, 640,80) = 238,1978 € ; prévoyance 7,59 € salarié et 8,54 € employeur ;
/// santé 222,06 € + 222,06 € : 7,59 + 222,06 + 8,54 = 238,19 passe ; 222,07 € (238,20) est
/// refusé. L'exclusion d'assiette (8,54 + 222,07 = 230,61 ≤ 268,76) reste respectée.
#[test]
fn regle_psc_limite_de_deduction_du_revenu_imposable() {
    let e = lire_cas(ETAM).entrees;
    let avec = |montant: &str| {
        let m = montant.to_owned();
        calcule_avec(&e, ETAM, move |c| {
            let g = c.non_cadre.as_mut().unwrap();
            g.sante_salariale = m.parse().unwrap();
            g.sante_patronale = m.parse().unwrap();
        })
    };
    assert!(avec("222.06").is_ok());
    refus(avec("222.07"), "limite de déduction");
}

/// Le plafond conventionnel de la part salariale (annexe Syntec, art. 2, point 3) n'est pas
/// surchargeable : une valeur du dossier qui le relève à 60 % n'est jamais retenue, la valeur
/// conventionnelle (50 %, valeur 0002) reste lue. Contrôle positif : le même dossier sans cette
/// saisie se résout aussi.
#[test]
fn regle_psc_part_salariale_maximale_non_relevable_par_le_dossier() {
    struct Releve {
        dossier: Dossier,
    }
    impl Surcharges for Releve {
        fn entrees(
            &self,
            identifiant: &str,
            portee: Portee,
        ) -> Result<Vec<Entree>, ErreurSurcharges> {
            if identifiant == "prevoyance-part-salarie-max" && portee == Portee::Tenant {
                let date = |a, j| {
                    paie_referentiel::time::Date::from_calendar_date(
                        a,
                        paie_referentiel::time::Month::January,
                        j,
                    )
                    .unwrap()
                };
                return Ok(vec![Entree::Valeur(paie_referentiel::Valeur {
                    id: "dossier-part-salariale-relevee".to_owned(),
                    cle: paie_referentiel::Cle::nouvelle([("idcc", "1486")]),
                    effet_debut: date(2026, 1),
                    effet_fin: None,
                    publie_le: date(2026, 1),
                    saisi_le: paie_referentiel::instant_exact("2026-01-01T00:00:00Z").unwrap(),
                    saisi_par: "test:dossier".to_owned(),
                    contenu: paie_referentiel::Contenu::Decimal(
                        paie_referentiel::rationnel("0.6").unwrap(),
                    ),
                    source: paie_referentiel::Source {
                        reference: "saisie fictive du dossier".to_owned(),
                        url: "https://exemple.invalid/".to_owned(),
                        consulte_le: date(2026, 1),
                    },
                    validations: Vec::new(),
                })]);
            }
            self.dossier.entrees(identifiant, portee)
        }
    }
    let cas = lire_cas(ETAM);
    let e = cas.entrees.clone();
    let dossier = || Dossier {
        at_mp: SurchargeAtMp(cas.at_mp.clone()),
        contrats: commun::contrats_psc(),
    };
    let r = resoudre_instantane(
        &referentiel_golden(),
        &besoins(&e),
        e.date_fait_generateur,
        cas.connu_a,
        &Releve { dossier: dossier() },
    );
    // Le paramètre n'est surchargeable par aucune portée : le résolveur ne consulte pas les
    // surcharges du dossier et retient la valeur conventionnelle.
    let inst = r.unwrap();
    let v = inst
        .valeurs()
        .iter()
        .find(|v| v.identifiant == "prevoyance-part-salarie-max")
        .unwrap();
    assert_eq!(v.valeur.id, "prevoyance-part-salarie-max-0002");
    assert!(
        resoudre_instantane(
            &referentiel_golden(),
            &besoins(&e),
            e.date_fait_generateur,
            cas.connu_a,
            &dossier(),
        )
        .is_ok()
    );
}

/// Les planchers lus sont ceux de la source primaire (KALI) : 1,50 % des cadres en vigueur depuis
/// le 01/01/2019 (ANI du 17/11/2017, art. 1er et 4) et part salariale Syntec de l'annexe de 2026,
/// les valeurs de source secondaire étant annulées.
#[test]
fn regle_psc_planchers_lus_sur_la_source_primaire() {
    let cas = lire_cas(CADRE);
    let inst = resoudre_instantane(
        &referentiel_golden(),
        &besoins(&cas.entrees),
        cas.entrees.date_fait_generateur,
        cas.connu_a,
        &SurchargeAtMp(cas.at_mp.clone()),
    )
    .unwrap();
    let id = |identifiant: &str| {
        inst.valeurs()
            .iter()
            .find(|v| v.identifiant == identifiant)
            .map(|v| (v.valeur.id.clone(), v.valeur.effet_debut.to_string()))
            .unwrap()
    };
    assert_eq!(
        id("prevoyance-cadre-garantie-employeur-t1"),
        (
            "prevoyance-cadre-garantie-employeur-t1-0002".to_owned(),
            "2019-01-01".to_owned()
        )
    );
    assert_eq!(
        id("prevoyance-part-salarie-max").0,
        "prevoyance-part-salarie-max-0002"
    );
}
