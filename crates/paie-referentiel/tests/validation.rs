//! Règles de validation de l'ADR-0009 : pour chacune, un cas positif et un cas négatif.
//! Port des tests de `scripts/tests/test_verifie_referentiel.py`.

#![allow(clippy::expect_used, clippy::panic)] // fonctions utilitaires de test hors des `#[test]`

mod common;

use common::*;
use paie_referentiel::Statut;

fn ss(contenu: String) -> Vec<(&'static str, String)> {
    vec![("securite-sociale/essai.toml", contenu)]
}

// --- schéma ---

#[test]
fn fichier_minimal_positif() {
    ok(&ss(bon()));
}

#[test]
fn domaine_inconnu_negatif() {
    ko(&[("inconnu/essai.toml", bon())], "domaine inconnu");
}

#[test]
fn chemin_sans_domaine_negatif() {
    ko(&[("essai.toml", bon())], "chemin attendu");
}

#[test]
fn nom_fichier_different_identifiant_negatif() {
    ko(&[("securite-sociale/autre.toml", bon())], "nom du fichier");
}

#[test]
fn identifiant_non_kebab_negatif() {
    ko(
        &[(
            "securite-sociale/Essai_X.toml",
            bon().replace("\"essai\"", "\"Essai_X\""),
        )],
        "kebab-case",
    );
}

#[test]
fn unite_composee_positif_et_inconnue_negative() {
    ok(&ss(
        bon().replace("unite = \"taux\"", "unite = \"euro_par_mois\"")
    ));
    ko(
        &ss(bon().replace("unite = \"taux\"", "unite = \"euros\"")),
        "unite invalide",
    );
}

#[test]
fn cle_inconnue_negatif() {
    ko(
        &ss(bon().replace("portee = \"national\"", "portee = \"national\"\nbidon = 1")),
        "clés inconnues",
    );
}

#[test]
fn type_booleen() {
    let b = entete(&Entete {
        type_: "booleen",
        ..ENTETE
    }) + &valeur(&Val {
        val: "valeur = \"vrai\"",
        ..VAL
    });
    ok(&[("divers/essai.toml", b.clone())]);
    ko(
        &[("divers/essai.toml", b.replace("\"vrai\"", "\"oui\""))],
        "booléen",
    );
}

#[test]
fn type_texte() {
    let b = entete(&Entete {
        type_: "texte",
        unite: "sans",
        ..ENTETE
    }) + &valeur(&Val {
        val: "valeur = \"libre\"",
        ..VAL
    });
    ok(&[("divers/essai.toml", b.clone())]);
    ko(
        &[("divers/essai.toml", b.replace("\"libre\"", "12"))],
        "texte attendu",
    );
}

#[test]
fn type_invalide_negatif() {
    ko(
        &ss(bon().replace("type = \"decimal\"", "type = \"flottant\"")),
        "type invalide",
    );
}

#[test]
fn toml_invalide_negatif() {
    ko(&ss("identifiant = ".to_owned()), "TOML invalide");
}

#[test]
fn utf8_invalide_negatif() {
    let r = paie_referentiel::Referentiel::depuis_fichiers(&[(
        "divers/essai.toml".to_owned(),
        vec![0xff, 0xfe],
    )]);
    assert!(r.is_err());
}

#[test]
fn dossier_vide_negatif() {
    assert!(paie_referentiel::Referentiel::depuis_fichiers(&[]).is_err());
}

// --- décimaux ---

fn avec_valeur(texte: &str) -> Vec<(&'static str, String)> {
    ss(entete_simple()
        + &valeur(&Val {
            val: &format!("valeur = {texte}"),
            ..VAL
        }))
}

#[test]
fn decimaux_valides() {
    for t in [
        "\"0\"",
        "\"4075.00\"",
        "\"4075\"",
        "\"-1.5\"",
        "\"0.069\"",
        "\"0.123456789012\"",
    ] {
        ok(&avec_valeur(t));
    }
}

