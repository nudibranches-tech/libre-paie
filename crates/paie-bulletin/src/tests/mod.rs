//! Tests de la projection sur des sorties du moteur **altérées** : chaque recoupement a son test,
//! chaque motif propre au bulletin aussi. Ces altérations sont impossibles par l'API publique
//! (la sortie est scellée) ; elles prouvent que la projection les refuserait quand même.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

#[path = "../../tests/commun/mod.rs"]
mod commun;

use paie_moteur::{Bulletin, Ligne, Nature};
use paie_types::Montant;

use crate::erreur::ErreurBulletin;
use crate::modele::{BulletinClarifie, Emissibilite};
use crate::projection::projeter;

fn cas(nom: &str) -> (commun::Cas, Bulletin) {
    let c = commun::lire_cas(nom);
    let b = commun::calcule(
        &commun::referentiel_golden(),
        &c.entrees,
        c.connu_a,
        &c.at_mp,
    )
    .unwrap_or_else(|e| panic!("{nom} : {e}"));
    (c, b)
}

fn projette(
    c: &commun::Cas,
    b: &Bulletin,
    motifs: &[String],
) -> Result<BulletinClarifie, ErreurBulletin> {
    projeter(&c.entrees, b, motifs, &commun::mentions_pour(&c.entrees))
}

fn est_incoherence(r: Result<BulletinClarifie, ErreurBulletin>, contient: &str) {
    match r {
        Err(ErreurBulletin::Incoherence { raison }) => {
            assert!(raison.contains(contient), "raison : {raison}");
        }
        autre => panic!(
            "incohérence attendue ({contient}), obtenu {:?}",
            autre.map(|_| ())
        ),
    }
}

const UN_CENTIME: Montant = Montant::depuis_centimes(1);

fn plus_un(m: Montant) -> Montant {
    m.ajouter(UN_CENTIME).unwrap()
}

/// Lignes que le moteur produira un jour : présentes (sans montant), elles lèvent les motifs
/// propres du bulletin. Sert de contrôle positif.
const RUBRIQUES_A_PRODUIRE: [&str; 3] = [
    "cotisations_statutaires",
    "formation_professionnelle",
    "taxe_apprentissage",
];

fn complet(b: &Bulletin) -> Bulletin {
    let mut b = b.clone();
    let modele = b.lignes[0].clone();
    for r in RUBRIQUES_A_PRODUIRE {
        b.lignes.push(Ligne {
            rubrique: r.to_owned(),
            nature: Nature::Remuneration,
            gain: None,
            ..modele.clone()
        });
    }
    b
}

#[test]
fn controle_positif_un_bulletin_sans_motif_est_emissible_sans_filigrane() {
    let (c, b) = cas("02-etam-35h-au-smic");
    let r = projette(&c, &complet(&b), &[]).unwrap();
    assert_eq!(r.emissibilite(), &Emissibilite::Emissible);
    assert!(r.motifs().is_empty());
    assert!(!r.html().unwrap().contains("NON ÉMISSIBLE"));
    assert!(!r.html().unwrap().contains("filigrane\""));
    let pdf = commun::texte_pdf(&r.pdf().unwrap());
    assert!(!pdf.contains("MISSIBLE"));
    // Un motif du moteur suffit à tout fermer.
    let r = projette(&c, &complet(&b), &["motif d'essai".to_owned()]).unwrap();
    assert!(matches!(r.emissibilite(), Emissibilite::NonEmissible(m) if m == &["motif d'essai"]));
    assert!(r.html().unwrap().contains("motif d'essai"));
    assert!(commun::texte_pdf(&r.pdf().unwrap()).contains("motif d'essai"));
}

fn motif_propre(rubrique: &str, extrait: &str) {
    let (c, b) = cas("02-etam-35h-au-smic");
    let mut b = complet(&b);
    // Le moteur ne donne aucun motif et la ligne manque : le bulletin se ferme lui-même.
    b.lignes.retain(|l| l.rubrique != rubrique);
    let r = projette(&c, &b, &[]).unwrap();
    let motifs = r.motifs();
    assert_eq!(motifs.len(), 1, "{motifs:?}");
    assert!(motifs[0].contains(extrait), "{}", motifs[0]);
    assert!(r.html().unwrap().contains("role=\"alert\""));
    assert!(commun::texte_pdf(&r.pdf().unwrap()).contains("NON ÉMISSIBLE"));
}

