//! Données de démonstration : `demo/cabinet.toml` (identités fictives) et les entrées des bulletins
//! de référence de `tests/golden/cas/`, incluses à la compilation. Aucune donnée réelle.
//!
//! Le référentiel de démonstration est `referentiel/` complété par
//! `tests/golden/referentiel-complement/` (même fusion que le harnais des bulletins de référence) :
//! toutes ses valeurs sont `non_validee`, donc aucun bulletin de démonstration n'est émissible.

use std::path::Path;

use paie_moteur::EntreesBulletin;
use paie_referentiel::time::Date;
use paie_referentiel::time::format_description::well_known::Iso8601;
use paie_referentiel::{Referentiel, instant_exact};
use paie_types::{CabinetId, Periode};
use serde::Deserialize;
use snafu::Snafu;

use std::collections::{BTreeMap, BTreeSet};

use paie_conges::demande::{Role, TypeConge};
use paie_conges::{
    ConfigConges, Exercice, JourMois, JourSemaine, PeriodeConge, PolitiqueSolde, UniteJours,
};
use paie_dsn::generateur::{
    ContactEntree, EmetteurEntree, EntrepriseEntree, EnvoiEntree, EtablissementEntree,
    OrganismeEntree, SalarieEntree,
};

use super::conges::{self, Acte, Decision};
use super::depot::{
    Cabinet, CompteConges, Cycle, Dossier, Etablissement, EtablissementDsn, NatureDeclaration,
    ParametrageConges, ParametresDsn, Salarie,
};
use super::format;
use super::memoire::DonneesCabinet;

/// Identifiant du cabinet de démonstration.
pub(crate) const CABINET_DEMO: CabinetId = CabinetId::depuis_octets([0x0d; 16]);

const CABINET: &str = include_str!("../../demo/cabinet.toml");

/// Contrats de protection sociale complémentaire fictifs des bulletins de référence, repris pour
/// chaque dossier de démonstration.
const CONTRATS_PSC: &str = include_str!("../../../../tests/golden/contrats-psc.toml");

const DSN: &str = include_str!("../../demo/dsn.toml");

const CONGES: &str = include_str!("../../demo/conges.toml");

/// Bulletins de référence utilisables par la démonstration.
const CAS: &[(&str, &str)] = &[
    (
        "01-cadre-forfait-jours-au-dessus-du-plafond",
        include_str!(
            "../../../../tests/golden/cas/01-cadre-forfait-jours-au-dessus-du-plafond.toml"
        ),
    ),
    (
        "02-etam-35h-au-smic",
        include_str!("../../../../tests/golden/cas/02-etam-35h-au-smic.toml"),
    ),
    (
        "03-entree-en-cours-de-mois",
        include_str!("../../../../tests/golden/cas/03-entree-en-cours-de-mois.toml"),
    ),
    (
        "04-temps-partiel",
        include_str!("../../../../tests/golden/cas/04-temps-partiel.toml"),
    ),
    (
        "05-arret-maladie-maintien-syntec",
        include_str!("../../../../tests/golden/cas/05-arret-maladie-maintien-syntec.toml"),
    ),
    (
        "06-heures-supplementaires",
        include_str!("../../../../tests/golden/cas/06-heures-supplementaires.toml"),
    ),
    (
        "07-conges-dixieme",
        include_str!("../../../../tests/golden/cas/07-conges-dixieme.toml"),
    ),
    (
        "08-conges-maintien",
        include_str!("../../../../tests/golden/cas/08-conges-maintien.toml"),
    ),
    (
        "09-sortie-solde-conges",
        include_str!("../../../../tests/golden/cas/09-sortie-solde-conges.toml"),
    ),
    (
        "10-cadre-au-dessus-de-4-plafonds",
        include_str!("../../../../tests/golden/cas/10-cadre-au-dessus-de-4-plafonds.toml"),
    ),
    (
        "11-janvier-2027-echec-ferme",
        include_str!("../../../../tests/golden/cas/11-janvier-2027-echec-ferme.toml"),
    ),
];