#[test]
fn decimaux_invalides() {
    for t in [
        "\"01.5\"",
        "\".5\"",
        "\"1.\"",
        "\"1,5\"",
        "\"0.1234567890123\"",
        "\"+1\"",
        "\"1e3\"",
        "\"\"",
        "\"1\\n\"",
    ] {
        ko(&avec_valeur(t), "valeur invalide");
    }
}

#[test]
fn taille_maximale_de_64_caracteres() {
    ok(&avec_valeur(&format!("\"{}\"", "9".repeat(64))));
    ko(
        &avec_valeur(&format!("\"{}\"", "9".repeat(65))),
        "valeur invalide",
    );
    ko(
        &avec_valeur(&format!("\"{}/{}\"", "9".repeat(32), "7".repeat(32))),
        "valeur invalide",
    );
    let entier = |n: usize| {
        entete(&Entete {
            type_: "entier",
            unite: "nombre",
            ..ENTETE
        }) + &valeur(&Val {
            val: &format!("valeur = \"{}\"", "9".repeat(n)),
            ..VAL
        })
    };
    ok(&ss(entier(64)));
    ko(&ss(entier(65)), "valeur invalide");
    let borne = |n: usize| {
        TRANCHES.replacen(
            "borne_sup = \"1000\"",
            &format!("borne_sup = \"1{}\"", "0".repeat(n)),
            1,
        )
    };
    ko(&bareme(&borne(70), UB), "borne_sup invalide");
}

#[test]
fn fractions_valides() {
    for t in ["\"2/3\"", "\"-2/3\"", "\"8150/2\"", "\"0/5\""] {
        ok(&avec_valeur(t));
    }
}

#[test]
fn fractions_invalides() {
    for t in [
        "\"1/0\"",
        "\"1/\"",
        "\"/2\"",
        "\"01/2\"",
        "\"1/02\"",
        "\"1/2/3\"",
        "\"1.5/2\"",
        "\"1/2.5\"",
        "\"2 /3\"",
        "\"1/2\\n\"",
    ] {
        ko(&avec_valeur(t), "valeur invalide");
    }
}

#[test]
fn entier_refuse_la_fraction() {
    let b = entete(&Entete {
        type_: "entier",
        unite: "nombre",
        ..ENTETE
    }) + &valeur(&Val {
        val: "valeur = \"4/2\"",
        ..VAL
    });
    ko(&ss(b), "valeur invalide");
}

#[test]
fn flottant_toml_refuse() {
    ko(&avec_valeur("0.069"), "valeur invalide");
}

#[test]
fn entier() {
    let b = entete(&Entete {
        type_: "entier",
        unite: "nombre",
        ..ENTETE
    }) + &valeur(&Val {
        val: "valeur = \"4\"",
        ..VAL
    });
    ok(&ss(b.clone()));
    ko(&ss(b.replace("\"4\"", "\"4.5\"")), "valeur invalide");
}

// --- dimensions ---

fn avec_cle(cle: &str) -> Vec<(&'static str, String)> {
    ss(entete(&Entete {
        dims: "[\"categorie_effectif\"]",
        ..ENTETE
    }) + &valeur(&Val { cle, ..VAL }))
}

#[test]
fn cle_conforme_positif() {
    ok(&avec_cle("{ categorie_effectif = \"moins_de_50\" }"));
}

#[test]
fn cle_manquante_negatif() {
    ko(&avec_cle("{}"), "dimensions");
}

#[test]
fn cle_en_trop_negatif() {
    ko(
        &avec_cle("{ categorie_effectif = \"x\", autre = \"y\" }"),
        "dimensions",
    );
}

#[test]
fn dimensions_dupliquees_negatif() {
    ko(
        &ss(entete(&Entete {
            dims: "[\"a\", \"a\"]",
            ..ENTETE
        }) + &valeur_simple()),
        "dimensions doit être",
    );
}

