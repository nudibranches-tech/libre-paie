//! Résolution bitemporelle, priorité des portées et échec fermé (ADR-0009).
#![allow(clippy::expect_used, clippy::panic)] // fonctions utilitaires de test hors des `#[test]`

mod common;

use std::cell::RefCell;

use common::*;
use paie_referentiel::time::macros::{date, datetime};
use paie_referentiel::{
    Annulation, Cle, Contenu, Entree, ErreurResolution, ErreurSurcharges, Portee, Rationnel,
    Referentiel, SansSurcharges, Source, Statut, Surcharges, Valeur,
};
use time::{Date, OffsetDateTime};

fn sans_cle() -> Cle {
    Cle::nouvelle(Vec::<(&str, &str)>::new())
}

fn dec(s: &str) -> Rationnel {
    paie_referentiel::rationnel(s).expect("rationnel de test")
}

fn texte_valeur(v: &str) -> String {
    format!("valeur = \"{v}\"")
}

fn lit(r: &Referentiel, d: Date, c: OffsetDateTime) -> Result<String, ErreurResolution> {
    r.resoudre("essai", &sans_cle(), d, c, &SansSurcharges)
        .map(|v| v.valeur.id)
}

fn val(id: &str, debut: &str, fin: Option<&str>, saisi: &str, v: &str) -> String {
    valeur(&Val {
        id,
        debut,
        fin,
        saisi,
        val: &texte_valeur(v),
        ..VAL
    })
}

fn annulation(id: &str, cible: &str, saisi: &str) -> String {
    format!(
        "\n[[valeur]]\nid = \"{id}\"\nannule = \"{cible}\"\nsaisi_le = {saisi}\nsaisi_par = \"agent:test\"\n[valeur.source]\nreference = \"Motif\"\nurl = \"https://exemple.invalid/\"\nconsulte_le = 2026-12-19\n"
    )
}

fn essai(corps: &[String]) -> Referentiel {
    ok(&[("divers/essai.toml", entete_simple() + &corps.concat())])
}

const T1: &str = "2026-12-18T20:00:00Z";
const T2: &str = "2026-12-19T08:00:00Z";
const T3: &str = "2026-12-20T08:00:00Z";

#[test]
fn la_saisie_la_plus_recente_connue_l_emporte() {
    let r = essai(&[
        val("v1", "2027-01-01", None, T1, "1"),
        val("v2", "2027-01-01", None, T2, "2"),
    ]);
    let d = date!(2027 - 02 - 01);
    assert_eq!(
        lit(&r, d, datetime!(2026-12-18 21:00 UTC)).expect("v1"),
        "v1"
    );
    assert_eq!(
        lit(&r, d, datetime!(2026-12-19 08:00 UTC)).expect("v2"),
        "v2"
    );
    assert_eq!(
        lit(&r, d, datetime!(2027-06-01 00:00 UTC)).expect("v2"),
        "v2"
    );
}

#[test]
fn rien_de_connu_avant_la_premiere_saisie() {
    let r = essai(&[val("v1", "2027-01-01", None, T1, "1")]);
    let e = lit(
        &r,
        date!(2027 - 02 - 01),
        datetime!(2026-12-18 19:59:59 UTC),
    )
    .expect_err("pas encore saisi");
    assert!(matches!(e, ErreurResolution::ValeurAbsente { .. }));
}

#[test]
fn l_effet_est_borne_inclusivement() {
    let r = essai(&[val("v1", "2027-01-01", Some("2027-01-31"), T1, "1")]);
    let c = datetime!(2026-12-19 00:00 UTC);
    assert!(lit(&r, date!(2026 - 12 - 31), c).is_err());
    assert_eq!(
        lit(&r, date!(2027 - 01 - 01), c).expect("début inclus"),
        "v1"
    );
    assert_eq!(
        lit(&r, date!(2027 - 01 - 31), c).expect("fin incluse"),
        "v1"
    );
    assert!(lit(&r, date!(2027 - 02 - 01), c).is_err());
}

