//! Invariants du bulletin (recherche préalable sur le calcul de la paie), en tests de propriétés, et rejeu.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use std::sync::OnceLock;

use commun::{calcule, referentiel_golden};
use num_rational::BigRational;
use num_traits::Zero;
use paie_moteur::{
    Absence, Bulletin, CategorieEffectif, CategorieEffectifHs, CategoriePrevoyance, Contrat,
    Cumuls, Dossier, EntreesBulletin, Etablissement, LotHeuresSupplementaires, Nature,
    NatureAbsence, Nombre, Prime, Regularisation, Salarie, Statut, TempsTravail, Variables,
    besoins, calculer, resoudre_instantane,
};
use paie_referentiel::time::OffsetDateTime;
use paie_referentiel::{Referentiel, instant_exact, rationnel};
use paie_types::{Montant, Periode};
use proptest::prelude::*;

fn referentiel() -> &'static Referentiel {
    static R: OnceLock<Referentiel> = OnceLock::new();
    R.get_or_init(referentiel_golden)
}

fn connu() -> OffsetDateTime {
    instant_exact("2026-12-20T03:00:00Z").unwrap()
}

/// Taux AT/MP de l'établissement fictif des tests.
const AT_MP: &str = "0.009";

fn n(s: &str) -> Nombre {
    Nombre(rationnel(s).unwrap())
}

fn euros(centimes: i64) -> Montant {
    Montant::depuis_centimes(centimes)
}

fn zero_cumuls() -> Cumuls {
    Cumuls {
        remuneration: Montant::ZERO,
        plafond: Montant::ZERO,
        tranche_1: Montant::ZERO,
        tranche_2: Montant::ZERO,
        chomage: Montant::ZERO,
        apec: Montant::ZERO,
        cet: Montant::ZERO,
        revenus_csg: Montant::ZERO,
        csg_dans_la_limite: Montant::ZERO,
        smic_rgdu: Montant::ZERO,
        reduction_rgdu: Montant::ZERO,
        heures_supplementaires_exonerees: Montant::ZERO,
        net_imposable: Montant::ZERO,
        prelevement_source: Montant::ZERO,
    }
}

/// Salarié à temps plein embauché le 1er décembre 2026, sans variable.
fn entrees(salaire_centimes: i64, statut: Statut) -> EntreesBulletin {
    EntreesBulletin {
        periode: Periode::new(2026, 12).unwrap(),
        date_fait_generateur: paie_moteur::nombre::lire_date("2026-12-31").unwrap(),
        dossier: Dossier {
            idcc: Some("1486".to_owned()),
            categorie_effectif: CategorieEffectif::MoinsDe50,
            categorie_effectif_heures_supplementaires: CategorieEffectifHs::MoinsDe20,
            regularisation_rgdu: Regularisation::Progressive,
            assujetti_forfait_social: true,
        },
        etablissement: Etablissement {
            commune: "75108".to_owned(),
            territoire: "metropole".to_owned(),
            assujetti_versement_mobilite: true,
            horaire_collectif_mensuel: None,
        },
        salarie: Salarie {
            anciennete_annees: 0,
            taux_pas: Some(n("0.05")),
            option_taux_non_personnalise: false,
        },
        contrat: Contrat {
            statut,
            categorie_prevoyance: match statut {
                Statut::IngenieurCadre => CategoriePrevoyance::Cadre,
                Statut::Etam => CategoriePrevoyance::NonCadre,
            },
            modalite: 1,
            date_debut: paie_moteur::nombre::lire_date("2026-12-01").unwrap(),
            date_fin: None,
            salaire_base_mensuel: euros(salaire_centimes),
            temps_travail: TempsTravail::Heures {
                heures_mensuelles: n("151.67"),
                temps_partiel: false,
                proratiser_plafond: false,
            },
            assujetti_assurance_chomage: true,
            contrat_court_premiers_mois: false,
            apprenti: false,
        },
        variables: Variables {
            unites_theoriques_mois: n("151.67"),
            absences: Vec::new(),
            heures_supplementaires: Vec::new(),
            primes: Vec::new(),
            conges_pris: None,
            indemnite_compensatrice: None,
            arret_maladie: None,
            versements_non_soumis: Montant::ZERO,
            autres_retenues: Montant::ZERO,
        },
        cumuls: zero_cumuls(),
    }
}

fn bulletin(e: &EntreesBulletin) -> Bulletin {
    calcule(referentiel(), e, connu(), AT_MP).unwrap_or_else(|err| panic!("{err}"))
}

fn total(montants: impl Iterator<Item = Option<Montant>>) -> Montant {
    Montant::somme(montants.flatten()).unwrap()
}

/// Équations de bilan au centime (I7, I8) et cohérence des lignes avec les totaux.
fn verifie_bilan(b: &Bulletin) {
    assert_eq!(
        total(b.lignes.iter().map(|l| l.gain)),
        b.brut,
        "brut = Σ gains"
    );
    let retenues = total(b.lignes.iter().map(|l| l.retenue_salariale));
    assert_eq!(retenues, b.total_retenues_salariales, "Σ retenues = total");
    assert_eq!(
        b.brut.soustraire(retenues).unwrap(),
        b.net_a_payer_avant_impot,
        "brut − cotisations salariales = net avant impôt"
    );
    assert_eq!(
        total(b.lignes.iter().map(|l| l.part_patronale)),
        b.total_part_patronale,
        "Σ parts patronales = total"
    );
    assert_eq!(
        b.brut.ajouter(b.total_part_patronale).unwrap(),
        b.cout_employeur
    );
    assert_eq!(
        b.net_a_payer_avant_impot.soustraire(b.pas.montant).unwrap(),
        b.net_a_payer,
        "net à payer = net avant impôt − PAS (sans versement ni retenue)"
    );
    for l in &b.lignes {
        if l.nature == Nature::Cotisation {
            for m in [l.retenue_salariale, l.part_patronale]
                .into_iter()
                .flatten()
            {
                assert!(m.centimes() >= 0, "cotisation négative : {}", l.rubrique);
            }
        }
    }
}