// --- barèmes ---

const TRANCHES: &str = "[[valeur.tranche]]\nborne_inf = \"0\"\nborne_sup = \"1000\"\nvaleur = \"0\"\n[[valeur.tranche]]\nborne_inf = \"1000\"\nborne_sup = \"2000\"\nvaleur = \"0.01\"\n[[valeur.tranche]]\nborne_inf = \"2000\"\nvaleur = \"0.05\"\n";

fn bareme(tranches: &str, unite_borne: &str) -> Vec<(&'static str, String)> {
    let entree = valeur(&Val { val: "", ..VAL }).replace("\n\n", "\n") + tranches;
    vec![(
        "pas/essai.toml",
        entete(&Entete {
            type_: "bareme",
            extra: unite_borne,
            ..ENTETE
        }) + &entree,
    )]
}

const UB: &str = "unite_borne = \"euro_par_mois\"\n";

#[test]
fn bareme_valide() {
    ok(&bareme(TRANCHES, UB));
}

#[test]
fn unite_borne_obligatoire() {
    ko(&bareme(TRANCHES, ""), "unite_borne");
}

#[test]
fn trou_entre_tranches() {
    ko(
        &bareme(
            &TRANCHES.replace("borne_inf = \"1000\"", "borne_inf = \"1100\""),
            UB,
        ),
        "non contiguës",
    );
}

#[test]
fn chevauchement_de_tranches() {
    ko(
        &bareme(
            &TRANCHES.replace("borne_inf = \"1000\"", "borne_inf = \"900\""),
            UB,
        ),
        "non contiguës",
    );
}

#[test]
fn contiguite_numerique_et_non_textuelle() {
    ok(&bareme(
        &TRANCHES.replace("borne_sup = \"1000\"", "borne_sup = \"1000.00\""),
        UB,
    ));
}

#[test]
fn derniere_tranche_ouverte() {
    ko(
        &bareme(&format!("{TRANCHES}borne_sup = \"9999\"\n"), UB),
        "dernière tranche",
    );
}

#[test]
fn tranche_intermediaire_fermee() {
    ko(
        &bareme(&TRANCHES.replacen("borne_sup = \"1000\"\n", "", 1), UB),
        "borne_sup obligatoire",
    );
}

#[test]
fn tranche_borne_inf_superieure_a_borne_sup() {
    ko(
        &bareme(
            &TRANCHES.replace("borne_sup = \"1000\"", "borne_sup = \"0\""),
            UB,
        ),
        "strictement inférieure",
    );
}

#[test]
fn bareme_sans_tranche_negatif() {
    ko(&bareme("", UB), "au moins une");
}

#[test]
fn valeur_propre_interdite() {
    let mut t = bareme(TRANCHES, UB);
    t[0].1 = t[0].1.replacen("saisi_par", "valeur = \"1\"\nsaisi_par", 1);
    ko(&t, "pas de valeur propre");
}

#[test]
fn tranches_hors_bareme() {
    ko(&ss(bon() + TRANCHES), "n'est admis que pour un barème");
}

#[test]
fn unite_borne_hors_bareme() {
    ko(
        &ss(entete(&Entete {
            extra: "unite_borne = \"euro\"\n",
            ..ENTETE
        }) + &valeur_simple()),
        "unite_borne",
    );
}

// --- sources ---

#[test]
fn source_presente_positif() {
    ok(&ss(bon()));
}

#[test]
fn source_absente_negatif() {
    let sans = bon()
        .split("[valeur.source]")
        .next()
        .unwrap_or_default()
        .to_owned();
    ko(&ss(sans), "source absente");
}

#[test]
fn url_vide_negatif() {
    ko(
        &ss(bon().replace("url = \"https://exemple.invalid/\"", "url = \"\"")),
        "source.url",
    );
}

