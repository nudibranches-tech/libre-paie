//! Propriétés (proptest) : machine à états de la demande contre un modèle écrit à part, et
//! invariants du journal de mouvements.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::{config_ouvrables, d, n};
use paie_conges::demande::{
    Contexte, Demande, Effet, Etat, Evenement, Role, TypeConge, soumettre, transition,
};
use paie_conges::{Exercice, Journal, Nature, PeriodeConge, PolitiqueSolde, UniteJours};
use proptest::prelude::*;

fn periode(debut: u32, longueur: u32) -> PeriodeConge {
    let base = d(2027, 3, 1);
    let j = |k: u32| base + paie_referentiel::time::Duration::days(i64::from(k));
    PeriodeConge {
        debut: j(debut),
        fin: j(debut + longueur),
        demi_debut: false,
        demi_fin: false,
    }
}

fn role() -> impl Strategy<Value = Role> {
    prop_oneof![
        Just(Role::Salarie),
        Just(Role::Manager),
        Just(Role::Gestionnaire)
    ]
}

fn motif() -> impl Strategy<Value = String> {
    prop_oneof![Just(String::new()), Just("  ".to_owned()), "[a-z ]{0,8}"]
}

fn evenement() -> impl Strategy<Value = Evenement> {
    prop_oneof![
        Just(Evenement::ValiderManager),
        motif().prop_map(|motif| Evenement::RefuserManager { motif }),
        Just(Evenement::ValiderGestionnaire),
        motif().prop_map(|motif| Evenement::RefuserGestionnaire { motif }),
        Just(Evenement::Annuler),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Modele {
    AttenteManager,
    AttenteGestionnaire,
    Validee,
    Refusee,
    Annulee,
}

/// Modèle de référence, écrit sans la machine : état suivant ou refus.
fn modele(etat: Modele, acteur: Role, e: &Evenement, avant_le_debut: bool) -> Option<Modele> {
    use Modele::*;
    let vide = |m: &str| m.trim().is_empty();
    match (etat, e) {
        (AttenteManager, Evenement::ValiderManager) if acteur == Role::Manager => {
            Some(AttenteGestionnaire)
        }
        (AttenteManager, Evenement::RefuserManager { motif })
            if acteur == Role::Manager && !vide(motif) =>
        {
            Some(Refusee)
        }
        (AttenteGestionnaire, Evenement::ValiderGestionnaire) if acteur == Role::Gestionnaire => {
            Some(Validee)
        }
        (AttenteGestionnaire, Evenement::RefuserGestionnaire { motif })
            if acteur == Role::Gestionnaire && !vide(motif) =>
        {
            Some(Refusee)
        }
        (AttenteManager | AttenteGestionnaire, Evenement::Annuler) if acteur != Role::Manager => {
            Some(Annulee)
        }
        (Validee, Evenement::Annuler) if acteur != Role::Manager && avant_le_debut => Some(Annulee),
        _ => None,
    }
}

fn vers_modele(e: &Etat) -> Modele {
    match e {
        Etat::EnAttenteManager => Modele::AttenteManager,
        Etat::EnAttenteGestionnaire => Modele::AttenteGestionnaire,
        Etat::Validee => Modele::Validee,
        Etat::Refusee { .. } => Modele::Refusee,
        Etat::Annulee { .. } => Modele::Annulee,
    }
}

proptest! {
    /// La machine suit le modèle pas à pas ; une transition refusée ne change rien ; les états
    /// finaux le restent ; la prise est inscrite exactement quand la demande est validée, et
    /// annulée exactement quand une demande validée est annulée ; un refus porte un motif non vide.
    #[test]
    fn proptest_machine_a_etats_conforme_au_modele(
        suite in proptest::collection::vec((role(), evenement()), 0..24),
        avant_le_debut in any::<bool>(),
        solde in 0i64..10,
    ) {
        let p = periode(10, 4);
        let jour = if avant_le_debut { d(2027, 3, 1) } else { d(2027, 3, 14) };
        let ctx = Contexte {
            date_du_jour: jour,
            politique_solde: PolitiqueSolde::Signaler,
            solde_disponible: n(solde, 1),
            autres_demandes: &[],
        };
        let mut demande = soumettre(1, TypeConge::CongesPayes, p, n(5, 1), &ctx).unwrap().demande;
        let mut etat = Modele::AttenteManager;
        let mut enregistrees = 0i32;
        for (acteur, evt) in suite {
            let attendu = modele(etat, acteur, &evt, avant_le_debut);
            match transition(&demande, acteur, &evt, &ctx) {
                Ok(t) => {
                    prop_assert_eq!(Some(vers_modele(&t.demande.etat)), attendu);
                    for e in &t.effets {
                        match e {
                            Effet::EnregistrerPrise { .. } => enregistrees += 1,
                            Effet::AnnulerPrise { .. } => enregistrees -= 1,
                            _ => {}
                        }
                    }
                    if let Etat::Refusee { motif, .. } = &t.demande.etat {
                        prop_assert!(!motif.trim().is_empty());
                    }
                    etat = vers_modele(&t.demande.etat);
                    demande = t.demande;
                }
                Err(_) => {
                    prop_assert_eq!(attendu, None);
                    prop_assert_eq!(vers_modele(&demande.etat), etat);
                }
            }
            prop_assert_eq!(enregistrees, i32::from(etat == Modele::Validee));
            if demande.etat.est_final() {
                for a in [Role::Salarie, Role::Manager, Role::Gestionnaire] {
                    for e in [Evenement::ValiderManager, Evenement::ValiderGestionnaire, Evenement::Annuler] {
                        prop_assert!(transition(&demande, a, &e, &ctx).is_err());
                    }
                }
            }
        }
    }

    /// Chevauchement : une demande est refusée exactement quand sa période rencontre celle d'une
    /// demande active du même salarié ; une demande refusée ou annulée ne bloque personne.
    #[test]
    fn proptest_chevauchement_iff_periodes_qui_se_rencontrent(
        a in (0u32..20, 0u32..6),
        b in (0u32..20, 0u32..6),
        etat_autre in 0u8..5,
    ) {
        let ctx0 = Contexte {
            date_du_jour: d(2027, 1, 1),
            politique_solde: PolitiqueSolde::Signaler,
            solde_disponible: n(100, 1),
            autres_demandes: &[],
        };
        let pa = periode(a.0, a.1);
        let pb = periode(b.0, b.1);
        let mut autre: Demande = soumettre(2, TypeConge::CongesPayes, pa, n(1, 1), &ctx0).unwrap().demande;
        autre.etat = match etat_autre {
            0 => Etat::EnAttenteManager,
            1 => Etat::EnAttenteGestionnaire,
            2 => Etat::Validee,
            3 => Etat::Refusee { par: Role::Manager, motif: "x".to_owned() },
            _ => Etat::Annulee { par: Role::Salarie },
        };
        let autres = [autre.clone()];
        let ctx = Contexte { autres_demandes: &autres, ..ctx0 };
        let r = soumettre(3, TypeConge::CongesPayes, pb, n(1, 1), &ctx);
        let se_rencontrent = pa.debut <= pb.fin && pb.debut <= pa.fin;
        prop_assert_eq!(r.is_err(), se_rencontrent && autre.etat.est_active());
    }

    /// Solde insuffisant : « bloquer » refuse exactement quand la demande dépasse le solde ;
    /// « signaler » accepte toujours et signale exactement le dépassement ; un congé sans solde
    /// n'est jamais soumis au solde.
    #[test]
    fn proptest_solde_insuffisant_selon_la_politique(jours in 1i64..15, solde in 0i64..15, bloque in any::<bool>()) {
        let ctx = Contexte {
            date_du_jour: d(2027, 1, 1),
            politique_solde: if bloque { PolitiqueSolde::Bloquer } else { PolitiqueSolde::Signaler },
            solde_disponible: n(solde, 1),
            autres_demandes: &[],
        };
        let r = soumettre(1, TypeConge::CongesPayes, periode(0, 1), n(jours, 1), &ctx);
        match (bloque, jours > solde) {
            (true, true) => prop_assert!(r.is_err()),
            (_, false) => prop_assert!(r.unwrap().avertissements.is_empty()),
            (false, true) => prop_assert_eq!(r.unwrap().avertissements.len(), 1),
        }
        let sans_solde = soumettre(1, TypeConge::CongeSansSolde, periode(0, 1), n(jours, 1), &ctx);
        prop_assert!(sans_solde.unwrap().avertissements.is_empty());
    }
}

#[derive(Debug, Clone)]
enum Op {
    Regulariser { exercice: i32, jours: i64 },
    Prendre { mois: u8, annee: i32, jours: i64 },
    Pertes { annee: i32 },
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        (2025i32..2028, 1i64..12).prop_map(|(exercice, jours)| Op::Regulariser { exercice, jours }),
        (2026i32..2029, 1u8..13, 1i64..8).prop_map(|(annee, mois, jours)| Op::Prendre {
            mois,
            annee,
            jours
        }),
        (2026i32..2030).prop_map(|annee| Op::Pertes { annee }),
    ]
}

proptest! {
    /// Journal : le solde d'un exercice est la somme de ses mouvements ; une prise retire
    /// exactement les jours demandés (au plus un lot en dépassement) et ne touche jamais un lot
    /// expiré ; un lot plus ancien est vidé avant qu'un plus récent soit entamé ; constater les
    /// pertes deux fois n'ajoute rien ; un journal rejoué est identique ; avec la politique
    /// « bloquer », une prise refusée laisse le journal inchangé.
    #[test]
    fn proptest_journal_invariants(ops in proptest::collection::vec(op(), 0..30), bloque in any::<bool>()) {
        let mut config = config_ouvrables(false);
        if bloque {
            config.politique_solde = PolitiqueSolde::Bloquer;
        }
        let mut j = Journal::nouveau(UniteJours::Ouvrables);
        for (i, o) in ops.into_iter().enumerate() {
            match o {
                Op::Regulariser { exercice, jours } => {
                    j.regulariser(d(exercice, 6, 1), Exercice(exercice), n(jours, 1), "reprise", "test").unwrap();
                }
                Op::Prendre { mois, annee, jours } => {
                    let date = d(annee, mois, 5);
                    let avant = j.clone();
                    let lots_avant = j.lots_valables(&config, date).unwrap();
                    match j.prendre(&config, date, &n(jours, 1), u64::try_from(i).unwrap()) {
                        Ok(r) => {
                            let nouveaux = &j.mouvements()[avant.mouvements().len()..];
                            let total: num_rational::BigRational =
                                nouveaux.iter().map(|m| m.jours.valeur().clone()).sum();
                            prop_assert_eq!(total, n(-jours, 1));
                            let courant = config.exercice_de(date);
                            for m in nouveaux {
                                prop_assert_eq!(m.nature, Nature::Prise);
                                let valable = lots_avant.iter().any(|l| l.exercice == m.exercice);
                                prop_assert!(valable || (m.exercice == courant && r.manque.is_some()));
                            }
                            // Ordre N-1 puis N : tout lot entamé après un lot plus ancien l'a vidé.
                            let touches: Vec<_> = nouveaux.iter().map(|m| m.exercice).collect();
                            let lots_apres = j.lots_valables(&config, date).unwrap();
                            for e in &touches {
                                for ancien in lots_avant.iter().filter(|l| l.exercice < *e && l.solde > n(0, 1)) {
                                    let apres = lots_apres.iter().find(|l| l.exercice == ancien.exercice).unwrap();
                                    prop_assert_eq!(&apres.solde, &n(0, 1));
                                }
                            }
                        }
                        Err(_) => {
                            prop_assert!(bloque);
                            prop_assert_eq!(&j, &avant);
                        }
                    }
                }
                Op::Pertes { annee } => {
                    let date = d(annee, 7, 1);
                    j.constater_pertes(&config, date).unwrap();
                    let n_avant = j.mouvements().len();
                    prop_assert!(j.constater_pertes(&config, date).unwrap().is_empty());
                    prop_assert_eq!(j.mouvements().len(), n_avant);
                }
            }
            for e in j.exercices() {
                let somme: num_rational::BigRational = j.mouvements().iter()
                    .filter(|m| m.exercice == e).map(|m| m.jours.valeur().clone()).sum();
                prop_assert_eq!(j.solde_exercice(e).unwrap(), somme);
            }
        }
        let rejoue = Journal::rejouer(UniteJours::Ouvrables, j.mouvements().to_vec()).unwrap();
        prop_assert_eq!(rejoue, j);
    }
}