/// Motifs propres du bulletin pour les lignes de santé et de prévoyance : la projection complète
/// refuserait d'abord le bulletin amputé (ses totaux ne se recoupent plus), on éprouve donc la
/// fonction des motifs seule, avec son contrôle positif.
fn motifs_sans(nom: &str, retirees: &[&str]) -> Vec<String> {
    let (_, mut b) = cas(nom);
    b.lignes
        .retain(|l| !retirees.contains(&l.rubrique.as_str()));
    let mut motifs = Vec::new();
    crate::projection::motifs_lignes_non_calculees(&b, &mut motifs);
    motifs
}

#[test]
fn motif_propre_complementaire_sante() {
    let motifs = motifs_sans("02-etam-35h-au-smic", &["frais_sante"]);
    assert!(
        motifs
            .iter()
            .any(|m| m.contains("Complémentaire garanties frais de santé obligatoire")),
        "{motifs:?}"
    );
    assert!(
        !motifs_sans("02-etam-35h-au-smic", &[])
            .iter()
            .any(|m| m.contains("frais de santé"))
    );
}

#[test]
fn motif_propre_prevoyance() {
    let toutes = motifs_sans(
        "10-cadre-au-dessus-de-4-plafonds",
        &["prevoyance_t1", "prevoyance_t2"],
    );
    assert!(
        toutes
            .iter()
            .any(|m| m.contains("Prévoyance, Incapacité, Invalidité, Décès, Autres")),
        "{toutes:?}"
    );
    // Contrôle positif : une seule tranche suffit.
    let une = motifs_sans("10-cadre-au-dessus-de-4-plafonds", &["prevoyance_t2"]);
    assert!(!une.iter().any(|m| m.contains("Prévoyance")), "{une:?}");
}

#[test]
fn lignes_de_sante_et_de_prevoyance_affichees() {
    // Cas 02 (ETAM, contrat non-cadre de tests/golden/contrats-psc.toml) : santé 32,20 € salarié et
    // 48,30 € employeur ; prévoyance tranche 1 seule.
    let (c, b) = cas("02-etam-35h-au-smic");
    let r = projette(&c, &complet(&b), &[]).unwrap();
    let l = |libelle: &str| {
        r.cotisations()
            .iter()
            .flat_map(|g| &g.lignes)
            .find(|l| l.libelle == libelle)
            .unwrap_or_else(|| panic!("ligne {libelle} absente"))
            .clone()
    };
    let sante = l("Complémentaire garanties frais de santé obligatoire");
    assert_eq!(sante.montant_salarie.unwrap().to_string(), "32,20");
    assert_eq!(sante.montant_employeur.unwrap().to_string(), "48,30");
    assert!(sante.base.is_none() && sante.taux_salarie.is_none());
    let prevoyance = l("Prévoyance, Incapacité, Invalidité, Décès, Autres");
    assert_eq!(prevoyance.composants.len(), 1);
}

#[test]
fn motif_propre_cotisations_statutaires() {
    motif_propre(
        "cotisations_statutaires",
        "Cotisations statutaires ou prévues par la convention collective",
    );
}

#[test]
fn motif_propre_formation_professionnelle() {
    motif_propre("formation_professionnelle", "formation professionnelle");
}

#[test]
fn motif_propre_taxe_apprentissage() {
    motif_propre("taxe_apprentissage", "taxe d'apprentissage");
}

#[test]
fn le_moteur_qui_retire_son_motif_ne_rend_pas_le_bulletin_emissible() {
    // Cas de la revue (J2) : drapeau vrai et motifs vidés, sans les lignes de santé, prévoyance…
    let (c, mut b) = cas("02-etam-35h-au-smic");
    b.emissible = true;
    b.motifs_non_emissible.clear();
    let r = projette(&c, &b, &[]).unwrap();
    assert!(matches!(r.emissibilite(), Emissibilite::NonEmissible(m) if m.len() == 3));
}