#[test]
fn fumee_etam_et_cadre() {
    for statut in [Statut::Etam, Statut::IngenieurCadre] {
        let b = bulletin(&entrees(250_000, statut));
        verifie_bilan(&b);
        assert!(
            !b.emissible,
            "valeurs non validées : bulletin non émissible"
        );
        assert!(!b.valeurs_non_validees.is_empty());
        for l in &b.lignes {
            if let paie_moteur::Origine::Regle(r) = &l.justification.origine {
                let texte = std::fs::read_to_string(commun::racine().join(r.fichier)).unwrap();
                let ligne = texte.lines().nth(r.ligne - 1).unwrap();
                assert!(
                    ligne
                        .trim_start()
                        .starts_with(&format!("définition {}", r.variable)),
                    "{} : {}:{} ne définit pas {}",
                    l.rubrique,
                    r.fichier,
                    r.ligne,
                    r.variable
                );
                // Le titre cite l'article, ou dit qu'il n'a pas été lu (Agirc-Arrco, question juridique ouverte).
                assert!(!r.article.is_empty(), "{} : section sans titre", l.rubrique);
                assert!(
                    l.justification.arrondi.is_some(),
                    "{} : arrondi non nommé",
                    l.rubrique
                );
            }
            if l.nature == Nature::Cotisation {
                assert!(
                    l.justification
                        .parametres
                        .iter()
                        .all(|p| !p.valeur_id.is_empty()),
                    "{} : paramètre sans id de valeur",
                    l.rubrique
                );
            }
        }
    }
}

/// I12, I13 : le même calcul rejoué donne exactement le même bulletin, octet pour octet, et un
/// instantané reconstruit à l'identique a la même empreinte.
#[test]
fn rejeu_identique() {
    let e = entrees(310_000, Statut::Etam);
    let inst = resoudre_instantane(
        referentiel(),
        &besoins(&e),
        e.date_fait_generateur,
        connu(),
        &commun::SurchargeAtMp(AT_MP.to_owned()),
    )
    .unwrap();
    let a = calculer(&e, &inst).unwrap();
    let b = calculer(&e, &inst.clone()).unwrap();
    assert_eq!(
        serde_json::to_vec(&a).unwrap(),
        serde_json::to_vec(&b).unwrap()
    );
    let c = bulletin(&e);
    assert_eq!(a, c, "résolution à nouveau au même instant : même bulletin");
    assert_eq!(a.rejeu.empreinte_instantane, inst.empreinte().to_string());
    assert_eq!(a.rejeu.connu_a, "2026-12-20T03:00:00Z");
    assert_eq!(a.rejeu.date_effet, "2026-12-31");
    assert!(a.rejeu.version_moteur.starts_with("paie-moteur "));
    let mut e2 = e.clone();
    e2.contrat.salaire_base_mensuel = euros(310_001);
    assert_ne!(
        bulletin(&e2).rejeu.empreinte_entrees,
        a.rejeu.empreinte_entrees,
        "une entrée différente change l'empreinte"
    );
}

/// Un instantané résolu à une autre date est refusé.
#[test]
fn instantane_d_une_autre_date_refuse() {
    let e = entrees(250_000, Statut::Etam);
    let inst = resoudre_instantane(
        referentiel(),
        &besoins(&e),
        paie_moteur::nombre::lire_date("2026-11-30").unwrap(),
        connu(),
        &commun::SurchargeAtMp(AT_MP.to_owned()),
    )
    .unwrap();
    assert!(matches!(
        calculer(&e, &inst),
        Err(paie_moteur::ErreurCalcul::DateInstantane { .. })
    ));
}

/// Surcharges du seul dossier : contrats de protection sociale, sans taux AT/MP d'établissement.
struct SeulementContratsPsc;

impl paie_referentiel::Surcharges for SeulementContratsPsc {
    fn entrees(
        &self,
        identifiant: &str,
        portee: paie_referentiel::Portee,
    ) -> Result<Vec<paie_referentiel::Entree>, paie_referentiel::ErreurSurcharges> {
        commun::contrats_psc().entrees(identifiant, portee)
    }
}

/// Échec fermé : sans taux AT/MP de l'établissement, aucune valeur par défaut.
#[test]
fn taux_at_mp_absent_echec_ferme() {
    let e = entrees(250_000, Statut::Etam);
    let r = resoudre_instantane(
        referentiel(),
        &besoins(&e),
        e.date_fait_generateur,
        connu(),
        &SeulementContratsPsc,
    );
    match r {
        Err(paie_moteur::ErreurCalcul::ParametresAbsents { identifiants, .. }) => {
            assert_eq!(identifiants, vec!["at-mp-taux".to_owned()]);
        }
        autre => panic!("échec fermé attendu, obtenu {autre:?}"),
    }
}

/// Échec fermé : sans contrats de protection sociale du dossier (paramètres de portée tenant),
/// aucune valeur par défaut, ni le taux de branche Syntec ; contrôle positif : avec les contrats,
/// seul le taux AT/MP manque.
#[test]
fn regle_psc_contrats_du_dossier_absents_echec_ferme() {
    let e = entrees(250_000, Statut::Etam);
    let r = resoudre_instantane(
        referentiel(),
        &besoins(&e),
        e.date_fait_generateur,
        connu(),
        &paie_referentiel::SansSurcharges,
    );
    match r {
        Err(paie_moteur::ErreurCalcul::ParametresAbsents { identifiants, .. }) => {
            assert_eq!(
                identifiants,
                vec![
                    "at-mp-taux".to_owned(),
                    "psc-prevoyance-taux-patronal".to_owned(),
                    "psc-prevoyance-taux-salarial".to_owned(),
                    "psc-sante-cotisation-patronale".to_owned(),
                    "psc-sante-cotisation-salariale".to_owned(),
                ]
            );
        }
        autre => panic!("échec fermé attendu, obtenu {autre:?}"),
    }
}

