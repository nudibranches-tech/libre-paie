//! Outils communs aux tests du bulletin : référentiel des bulletins de référence, cas, mentions fictives.
#![allow(
    dead_code,
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use std::path::{Path, PathBuf};

use paie_moteur::{
    BulletinScelle, EntreesBulletin, ErreurCalcul, besoins, calculer, calculer_scelle,
    resoudre_instantane,
};
use paie_referentiel::time::{Date, Month, OffsetDateTime};
use paie_referentiel::{
    Cle, Contenu, Entree, ErreurSurcharges, Portee, Referentiel, Source, Surcharges, Valeur,
    instant_exact, rationnel,
};

/// Racine du dépôt.
pub(crate) fn racine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fichiers(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
    let mut entrees: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entrees.sort();
    for p in entrees {
        if p.is_dir() {
            fichiers(&p, base, out);
        } else if p.extension().is_some_and(|x| x == "toml") {
            let rel = p
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, std::fs::read(&p).unwrap()));
        }
    }
}

/// `referentiel/` complété par `tests/golden/referentiel-complement/` (voir son README) : un
/// fichier qui existe déjà reçoit seulement les entrées `[[valeur]]` du complément.
pub(crate) fn referentiel_golden() -> Referentiel {
    let r = racine();
    let mut base = Vec::new();
    fichiers(&r.join("referentiel"), &r.join("referentiel"), &mut base);
    let mut complement = Vec::new();
    let dir = r.join("tests/golden/referentiel-complement");
    fichiers(&dir, &dir, &mut complement);
    for (rel, octets) in complement {
        let texte = String::from_utf8(octets).unwrap();
        if let Some((_, existant)) = base.iter_mut().find(|(r, _)| *r == rel) {
            let debut = texte
                .find("[[valeur]]")
                .expect("complément sans [[valeur]]");
            existant.extend_from_slice(b"\n");
            existant.extend_from_slice(&texte.as_bytes()[debut..]);
        } else {
            base.push((rel, texte.into_bytes()));
        }
    }
    Referentiel::depuis_fichiers(&base).unwrap_or_else(|e| panic!("référentiel des tests : {e}"))
}

/// Surcharges du dossier fictif : le taux AT/MP notifié de l'établissement et les contrats de
/// protection sociale complémentaire du dossier.
#[derive(Debug, Clone)]
pub(crate) struct SurchargeAtMp(pub(crate) String);

/// Contrats de protection sociale complémentaire du dossier fictif des bulletins de référence
/// (`tests/golden/contrats-psc.toml`), fournis comme surcharges de portée tenant.
pub(crate) fn contrats_psc() -> paie_moteur::ContratsPsc {
    let chemin = racine().join("tests/golden/contrats-psc.toml");
    let texte = std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
    toml::from_str(&texte).unwrap_or_else(|e| panic!("{chemin:?} : {e}"))
}

impl Surcharges for SurchargeAtMp {
    fn entrees(&self, identifiant: &str, portee: Portee) -> Result<Vec<Entree>, ErreurSurcharges> {
        if portee == Portee::Tenant {
            return contrats_psc().entrees(identifiant, portee);
        }
        if identifiant != "at-mp-taux" || portee != Portee::Etablissement {
            return Ok(Vec::new());
        }
        let date = |a, m, j| Date::from_calendar_date(a, m, j).unwrap();
        Ok(vec![Entree::Valeur(Valeur {
            id: "etablissement-fictif-at-mp-0001".to_owned(),
            cle: Cle::default(),
            effet_debut: date(2020, Month::January, 1),
            effet_fin: None,
            publie_le: date(2020, Month::January, 1),
            saisi_le: instant_exact("2020-01-01T00:00:00Z").unwrap(),
            saisi_par: "test:etablissement-fictif".to_owned(),
            contenu: Contenu::Decimal(rationnel(&self.0).expect("taux AT/MP illisible")),
            source: Source {
                reference: "Notification fictive du taux AT/MP (établissement de test)".to_owned(),
                url: "https://exemple.invalid/".to_owned(),
                consulte_le: date(2026, Month::December, 19),
            },
            validations: Vec::new(),
        })])
    }
}