#[test]
fn consulte_le_obligatoire() {
    ko(
        &ss(bon().replace("consulte_le = 2026-12-18", "")),
        "consulte_le",
    );
}

// --- chevauchement ---

fn deux(
    d1: (&str, Option<&str>),
    d2: (&str, Option<&str>),
    s1: &str,
    s2: &str,
    cle2: &str,
) -> Vec<(&'static str, String)> {
    ss(entete_simple()
        + &valeur(&Val {
            id: "essai-0001",
            debut: d1.0,
            fin: d1.1,
            saisi: s1,
            ..VAL
        })
        + &valeur(&Val {
            id: "essai-0002",
            cle: cle2,
            debut: d2.0,
            fin: d2.1,
            saisi: s2,
            ..VAL
        }))
}

const T0: &str = "2026-12-18T20:00:00Z";

#[test]
fn periodes_contigues_positif() {
    ok(&deux(
        ("2026-01-01", Some("2026-12-31")),
        ("2027-01-01", None),
        T0,
        T0,
        "{}",
    ));
}

#[test]
fn chevauchement_meme_saisi_le_negatif() {
    ko(
        &deux(("2026-01-01", None), ("2027-01-01", None), T0, T0, "{}"),
        "se chevauchent",
    );
}

#[test]
fn chevauchement_meme_saisi_le_fuseaux_differents_negatif() {
    ko(
        &deux(
            ("2026-01-01", None),
            ("2027-01-01", None),
            T0,
            "2026-12-18T21:00:00+01:00",
            "{}",
        ),
        "se chevauchent",
    );
}

#[test]
fn chevauchement_saisi_le_different_positif() {
    ok(&deux(
        ("2026-01-01", None),
        ("2027-01-01", None),
        T0,
        "2026-12-19T08:00:00Z",
        "{}",
    ));
}

#[test]
fn cles_differentes_positif() {
    let f = ss(entete(&Entete {
        dims: "[\"territoire\"]",
        ..ENTETE
    }) + &valeur(&Val {
        id: "essai-0001",
        cle: "{ territoire = \"a\" }",
        ..VAL
    }) + &valeur(&Val {
        id: "essai-0002",
        cle: "{ territoire = \"b\" }",
        ..VAL
    }));
    ok(&f);
}

#[test]
fn effet_fin_avant_debut_negatif() {
    ko(
        &ss(entete_simple()
            + &valeur(&Val {
                debut: "2027-01-01",
                fin: Some("2026-01-01"),
                ..VAL
            })),
        "antérieure",
    );
}

#[test]
fn saisi_le_sans_fuseau_negatif() {
    ko(
        &ss(bon().replace("2026-12-18T20:00:00Z", "2026-12-18T20:00:00")),
        "saisi_le",
    );
}

#[test]
fn date_inexistante_negatif() {
    ko(
        &ss(bon().replace("effet_debut = 2027-01-01", "effet_debut = 2027-02-30")),
        "TOML invalide",
    );
}

// --- identifiants ---

#[test]
fn id_unique_positif() {
    let autre = entete(&Entete {
        ident: "autre",
        ..ENTETE
    }) + &valeur(&Val {
        id: "autre-0001",
        ..VAL
    });
    ok(&[
        ("securite-sociale/essai.toml", bon()),
        ("securite-sociale/autre.toml", autre),
    ]);
}

#[test]
fn id_duplique_entre_fichiers_negatif() {
    let autre = entete(&Entete {
        ident: "autre",
        ..ENTETE
    }) + &valeur_simple();
    ko(
        &[
            ("securite-sociale/essai.toml", bon()),
            ("securite-sociale/autre.toml", autre),
        ],
        "id non unique",
    );
}

#[test]
fn id_duplique_dans_fichier_negatif() {
    ko(
        &ss(entete_simple()
            + &valeur(&Val { id: "x-1", ..VAL })
            + &valeur(&Val {
                id: "x-1",
                debut: "2028-01-01",
                ..VAL
            })),
        "id non unique",
    );
}