/// Un paramètre retiré de l'instantané fait échouer le calcul (aucune valeur par défaut).
#[test]
fn parametre_retire_de_l_instantane_echec_ferme() {
    let e = entrees(250_000, Statut::Etam);
    let tous = besoins(&e);
    let sans_pmss: Vec<_> = tous
        .into_iter()
        .filter(|b| b.identifiant != "pmss")
        .collect();
    let inst = resoudre_instantane(
        referentiel(),
        &sans_pmss,
        e.date_fait_generateur,
        connu(),
        &commun::SurchargeAtMp(AT_MP.to_owned()),
    )
    .unwrap();
    assert!(matches!(
        calculer(&e, &inst),
        Err(paie_moteur::ErreurCalcul::ParametreAbsent { identifiant, .. }) if identifiant == "pmss"
    ));
}

/// Absence non rémunérée : la réduction du plafond (R. 242-2 CSS) n'est pas formalisée, le moteur
/// refuse le mois (`regles/legal/assiettes.catala_fr`).
#[test]
fn absence_non_remuneree_refusee() {
    let mut e = entrees(250_000, Statut::Etam);
    e.variables.absences = vec![Absence {
        nature: NatureAbsence::NonRemuneree,
        unites: n("7"),
    }];
    assert!(matches!(
        calcule(referentiel(), &e, connu(), AT_MP),
        Err(paie_moteur::ErreurCalcul::NonPrisEnCharge { .. })
    ));
}

/// Situations non prises en charge : refus explicite.
#[test]
fn apprenti_refuse() {
    let mut e = entrees(150_000, Statut::Etam);
    e.contrat.apprenti = true;
    assert!(matches!(
        calcule(referentiel(), &e, connu(), AT_MP),
        Err(paie_moteur::ErreurCalcul::NonPrisEnCharge { .. })
    ));
}

/// I10 : une absence couvrant presque tout le mois laisse un salaire positif ; un mois sans
/// rémunération est refusé avant la RGDU (non pris en charge) ; une absence supérieure au mois est refusée.
#[test]
fn absence_du_mois_complet() {
    let mut e = entrees(250_000, Statut::Etam);
    e.variables.absences = vec![Absence {
        nature: NatureAbsence::HorsContrat,
        unites: n("140"),
    }];
    let b = bulletin(&e);
    assert!(b.brut.centimes() > 0);
    verifie_bilan(&b);
    // Une absence presque complète laisse 0,16 € de brut : le forfait de frais de santé du
    // contrat (32,20 € salarié) rendrait le net négatif, ce que la règle Nets refuse.
    e.variables.absences[0].unites = n("151.66");
    assert!(matches!(
        calcule(referentiel(), &e, connu(), AT_MP),
        Err(paie_moteur::ErreurCalcul::Regle { scope: "Nets", .. })
    ));
    e.variables.absences[0].unites = n("151.67");
    assert!(matches!(
        calcule(referentiel(), &e, connu(), AT_MP),
        Err(paie_moteur::ErreurCalcul::NonPrisEnCharge { .. })
    ));
    e.variables.absences[0].unites = n("151.68");
    assert!(matches!(
        calcule(referentiel(), &e, connu(), AT_MP),
        Err(paie_moteur::ErreurCalcul::EntreeInvalide { .. })
    ));
}

/// Tmin + Tdelta lus dans le référentiel (moins de 50 salariés), au fait générateur des tests.
fn coefficient_maximal() -> BigRational {
    let lire = |id: &str, cle: paie_referentiel::Cle| {
        let v = referentiel()
            .resoudre(
                id,
                &cle,
                paie_moteur::nombre::lire_date("2026-12-31").unwrap(),
                connu(),
                &paie_referentiel::SansSurcharges,
            )
            .unwrap();
        match v.contenu() {
            paie_referentiel::Contenu::Decimal(r) => r.clone(),
            autre => panic!("{autre:?}"),
        }
    };
    lire("rgdu-tmin", paie_referentiel::Cle::default())
        + lire(
            "rgdu-tdelta",
            paie_referentiel::Cle::nouvelle([("categorie_effectif", "moins_de_50")]),
        )
}