/// Résout puis calcule.
pub(crate) fn calcule(
    referentiel: &Referentiel,
    entrees: &EntreesBulletin,
    connu_a: OffsetDateTime,
    at_mp: &str,
) -> Result<paie_moteur::Bulletin, ErreurCalcul> {
    let inst = resoudre_instantane(
        referentiel,
        &besoins(entrees),
        entrees.date_fait_generateur,
        connu_a,
        &SurchargeAtMp(at_mp.to_owned()),
    )?;
    calculer(entrees, &inst)
}

/// Un cas de `tests/golden/cas/`.
#[derive(Clone)]
pub(crate) struct Cas {
    pub(crate) nom: String,
    pub(crate) entrees: EntreesBulletin,
    pub(crate) connu_a: OffsetDateTime,
    pub(crate) at_mp: String,
    pub(crate) attendu: toml::Table,
}

pub(crate) fn lire_cas(nom: &str) -> Cas {
    let chemin = racine()
        .join("tests/golden/cas")
        .join(format!("{nom}.toml"));
    let texte = std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
    let mut t: toml::Table = toml::from_str(&texte).unwrap_or_else(|e| panic!("{nom} : {e}"));
    let cas = t
        .remove("cas")
        .and_then(|v| v.as_table().cloned())
        .expect("[cas]");
    let entree = t.remove("entree").expect("[entree]");
    let entrees: EntreesBulletin = entree
        .try_into()
        .unwrap_or_else(|e| panic!("{nom} : entrée : {e}"));
    let attendu = t
        .remove("attendu")
        .and_then(|v| v.as_table().cloned())
        .expect("[attendu]");
    Cas {
        nom: nom.to_owned(),
        entrees,
        connu_a: instant_exact(cas["connu_a"].as_str().unwrap()).unwrap(),
        at_mp: cas["at_mp_taux"].as_str().unwrap().to_owned(),
        attendu,
    }
}

/// Liste des cas présents.
pub(crate) fn noms_des_cas() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(racine().join("tests/golden/cas"))
        .unwrap()
        .filter_map(|e| {
            let p = e.unwrap().path();
            (p.extension()? == "toml")
                .then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
        })
        .collect();
    v.sort();
    v
}

use paie_bulletin::{
    Classification, ConventionCollective, Employeur, EtablissementMentions, IdentiteSalarie,
    Mentions, PeriodeConge,
};
use paie_moteur::{Nombre, TempsTravail};

/// Mentions fictives : SIREN 999999980 et SIRET 99999998000017, absents de l'annuaire public
/// (preuve : `fixtures/dsn/synthetique/dsn_mensuelle_syntec_minimale.explication.md`, consulté le
/// 2026-12-18) ; aucune personne réelle.
pub(crate) fn mentions_pour(e: &EntreesBulletin) -> Mentions {
    let (debut, fin) = {
        let m = paie_referentiel::time::Month::try_from(e.periode.mois()).unwrap();
        let an = i32::from(e.periode.annee());
        (
            Date::from_calendar_date(an, m, 1).unwrap(),
            Date::from_calendar_date(an, m, m.length(an)).unwrap(),
        )
    };
    Mentions {
        employeur: Employeur {
            nom: "Société Exemple Alpha SAS (fictive)".to_owned(),
            adresse: vec!["1 rue de l'Exemple".to_owned(), "75001 Paris".to_owned()],
        },
        etablissement: EtablissementMentions {
            designation: None,
            siret: "99999998000017".to_owned(),
            code_activite: "6202A".to_owned(),
        },
        convention: e.dossier.idcc.as_ref().map(|idcc| ConventionCollective {
            intitule: "Convention collective nationale des bureaux d'études techniques (Syntec)"
                .to_owned(),
            idcc: idcc.clone(),
        }),
        salarie: IdentiteSalarie {
            nom: "EXEMPLE Alice (fictive)".to_owned(),
            matricule: Some("A-0007".to_owned()),
            emploi: "Ingénieure d'études".to_owned(),
            classification: e.dossier.idcc.as_ref().map(|_| Classification {
                position: "Position 2.1, coefficient 115".to_owned(),
            }),
        },
        date_paiement: fin,
        heures_taux_normal: match &e.contrat.temps_travail {
            TempsTravail::Heures {
                heures_mensuelles, ..
            } => Some(heures_mensuelles.clone()),
            TempsTravail::ForfaitJours { .. } => None,
        },
        conge: e.variables.conges_pris.as_ref().map(|_| PeriodeConge {
            du: debut,
            au: debut.saturating_add(paie_referentiel::time::Duration::days(4)),
        }),
    }
}