#[test]
fn identifiant_duplique_entre_domaines_negatif() {
    let autre = bon().replace("essai-0001", "essai-0002");
    ko(
        &[
            ("securite-sociale/essai.toml", bon()),
            ("divers/essai.toml", autre),
        ],
        "déjà déclaré",
    );
}

// --- annulations ---

const ANN: &str = "\n[[valeur]]\nid = \"essai-0009\"\nannule = \"essai-0001\"\nsaisi_le = 2026-12-19T08:00:00Z\nsaisi_par = \"agent:test\"\n[valeur.source]\nreference = \"Motif : saisie erronée\"\nurl = \"https://exemple.invalid/\"\nconsulte_le = 2026-12-19\n";

#[test]
fn annulation_valide() {
    ok(&ss(bon() + ANN));
}

#[test]
fn annulation_cible_inconnue() {
    ko(
        &ss(bon() + &ANN.replace("\"essai-0001\"", "\"inconnu\"")),
        "introuvable",
    );
}

#[test]
fn annulation_avec_valeur_interdite() {
    ko(
        &ss(bon() + &ANN.replacen("saisi_par", "valeur = \"1\"\nsaisi_par", 1)),
        "clés interdites",
    );
}

#[test]
fn annulation_sans_source() {
    let sans = ANN.split("[valeur.source]").next().unwrap_or_default();
    ko(&ss(bon() + sans), "source absente");
}

#[test]
fn on_n_annule_pas_une_annulation() {
    let deuxieme = ANN
        .replace("essai-0009", "essai-0010")
        .replace("annule = \"essai-0001\"", "annule = \"essai-0009\"");
    ko(&ss(bon() + ANN + &deuxieme), "annule pas une annulation");
}

// --- portée ---

#[test]
fn declaration_sans_valeur_tenant_positif() {
    ok(&[(
        "securite-sociale/at.toml",
        entete(&Entete {
            ident: "at",
            portee: "etablissement",
            ..ENTETE
        }),
    )]);
}

#[test]
fn declaration_sans_valeur_national_negatif() {
    ko(
        &[(
            "securite-sociale/at.toml",
            entete(&Entete {
                ident: "at",
                ..ENTETE
            }),
        )],
        "aucune valeur",
    );
}

#[test]
fn portee_inconnue_negatif() {
    ko(
        &ss(bon().replace("\"national\"", "\"planete\"")),
        "portee invalide",
    );
}

#[test]
fn surchargeable_par_invalide_negatif() {
    ko(
        &ss(bon().replace("surchargeable_par = []", "surchargeable_par = [\"x\"]")),
        "surchargeable_par",
    );
}

// --- statut dérivé ---

fn validation(par: &str, date: &str, primaire: &str, avis: &str, vid: &str) -> String {
    format!(
        "\n[[validation]]\nvaleur_id = \"{vid}\"\nrelu_par = \"{par}\"\nrelu_le = {date}\nprimaire = {primaire}\navis = \"{avis}\"\n"
    )
}

fn v(par: &str, date: &str, primaire: &str, avis: &str) -> String {
    validation(par, date, primaire, avis, "essai-0001")
}

fn statut(validations: &[String]) -> Statut {
    let r = ok(&ss(bon() + &validations.concat()));
    r.statuts()
        .get("essai-0001")
        .copied()
        .expect("statut de essai-0001")
}

#[test]
fn sans_validation_non_validee() {
    assert_eq!(statut(&[]), Statut::NonValidee);
}

#[test]
fn validation_primaire_conforme_validee() {
    assert_eq!(
        statut(&[v("agent:relecteur", "2026-12-19", "true", "conforme")]),
        Statut::Validee
    );
}

#[test]
fn meme_personne_non_validee() {
    assert_eq!(
        statut(&[v("agent:test", "2026-12-19", "true", "conforme")]),
        Statut::NonValidee
    );
}