#[test]
fn un_instant_exprime_dans_un_autre_fuseau_est_compare_en_instant() {
    let r = essai(&[val("v1", "2027-01-01", None, T1, "1")]);
    // 2026-12-18T21:00:00+01:00 = 20:00:00Z : la saisie est connue.
    assert_eq!(
        lit(&r, date!(2027 - 02 - 01), datetime!(2026-12-18 21:00 +1)).expect("connu"),
        "v1"
    );
    assert!(lit(&r, date!(2027 - 02 - 01), datetime!(2026-12-18 20:59 +1)).is_err());
}

#[test]
fn annulation_restaure_l_antecedent() {
    let r = essai(&[
        val("v1", "2027-01-01", None, T1, "1"),
        val("v2", "2027-01-01", None, T2, "2"),
        annulation("a1", "v2", "2026-12-20T08:00:00Z"),
    ]);
    let d = date!(2027 - 02 - 01);
    assert_eq!(
        lit(&r, d, datetime!(2026-12-19 12:00 UTC)).expect("v2 avant l'annulation"),
        "v2"
    );
    assert_eq!(
        lit(&r, d, datetime!(2026-12-20 08:00 UTC)).expect("antécédent"),
        "v1"
    );
}

#[test]
fn valeur_annulee_sans_antecedent_echec_ferme() {
    let r = essai(&[
        val("v1", "2027-01-01", None, T1, "1"),
        annulation("a1", "v1", T2),
    ]);
    let d = date!(2027 - 02 - 01);
    assert_eq!(
        lit(&r, d, datetime!(2026-12-18 21:00 UTC)).expect("avant l'annulation"),
        "v1"
    );
    let e = lit(&r, d, datetime!(2026-12-19 08:00 UTC)).expect_err("annulée");
    assert!(matches!(e, ErreurResolution::ValeurAnnulee { .. }), "{e}");
}

#[test]
fn annulation_d_une_valeur_hors_periode_n_est_pas_signalee() {
    let r = essai(&[
        val("v1", "2027-01-01", Some("2027-01-31"), T1, "1"),
        annulation("a1", "v1", T2),
    ]);
    let e = lit(&r, date!(2027 - 06 - 01), datetime!(2026-12-19 12:00 UTC)).expect_err("absente");
    assert!(matches!(e, ErreurResolution::ValeurAbsente { .. }), "{e}");
}

#[test]
fn deux_entrees_au_meme_saisi_le_sont_ambigues_dans_une_couche_en_base() {
    let r = ok(&[(
        "divers/essai.toml",
        entete(&Entete {
            portee: "tenant",
            ..ENTETE
        }),
    )]);
    let magasin = Magasin::nouveau(vec![
        (Portee::Tenant, entree("s1", "2027-01-01", None, T1, "1")),
        (Portee::Tenant, entree("s2", "2027-01-01", None, T1, "2")),
    ]);
    let e = r.resoudre(
        "essai",
        &sans_cle(),
        date!(2027 - 02 - 01),
        datetime!(2026-12-19 00:00 UTC),
        &magasin,
    );
    assert!(
        matches!(e, Err(ErreurResolution::LectureAmbigue { .. })),
        "{e:?}"
    );
}

#[test]
fn parametre_inconnu_et_cle_invalide() {
    let r = essai(&[val("v1", "2027-01-01", None, T1, "1")]);
    let c = datetime!(2026-12-19 00:00 UTC);
    let e = r.resoudre(
        "autre",
        &sans_cle(),
        date!(2027 - 02 - 01),
        c,
        &SansSurcharges,
    );
    assert!(matches!(e, Err(ErreurResolution::ParametreInconnu { .. })));
    let cle = Cle::nouvelle([("territoire", "metropole")]);
    let e = r.resoudre("essai", &cle, date!(2027 - 02 - 01), c, &SansSurcharges);
    assert!(matches!(e, Err(ErreurResolution::CleInvalide { .. })));
}