fn smic_rgdu_mois(b: &Bulletin) -> BigRational {
    BigRational::new(b.rgdu.smic_mois.centimes().into(), 100.into())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, .. ProptestConfig::default() })]

    /// I7, I8 et cotisations positives, pour des salaires, primes, absences et heures variés.
    /// Salaire d'au moins 500 € et absence d'au plus 120 unités : un brut plus faible ne couvre
    /// pas le forfait de frais de santé du contrat (net négatif, refusé par la règle Nets ; voir
    /// `absence_du_mois_complet`).
    #[test]
    fn bilan_au_centime(
        salaire in 50_000i64..2_500_000,
        prime in 0i64..500_000,
        absence in 0u32..12_000,
        heures in 0u32..20,
        cadre in any::<bool>(),
    ) {
        let mut e = entrees(salaire, if cadre { Statut::IngenieurCadre } else { Statut::Etam });
        if prime > 0 {
            e.variables.primes = vec![Prime { libelle: "Prime".to_owned(), montant: euros(prime) }];
        }
        if absence > 0 {
            e.variables.absences = vec![Absence {
                nature: NatureAbsence::HorsContrat,
                unites: Nombre(BigRational::new(absence.into(), 100.into())),
            }];
        }
        if heures > 0 {
            e.variables.heures_supplementaires = vec![LotHeuresSupplementaires {
                heures: Nombre(BigRational::from_integer(heures.into())),
                taux_horaire: euros(1_500),
                majoration: n("0.25"),
                majoration_limite: n("0.25"),
            }];
        }
        let b = bulletin(&e);
        verifie_bilan(&b);
        prop_assert!(b.net_a_payer.centimes() >= 0);
    }

    /// I14 : une hausse du salaire de base ne baisse jamais le net avant impôt, sauf à la falaise
    /// de la RGDU, qui ne touche que la part patronale ; et le coût employeur ne baisse pas
    /// hors de la falaise.
    #[test]
    /// Salaire d'au moins 100 € : en deçà, le forfait de frais de santé rend le net négatif.
    fn monotonie_du_net(salaire in 10_000i64..2_000_000, hausse in 1i64..100_000) {
        let a = bulletin(&entrees(salaire, Statut::Etam));
        let b = bulletin(&entrees(salaire + hausse, Statut::Etam));
        prop_assert!(b.net_a_payer_avant_impot >= a.net_a_payer_avant_impot);
        prop_assert!(b.net_imposable >= a.net_imposable);
        prop_assert!(b.brut > a.brut);
    }

    /// I2 et falaise : RGDU nulle à 3 SMIC de référence et au-delà ; coefficient dans
    /// [0, Tmin + Tdelta] et nul seulement au-delà du seuil.
    #[test]
    fn rgdu_nulle_a_trois_smic(salaire in 100_000i64..2_000_000) {
        let b = bulletin(&entrees(salaire, Statut::Etam));
        let smic = smic_rgdu_mois(&b);
        let brut = BigRational::new(b.brut.centimes().into(), 100.into());
        let trois = BigRational::from_integer(3.into());
        if brut >= smic.clone() * trois {
            prop_assert!(b.rgdu.montant == Montant::ZERO);
            prop_assert!(b.rgdu.coefficient.0.is_zero());
        } else {
            prop_assert!(b.rgdu.coefficient.0 > BigRational::zero());
            prop_assert!(b.rgdu.montant.centimes() > 0);
        }
        prop_assert!(b.rgdu.coefficient.0 <= coefficient_maximal());
    }

    /// Le coefficient de la RGDU décroît quand la rémunération croît.
    #[test]
    fn rgdu_decroissante(salaire in 150_000i64..600_000, hausse in 1i64..50_000) {
        let a = bulletin(&entrees(salaire, Statut::Etam));
        let b = bulletin(&entrees(salaire + hausse, Statut::Etam));
        prop_assert!(b.rgdu.coefficient.0 <= a.rgdu.coefficient.0);
    }
}

// ---------------------------------------------------------------------------------------------
// Validation des entrées (revue du moteur, point 1)
// ---------------------------------------------------------------------------------------------

/// Une mutation invalide et le champ que l'erreur doit nommer.
fn mutation(e: &mut EntreesBulletin, genre: usize, v: i64) -> String {
    let negatif = euros(-v);
    let rn = Nombre(BigRational::from_integer((-v).into()));
    match genre {
        0 => {
            e.variables.primes = vec![Prime {
                libelle: "Prime".to_owned(),
                montant: negatif,
            }];
            "variables.primes[0].montant".to_owned()
        }
        1 => {
            e.cumuls.remuneration = negatif;
            "cumuls.remuneration".to_owned()
        }
        2 => {
            e.cumuls.reduction_rgdu = negatif;
            "cumuls.reduction_rgdu".to_owned()
        }
        3 => {
            e.variables.heures_supplementaires = vec![LotHeuresSupplementaires {
                heures: n("2"),
                taux_horaire: negatif,
                majoration: n("0.25"),
                majoration_limite: n("0.25"),
            }];
            "variables.heures_supplementaires[0].taux_horaire".to_owned()
        }
        4 => {
            e.variables.heures_supplementaires = vec![LotHeuresSupplementaires {
                heures: rn,
                taux_horaire: euros(1_500),
                majoration: n("0.25"),
                majoration_limite: n("0.25"),
            }];
            "variables.heures_supplementaires[0].heures".to_owned()
        }
        5 => {
            e.salarie.taux_pas = Some(rn);
            "salarie.taux_pas".to_owned()
        }
        6 => {
            e.salarie.taux_pas = Some(Nombre(BigRational::new((v + 100).into(), 100.into())));
            "salarie.taux_pas".to_owned()
        }
        7 => {
            e.variables.autres_retenues = negatif;
            "variables.autres_retenues".to_owned()
        }
        8 => {
            e.contrat.salaire_base_mensuel = negatif;
            "contrat.salaire_base_mensuel".to_owned()
        }
        _ => {
            e.variables.conges_pris = Some(paie_moteur::CongesPris {
                jours: n("1"),
                jours_droit: n("25"),
                remuneration_reference: euros(3_000_000),
                remuneration_arrets_non_professionnels: Montant::ZERO,
                remuneration_maintien: negatif,
            });
            "variables.conges_pris.remuneration_maintien".to_owned()
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, .. ProptestConfig::default() })]

    /// Toute entrée invalide est refusée avant le calcul, avec le champ en cause ; le contrôle
    /// positif (les mêmes entrées sans la mutation) calcule.
    #[test]
    fn entrees_invalides_toutes_refusees(genre in 0usize..10, v in 1i64..1_000_000) {
        let base = entrees(250_000, Statut::Etam);
        prop_assert!(calcule(referentiel(), &base, connu(), AT_MP).is_ok());
        let mut e = base.clone();
        let champ = mutation(&mut e, genre, v);
        match paie_moteur::valider(&e) {
            Err(paie_moteur::ErreurCalcul::EntreeInvalide { champ: c, .. }) => prop_assert_eq!(c, champ.clone()),
            autre => prop_assert!(false, "{champ} : refus attendu, obtenu {autre:?}"),
        }
        let refus = matches!(
            calcule(referentiel(), &e, connu(), AT_MP),
            Err(paie_moteur::ErreurCalcul::EntreeInvalide { .. })
        );
        prop_assert!(refus);
    }
}