/// Nombre exact.
pub(crate) fn nb(s: &str) -> Nombre {
    Nombre(paie_referentiel::rationnel(s).unwrap())
}

/// Résout puis calcule, sortie scellée.
pub(crate) fn calcule_scelle(
    referentiel: &Referentiel,
    entrees: &EntreesBulletin,
    connu_a: OffsetDateTime,
    at_mp: &str,
) -> Result<BulletinScelle, ErreurCalcul> {
    let inst = resoudre_instantane(
        referentiel,
        &besoins(entrees),
        entrees.date_fait_generateur,
        connu_a,
        &SurchargeAtMp(at_mp.to_owned()),
    )?;
    calculer_scelle(entrees, &inst)
}

/// Calcule un cas et produit son bulletin clarifié.
pub(crate) fn bulletin_du_cas(nom: &str) -> (Cas, BulletinScelle, paie_bulletin::BulletinClarifie) {
    let cas = lire_cas(nom);
    let scelle = calcule_scelle(&referentiel_golden(), &cas.entrees, cas.connu_a, &cas.at_mp)
        .unwrap_or_else(|e| panic!("{nom} : {e}"));
    let b = paie_bulletin::produire(&scelle, &mentions_pour(&cas.entrees))
        .unwrap_or_else(|e| panic!("{nom} : {e}"));
    (cas, scelle, b)
}

/// Texte d'un PDF (flux non compressés) : chaînes littérales `(...)` ou hexadécimales `<...>` de
/// l'opérateur `Tj`, décodées en WinAnsi, une par ligne.
pub(crate) fn texte_pdf(pdf: &[u8]) -> String {
    fn winansi(b: u8) -> char {
        match b {
            0x80 => '€',
            0x95 => '•',
            0x97 => '—',
            b => char::from(b),
        }
    }
    let mut sortie = String::new();
    let mut i = 0;
    while i < pdf.len() {
        if pdf[i] == b'(' {
            let mut j = i + 1;
            let mut profondeur = 1;
            while j < pdf.len() {
                match pdf[j] {
                    b'\\' => {
                        j += 1;
                        sortie.push(winansi(pdf[j]));
                    }
                    b'(' => {
                        profondeur += 1;
                        sortie.push('(');
                    }
                    b')' => {
                        profondeur -= 1;
                        if profondeur == 0 {
                            break;
                        }
                        sortie.push(')');
                    }
                    b => sortie.push(winansi(b)),
                }
                j += 1;
            }
            sortie.push('\n');
            i = j;
        } else if pdf[i] == b'<' && pdf.get(i + 1).is_some_and(|c| c.is_ascii_hexdigit()) {
            let mut j = i + 1;
            let mut chiffres = Vec::new();
            while j < pdf.len() && pdf[j] != b'>' {
                chiffres.push(pdf[j]);
                j += 1;
            }
            for paire in chiffres.chunks(2) {
                let t = std::str::from_utf8(paire).unwrap();
                sortie.push(winansi(u8::from_str_radix(t, 16).unwrap()));
            }
            sortie.push('\n');
            i = j;
        }
        i += 1;
    }
    sortie
}