#[test]
fn statut_derive_dans_la_valeur_resolue() {
    let v = val("v1", "2027-01-01", None, T1, "1");
    let validation = "\n[[validation]]\nvaleur_id = \"v1\"\nrelu_par = \"agent:relecteur\"\nrelu_le = 2026-12-19\nprimaire = true\navis = \"conforme\"\n";
    let r = essai(&[v.clone(), validation.to_owned()]);
    let res = r.resoudre(
        "essai",
        &sans_cle(),
        date!(2027 - 02 - 01),
        datetime!(2026-12-19 00:00 UTC),
        &SansSurcharges,
    );
    assert_eq!(res.expect("résolu").statut(), Statut::Validee);
    let r = essai(&[v]);
    let res = r.resoudre(
        "essai",
        &sans_cle(),
        date!(2027 - 02 - 01),
        datetime!(2026-12-19 00:00 UTC),
        &SansSurcharges,
    );
    assert_eq!(res.expect("résolu").statut(), Statut::NonValidee);
}

// --- portées ---

/// Magasin de surcharges en mémoire, qui enregistre les portées interrogées.
struct Magasin {
    entrees: Vec<(Portee, Entree)>,
    appels: RefCell<Vec<Portee>>,
    panne: bool,
}

impl Magasin {
    fn nouveau(entrees: Vec<(Portee, Entree)>) -> Self {
        Self {
            entrees,
            appels: RefCell::default(),
            panne: false,
        }
    }
}

impl Surcharges for Magasin {
    fn entrees(&self, _identifiant: &str, portee: Portee) -> Result<Vec<Entree>, ErreurSurcharges> {
        self.appels.borrow_mut().push(portee);
        if self.panne {
            return Err(ErreurSurcharges {
                motif: "base indisponible".to_owned(),
            });
        }
        Ok(self
            .entrees
            .iter()
            .filter(|(p, _)| *p == portee)
            .map(|(_, e)| e.clone())
            .collect())
    }
}

fn instant(s: &str) -> OffsetDateTime {
    let (jour, heure) = s.trim_end_matches('Z').split_once('T').expect("horodatage");
    let mut j = jour.split('-').map(|x| x.parse::<i32>().expect("entier"));
    let mut h = heure.split(':').map(|x| x.parse::<u8>().expect("entier"));
    let date = Date::from_calendar_date(
        j.next().expect("année"),
        time::Month::try_from(u8::try_from(j.next().expect("mois")).expect("mois")).expect("mois"),
        u8::try_from(j.next().expect("jour")).expect("jour"),
    )
    .expect("date");
    date.with_hms(h.next().expect("h"), h.next().expect("m"), 0)
        .expect("heure")
        .assume_utc()
}

fn source() -> Source {
    Source {
        reference: "Surcharge de test".to_owned(),
        url: "https://exemple.invalid/".to_owned(),
        consulte_le: date!(2026 - 12 - 18),
    }
}

fn entree(id: &str, debut: &str, fin: Option<&str>, saisi: &str, v: &str) -> Entree {
    let jour = |s: &str| {
        let mut p = s.split('-').map(|x| x.parse::<i32>().expect("entier"));
        Date::from_calendar_date(
            p.next().expect("a"),
            time::Month::try_from(u8::try_from(p.next().expect("m")).expect("m")).expect("m"),
            u8::try_from(p.next().expect("j")).expect("j"),
        )
        .expect("date")
    };
    Entree::Valeur(Valeur {
        id: id.to_owned(),
        cle: sans_cle(),
        effet_debut: jour(debut),
        effet_fin: fin.map(jour),
        publie_le: date!(2026 - 11 - 28),
        saisi_le: instant(saisi),
        saisi_par: "agent:test".to_owned(),
        contenu: Contenu::Decimal(dec(v)),
        source: source(),
        validations: Vec::new(),
    })
}