/// Bornes du taux PAS : 0 et 1 sont admis, pas au-delà.
#[test]
fn taux_pas_bornes() {
    for (t, ok) in [
        ("0", true),
        ("1", true),
        ("-1/100", false),
        ("101/100", false),
    ] {
        let mut e = entrees(250_000, Statut::Etam);
        e.salarie.taux_pas = Some(n(t));
        assert_eq!(paie_moteur::valider(&e).is_ok(), ok, "taux {t}");
    }
}

/// Aucun champ n'est admis négatif tant que les rappels ne sont pas pris en charge.
#[test]
fn liste_des_champs_signes_vide_et_justifiee() {
    assert!(paie_moteur::CHAMPS_SIGNES.is_empty());
}

// ---------------------------------------------------------------------------------------------
// Refus explicites avant Catala (point 4)
// ---------------------------------------------------------------------------------------------

/// Mois sans rémunération (non pris en charge) : `NonPrisEnCharge`, que le salarié soit éligible ou non à la
/// RGDU et même avec des cumuls ; contrôle positif : une prime de 100 € calcule (une prime d'un
/// centime ne couvre plus le forfait de frais de santé : le net serait négatif).
#[test]
fn mois_sans_remuneration_refuse_avant_catala() {
    for eligible in [true, false] {
        let mut e = entrees(250_000, Statut::Etam);
        e.contrat.assujetti_assurance_chomage = eligible;
        e.cumuls.remuneration = euros(2_500_000);
        e.cumuls.plafond = euros(4_000_000);
        e.cumuls.tranche_1 = euros(2_500_000);
        e.cumuls.chomage = euros(2_500_000);
        e.cumuls.apec = euros(2_500_000);
        e.cumuls.smic_rgdu = euros(1_800_000);
        e.variables.absences = vec![Absence {
            nature: NatureAbsence::HorsContrat,
            unites: n("151.67"),
        }];
        match calcule(referentiel(), &e, connu(), AT_MP) {
            Err(paie_moteur::ErreurCalcul::NonPrisEnCharge { quoi }) => {
                assert!(quoi.contains("non pris en charge"))
            }
            autre => panic!("refus attendu, obtenu {autre:?}"),
        }
        e.contrat.salaire_base_mensuel = euros(0);
        e.variables.absences.clear();
        assert!(matches!(
            calcule(referentiel(), &e, connu(), AT_MP),
            Err(paie_moteur::ErreurCalcul::NonPrisEnCharge { .. })
        ));
        e.variables.primes = vec![Prime {
            libelle: "Prime".to_owned(),
            montant: euros(10_000),
        }];
        assert!(calcule(referentiel(), &e, connu(), AT_MP).is_ok());
    }
}

/// Maintien de salaire hors Syntec : `NonPrisEnCharge` de bout en bout (résolution comprise, sans
/// paramètre conventionnel demandé) ; contrôle positif : le même arrêt chez Syntec calcule.
#[test]
fn maintien_hors_syntec_refuse_avant_catala() {
    let arret = paie_moteur::ArretMaladie {
        origine: paie_moteur::OrigineArret::MaladieOuAccidentNonProfessionnel,
        conditions_legales_remplies: true,
        jours_arret_periode: 5,
        jours_meme_arret_anterieurs: 0,
        jours_indemnises_douze_mois_loi: 0,
        jours_indemnises_douze_mois_convention: 0,
        salaire_journalier_reference_loi: euros(8_000),
        salaire_journalier_reference_convention: euros(8_000),
        ijss_brutes_jours_indemnises_loi: Montant::ZERO,
        prevoyance_employeur_jours_indemnises_loi: Montant::ZERO,
        ijss_brutes_jours_indemnises_convention: euros(8_000),
        prevoyance_jours_indemnises_convention: Montant::ZERO,
        plafond_net_convention: euros(30_000),
        complement_contractuel: None,
        subrogation: false,
        ijss_nettes_periode: euros(7_000),
    };
    let mut e = entrees(250_000, Statut::Etam);
    e.salarie.anciennete_annees = 3;
    e.variables.absences = vec![Absence {
        nature: NatureAbsence::Maladie,
        unites: n("21"),
    }];
    e.variables.arret_maladie = Some(arret);
    assert!(
        calcule(referentiel(), &e, connu(), AT_MP).is_ok(),
        "Syntec : calcul"
    );
    for idcc in [None, Some("1501".to_owned())] {
        e.dossier.idcc = idcc;
        assert!(
            besoins(&e)
                .iter()
                .all(|b| !b.identifiant.starts_with("maintien-")
                    || b.identifiant.starts_with("maintien-legal-")),
            "aucun paramètre conventionnel demandé hors Syntec"
        );
        match calcule(referentiel(), &e, connu(), AT_MP) {
            Err(paie_moteur::ErreurCalcul::NonPrisEnCharge { quoi }) => {
                assert!(quoi.contains("Syntec"))
            }
            autre => panic!("refus attendu, obtenu {autre:?}"),
        }
    }
}

