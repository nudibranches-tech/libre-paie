//! Chaque mention obligatoire est présente dans le bulletin et rattachée à sa source : article de
//! la base LEGI de la DILA lu le 19/12/2026 (`fixtures/sources/bulletin/legi-articles.txt`). Le
//! résultat attendu est le texte de l'article, pas la sortie du code.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

mod commun;

use commun::{bulletin_du_cas, mentions_pour, texte_pdf};
use paie_bulletin::{ErreurBulletin, Mention, produire};

fn sources() -> String {
    std::fs::read_to_string(commun::racine().join("fixtures/sources/bulletin/legi-articles.txt"))
        .unwrap()
}

fn article<'a>(texte: &'a str, entete: &str) -> &'a str {
    let debut = texte
        .find(entete)
        .unwrap_or_else(|| panic!("{entete} absent des sources"));
    let reste = &texte[debut..];
    let fin = reste[4..].find("\n#").map_or(reste.len(), |i| i + 4);
    &reste[..fin]
}

fn html_et_pdf(nom: &str) -> (String, String) {
    let (_, _, b) = bulletin_du_cas(nom);
    (b.html().unwrap(), texte_pdf(&b.pdf().unwrap()))
}

fn dans_les_deux(nom: &str, attendus: &[&str]) {
    let (h, p) = html_et_pdf(nom);
    let h = h.replace('\u{a0}', " ");
    let p = p.replace(['\u{a0}', '\n'], " ");
    for a in attendus {
        assert!(h.contains(a), "{nom} : HTML sans {a:?}");
        assert!(p.contains(a), "{nom} : PDF sans {a:?}");
    }
}

#[test]
fn regle_toute_mention_a_une_source_lue_dans_la_dila() {
    let s = sources();
    for m in Mention::TOUTES {
        let src = m.source();
        assert!(src.legi.starts_with("LEGIARTI"), "{m:?}");
        assert!(
            s.contains(src.legi),
            "{m:?} : {} absent des sources capturées",
            src.legi
        );
        assert_eq!(src.consulte_le, "2026-12-19", "{m:?}");
    }
}

/// Alinéas de R. 3243-1 (LEGIARTI000048841718) : le texte cité dans le test est celui de la source.
#[test]
fn regle_r3243_1_texte_des_alineas() {
    let s = sources();
    let r = article(&s, "#### R3243-1");
    for (alinea, extrait) in [
        ("1°", "Le nom et l'adresse de l'employeur"),
        (
            "2°",
            "le numéro d'inscription de l'employeur au répertoire national",
        ),
        (
            "3°",
            "l'intitulé de la convention collective de branche applicable",
        ),
        (
            "4°",
            "Le nom et l'emploi du salarié ainsi que sa position dans la classification",
        ),
        ("5°", "La période et le nombre d'heures de travail"),
        ("7°", "Le montant de la rémunération brute du salarié"),
        ("9° bis", "Le montant des revenus professionnels"),
        (
            "10°",
            "Le montant de la somme effectivement reçue par le salarié",
        ),
        ("11°", "La date de paiement de cette somme"),
        (
            "12°",
            "Les dates de congé et le montant de l'indemnité correspondante",
        ),
        ("13°", "Le montant total des exonérations et exemptions"),
        ("14°", "Le montant total versé par l'employeur"),
        (
            "15°",
            "rubrique dédiée au bulletin de paie sur le portail www. service-public. fr",
        ),
    ] {
        assert!(
            r.contains(&format!("\n{alinea} ")) || r.contains(alinea),
            "{alinea}"
        );
        assert!(r.contains(extrait), "R. 3243-1 {alinea} : {extrait}");
    }
    let r5 = article(&s, "#### R3243-5");
    assert!(r5.contains("conserver sans limitation de durée"));
}

#[test]
fn regle_r3243_1_1_a_4_identite_convention_classification() {
    dans_les_deux(
        "06-heures-supplementaires",
        &[
            "Société Exemple Alpha SAS (fictive)",
            "1 rue de l'Exemple",
            "75001 Paris",
            "SIRET : 99999998000017",
            "Code d'activité (NAF) : 6202A",
            "Convention collective : Convention collective nationale des bureaux d'études techniques (Syntec) (IDCC 1486)",
            "EXEMPLE Alice (fictive)",
            "Emploi : Ingénieure d'études",
            "Classification : Position 2.1, coefficient 115",
        ],
    );
}

#[test]
fn regle_r3243_1_5_periode_heures_taux_majorations() {
    dans_les_deux(
        "06-heures-supplementaires",
        &[
            "Période : du 01/09/2026 au 30/09/2026",
            "Heures rémunérées au taux normal : 151,67 h",
            "8 h, majoration de 25,00 %, taux horaire de base 15,16 €",
            "4 h, majoration de 50,00 %, taux horaire de base 15,16 €",
        ],
    );
}