/// Complément de référentiel des bulletins de référence (chemin relatif à `referentiel/`).
const COMPLEMENT: &[(&str, &str)] = &[
    (
        "retraite/apec-employeur.toml",
        include_str!(
            "../../../../tests/golden/referentiel-complement/retraite/apec-employeur.toml"
        ),
    ),
    (
        "retraite/apec-limite-pass.toml",
        include_str!(
            "../../../../tests/golden/referentiel-complement/retraite/apec-limite-pass.toml"
        ),
    ),
    (
        "retraite/apec-salarie.toml",
        include_str!("../../../../tests/golden/referentiel-complement/retraite/apec-salarie.toml"),
    ),
];

/// Erreur de chargement de la démonstration : le serveur refuse de démarrer.
#[derive(Debug, Snafu)]
#[snafu(display("données de démonstration : {message}"))]
pub(crate) struct ErreurDemo {
    message: String,
}

fn erreur(message: impl Into<String>) -> ErreurDemo {
    ErreurDemo {
        message: message.into(),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fichier {
    cabinet: FichierCabinet,
    dossier: Vec<FichierDossier>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierCabinet {
    nom: String,
    gestionnaire: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierDossier {
    code: String,
    raison_sociale: String,
    siren: String,
    adresse: Vec<String>,
    convention: String,
    periode: String,
    calcul_lance: bool,
    etablissement: Vec<FichierEtablissement>,
    salarie: Vec<FichierSalarie>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierEtablissement {
    code: String,
    nom: String,
    siret: String,
    naf: String,
    commune: String,
    at_mp: Option<String>,
    at_mp_source: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierSalarie {
    code: String,
    nom: String,
    matricule: String,
    emploi: String,
    classification: Option<String>,
    etablissement: String,
    cas: String,
    conge: Option<[String; 2]>,
    #[serde(default = "vrai")]
    variables_confirmees: bool,
    /// Les congés payés du mois viennent du journal de congés (`conges.toml`) et non des entrées
    /// du cas : `conges_pris` du cas est retiré, le serveur le reprend du congé validé.
    #[serde(default)]
    conges_du_journal: bool,
}

fn vrai() -> bool {
    true
}

/// Nom du gestionnaire fictif de la démonstration.
pub(crate) fn gestionnaire_demo() -> Result<String, ErreurDemo> {
    let f: Fichier = toml::from_str(CABINET).map_err(|e| erreur(e.to_string()))?;
    Ok(f.cabinet.gestionnaire)
}

/// Codes des dossiers de la démonstration.
pub(crate) fn codes_dossiers_demo() -> Result<Vec<String>, ErreurDemo> {
    let f: Fichier = toml::from_str(CABINET).map_err(|e| erreur(e.to_string()))?;
    Ok(f.dossier.into_iter().map(|d| d.code).collect())
}

fn date(texte: &str) -> Result<Date, ErreurDemo> {
    Date::parse(texte, &Iso8601::DATE).map_err(|e| erreur(format!("date {texte} : {e}")))
}

fn periode(texte: &str) -> Result<Periode, ErreurDemo> {
    let (a, m) = texte
        .split_once('-')
        .ok_or_else(|| erreur(format!("période {texte}")))?;
    let a: u16 = a.parse().map_err(|_| erreur(format!("période {texte}")))?;
    let m: u8 = m.parse().map_err(|_| erreur(format!("période {texte}")))?;
    Periode::new(a, m).map_err(|e| erreur(format!("période {texte} : {e}")))
}

/// Entrées et instant de connaissance d'un bulletin de référence.
pub(crate) fn lire_cas(
    nom: &str,
) -> Result<(EntreesBulletin, paie_referentiel::time::OffsetDateTime), ErreurDemo> {
    let texte = CAS
        .iter()
        .find(|(n, _)| *n == nom)
        .map(|(_, t)| *t)
        .ok_or_else(|| erreur(format!("cas inconnu : {nom}")))?;
    let mut t: toml::Table = toml::from_str(texte).map_err(|e| erreur(format!("{nom} : {e}")))?;
    let connu_a = t
        .get("cas")
        .and_then(|c| c.get("connu_a"))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| erreur(format!("{nom} : [cas] connu_a")))?;
    let connu_a = instant_exact(connu_a).map_err(|e| erreur(format!("{nom} : {e}")))?;
    let entree = t
        .remove("entree")
        .ok_or_else(|| erreur(format!("{nom} : [entree]")))?;
    let entrees: EntreesBulletin = entree
        .try_into()
        .map_err(|e| erreur(format!("{nom} : entrée : {e}")))?;
    Ok((entrees, connu_a))
}

/// Le cabinet de démonstration : dossiers, données déclaratives DSN, congés. Les acquisitions
/// de congés sont calculées par `paie-conges` avec les paramètres de `referentiel`.
pub(crate) fn cabinet_demo(referentiel: &Referentiel) -> Result<DonneesCabinet, ErreurDemo> {
    let f: Fichier = toml::from_str(CABINET).map_err(|e| erreur(e.to_string()))?;
    let mut dossiers = Vec::new();
    for d in f.dossier {
        let periode_dossier = periode(&d.periode)?;
        let etablissements: Vec<Etablissement> = d
            .etablissement
            .into_iter()
            .map(|e| Etablissement {
                code: e.code,
                nom: e.nom,
                siret: e.siret,
                naf: e.naf,
                commune: e.commune,
                at_mp: e.at_mp,
                at_mp_source: e.at_mp_source,
                paie: None,
            })
            .collect();
        let mut salaries = Vec::new();
        for s in d.salarie {
            if !etablissements.iter().any(|e| e.code == s.etablissement) {
                return Err(erreur(format!(
                    "{} : établissement inconnu {}",
                    s.code, s.etablissement
                )));
            }
            let (mut entrees, connu_a) = lire_cas(&s.cas)?;
            if s.conges_du_journal {
                if s.conge.is_some() || entrees.variables.conges_pris.is_none() {
                    return Err(erreur(format!(
                        "{} : conges_du_journal exige un cas avec congés payés et aucune mention `conge`",
                        s.code
                    )));
                }
                entrees.variables.conges_pris = None;
            }
            if entrees.periode != periode_dossier {
                return Err(erreur(format!(
                    "{} : le cas {} n'est pas de la période du dossier {}",
                    s.code, s.cas, d.code
                )));
            }
            let conge = match s.conge {
                Some([du, au]) => Some((date(&du)?, date(&au)?)),
                None => None,
            };
            salaries.push(Salarie {
                code: s.code,
                nom: s.nom,
                matricule: s.matricule,
                emploi: s.emploi,
                classification: s.classification,
                etablissement: s.etablissement,
                entrees,
                connu_a,
                conge,
                variables_confirmees: s.variables_confirmees,
                cas_reference: Some(s.cas),
                saisie: None,
            });
        }
        dossiers.push((
            Dossier {
                code: d.code,
                raison_sociale: d.raison_sociale,
                siren: d.siren,
                adresse: d.adresse,
                convention: d.convention,
                periode: periode_dossier,
                cycle: if d.calcul_lance {
                    Cycle::Calcule
                } else {
                    Cycle::Saisie
                },
                etablissements,
                paie: None,
                contrats_psc: Some(
                    toml::from_str(CONTRATS_PSC)
                        .map_err(|e| erreur(format!("contrats de protection sociale : {e}")))?,
                ),
            },
            salaries,
        ));
    }
    let dsn = dsn_demo()?;
    let (conges, comptes) = conges_demo(&dossiers, referentiel)?;
    Ok(DonneesCabinet {
        cabinet: Cabinet {
            id: CABINET_DEMO,
            nom: f.cabinet.nom,
        },
        dossiers,
        dsn,
        conges,
        comptes,
        clotures: BTreeMap::new(),
        identites: BTreeMap::new(),
        declaratifs: BTreeMap::new(),
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierDsn {
    dossier: Vec<FichierDsnDossier>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierDsnDossier {
    code: String,
    envoi: EnvoiEntree,
    emetteur: EmetteurEntree,
    contact: ContactEntree,
    declaration: NatureDeclaration,
    entreprise: EntrepriseEntree,
    etablissement: Vec<FichierDsnEtablissement>,
    salarie: Vec<FichierDsnSalarie>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierDsnEtablissement {
    code: String,
    entree: EtablissementEntree,
    urssaf: OrganismeEntree,
    retraite_complementaire: Option<OrganismeEntree>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierDsnSalarie {
    code: String,
    dsn: SalarieEntree,
}

/// Données déclaratives DSN de la démonstration (`demo/dsn.toml`).
fn dsn_demo() -> Result<BTreeMap<String, ParametresDsn>, ErreurDemo> {
    let f: FichierDsn = toml::from_str(DSN).map_err(|e| erreur(format!("dsn.toml : {e}")))?;
    Ok(f.dossier
        .into_iter()
        .map(|d| {
            (
                d.code,
                ParametresDsn {
                    envoi: d.envoi,
                    emetteur: d.emetteur,
                    contact: d.contact,
                    declaration: d.declaration,
                    entreprise: d.entreprise,
                    etablissements: d
                        .etablissement
                        .into_iter()
                        .map(|e| {
                            (
                                e.code,
                                EtablissementDsn {
                                    entree: e.entree,
                                    urssaf: e.urssaf,
                                    retraite_complementaire: e.retraite_complementaire,
                                },
                            )
                        })
                        .collect(),
                    salaries: d.salarie.into_iter().map(|s| (s.code, s.dsn)).collect(),
                },
            )
        })
        .collect())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierConges {
    referentiel_connu_a: String,
    dossier: Vec<FichierCongesDossier>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierCongesDossier {
    code: String,
    unite: UniteJours,
    politique_solde: PolitiqueSolde,
    debut_periode_reference: String,
    convention_syntec: bool,
    annees_calendrier: Vec<i32>,
    feries_chomes: Vec<String>,
    salarie: Vec<FichierCongesSalarie>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierCongesSalarie {
    code: String,
    reprise_exercice: Option<FichierRepriseExercice>,
    date_anciennete: Option<String>,
    acquis_du: Option<String>,
    acquis_au: Option<String>,
    #[serde(default)]
    demande: Vec<FichierDemande>,
}

/// Reprise complète d'un exercice d'un ancien logiciel : jours et rémunérations de référence.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierRepriseExercice {
    exercice: i32,
    droit: String,
    supplementaires: String,
    pris: String,
    mois: String,
    jusqu_a: String,
    remuneration: String,
    arrets_non_professionnels: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierDemande {
    #[serde(rename = "type")]
    type_conge: String,
    du: String,
    au: String,
    #[serde(default)]
    demi_debut: bool,
    #[serde(default)]
    demi_fin: bool,
    gestes: Vec<FichierGeste>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierGeste {
    le: String,
    geste: String,
    motif: Option<String>,
}

/// Utilisateurs fictifs qui ont fait les gestes rejoués de la démonstration.
const AUTEUR_GESTIONNAIRE: &str = "demo-gestionnaire";
const AUTEUR_EMPLOYEUR: &str = "demo-employeur";

fn config_demo(d: &FichierCongesDossier) -> Result<ConfigConges, ErreurDemo> {
    let (m, j) = d
        .debut_periode_reference
        .split_once('-')
        .ok_or_else(|| erreur(format!("{} : debut_periode_reference", d.code)))?;
    let debut = JourMois::new(
        m.parse().map_err(|_| erreur("mois de début"))?,
        j.parse().map_err(|_| erreur("jour de début"))?,
    )
    .map_err(|e| erreur(e.to_string()))?;
    let jours_decomptes = match d.unite {
        UniteJours::Ouvres => vec![
            JourSemaine::Lundi,
            JourSemaine::Mardi,
            JourSemaine::Mercredi,
            JourSemaine::Jeudi,
            JourSemaine::Vendredi,
        ],
        UniteJours::Ouvrables => vec![
            JourSemaine::Lundi,
            JourSemaine::Mardi,
            JourSemaine::Mercredi,
            JourSemaine::Jeudi,
            JourSemaine::Vendredi,
            JourSemaine::Samedi,
        ],
    };
    if d.unite == UniteJours::Ouvres && !d.convention_syntec {
        return Err(erreur(format!(
            "{} : jours ouvrés hors Syntec sans équivalence du dossier",
            d.code
        )));
    }
    Ok(ConfigConges {
        unite: d.unite,
        politique_solde: d.politique_solde,
        debut_periode_reference: debut,
        convention_syntec: d.convention_syntec,
        jours_decomptes,
        ratio_ouvres: None,
        stipulation_fractionnement: false,
    })
}

fn type_conge(t: &str) -> Result<TypeConge, ErreurDemo> {
    match t {
        "conges_payes" => Ok(TypeConge::CongesPayes),
        "conge_sans_solde" => Ok(TypeConge::CongeSansSolde),
        "evenement_familial" => Ok(TypeConge::EvenementFamilial),
        autre => Err(erreur(format!("type de congé inconnu : {autre}"))),
    }
}

/// Mois de `du` à `au` inclus.
fn mois_entre(du: Periode, au: Periode) -> Result<Vec<Periode>, ErreurDemo> {
    let mut v = Vec::new();
    let mut p = du;
    while p <= au {
        v.push(p);
        p = p.suivante().map_err(|e| erreur(e.to_string()))?;
    }
    Ok(v)
}

/// Rejoue l'historique d'un salarié : reprise, acquisitions mensuelles, demandes (chacune par la
/// machine à états de `paie-conges`, à sa date).
fn compte_demo(
    s: &FichierCongesSalarie,
    p: &ParametrageConges,
    sal: &Salarie,
    referentiel: &Referentiel,
    connu_a: paie_referentiel::time::OffsetDateTime,
) -> Result<CompteConges, ErreurDemo> {
    let mut compte = conges::compte_vide(p);
    compte.date_anciennete = s.date_anciennete.as_deref().map(date).transpose()?;
    if let Some(r) = &s.reprise_exercice {
        compte = reprise_demo(
            &compte,
            p,
            r,
            referentiel,
            connu_a,
            (sal.entrees.periode, sal.entrees.contrat.date_debut),
        )
            .map_err(|e| erreur(format!("{} : reprise : {e}", s.code)))?;
    }
    let premier = |x: &Option<String>| x.as_deref().map(periode).transpose();
    let (du, au) = (premier(&s.acquis_du)?, premier(&s.acquis_au)?);
    if let (Some(du), Some(au)) = (du, au) {
        let contrat = &sal.entrees.contrat;
        for mois in mois_entre(du, au)? {
            // Une donnée de démonstration qui acquiert hors du contrat est une erreur de données :
            // le démarrage échoue (au lieu d'un compteur incomplet sans explication).
            if paie_conges::mois_hors_contrat(mois, contrat.date_debut, contrat.date_fin)
                .map_err(|e| erreur(e.to_string()))?
            {
                return Err(erreur(format!(
                    "{} : acquisition de {mois} hors du contrat (entrée le {}) : L. 3141-3",
                    s.code,
                    format::date(contrat.date_debut)
                )));
            }
            conges::acquerir_mois_entier(&mut compte, p, referentiel, connu_a, mois, contrat);
        }
    }
    for dem in &s.demande {
        let periode_conge = PeriodeConge {
            debut: date(&dem.du)?,
            fin: date(&dem.au)?,
            demi_debut: dem.demi_debut,
            demi_fin: dem.demi_fin,
        };
        let t = type_conge(&dem.type_conge)?;
        for g in &dem.gestes {
            let le = date(&g.le)?;
            let acte = |role, utilisateur: &str| Acte {
                date: le,
                utilisateur: utilisateur.to_owned(),
                role,
            };
            let motif = || g.motif.clone().unwrap_or_default();
            let id = compte.demandes.iter().map(|d| d.demande.id).max();
            let resultat = match (g.geste.as_str(), id) {
                ("saisie", _) => conges::soumettre(
                    &compte,
                    p,
                    t,
                    periode_conge,
                    &acte(Role::Gestionnaire, AUTEUR_GESTIONNAIRE),
                ),
                (geste, Some(id)) => {
                    let (decision, role, qui) = match geste {
                        "valider_employeur" => {
                            (Decision::ValiderEmployeur, Role::Manager, AUTEUR_EMPLOYEUR)
                        }
                        "refuser_employeur" => (
                            Decision::RefuserEmployeur { motif: motif() },
                            Role::Manager,
                            AUTEUR_EMPLOYEUR,
                        ),
                        "valider_gestionnaire" => (
                            Decision::ValiderGestionnaire,
                            Role::Gestionnaire,
                            AUTEUR_GESTIONNAIRE,
                        ),
                        "refuser_gestionnaire" => (
                            Decision::RefuserGestionnaire { motif: motif() },
                            Role::Gestionnaire,
                            AUTEUR_GESTIONNAIRE,
                        ),
                        "annuler" => (Decision::Annuler, Role::Gestionnaire, AUTEUR_GESTIONNAIRE),
                        autre => return Err(erreur(format!("geste inconnu : {autre}"))),
                    };
                    conges::decider(&compte, p, id, &decision, &acte(role, qui))
                }
                (geste, None) => return Err(erreur(format!("{geste} avant toute saisie"))),
            };
            compte = resultat.map_err(|e| erreur(format!("{} : {} : {e}", s.code, g.geste)))?;
        }
    }
    Ok(compte)
}

/// Reprise d'une période de référence de la démonstration, par **la même validation que le
/// formulaire de l'écran 09** (`conges::reprendre_exercice`) : une donnée de démonstration qui ne
/// passerait pas la saisie fait échouer le démarrage.
fn reprise_demo(
    compte: &CompteConges,
    p: &ParametrageConges,
    r: &FichierRepriseExercice,
    referentiel: &Referentiel,
    connu_a: paie_referentiel::time::OffsetDateTime,
    (periode_en_cours, entree): (Periode, paie_referentiel::time::Date),
) -> Result<CompteConges, ErreurDemo> {
    let nombre =
        |x: &str| paie_referentiel::rationnel(x).ok_or_else(|| erreur(format!("nombre {x}")));
    let montant = |x: &str| {
        x.parse::<paie_types::Montant>()
            .map_err(|e| erreur(format!("montant {x} : {e}")))
    };
    let jusqu_a = periode(&r.jusqu_a)?;
    let saisie = conges::SaisieReprise {
        exercice: Exercice(r.exercice),
        droit: nombre(&r.droit)?,
        supplementaires: nombre(&r.supplementaires)?,
        pris: nombre(&r.pris)?,
        mois_acquis: nombre(&r.mois)?,
        jusqu_a,
        remuneration: montant(&r.remuneration)?,
        arrets_non_professionnels: montant(&r.arrets_non_professionnels)?,
        motif: "reprise de l'ancien logiciel (démonstration)".to_owned(),
    };
    let params = conges::parametres_du_mois(referentiel, connu_a, jusqu_a).map_err(erreur)?;
    let acte = Acte {
        date: p
            .config
            .debut_exercice(saisie.exercice)
            .map_err(|e| erreur(e.to_string()))?,
        utilisateur: AUTEUR_GESTIONNAIRE.to_owned(),
        role: Role::Gestionnaire,
    };
    conges::reprendre_exercice(compte, p, &params, periode_en_cours, entree, &saisie, &acte)
        .map_err(|e| erreur(e.to_string()))
}

type Comptes = BTreeMap<(String, String), CompteConges>;

/// Paramétrage et comptes de congés de la démonstration (`demo/conges.toml`).
fn conges_demo(
    dossiers: &[(Dossier, Vec<Salarie>)],
    referentiel: &Referentiel,
) -> Result<(BTreeMap<String, ParametrageConges>, Comptes), ErreurDemo> {
    let f: FichierConges =
        toml::from_str(CONGES).map_err(|e| erreur(format!("conges.toml : {e}")))?;
    let connu_a = instant_exact(&f.referentiel_connu_a)
        .map_err(|e| erreur(format!("conges.toml : referentiel_connu_a : {e}")))?;
    let mut parametrages = BTreeMap::new();
    let mut comptes = BTreeMap::new();
    for d in f.dossier {
        let (_, salaries) = dossiers
            .iter()
            .find(|(x, _)| x.code == d.code)
            .ok_or_else(|| erreur(format!("conges.toml : dossier inconnu {}", d.code)))?;
        let feries: BTreeSet<_> = d
            .feries_chomes
            .iter()
            .map(|x| date(x))
            .collect::<Result<_, _>>()?;
        let annees: BTreeSet<i32> = d.annees_calendrier.iter().copied().collect();
        if feries.iter().any(|j| !annees.contains(&j.year())) {
            return Err(erreur(format!(
                "{} : férié hors des années déclarées",
                d.code
            )));
        }
        let p = ParametrageConges {
            config: config_demo(&d)?,
            annees_calendrier: annees,
            feries_chomes: feries,
        };
        for s in &d.salarie {
            let sal = salaries
                .iter()
                .find(|x| x.code == s.code)
                .ok_or_else(|| erreur(format!("conges.toml : salarié inconnu {}", s.code)))?;
            let compte = compte_demo(s, &p, sal, referentiel, connu_a)?;
            comptes.insert((d.code.clone(), s.code.clone()), compte);
        }
        parametrages.insert(d.code, p);
    }
    Ok((parametrages, comptes))
}

fn fichiers(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), ErreurDemo> {
    let lecture = std::fs::read_dir(dir).map_err(|e| erreur(format!("{}: {e}", dir.display())))?;
    let mut chemins = Vec::new();
    for e in lecture {
        chemins.push(e.map_err(|e| erreur(e.to_string()))?.path());
    }
    chemins.sort();
    for p in chemins {
        if p.is_dir() {
            fichiers(&p, base, out)?;
        } else if p.extension().is_some_and(|x| x == "toml") {
            let rel = p
                .strip_prefix(base)
                .map_err(|e| erreur(e.to_string()))?
                .to_string_lossy()
                .replace('\\', "/");
            let octets = std::fs::read(&p).map_err(|e| erreur(format!("{}: {e}", p.display())))?;
            out.push((rel, octets));
        }
    }
    Ok(())
}

/// `racine` (le référentiel) complété par le complément des bulletins de référence : un fichier
/// qui existe déjà reçoit seulement les entrées `[[valeur]]` du complément.
pub(crate) fn referentiel_demo(racine: &Path) -> Result<Referentiel, ErreurDemo> {
    let mut base = Vec::new();
    fichiers(racine, racine, &mut base)?;
    for (rel, texte) in COMPLEMENT {
        if let Some((_, existant)) = base.iter_mut().find(|(r, _)| r == rel) {
            let debut = texte
                .find("[[valeur]]")
                .ok_or_else(|| erreur(format!("complément sans [[valeur]] : {rel}")))?;
            let suite = texte
                .get(debut..)
                .ok_or_else(|| erreur(format!("complément illisible : {rel}")))?;
            existant.extend_from_slice(b"\n");
            existant.extend_from_slice(suite.as_bytes());
        } else {
            base.push(((*rel).to_owned(), texte.as_bytes().to_vec()));
        }
    }
    Referentiel::depuis_fichiers(&base).map_err(|e| erreur(format!("référentiel : {e}")))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::serveur::tests::calculateur;

    /// La démonstration se charge entièrement : chaque reprise passe la validation du formulaire.
    #[test]
    fn demo_chargee_par_la_validation_du_formulaire() {
        let c = cabinet_demo(calculateur().referentiel()).unwrap();
        let repris = c
            .comptes
            .values()
            .filter(|x| !x.remunerations.is_empty())
            .count();
        assert!(repris >= 9, "{repris} comptes repris");
    }

    /// L. 3141-3 (LEGIARTI000033020826, DILA LEGI, consulté le 19/12/2026) : « par mois de
    /// travail effectif chez le même employeur ». Aucun compte de la démonstration ne porte
    /// d'acquisition pour un mois antérieur à l'entrée ou postérieur à la sortie du contrat de son
    /// salarié ; DÉMO Daniel, entré le 01/12/2026 dans un dossier dont décembre n'est pas clos,
    /// n'a donc aucune acquisition. Contrôle positif : d'autres salariés en ont.
    #[test]
    fn regle_demo_aucune_acquisition_hors_du_contrat() {
        let c = cabinet_demo(calculateur().referentiel()).unwrap();
        let mut acquisitions = 0;
        for (dossier, salaries) in &c.dossiers {
            for s in salaries {
                let Some(compte) = c.comptes.get(&(dossier.code.clone(), s.code.clone())) else {
                    continue;
                };
                let contrat = &s.entrees.contrat;
                for m in compte.journal.mouvements() {
                    if let paie_conges::Source::Acquisition { mois, .. } = &m.source {
                        acquisitions += 1;
                        assert!(
                            !paie_conges::mois_hors_contrat(
                                *mois,
                                contrat.date_debut,
                                contrat.date_fin
                            )
                            .unwrap(),
                            "{} / {} : acquisition de {mois} hors du contrat",
                            dossier.code,
                            s.code
                        );
                    }
                }
            }
        }
        assert!(acquisitions > 0, "aucune acquisition dans la démonstration");
        let daniel = c
            .comptes
            .get(&("alpha".to_owned(), "a-0044".to_owned()))
            .unwrap();
        assert!(daniel.journal.mouvements().is_empty());
        assert!(!daniel.incomplet());
    }

    /// Une donnée de démonstration qui acquiert avant l'entrée fait échouer le chargement (au lieu
    /// d'un compteur faux ou incomplet) ; contrôle positif : le mois d'entrée, entier, s'acquiert.
    #[test]
    fn regle_demo_acquisition_avant_l_entree_refusee() {
        let r = calculateur();
        let c = cabinet_demo(r.referentiel()).unwrap();
        let (_, salaries) = c.dossiers.iter().find(|(d, _)| d.code == "alpha").unwrap();
        let daniel = salaries.iter().find(|s| s.code == "a-0044").unwrap();
        assert_eq!(daniel.entrees.contrat.date_debut.to_string(), "2026-12-01");
        let p = c.conges.get("alpha").unwrap();
        let connu_a = instant_exact("2026-12-19T18:00:00Z").unwrap();
        let fichier = |du: &str, au: &str| FichierCongesSalarie {
            code: "a-0044".to_owned(),
            reprise_exercice: None,
            date_anciennete: Some("2026-12-01".to_owned()),
            acquis_du: Some(du.to_owned()),
            acquis_au: Some(au.to_owned()),
            demande: Vec::new(),
        };
        for (du, au) in [
            ("2026-06", "2026-11"),
            ("2026-11", "2026-12"),
            ("2026-11", "2026-11"),
        ] {
            let e = compte_demo(&fichier(du, au), p, daniel, r.referentiel(), connu_a).unwrap_err();
            assert!(
                e.to_string().contains("hors du contrat"),
                "{du}..{au} : {e}"
            );
        }
        let compte = compte_demo(
            &fichier("2026-12", "2026-12"),
            p,
            daniel,
            r.referentiel(),
            connu_a,
        )
        .unwrap();
        assert!(!compte.incomplet());
        assert_eq!(compte.journal.mouvements().len(), 1);
    }

    /// Une reprise de démonstration qui ne passerait pas la saisie fait échouer le chargement :
    /// 20 jours pour 11 mois (au moins 22,9167), dernier mois égal à la paie en cours.
    #[test]
    fn reprise_de_demonstration_invalide_refusee() {
        let f: FichierConges = toml::from_str(CONGES).unwrap();
        let d = f.dossier.into_iter().find(|d| d.code == "gamma").unwrap();
        let p = ParametrageConges {
            config: config_demo(&d).unwrap(),
            annees_calendrier: d.annees_calendrier.iter().copied().collect(),
            feries_chomes: BTreeSet::new(),
        };
        let connu_a = instant_exact("2026-12-19T18:00:00Z").unwrap();
        let entree = paie_referentiel::time::Date::from_calendar_date(
            2020,
            paie_referentiel::time::Month::January,
            6,
        )
        .unwrap();
        let periode = (Periode::new(2026, 10).unwrap(), entree);
        let reprise = |droit: &str, jusqu_a: &str| FichierRepriseExercice {
            exercice: 2025,
            droit: droit.to_owned(),
            supplementaires: "0".to_owned(),
            pris: "0".to_owned(),
            mois: "11".to_owned(),
            jusqu_a: jusqu_a.to_owned(),
            remuneration: "34100.00".to_owned(),
            arrets_non_professionnels: "0.00".to_owned(),
        };
        let r = calculateur();
        let vide = conges::compte_vide(&p);
        assert!(
            reprise_demo(
                &vide,
                &p,
                &reprise("22.92", "2026-04"),
                r.referentiel(),
                connu_a,
                periode
            )
            .is_ok()
        );
        let e = reprise_demo(
            &vide,
            &p,
            &reprise("20", "2026-04"),
            r.referentiel(),
            connu_a,
            periode,
        )
        .unwrap_err();
        assert!(e.to_string().contains("inférieurs au droit"), "{e}");
        let tard = (Periode::new(2026, 4).unwrap(), entree);
        let e = reprise_demo(
            &vide,
            &p,
            &reprise("22.92", "2026-04"),
            r.referentiel(),
            connu_a,
            tard,
        )
        .unwrap_err();
        assert!(
            e.to_string().contains("doit précéder la paie en cours"),
            "{e}"
        );
    }
}