#[test]
fn non_primaire_non_validee() {
    assert_eq!(
        statut(&[v("agent:relecteur", "2026-12-19", "false", "conforme")]),
        Statut::NonValidee
    );
}

#[test]
fn avis_non_conforme_posterieur_non_validee() {
    assert_eq!(
        statut(&[
            v("agent:relecteur", "2026-12-19", "true", "conforme"),
            v("agent:relecteur", "2026-12-20", "true", "non_conforme")
        ]),
        Statut::NonValidee
    );
}

#[test]
fn conforme_posterieur_a_non_conforme_validee() {
    assert_eq!(
        statut(&[
            v("agent:relecteur", "2026-12-19", "true", "non_conforme"),
            v("agent:relecteur", "2026-12-21", "true", "conforme")
        ]),
        Statut::Validee
    );
}

#[test]
fn egalite_de_date_derniere_du_fichier() {
    assert_eq!(
        statut(&[
            v("agent:relecteur", "2026-12-19", "true", "conforme"),
            v("agent:relecteur", "2026-12-19", "true", "non_conforme")
        ]),
        Statut::NonValidee
    );
    assert_eq!(
        statut(&[
            v("agent:relecteur", "2026-12-19", "true", "non_conforme"),
            v("agent:relecteur", "2026-12-19", "true", "conforme")
        ]),
        Statut::Validee
    );
}

#[test]
fn derniere_par_date_et_non_par_ordre_du_fichier() {
    // La validation la plus récente par `relu_le` est écrite en premier : elle l'emporte quand même.
    assert_eq!(
        statut(&[
            v("agent:relecteur", "2026-12-21", "true", "conforme"),
            v("agent:relecteur", "2026-12-19", "true", "non_conforme")
        ]),
        Statut::Validee
    );
    assert_eq!(
        statut(&[
            v("agent:relecteur", "2026-12-21", "true", "non_conforme"),
            v("agent:relecteur", "2026-12-19", "true", "conforme")
        ]),
        Statut::NonValidee
    );
}

#[test]
fn fractions_refusees_pour_les_bornes_de_bareme() {
    // Positif : décimal numériquement égal ; négatif : même valeur écrite en fraction.
    ok(&bareme(
        &TRANCHES.replace("borne_sup = \"1000\"", "borne_sup = \"1000.00\""),
        UB,
    ));
    ko(
        &bareme(
            &TRANCHES.replace("borne_sup = \"1000\"", "borne_sup = \"2000/2\""),
            UB,
        ),
        "borne_sup invalide",
    );
    ko(
        &bareme(
            &TRANCHES.replace("borne_inf = \"1000\"", "borne_inf = \"2000/2\""),
            UB,
        ),
        "borne_inf invalide",
    );
}

#[test]
fn fraction_admise_pour_la_valeur_d_une_tranche() {
    ok(&bareme(
        &TRANCHES.replace("valeur = \"0.01\"", "valeur = \"1/3\""),
        UB,
    ));
}

#[test]
fn validation_cible_inconnue_negatif() {
    ko(
        &ss(bon()
            + &validation(
                "agent:relecteur",
                "2026-12-19",
                "true",
                "conforme",
                "fantome",
            )),
        "introuvable",
    );
}

#[test]
fn avis_invalide_negatif() {
    ko(
        &ss(bon() + &v("agent:relecteur", "2026-12-19", "true", "peut-etre")),
        "avis",
    );
}

#[test]
fn primaire_non_booleen_negatif() {
    ko(
        &ss(bon() + &v("agent:relecteur", "2026-12-19", "\"oui\"", "conforme")),
        "primaire",
    );
}

#[test]
fn relu_le_invalide_negatif() {
    ko(
        &ss(bon() + &v("agent:relecteur", "\"hier\"", "true", "conforme")),
        "relu_le",
    );
}