#[test]
fn regle_r3243_1_5_a_forfait_en_jours() {
    // Cas 01 : forfait annuel en jours ; le volume est celui du contrat, aucune heure n'est inventée.
    dans_les_deux(
        "01-cadre-forfait-jours-au-dessus-du-plafond",
        &["Forfait annuel en jours : 218 jours par an"],
    );
    let (h, _) = html_et_pdf("01-cadre-forfait-jours-au-dessus-du-plafond");
    assert!(!h.contains("Heures rémunérées au taux normal"));
}

#[test]
fn regle_r3243_1_7_et_8_brut_et_cotisations() {
    dans_les_deux(
        "06-heures-supplementaires",
        &[
            "MONTANT BRUT",
            "2 542,56",
            "Sécurité Sociale Vieillesse plafonnée",
            "6,90 %",
            "175,44",
            "TOTAL DES COTISATIONS ET CONTRIBUTIONS OBLIGATOIRES",
        ],
    );
}

#[test]
fn regle_r3243_1_9_pas_assiette_taux_montant_et_somme_sans_retenue() {
    dans_les_deux(
        "06-heures-supplementaires",
        &[
            "IMPÔT SUR LE REVENU PRÉLEVÉ À LA SOURCE",
            "Prélèvement à la source : taux personnalisé.",
            "56,64",
            "Somme qui aurait été versée en l'absence de retenue à la source : 1 991,94 €",
        ],
    );
}

#[test]
fn regle_r3243_1_9_bis_et_10_net_social_et_net_a_payer() {
    dans_les_deux(
        "06-heures-supplementaires",
        &[
            "MONTANT NET SOCIAL",
            "2 051,68",
            "MONTANT NET A PAYER AVANT IMPOT SUR LE REVENU",
            "1 991,94",
            "MONTANT NET A PAYER (en Euros)",
            "1 935,30",
        ],
    );
}

#[test]
fn regle_r3243_1_11_date_de_paiement() {
    dans_les_deux(
        "06-heures-supplementaires",
        &["Date de paiement : 30/09/2026"],
    );
}

#[test]
fn regle_r3243_1_12_dates_de_conge_et_indemnite() {
    // Cas 07 : congés payés ; indemnité du moteur 744,00 €.
    dans_les_deux(
        "07-conges-dixieme",
        &["Congé du 01/", "indemnité de congés payés de 744,00 €"],
    );
}

#[test]
fn regle_r3243_1_13_et_14_exonerations_et_total_verse() {
    // Arrêté art. 4 : une ligne d'exonérations et allègements, total salarié et total employeur.
    dans_les_deux(
        "06-heures-supplementaires",
        &[
            "EXONÉRATIONS ET ALLÈGEMENTS DE COTISATIONS",
            "TOTAL VERSÉ PAR L'EMPLOYEUR : 3 183,69 €",
        ],
    );
    let (_, _, b) = bulletin_du_cas("06-heures-supplementaires");
    // RGDU 438,21 + 77,92 + déduction HS 18,00 côté employeur ; réduction HS 27,43 côté salarié.
    assert_eq!(b.exonerations().employeur.to_string(), "534,13");
    assert_eq!(b.exonerations().salarie.to_string(), "27,43");
}

#[test]
fn regle_r3243_1_15_et_r3243_5_conservation_et_service_public_sans_cpa() {
    dans_les_deux(
        "06-heures-supplementaires",
        &[
            "conservez ce bulletin de paie sans limitation de durée",
            "rubrique dédiée du portail www.service-public.fr",
        ],
    );
    let (h, _) = html_et_pdf("06-heures-supplementaires");
    assert!(h.contains("href=\"https://www.service-public.fr\""));
    // Aucun texte n'impose de mention du CPA sur le bulletin (R. 3243-9 oblige l'accès, pas la
    // mention) : la phrase affirmerait un service que libre-paie ne fournit pas (question juridique ouverte).
    assert!(!h.contains("moncompteactivite") && !h.contains("compte personnel d'activité"));
}