#[test]
fn motif_cet_t1_t2_protege_et_cite_l_issue() {
    let (c, b) = cas("10-cadre-au-dessus-de-4-plafonds");
    let r = projette(&c, &complet(&b), &[]).unwrap();
    let motifs = r.motifs();
    assert_eq!(motifs.len(), 1, "{motifs:?}");
    assert!(
        motifs[0].contains("répartition de la CET")
            && motifs[0].contains("question juridique ouverte")
    );
    // Sans CET en tranche 2 (cas 02), aucun motif de répartition.
    let (c2, b2) = cas("02-etam-35h-au-smic");
    let r2 = projette(&c2, &complet(&b2), &[]).unwrap();
    assert!(r2.motifs().is_empty());
}

#[test]
fn ligne_t2_du_cas_10_attendu_chiffre() {
    // Calcul à la main (arrêté art. 1er I ; répartition de la CET au prorata des bases, question juridique ouverte) :
    // salarié : T1 126,16 + 34,44 + 25,20 × 4 005 / 18 000 (5,61) = 166,21 ;
    //           T2 1 209,17 + 151,15 + (25,20 − 5,61 = 19,59) = 1 379,91.
    // employeur : T1 189,04 + 51,66 + 37,80 × 4 005 / 18 000 (8,41) = 249,11 ;
    //             T2 1 812,35 + 226,72 + (37,80 − 8,41 = 29,39) = 2 068,46.
    let (c, b) = cas("10-cadre-au-dessus-de-4-plafonds");
    let r = projette(&c, &b, &[]).unwrap();
    let l = |libelle: &str| {
        r.cotisations()
            .iter()
            .flat_map(|g| &g.lignes)
            .find(|l| l.libelle == libelle)
            .unwrap()
            .clone()
    };
    let t1 = l("Retraite complémentaire, CEG et CET T1");
    let t2 = l("Retraite complémentaire, CEG et CET T2");
    assert_eq!(t1.montant_salarie.unwrap().to_string(), "166,21");
    assert_eq!(t2.montant_salarie.unwrap().to_string(), "1379,91");
    assert_eq!(t1.montant_employeur.unwrap().to_string(), "249,11");
    assert_eq!(t2.montant_employeur.unwrap().to_string(), "2068,46");
    // La CET n'est comptée qu'une fois : T1 + T2 = lignes du moteur.
    let somme = |f: fn(&crate::LigneCotisation) -> Option<Montant>| {
        Montant::somme([t1.clone(), t2.clone()].iter().filter_map(f)).unwrap()
    };
    let moteur = |f: fn(&Ligne) -> Option<Montant>| {
        Montant::somme(
            b.lignes
                .iter()
                .filter(|l| {
                    ["retraite_t1", "retraite_t2", "ceg_t1", "ceg_t2", "cet"]
                        .contains(&l.rubrique.as_str())
                })
                .filter_map(f),
        )
        .unwrap()
    };
    assert_eq!(
        somme(|l| l.montant_salarie),
        moteur(|l| l.retenue_salariale)
    );
    assert_eq!(somme(|l| l.montant_employeur), moteur(|l| l.part_patronale));
}

// Recoupements : une altération par test.

fn altere(f: impl FnOnce(&mut Bulletin), contient: &str) {
    let (c, mut b) = cas("06-heures-supplementaires");
    f(&mut b);
    est_incoherence(projette(&c, &b, &[]), contient);
}

#[test]
fn recoupe_le_brut() {
    altere(|b| b.brut = plus_un(b.brut), "montant brut");
}

#[test]
fn recoupe_les_retenues_salariales() {
    altere(
        |b| b.total_retenues_salariales = plus_un(b.total_retenues_salariales),
        "retenues salariales",
    );
}

#[test]
fn recoupe_les_parts_patronales() {
    altere(
        |b| b.total_part_patronale = plus_un(b.total_part_patronale),
        "parts patronales",
    );
}

#[test]
fn recoupe_le_total_verse_par_l_employeur() {
    altere(
        |b| b.cout_employeur = plus_un(b.cout_employeur),
        "total versé",
    );
}

#[test]
fn recoupe_le_net_avant_impot_du_moteur() {
    altere(
        |b| b.net_a_payer_avant_impot = plus_un(b.net_a_payer_avant_impot),
        "net avant impôt",
    );
}

#[test]
fn recoupe_le_net_a_payer() {
    altere(|b| b.net_a_payer = plus_un(b.net_a_payer), "net à payer");
}

#[test]
fn recoupe_le_cumul_du_prelevement_a_la_source() {
    altere(
        |b| b.cumuls.prelevement_source = plus_un(b.cumuls.prelevement_source),
        "prélèvement à la source",
    );
}