fn param_national_surchargeable() -> Referentiel {
    ok(&[(
        "divers/essai.toml",
        entete(&Entete {
            surchargeable_par: "[\"tenant\"]",
            ..ENTETE
        }) + &val("n1", "2027-01-01", None, T1, "10"),
    )])
}

fn resolu(
    r: &Referentiel,
    m: &dyn Surcharges,
    d: Date,
) -> Result<(String, Portee), ErreurResolution> {
    r.resoudre("essai", &sans_cle(), d, datetime!(2026-12-25 00:00 UTC), m)
        .map(|v| (v.valeur.id, v.portee))
}

#[test]
fn la_surcharge_tenant_prime_sur_le_national() {
    let r = param_national_surchargeable();
    let m = Magasin::nouveau(vec![(
        Portee::Tenant,
        entree("t1", "2027-01-01", None, T2, "20"),
    )]);
    assert_eq!(
        resolu(&r, &m, date!(2027 - 02 - 01)).expect("tenant"),
        ("t1".to_owned(), Portee::Tenant)
    );
}

#[test]
fn sans_surcharge_lisible_on_retombe_sur_le_national() {
    let r = param_national_surchargeable();
    let m = Magasin::nouveau(vec![(
        Portee::Tenant,
        entree("t1", "2027-03-01", None, T2, "20"),
    )]);
    assert_eq!(
        resolu(&r, &m, date!(2027 - 02 - 01)).expect("national"),
        ("n1".to_owned(), Portee::National)
    );
    // Surcharge pas encore connue à C : même repli.
    let m = Magasin::nouveau(vec![(
        Portee::Tenant,
        entree("t1", "2027-01-01", None, "2027-01-01T00:00", "20"),
    )]);
    assert_eq!(
        resolu(&r, &m, date!(2027 - 02 - 01)).expect("national"),
        ("n1".to_owned(), Portee::National)
    );
}

#[test]
fn la_portee_prioritaire_prime_meme_si_une_portee_plus_basse_est_plus_recente() {
    let r = param_national_surchargeable();
    let m = Magasin::nouveau(vec![(
        Portee::Tenant,
        entree("t1", "2027-01-01", None, T1, "20"),
    )]);
    let plus_recent_national = ok(&[(
        "divers/essai.toml",
        entete(&Entete {
            surchargeable_par: "[\"tenant\"]",
            ..ENTETE
        }) + &val("n2", "2027-01-01", None, T3, "30"),
    )]);
    assert_eq!(
        resolu(&plus_recent_national, &m, date!(2027 - 02 - 01))
            .expect("tenant")
            .0,
        "t1"
    );
    assert_eq!(
        resolu(&r, &m, date!(2027 - 02 - 01)).expect("tenant").0,
        "t1"
    );
}

#[test]
fn une_portee_non_autorisee_est_refusee_et_jamais_interrogee() {
    let r = param_national_surchargeable();
    let m = Magasin::nouveau(vec![(
        Portee::Etablissement,
        entree("e1", "2027-01-01", None, T2, "99"),
    )]);
    assert_eq!(
        resolu(&r, &m, date!(2027 - 02 - 01)).expect("national").1,
        Portee::National
    );
    assert_eq!(*m.appels.borrow(), vec![Portee::Tenant]);
}

#[test]
fn une_annulation_de_surcharge_fait_retomber_sur_le_national() {
    let r = param_national_surchargeable();
    let ann = Entree::Annulation(Annulation {
        id: "a1".to_owned(),
        cible: "t1".to_owned(),
        saisi_le: instant(T3),
        saisi_par: "agent:test".to_owned(),
        source: source(),
    });
    let m = Magasin::nouveau(vec![
        (Portee::Tenant, entree("t1", "2027-01-01", None, T2, "20")),
        (Portee::Tenant, ann),
    ]);
    assert_eq!(
        resolu(&r, &m, date!(2027 - 02 - 01)).expect("national").1,
        Portee::National
    );
}