#[test]
fn regle_arrete_art_1_regroupements_du_modele() {
    // Libellés et ordre de l'article 1er I (LEGIARTI000049854119). Cas 10 : tranche 2 et CET.
    let (_, _, b) = bulletin_du_cas("10-cadre-au-dessus-de-4-plafonds");
    let libelles: Vec<&str> = b
        .cotisations()
        .iter()
        .flat_map(|g| g.lignes.iter().map(|l| l.libelle))
        .collect();
    assert_eq!(
        libelles,
        [
            "Sécurité Sociale Maladie Maternité Invalidité Décès",
            "Complémentaire garanties frais de santé obligatoire",
            "Prévoyance, Incapacité, Invalidité, Décès, Autres",
            "Accidents du travail & maladies professionnelles",
            "Sécurité Sociale Vieillesse plafonnée",
            "Sécurité Sociale Vieillesse déplafonnée",
            "Retraite complémentaire, CEG et CET T1",
            "Retraite complémentaire, CEG et CET T2",
            "Famille",
            "Assurance chômage",
            "Apec",
            "Autres charges dues par l'employeur",
            "CSG déductible de l'impôt sur le revenu",
            "CSG/ CRDS non déductible de l'impôt sur le revenu",
        ]
    );
    let s = sources();
    let modele = article(&s, "#### 1 | LEGIARTI000049854119");
    for l in &libelles {
        assert!(
            modele.contains(l),
            "libellé absent du modèle de l'arrêté : {l}"
        );
    }
}

#[test]
fn regle_arrete_art_3_autres_charges_une_seule_rubrique_sans_taux() {
    // CSA 7,63 + FNAL 2,54 + dialogue social 0,41 + versement mobilité 81,36 + forfait social
    // 4,78 (8 % de 11,44 + 48,30 de prévoyance et de santé patronales) = 96,72 (cas 06).
    let (_, _, b) = bulletin_du_cas("06-heures-supplementaires");
    let l = b
        .cotisations()
        .iter()
        .flat_map(|g| &g.lignes)
        .find(|l| l.libelle == "Autres charges dues par l'employeur")
        .unwrap();
    assert_eq!(l.montant_employeur.unwrap().to_string(), "96,72");
    assert!(l.taux_employeur.is_none() && l.base.is_none() && l.montant_salarie.is_none());
    assert_eq!(l.composants.len(), 5);
}

#[test]
fn regle_r3243_2_csg_et_crds_non_deductibles_agregees() {
    // CSG non déductible 61,39 + CRDS 12,79 = 74,18 (cas 06, assiette avec la prévoyance et la
    // santé patronales) : une seule ligne.
    let (_, _, b) = bulletin_du_cas("06-heures-supplementaires");
    let l = b
        .cotisations()
        .iter()
        .flat_map(|g| &g.lignes)
        .find(|l| l.libelle == "CSG/ CRDS non déductible de l'impôt sur le revenu")
        .unwrap();
    assert_eq!(l.montant_salarie.unwrap().to_string(), "74,18");
}

#[test]
fn regle_arrete_art_1_iv_heures_exonerees_mois_et_cumul() {
    // Cas 06 : cumul avant 0,00 ; cumul après 226,35 (attendu du cas).
    let (_, _, b) = bulletin_du_cas("06-heures-supplementaires");
    assert_eq!(b.heures_exonerees().mois.to_string(), "226,35");
    assert_eq!(b.heures_exonerees().cumul.to_string(), "226,35");
    assert_eq!(b.net_imposable().cumul.to_string(), "16977,75");
}

#[test]
fn les_mentions_manquantes_sont_des_erreurs() {
    let (cas, moteur, _) = bulletin_du_cas("06-heures-supplementaires");
    let bon = mentions_pour(&cas.entrees);
    let essai = |f: &dyn Fn(&mut paie_bulletin::Mentions)| {
        let mut m = bon.clone();
        f(&mut m);
        produire(&moteur, &m).unwrap_err()
    };
    assert!(matches!(
        essai(&|m| m.employeur.nom.clear()),
        ErreurBulletin::MentionManquante { .. }
    ));
    assert!(matches!(
        essai(&|m| m.employeur.adresse.clear()),
        ErreurBulletin::MentionManquante { .. }
    ));
    assert!(matches!(
        essai(&|m| m.etablissement.siret = "123".into()),
        ErreurBulletin::MentionInvalide { .. }
    ));
    assert!(matches!(
        essai(&|m| m.etablissement.code_activite = "62".into()),
        ErreurBulletin::MentionInvalide { .. }
    ));
    assert!(matches!(
        essai(&|m| m.convention = None),
        ErreurBulletin::MentionManquante { .. }
    ));
    assert!(matches!(
        essai(&|m| m.salarie.classification = None),
        ErreurBulletin::MentionManquante { .. }
    ));
    assert!(matches!(
        essai(&|m| m.salarie.emploi.clear()),
        ErreurBulletin::MentionManquante { .. }
    ));
    assert!(matches!(
        essai(&|m| m.heures_taux_normal = None),
        ErreurBulletin::MentionManquante { .. }
    ));
    assert!(matches!(
        essai(&|m| m.convention.as_mut().unwrap().idcc = "9999".into()),
        ErreurBulletin::MentionInvalide { .. }
    ));
    // Congés payés pris sans dates de congé.
    let (cas7, moteur7, _) = bulletin_du_cas("07-conges-dixieme");
    let mut m = mentions_pour(&cas7.entrees);
    m.conge = None;
    assert!(matches!(
        produire(&moteur7, &m).unwrap_err(),
        ErreurBulletin::MentionManquante { .. }
    ));
}