/// NC1 de la revue juridique : une absence maladie sans données d'arrêt, ou un arrêt sans absence,
/// est refusé ; un arrêt sans aucun maintien (ancienneté nulle) réduit le plafond des jours non
/// rémunérés (R. 242-2 I ; BOSS Assiette § 840 à 900) : 5 jours sur 31 en décembre 2026,
/// 4 005 × 26 / 31 = 104 130 / 31 = 3 359,032… → 3 359,03 € ; contrôle positif : avec le maintien
/// Syntec (3 ans d'ancienneté), le plafond reste entier (4 005,00 €).
#[test]
fn maladie_sans_maintien_reduit_le_plafond_et_refus() {
    let mut e = entrees(250_000, Statut::Etam);
    e.variables.absences = vec![Absence {
        nature: NatureAbsence::Maladie,
        unites: n("21"),
    }];
    assert!(matches!(
        calcule(referentiel(), &e, connu(), AT_MP),
        Err(paie_moteur::ErreurCalcul::NonPrisEnCharge { .. })
    ));
    let arret = paie_moteur::ArretMaladie {
        origine: paie_moteur::OrigineArret::MaladieOuAccidentNonProfessionnel,
        conditions_legales_remplies: true,
        jours_arret_periode: 5,
        jours_meme_arret_anterieurs: 0,
        jours_indemnises_douze_mois_loi: 0,
        jours_indemnises_douze_mois_convention: 0,
        salaire_journalier_reference_loi: euros(8_000),
        salaire_journalier_reference_convention: euros(8_000),
        ijss_brutes_jours_indemnises_loi: Montant::ZERO,
        prevoyance_employeur_jours_indemnises_loi: Montant::ZERO,
        ijss_brutes_jours_indemnises_convention: euros(8_000),
        prevoyance_jours_indemnises_convention: Montant::ZERO,
        plafond_net_convention: euros(30_000),
        complement_contractuel: None,
        subrogation: false,
        ijss_nettes_periode: euros(7_000),
    };
    e.variables.arret_maladie = Some(arret);
    e.salarie.anciennete_annees = 0;
    let b = bulletin(&e);
    assert!(b.lignes.iter().all(|l| l.rubrique != "maintien_maladie"));
    assert_eq!(b.plafond_periode, euros(335_903));
    e.salarie.anciennete_annees = 3;
    let b = bulletin(&e);
    assert!(b.lignes.iter().any(|l| l.rubrique == "maintien_maladie"));
    assert_eq!(b.plafond_periode, euros(400_500));
    e.variables.absences.clear();
    assert!(matches!(
        calcule(referentiel(), &e, connu(), AT_MP),
        Err(paie_moteur::ErreurCalcul::NonPrisEnCharge { .. })
    ));
}

/// NC3 : pas de déduction forfaitaire patronale pour des heures complémentaires (temps partiel) ni
/// hors du champ de la RGDU (L. 241-18 ; BOSS HS § 570) ; contrôle positif : temps plein assujetti.
#[test]
fn deduction_forfaitaire_seulement_heures_supplementaires_dans_le_champ() {
    let lot = LotHeuresSupplementaires {
        heures: n("8"),
        taux_horaire: euros(1_500),
        majoration: n("0.25"),
        majoration_limite: n("0.25"),
    };
    let deduction = |e: &EntreesBulletin| {
        bulletin(e)
            .lignes
            .iter()
            .any(|l| l.rubrique == "deduction_patronale_heures_supplementaires")
    };
    let mut e = entrees(250_000, Statut::Etam);
    e.variables.heures_supplementaires = vec![lot];
    assert!(deduction(&e), "temps plein dans le champ : déduction");
    let mut hors_champ = e.clone();
    hors_champ.contrat.assujetti_assurance_chomage = false;
    assert!(!deduction(&hors_champ), "hors champ de la RGDU");
    let mut partiel = e.clone();
    partiel.contrat.temps_travail = TempsTravail::Heures {
        heures_mensuelles: n("104"),
        temps_partiel: true,
        proratiser_plafond: false,
    };
    assert!(!deduction(&partiel), "heures complémentaires");
}

/// NC4 : non émissible dès qu'une règle NV est utilisée, et le périmètre obligatoire manque ; la
/// liste des règles NV est lue dans `regles/README.md`.
#[test]
fn emissibilite_regles_non_validees_et_perimetre() {
    let etats = paie_moteur::etats_des_regles();
    let texte = std::fs::read_to_string(commun::racine().join("regles/README.md")).unwrap();
    let lignes_nv = texte
        .lines()
        .skip_while(|l| !l.starts_with("| Fichier | Champ d'application | Règle |"))
        .take_while(|l| l.starts_with('|'))
        .filter(|l| l.split('|').nth(5).is_some_and(|c| c.contains("NV")))
        .count();
    assert!(lignes_nv > 0);
    assert_eq!(etats.iter().filter(|e| e.non_validee()).count(), lignes_nv);
    for scope in [
        "Arrondis",
        "MaintienSalaire",
        "PrelevementSource",
        "IndemniteConges",
    ] {
        assert!(
            etats.iter().any(|e| e.scope == scope && e.non_validee()),
            "{scope} devrait être NV"
        );
    }
    let b = bulletin(&entrees(250_000, Statut::Etam));
    assert!(!b.emissible);
    assert!(
        b.motifs_non_emissible
            .iter()
            .any(|m| m.contains("Arrondis"))
    );
    assert!(
        b.motifs_non_emissible
            .iter()
            .any(|m| m.contains("PrelevementSource"))
    );
    // La protection sociale complémentaire est calculée par une règle NV ; le périmètre reste
    // incomplet pour la formation professionnelle et la taxe d'apprentissage.
    assert!(
        b.motifs_non_emissible
            .iter()
            .any(|m| m.contains("ProtectionSocialeComplementaire"))
    );
    assert!(
        b.motifs_non_emissible
            .iter()
            .any(|m| m.contains("formation professionnelle"))
    );
    assert!(
        !b.motifs_non_emissible
            .iter()
            .any(|m| m.contains("protection sociale complémentaire obligatoire non calculée"))
    );
    assert!(
        !b.motifs_non_emissible
            .iter()
            .any(|m| m.contains("MaintienSalaire")),
        "règle non utilisée"
    );
    assert!(paie_moteur::motifs_regles_non_validees(&[]).is_empty());
}