#[test]
fn recoupe_le_cumul_du_net_imposable() {
    altere(
        |b| b.cumuls.net_imposable = plus_un(b.cumuls.net_imposable),
        "net imposable",
    );
}

#[test]
fn recoupe_une_ligne_de_remuneration() {
    altere(
        |b| {
            let l = b
                .lignes
                .iter_mut()
                .find(|l| l.rubrique == "salaire_base")
                .unwrap();
            l.gain = l.gain.map(plus_un);
        },
        "montant brut",
    );
}

#[test]
fn recoupe_une_ligne_de_cotisation_avec_le_total_du_moteur() {
    altere(
        |b| {
            let l = b
                .lignes
                .iter_mut()
                .find(|l| l.rubrique == "maladie")
                .unwrap();
            l.part_patronale = l.part_patronale.map(plus_un);
        },
        "parts patronales",
    );
}

#[test]
fn refuse_une_rubrique_en_double() {
    // Totaux du moteur cohérents avec le doublon : seul le contrôle d'unicité l'arrête.
    let (c, mut b) = cas("06-heures-supplementaires");
    let fnal = b
        .lignes
        .iter()
        .find(|l| l.rubrique == "fnal")
        .unwrap()
        .clone();
    let m = fnal.part_patronale.unwrap();
    b.lignes.push(fnal);
    b.total_part_patronale = b.total_part_patronale.ajouter(m).unwrap();
    b.cout_employeur = b.cout_employeur.ajouter(m).unwrap();
    est_incoherence(projette(&c, &b, &[]), "rubrique en double");
}

#[test]
fn refuse_une_rubrique_inconnue() {
    let (c, mut b) = cas("06-heures-supplementaires");
    b.lignes[3].rubrique = "taxe_nouvelle".into();
    assert!(matches!(
        projette(&c, &b, &[]),
        Err(ErreurBulletin::RubriqueInconnue { .. })
    ));
}

#[test]
fn refuse_un_montant_du_mois_negatif() {
    let (c, mut b) = cas("06-heures-supplementaires");
    let net_social = b.montant_net_social;
    b.montant_net_social = Montant::ZERO.soustraire(net_social).unwrap();
    est_incoherence(projette(&c, &b, &[]), "net social négatif");
    // Cumul des heures exonérées remis à zéro : le mois devient négatif.
    let (c, mut b) = cas("06-heures-supplementaires");
    let mut c2 = c.clone();
    c2.entrees.cumuls.heures_supplementaires_exonerees = "100.00".parse().unwrap();
    b.cumuls.heures_supplementaires_exonerees = Montant::ZERO;
    est_incoherence(projette(&c2, &b, &[]), "heures exonérées du mois négatif");
}

#[test]
fn refuse_une_base_du_pas_superieure_au_net_imposable() {
    altere(
        |b| b.pas.base = b.net_imposable.ajouter("1000.00".parse().unwrap()).unwrap(),
        "base du prélèvement",
    );
}

#[test]
fn le_motif_csg_crds_vient_des_heures_des_entrees_pas_des_cumuls() {
    // Cumul des heures exonérées remis à zéro (diff nulle) : le motif reste, les entrées ont des heures.
    let (mut c, mut b) = cas("06-heures-supplementaires");
    b.cumuls.heures_supplementaires_exonerees = c.entrees.cumuls.heures_supplementaires_exonerees;
    let r = projette(&c, &b, &[]).unwrap();
    assert!(
        r.motifs()
            .iter()
            .any(|m| m.contains("CSG/CRDS sur les revenus non imposables"))
    );
    // Sans heures dans les entrées ni exonération : pas de motif CSG/CRDS.
    c.entrees.variables.heures_supplementaires.clear();
    let (c2, b2) = cas("02-etam-35h-au-smic");
    let r2 = projette(&c2, &b2, &[]).unwrap();
    assert!(
        !r2.motifs()
            .iter()
            .any(|m| m.contains("CSG/CRDS sur les revenus non imposables"))
    );
}

#[test]
fn refuse_une_periode_differente() {
    let (c, mut b) = cas("06-heures-supplementaires");
    b.periode = b.periode.suivante().unwrap();
    est_incoherence(projette(&c, &b, &[]), "période");
}
