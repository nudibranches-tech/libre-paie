//! Outils communs aux tests : fabrique de fichiers TOML du référentiel.
#![allow(dead_code, clippy::expect_used, clippy::panic)] // utilisé par des fichiers de test différents ; helpers hors `#[test]`

use paie_referentiel::{ErreurChargement, Referentiel};

/// Source valide, à coller après une `[[valeur]]`.
pub(crate) const SOURCE: &str = "[valeur.source]\nreference = \"Source de test\"\nurl = \"https://exemple.invalid/\"\nconsulte_le = 2026-12-18\n";

pub(crate) struct Entete<'a> {
    pub(crate) ident: &'a str,
    pub(crate) type_: &'a str,
    pub(crate) unite: &'a str,
    pub(crate) dims: &'a str,
    pub(crate) portee: &'a str,
    pub(crate) extra: &'a str,
    pub(crate) surchargeable_par: &'a str,
}

pub(crate) const ENTETE: Entete<'static> = Entete {
    ident: "essai",
    type_: "decimal",
    unite: "taux",
    dims: "[]",
    portee: "national",
    extra: "",
    surchargeable_par: "[]",
};

pub(crate) fn entete(e: &Entete<'_>) -> String {
    format!(
        "identifiant = \"{}\"\nlibelle = \"Paramètre de test\"\ntype = \"{}\"\nunite = \"{}\"\n{}portee = \"{}\"\nsurchargeable_par = {}\ndimensions = {}\n",
        e.ident, e.type_, e.unite, e.extra, e.portee, e.surchargeable_par, e.dims
    )
}

pub(crate) fn entete_simple() -> String {
    entete(&ENTETE)
}

pub(crate) struct Val<'a> {
    pub(crate) id: &'a str,
    pub(crate) cle: &'a str,
    pub(crate) debut: &'a str,
    pub(crate) fin: Option<&'a str>,
    pub(crate) saisi: &'a str,
    pub(crate) val: &'a str,
    pub(crate) par: &'a str,
}

pub(crate) const VAL: Val<'static> = Val {
    id: "essai-0001",
    cle: "{}",
    debut: "2027-01-01",
    fin: None,
    saisi: "2026-12-18T20:00:00Z",
    val: "valeur = \"0.069\"",
    par: "agent:test",
};

pub(crate) fn valeur(v: &Val<'_>) -> String {
    let fin = v
        .fin
        .map(|f| format!("effet_fin = {f}\n"))
        .unwrap_or_default();
    format!(
        "\n[[valeur]]\nid = \"{}\"\ncle = {}\neffet_debut = {}\n{fin}publie_le = 2026-11-28\nsaisi_le = {}\nsaisi_par = \"{}\"\n{}\n{SOURCE}",
        v.id, v.cle, v.debut, v.saisi, v.par, v.val
    )
}

pub(crate) fn valeur_simple() -> String {
    valeur(&VAL)
}

/// Fichier minimal valide.
pub(crate) fn bon() -> String {
    entete_simple() + &valeur_simple()
}

pub(crate) fn charge(fichiers: &[(&str, String)]) -> Result<Referentiel, Vec<String>> {
    let bruts: Vec<(String, Vec<u8>)> = fichiers
        .iter()
        .map(|(rel, c)| ((*rel).to_owned(), c.clone().into_bytes()))
        .collect();
    match Referentiel::depuis_fichiers(&bruts) {
        Ok(r) => Ok(r),
        Err(ErreurChargement::Invalide { erreurs }) => Err(erreurs),
        Err(e) => Err(vec![e.to_string()]),
    }
}

pub(crate) fn ok(fichiers: &[(&str, String)]) -> Referentiel {
    match charge(fichiers) {
        Ok(r) => r,
        Err(e) => panic!("erreurs inattendues : {e:?}"),
    }
}

pub(crate) fn ko(fichiers: &[(&str, String)], fragment: &str) {
    match charge(fichiers) {
        Ok(_) => panic!("{fragment:?} attendu, mais le référentiel est accepté"),
        Err(e) => assert!(
            e.iter().any(|m| m.contains(fragment)),
            "{fragment:?} absent de {e:?}"
        ),
    }
}