/// Chaque libellé imposé par l'article 1er I figure mot pour mot dans la capture de l'article
/// (une cellule du tableau par ligne, suivie de « | »), et dans le HTML et le PDF rendus.
#[test]
fn regle_arrete_art_1_libelles_imposes_mot_pour_mot() {
    let s = sources();
    let modele = article(&s, "#### 1 | LEGIARTI000049854119");
    let lignes: Vec<&str> = modele.lines().collect();
    let (_, _, b) = bulletin_du_cas("06-heures-supplementaires");
    let (h, p) = (
        b.html().unwrap().replace('\u{a0}', " "),
        texte_pdf(&b.pdf().unwrap()).replace(['\u{a0}', '\n'], " "),
    );
    for l in paie_bulletin::LIBELLES_IMPOSES {
        let cellule = format!("{l} |");
        assert!(
            lignes.iter().any(|x| *x == cellule),
            "libellé absent du modèle de l'arrêté : {l}"
        );
    }
    // Rendus : les libellés qui apparaissent dans un bulletin du cas 06 (sans remboursements).
    for l in [
        "MONTANT BRUT",
        "COTISATIONS ET CONTRIBUTIONS SOCIALES OBLIGATOIRES",
        "TOTAL DES COTISATIONS ET CONTRIBUTIONS OBLIGATOIRES",
        "EXONÉRATIONS ET ALLÈGEMENTS DE COTISATIONS",
        "MONTANT NET SOCIAL",
        "MONTANT NET A PAYER AVANT IMPOT SUR LE REVENU",
        "IMPOT SUR LE REVENU",
        "Montant net imposable",
        "Montant net des HC/ HS/ RTT exonérées",
        "IMPÔT SUR LE REVENU PRÉLEVÉ À LA SOURCE",
        "MONTANT NET A PAYER (en Euros)",
        "TOTAL VERSÉ PAR L'EMPLOYEUR",
    ] {
        assert!(
            paie_bulletin::LIBELLES_IMPOSES.contains(&l),
            "{l} hors de la liste"
        );
        assert!(
            h.contains(l) || h.contains(&l.replace('\'', "&#39;")),
            "HTML sans {l}"
        );
        assert!(p.contains(l), "PDF sans {l}");
    }
    // Les titres de groupe et les lignes de cotisations suivent le même modèle.
    for g in b.cotisations() {
        if let Some(t) = g.titre {
            assert!(lignes.iter().any(|x| *x == format!("{t} |")), "{t}");
        }
    }
}

#[test]
fn regle_arrete_art_1_remboursements_et_deductions_diverses() {
    // Cas 06 avec un remboursement de frais de 12,50 € et une retenue de 5,00 € : l'intitulé du
    // bloc est écrit, le PDF se rend (aucun caractère hors WinAnsi), le bulletin est non émissible
    // faute de la nature du versement (R. 3243-1 8° b ; question juridique ouverte).
    let mut cas = commun::lire_cas("06-heures-supplementaires");
    cas.entrees.variables.versements_non_soumis = "12.50".parse().unwrap();
    cas.entrees.variables.autres_retenues = "5.00".parse().unwrap();
    let scelle = commun::calcule_scelle(
        &commun::referentiel_golden(),
        &cas.entrees,
        cas.connu_a,
        &cas.at_mp,
    )
    .unwrap();
    let b = produire(&scelle, &mentions_pour(&cas.entrees)).unwrap();
    assert_eq!(b.divers().len(), 2);
    // 1 991,94 (net avant impôt du cas 06) + 12,50 − 5,00.
    assert_eq!(b.net_avant_impot().to_string(), "1999,44");
    assert!(
        b.motifs()
            .iter()
            .any(|m| m.contains("REMBOURSEMENTS ET DÉDUCTIONS DIVERSES")
                && m.contains("nature du versement"))
    );
    let h = b.html().unwrap();
    assert!(
        h.contains("REMBOURSEMENTS ET DÉDUCTIONS DIVERSES")
            && h.contains("Autres (versements non soumis à cotisations)")
    );
    let pdf = texte_pdf(&b.pdf().unwrap()).replace('\n', " ");
    assert!(pdf.contains("REMBOURSEMENTS ET DÉDUCTIONS DIVERSES"));
    assert!(pdf.contains("Autres (versements non soumis à cotisations)") && pdf.contains("-5,00"));
}