/// Revue (3) : chaque champ d'application du code engendré, et chaque module de fonctions appelé
/// d'un autre module, a une ligne dans le tableau « État des règles » de `regles/README.md`.
#[test]
fn chaque_regle_engendree_a_un_statut_declare() {
    let table = paie_moteur::regles_engendrees();
    assert!(table.contains_key("CotisationsLegales") && table.contains_key("TauxRgdu"));
    let etats = paie_moteur::etats_des_regles();
    let mut noms: std::collections::BTreeSet<String> = table.keys().cloned().collect();
    noms.extend(table.values().flatten().cloned());
    let sans: Vec<&String> = noms
        .iter()
        .filter(|n| !etats.iter().any(|e| &e.scope == *n))
        .collect();
    assert!(
        sans.is_empty(),
        "règles sans statut dans regles/README.md : {sans:?}"
    );
}

/// Revue (3) : une règle utilisée sans ligne de statut rend le bulletin non émissible (échec
/// fermé), et les règles utilisées sont celles réellement appelées, transitivement.
#[test]
fn regle_sans_statut_non_emissible_et_regles_utilisees_mecaniques() {
    let motifs = paie_moteur::motifs_regles_non_validees(&["RegleSansLigne".to_owned()]);
    assert_eq!(motifs.len(), 1);
    assert!(motifs[0].contains("sans statut déclaré"));
    let b = bulletin(&entrees(250_000, Statut::Etam));
    for r in [
        "Nets",
        "TauxRgdu",
        "CotisationsLegales",
        "AssietteCumulee",
        "AssietteCsgCrds",
        "CoefficientRgdu",
        "Arrondis",
        "PrelevementSource",
    ] {
        assert!(b.regles_utilisees.iter().any(|x| x == r), "{r} non noté");
    }
    assert!(!b.regles_utilisees.iter().any(|x| x == "MaintienSalaire"));
    assert!(
        b.motifs_non_emissible
            .iter()
            .any(|m| m.contains("Montant net social"))
    );
    let attendus = paie_moteur::motifs_regles_non_validees(&b.regles_utilisees);
    assert!(attendus.iter().all(|m| b.motifs_non_emissible.contains(m)));
}

fn champ_refuse(e: &EntreesBulletin) -> Option<String> {
    match calcule(referentiel(), e, connu(), AT_MP) {
        Err(paie_moteur::ErreurCalcul::EntreeInvalide { champ, .. }) => Some(champ),
        _ => None,
    }
}

/// Revue (3) : cumuls incohérents refusés. Cas de la revue sur le bulletin de référence 02 : une
/// part CSG cumulée de 50 000 € sans revenus cumulés faisait passer le net de 1 501,97 € à
/// 1 417,09 € ; une CET cumulée de 1 000 € sous le plafond donnait 1 503,37 €. Les deux sont
/// maintenant refusés ; contrôle positif : le cas intact calcule 1 456,66 € (net à payer du cas
/// 02 avec la protection sociale complémentaire, recalculé dans le cas).
#[test]
fn cumuls_incoherents_refuses() {
    let base = commun::lire_cas("02-etam-35h-au-smic");
    let referentiel_cas = referentiel();
    let intact = calcule(referentiel_cas, &base.entrees, base.connu_a, &base.at_mp).unwrap();
    assert_eq!(intact.net_a_payer, euros(145_666));
    let mut e = base.entrees.clone();
    e.cumuls.csg_dans_la_limite = euros(5_000_000);
    assert_eq!(
        champ_refuse_cas(&e, &base).as_deref(),
        Some("cumuls.csg_dans_la_limite")
    );
    let mut e = base.entrees.clone();
    e.cumuls.cet = euros(100_000);
    assert_eq!(champ_refuse_cas(&e, &base).as_deref(), Some("cumuls.cet"));
    let mut e = base.entrees.clone();
    e.cumuls.tranche_1 = euros(100);
    assert_eq!(
        champ_refuse_cas(&e, &base).as_deref(),
        Some("cumuls.tranche_1")
    );
}

fn champ_refuse_cas(e: &EntreesBulletin, cas: &commun::Cas) -> Option<String> {
    match calcule(referentiel(), e, cas.connu_a, &cas.at_mp) {
        Err(paie_moteur::ErreurCalcul::EntreeInvalide { champ, .. }) => Some(champ),
        _ => None,
    }
}

