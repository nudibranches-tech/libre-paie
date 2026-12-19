//! Instantané : immutabilité apparente, empreinte stable, rejeu.
#![allow(clippy::expect_used, clippy::panic)] // fonctions utilitaires de test hors des `#[test]`

mod common;

use common::*;
use paie_referentiel::time::macros::{date, datetime};
use paie_referentiel::{
    Cle, ErreurInstantane, Instantane, Referentiel, SansSurcharges, ValeurResolue,
};
use sha2::{Digest, Sha256};

fn r() -> Referentiel {
    let a = entete(&Entete {
        ident: "taux-a",
        ..ENTETE
    }) + &valeur(&Val {
        id: "a-1",
        val: "valeur = \"0.0450\"",
        ..VAL
    });
    let b = entete(&Entete {
        ident: "taux-b",
        dims: "[\"zone\"]",
        ..ENTETE
    }) + &valeur(&Val {
        id: "b-1",
        cle: "{ zone = \"z1\" }",
        saisi: "2026-12-18T20:00:00Z",
        ..VAL
    }) + &valeur(&Val {
        id: "b-2",
        cle: "{ zone = \"z1\" }",
        saisi: "2026-12-19T20:00:00Z",
        val: "valeur = \"0.02\"",
        ..VAL
    });
    ok(&[("divers/taux-a.toml", a), ("divers/taux-b.toml", b)])
}

fn resout(r: &Referentiel, id: &str, cle: &Cle, c: time::OffsetDateTime) -> ValeurResolue {
    r.resoudre(id, cle, date!(2027 - 02 - 01), c, &SansSurcharges)
        .expect("résolu")
}

fn zone() -> Cle {
    Cle::nouvelle([("zone", "z1")])
}

const CANONIQUE: &str = "libre-paie/instantane/v1\neffet=10:2027-02-01\nconnu=20:2026-12-20T00:00:00Z\nnombre=1:2\nparametre=6:taux-a\nportee=8:national\nunite=4:taux\nvaleur_id=3:a-1\nstatut=11:non_validee\ndecimal=5:9/200\nparametre=6:taux-b\ndimension=4:zone\ncle=2:z1\nportee=8:national\nunite=4:taux\nvaleur_id=3:b-2\nstatut=11:non_validee\ndecimal=4:1/50\n";

fn instantane(c: time::OffsetDateTime) -> Instantane {
    let r = r();
    let valeurs = vec![
        resout(&r, "taux-b", &zone(), c),
        resout(&r, "taux-a", &Cle::default(), c),
    ];
    Instantane::fige(date!(2027 - 02 - 01), c, valeurs).expect("instantané")
}

#[test]
fn forme_canonique_et_empreinte_stables() {
    let i = instantane(datetime!(2026-12-20 00:00 UTC));
    assert_eq!(i.forme_canonique(), CANONIQUE);
    // Empreinte attendue calculée indépendamment, sur le texte canonique ci-dessus.
    let attendu: [u8; 32] = Sha256::digest(CANONIQUE.as_bytes()).into();
    assert_eq!(i.empreinte().octets(), &attendu);
    assert_eq!(i.empreinte().to_string().len(), 64);
}

#[test]
fn l_ordre_d_entree_et_l_echelle_decimale_ne_changent_pas_l_empreinte() {
    let c = datetime!(2026-12-20 00:00 UTC);
    let r = r();
    let direct = Instantane::fige(
        date!(2027 - 02 - 01),
        c,
        vec![
            resout(&r, "taux-a", &Cle::default(), c),
            resout(&r, "taux-b", &zone(), c),
        ],
    )
    .expect("instantané");
    // « 0.0450 » dans le fichier, « 0.045 » canonique : même empreinte.
    assert_eq!(direct.empreinte(), instantane(c).empreinte());
}

#[test]
fn le_fuseau_de_connu_a_ne_change_pas_l_empreinte() {
    let utc = instantane(datetime!(2026-12-20 00:00 UTC));
    let paris = instantane(datetime!(2026-12-20 01:00 +1));
    assert_eq!(utc.empreinte(), paris.empreinte());
}

#[test]
fn rejeu_une_valeur_saisie_plus_tard_change_l_empreinte() {
    let avant = instantane(datetime!(2026-12-18 21:00 UTC));
    let apres = instantane(datetime!(2026-12-20 00:00 UTC));
    assert_ne!(avant.empreinte(), apres.empreinte());
    let ids = |i: &Instantane| {
        i.valeurs()
            .iter()
            .map(|v| v.valeur.id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&avant), ["a-1", "b-1"]);
    assert_eq!(ids(&apres), ["a-1", "b-2"]);
}

#[test]
fn un_doublon_est_refuse() {
    let c = datetime!(2026-12-20 00:00 UTC);
    let r = r();
    let v = resout(&r, "taux-a", &Cle::default(), c);
    let e = Instantane::fige(date!(2027 - 02 - 01), c, vec![v.clone(), v]).expect_err("doublon");
    assert!(matches!(e, ErreurInstantane::Doublon { .. }));
}

#[test]
fn des_dates_differentes_sont_refusees() {
    let c = datetime!(2026-12-20 00:00 UTC);
    let r = r();
    let v = resout(&r, "taux-a", &Cle::default(), c);
    let e = Instantane::fige(date!(2027 - 03 - 01), c, vec![v.clone()]).expect_err("date");
    assert!(matches!(e, ErreurInstantane::DatesDifferentes { .. }));
    let e = Instantane::fige(
        date!(2027 - 02 - 01),
        datetime!(2026-12-21 00:00 UTC),
        vec![v],
    )
    .expect_err("connu");
    assert!(matches!(e, ErreurInstantane::DatesDifferentes { .. }));
}

#[test]
fn trois_ecritures_d_une_meme_valeur_ont_la_meme_empreinte() {
    let c = datetime!(2026-12-20 00:00 UTC);
    let empreinte = |ecriture: &str| {
        let f = entete(&Entete {
            ident: "taux-a",
            ..ENTETE
        }) + &valeur(&Val {
            val: &format!("valeur = \"{ecriture}\""),
            ..VAL
        });
        let r = ok(&[("divers/taux-a.toml", f)]);
        let v = resout(&r, "taux-a", &Cle::default(), c);
        Instantane::fige(date!(2027 - 02 - 01), c, vec![v])
            .expect("instantané")
            .empreinte()
    };
    assert_eq!(empreinte("4075.00"), empreinte("4075"));
    assert_eq!(empreinte("4075"), empreinte("8150/2"));
    assert_ne!(empreinte("4075"), empreinte("4075/3"));
}

#[test]
fn deux_instants_de_la_meme_seconde_ont_la_meme_empreinte() {
    let a = instantane(datetime!(2026-12-20 00:00:00.1 UTC));
    let b = instantane(datetime!(2026-12-20 00:00:00.9 UTC));
    let c = instantane(datetime!(2026-12-20 00:00:01 UTC));
    assert_eq!(a.empreinte(), b.empreinte());
    assert_eq!(a.connu_a(), datetime!(2026-12-20 00:00:00 UTC));
    assert_ne!(a.empreinte(), c.empreinte());
    assert!(
        a.forme_canonique()
            .contains("connu=20:2026-12-20T00:00:00Z\n")
    );
}