#[test]
fn portee_etablissement_prime_sur_tenant() {
    let r = ok(&[(
        "divers/essai.toml",
        entete(&Entete {
            portee: "tenant",
            surchargeable_par: "[\"etablissement\"]",
            ..ENTETE
        }),
    )]);
    let m = Magasin::nouveau(vec![
        (Portee::Tenant, entree("t1", "2027-01-01", None, T2, "20")),
        (
            Portee::Etablissement,
            entree("e1", "2027-01-01", None, T1, "30"),
        ),
    ]);
    assert_eq!(
        resolu(&r, &m, date!(2027 - 02 - 01))
            .expect("établissement")
            .1,
        Portee::Etablissement
    );
}

#[test]
fn parametre_de_portee_tenant_sans_valeur_en_base_echec_ferme() {
    let r = ok(&[(
        "divers/essai.toml",
        entete(&Entete {
            portee: "tenant",
            ..ENTETE
        }),
    )]);
    let e =
        resolu(&r, &SansSurcharges, date!(2027 - 02 - 01)).expect_err("pas de valeur par défaut");
    assert!(matches!(e, ErreurResolution::ValeurAbsente { .. }), "{e}");
}

#[test]
fn valeur_par_defaut_du_fichier_sous_la_surcharge_en_base() {
    let r = ok(&[(
        "divers/essai.toml",
        entete(&Entete {
            portee: "tenant",
            ..ENTETE
        }) + &val("d1", "2027-01-01", None, T3, "5"),
    )]);
    assert_eq!(
        resolu(&r, &SansSurcharges, date!(2027 - 02 - 01)).expect("défaut"),
        ("d1".to_owned(), Portee::Tenant)
    );
    // Une surcharge en base, même saisie avant la valeur par défaut, la prime.
    let m = Magasin::nouveau(vec![(
        Portee::Tenant,
        entree("t1", "2027-01-01", None, T1, "20"),
    )]);
    assert_eq!(
        resolu(&r, &m, date!(2027 - 02 - 01)).expect("surcharge").0,
        "t1"
    );
}

#[test]
fn panne_du_stockage_echec_ferme_sans_repli_sur_le_national() {
    let r = param_national_surchargeable();
    let mut m = Magasin::nouveau(Vec::new());
    m.panne = true;
    let e = resolu(&r, &m, date!(2027 - 02 - 01)).expect_err("panne");
    assert!(
        matches!(e, ErreurResolution::SurchargesIllisibles { .. }),
        "{e}"
    );
}

#[test]
fn valeur_de_type_incoherent_en_base_echec_ferme() {
    let r = param_national_surchargeable();
    let Entree::Valeur(mut v) = entree("t1", "2027-01-01", None, T2, "20") else {
        unreachable!()
    };
    v.contenu = Contenu::Texte("vingt".to_owned());
    let m = Magasin::nouveau(vec![(Portee::Tenant, Entree::Valeur(v))]);
    let e = resolu(&r, &m, date!(2027 - 02 - 01)).expect_err("type");
    assert!(matches!(e, ErreurResolution::TypeIncoherent { .. }), "{e}");
}

#[test]
fn nombre_de_plus_de_64_caracteres_en_base_echec_ferme() {
    let r = param_national_surchargeable();
    let grand = |n: usize| {
        let Entree::Valeur(mut v) = entree("t1", "2027-01-01", None, T2, "20") else {
            unreachable!()
        };
        v.contenu = Contenu::Decimal(Rationnel::from_integer(
            "9".repeat(n).parse().expect("entier"),
        ));
        Magasin::nouveau(vec![(Portee::Tenant, Entree::Valeur(v))])
    };
    assert_eq!(
        resolu(&r, &grand(64), date!(2027 - 02 - 01))
            .expect("64 caractères")
            .0,
        "t1"
    );
    let e = resolu(&r, &grand(65), date!(2027 - 02 - 01)).expect_err("65 caractères");
    assert!(matches!(e, ErreurResolution::NombreTropLong { .. }), "{e}");
}