/// Revue (3) : bornes refusées avant Catala ; contrôles positifs.
#[test]
fn horaire_collectif_et_duree_d_arret_bornes() {
    let mut e = entrees(250_000, Statut::Etam);
    e.etablissement.horaire_collectif_mensuel = Some(n("0"));
    assert_eq!(
        champ_refuse(&e).as_deref(),
        Some("etablissement.horaire_collectif_mensuel")
    );
    e.etablissement.horaire_collectif_mensuel = Some(n("151.67"));
    assert!(champ_refuse(&e).is_none());
    e.salarie.anciennete_annees = 3;
    e.variables.absences = vec![Absence {
        nature: NatureAbsence::Maladie,
        unites: n("21"),
    }];
    let arret = |jours| paie_moteur::ArretMaladie {
        origine: paie_moteur::OrigineArret::MaladieOuAccidentNonProfessionnel,
        conditions_legales_remplies: true,
        jours_arret_periode: jours,
        jours_meme_arret_anterieurs: 0,
        jours_indemnises_douze_mois_loi: 0,
        jours_indemnises_douze_mois_convention: 0,
        salaire_journalier_reference_loi: euros(8_000),
        salaire_journalier_reference_convention: euros(8_000),
        ijss_brutes_jours_indemnises_loi: Montant::ZERO,
        prevoyance_employeur_jours_indemnises_loi: Montant::ZERO,
        ijss_brutes_jours_indemnises_convention: euros(8_000),
        prevoyance_jours_indemnises_convention: Montant::ZERO,
        plafond_net_convention: euros(30_000),
        complement_contractuel: None,
        subrogation: false,
        ijss_nettes_periode: euros(7_000),
    };
    e.variables.arret_maladie = Some(arret(400));
    assert_eq!(
        champ_refuse(&e).as_deref(),
        Some("variables.arret_maladie.jours_arret_periode")
    );
    e.variables.arret_maladie = Some(arret(32));
    assert!(champ_refuse(&e).is_some(), "décembre a 31 jours");
    e.variables.arret_maladie = Some(arret(31));
    assert!(champ_refuse(&e).is_none());
    let mut a = arret(5);
    a.jours_indemnises_douze_mois_loi = 400;
    e.variables.arret_maladie = Some(a);
    assert_eq!(
        champ_refuse(&e).as_deref(),
        Some("variables.arret_maladie.jours_indemnises_douze_mois_loi")
    );
}

/// `CONFORMITE.md` ne contredit ni `regles/README.md` ni les tests (ADR-0021) :
/// - chaque test cité par « Règles prouvées » existe dans l'un des deux fichiers
///   `regles_prouvees.rs`, et chaque test `regle_*` de ces fichiers y est cité ;
/// - une ligne de « Règles prouvées » ou de « Règles vérifiées sur des cas » porte NV si et
///   seulement si l'un de ses champs d'application est NV ;
/// - tant que l'arrondi au centime est NV, la section dit qu'il est hors de la preuve.
#[test]
fn conformite_concorde_avec_le_statut_des_regles() {
    let texte = std::fs::read_to_string(commun::racine().join("CONFORMITE.md")).unwrap();
    let section = |titre: &str| -> String {
        let debut = texte
            .find(titre)
            .unwrap_or_else(|| panic!("section {titre} absente"));
        let reste = &texte[debut + titre.len()..];
        reste[..reste.find("\n## ").unwrap_or(reste.len())].to_owned()
    };
    let etats = paie_moteur::etats_des_regles();
    let nv = |scope: &str| etats.iter().any(|e| e.scope == scope && e.non_validee());
    let connu = |scope: &str| etats.iter().any(|e| e.scope == scope);
    let mot_regle = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
    let prouvees = section("## Règles prouvées");
    let fichiers = [
        include_str!("regles_prouvees.rs"),
        include_str!("../../paie-referentiel/tests/regles_prouvees.rs"),
    ];
    let existants: std::collections::BTreeSet<&str> = fichiers
        .iter()
        .flat_map(|f| f.split("\nfn ").skip(1))
        .filter_map(|f| f.split('(').next())
        .filter(|f| f.starts_with("regle_"))
        .collect();
    let cites: std::collections::BTreeSet<&str> = prouvees
        .split(mot_regle)
        .filter(|m| m.starts_with("regle_"))
        .collect();
    assert!(!existants.is_empty());
    assert_eq!(
        cites, existants,
        "tests cités par « Règles prouvées » et tests des fichiers regles_prouvees.rs"
    );
    if nv("Arrondis") {
        assert!(
            prouvees.contains("L'arrondi au centime d'une ligne est hors de la preuve"),
            "tant que `Arrondis` est NV, « Règles prouvées » doit le dire"
        );
    }
    let mut n = 0;
    for l in prouvees
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Règle") && !l.starts_with("|---"))
    {
        let c: Vec<&str> = l.split('|').map(str::trim).collect();
        assert_eq!(c.len(), 9, "sept colonnes attendues : {l}");
        assert!(c[4].contains("`regle_"), "ligne sans test : {l}");
        let scopes: Vec<&str> = c[5].split('`').skip(1).step_by(2).collect();
        for s in &scopes {
            assert!(
                connu(s),
                "champ d'application inconnu de regles/README.md : {s}"
            );
        }
        let statut_nv = c[5].split(mot_regle).any(|m| m == "NV");
        assert_eq!(
            statut_nv,
            scopes.iter().any(|s| nv(s)),
            "statut contradictoire avec regles/README.md : {l}"
        );
        assert!(
            !c[6].is_empty(),
            "ce qui est hors de la preuve manque : {l}"
        );
        n += 1;
    }
    assert!(n > 0, "« Règles prouvées » sans ligne");
    let verifiees = section("## Règles vérifiées sur des cas, non validées");
    let mut n = 0;
    for l in verifiees
        .lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| Règle"))
    {
        let c: Vec<&str> = l.split('|').map(str::trim).collect();
        let scopes: Vec<&str> = c[2].split('`').skip(1).step_by(2).collect();
        assert!(!scopes.is_empty(), "ligne sans champ d'application : {l}");
        let statut_nv = c[3]
            .split(|ch: char| !ch.is_alphanumeric())
            .any(|m| m == "NV");
        let readme_nv = scopes.iter().any(|s| nv(s));
        assert_eq!(
            statut_nv, readme_nv,
            "statut contradictoire avec regles/README.md : {l}"
        );
        n += 1;
    }
    assert!(n > 0);
}
