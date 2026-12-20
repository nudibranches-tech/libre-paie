//! Catalogue du signalement DPAE (nature de déclaration 10, norme DSN P27V01), embarqué et vérifié
//! au chargement.
//!
//! - `fixtures/dpae/P27V01/{blocs,rubriques,types,controles}.toml` : données factuelles relevées
//!   dans les tableurs officiels du GIP-MDS (cahier technique CT2027.1.3), par
//!   `fixtures/dpae/P27V01/outils/extraire_catalogue_dpae.py` ;
//! - `donnees/traitement-controles-P27V01.toml` : pour chaque contrôle du cahier, `evalue` ou le
//!   motif pour lequel le validateur natif ne l'évalue pas ;
//! - `donnees/constantes-P27V01.toml` : bornes fixées par des contrôles du cahier.
//!
//! Le chargement échoue (échec fermé) si une référence croisée manque, si une expression ne
//! compile pas, si un contrôle n'a pas de traitement, ou si la liste des contrôles `evalue` diffère
//! de ceux que le validateur implémente.

use std::collections::{BTreeMap, BTreeSet};

use paie_dsn::norme::compiler_format;
use regex::Regex;
use serde::Deserialize;
use snafu::{ResultExt, Snafu};

use crate::rapport::MotifNonEvalue;

/// Textes embarqués du catalogue.
pub mod sources {
    /// Blocs et cardinalités du modèle DPAE.
    pub const BLOCS: &str = include_str!("../../../fixtures/dpae/P27V01/blocs.toml");
    /// Rubriques et usages en nature 10.
    pub const RUBRIQUES: &str = include_str!("../../../fixtures/dpae/P27V01/rubriques.toml");
    /// Types de données.
    pub const TYPES: &str = include_str!("../../../fixtures/dpae/P27V01/types.toml");
    /// Contrôles du cahier portés par une rubrique admise en nature 10.
    pub const CONTROLES: &str = include_str!("../../../fixtures/dpae/P27V01/controles.toml");
    /// Traitement de chaque contrôle par le validateur natif.
    pub const TRAITEMENT: &str = include_str!("../donnees/traitement-controles-P27V01.toml");
    /// Constantes de la norme employées par les contrôles.
    pub const CONSTANTES: &str = include_str!("../donnees/constantes-P27V01.toml");
}

/// Erreur de chargement du catalogue.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum ErreurCatalogue {
    /// Fichier TOML illisible.
    #[snafu(display("catalogue DPAE : fichier {fichier} illisible"))]
    Toml {
        /// Fichier en cause.
        fichier: &'static str,
        /// Cause.
        source: toml::de::Error,
    },
    /// Référence croisée ou propriété du catalogue violée.
    #[snafu(display("catalogue DPAE incohérent : {detail}"))]
    Incoherent {
        /// Ce qui ne va pas.
        detail: String,
    },
    /// Expression régulière du cahier refusée.
    #[snafu(display("catalogue DPAE : format du type {type_id} refusé"))]
    Format {
        /// Type en cause.
        type_id: String,
        /// Cause.
        source: regex::Error,
    },
}

fn incoherent(detail: impl Into<String>) -> ErreurCatalogue {
    ErreurCatalogue::Incoherent {
        detail: detail.into(),
    }
}

/// Nature d'un type de données.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Nature {
    /// Texte libre (éventuellement contraint par une expression).
    Alphanumeric,
    /// Nombre.
    Numeric,
    /// Date `JJMMAAAA`.
    Date,
    /// Liste fermée de codes.
    Enumeration,
    /// Valeur d'une table de référence externe (non capturée).
    ExternalReferential,
}

/// Usage d'une rubrique dans le signalement DPAE (tableau des usages, colonne de la nature 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Usage {
    /// Obligatoire.
    Obligatoire,
    /// Conditionnel (les contrôles CCH disent quand).
    Conditionnel,
    /// Facultatif.
    Facultatif,
    /// Interdit.
    Interdit,
}

/// Borne supérieure d'une cardinalité.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Maximum {
    /// Borne finie.
    Borne(usize),
    /// Non borné.
    Illimite,
}

impl Maximum {
    /// Vrai si `n` dépasse la borne.
    #[must_use]
    pub fn depasse(self, n: usize) -> bool {
        match self {
            Self::Borne(m) => n > m,
            Self::Illimite => false,
        }
    }
}

/// Un bloc du modèle DPAE.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bloc {
    /// Identifiant (`S21.G00.30`).
    pub id: String,
    /// Libellé court, rédigé par libre-paie.
    pub libelle: String,
    /// Bloc parent (`DSN` pour les racines).
    pub parent: String,
    /// Nombre minimal d'occurrences dans le parent.
    pub min: usize,
    /// Nombre maximal d'occurrences dans le parent.
    pub max: Maximum,
}

/// Une rubrique, avec les caractéristiques de son type.
#[derive(Debug, Clone)]
pub struct Rubrique {
    /// Identifiant (`S21.G00.30.001`).
    pub id: String,
    /// Bloc.
    pub bloc: String,
    /// Identifiant du type.
    pub type_id: String,
    /// Usage en nature 10.
    pub usage: Usage,
    /// Nature du type.
    pub nature: Nature,
    /// Longueur minimale (caractères).
    pub longueur_min: usize,
    /// Longueur maximale (caractères).
    pub longueur_max: usize,
    /// Expression régulière du type (toute la valeur), si le cahier en donne une.
    pub format: Option<Regex>,
    /// Codes admis d'une énumération.
    pub valeurs: Option<Vec<String>>,
}

/// Type de contrôle du cahier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum TypeControle {
    /// Syntaxe.
    #[serde(rename = "CSL")]
    Csl,
    /// Cohérence.
    #[serde(rename = "CCH")]
    Cch,
    /// Référentiel externe.
    #[serde(rename = "CRE")]
    Cre,
    /// Existence au répertoire SIRENE.
    #[serde(rename = "CME")]
    Cme,
    /// Inter-déclarations.
    #[serde(rename = "CID")]
    Cid,
    /// Structure ou transport.
    #[serde(rename = "CST")]
    Cst,
    /// Signalement non bloquant.
    #[serde(rename = "SIG")]
    Sig,
}

/// Un contrôle du cahier et son traitement par le validateur natif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Controle {
    /// Identifiant (`S21.G00.40.007/CCH-11`).
    pub id: String,
    /// Rubrique portée.
    pub rubrique: String,
    /// Type.
    pub type_controle: TypeControle,
    /// Bloquant.
    pub bloquant: bool,
    /// `None` si le validateur l'évalue, sinon le motif.
    pub non_evalue: Option<MotifNonEvalue>,
}

/// Constantes de la norme employées par des contrôles du cahier (pas des paramètres de paie :
/// elles changent avec le millésime de la norme, pas avec la date du fait générateur).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constantes {
    /// `S20.G00.05.003/CCH-11` : numéro de fraction imposé à un signalement.
    pub fraction_signalement: String,
    /// `S21.G00.30.006/CCH-12` : écart maximal, en années, entre l'année de naissance et l'année
    /// en cours.
    pub age_max_annees: i32,
    /// `S21.G00.40.082/CCH-12` : durée prévisionnelle d'un CDD, en mois, au-delà de laquelle la
    /// période d'essai est obligatoire.
    pub essai_cdd_duree_mois: u8,
    /// `S21.G00.30.001/CCH-11` et `S21.G00.30.014/CCH-11` : année à partir de laquelle les
    /// départements 2A et 2B remplacent le 20.
    pub annee_departements_corse: i32,
    /// `S21.G00.30.001/CCH-11` et `S21.G00.30.014/CCH-11` : année à partir de laquelle le
    /// département 96 n'est plus admis.
    pub annee_fin_departement_96: i32,
}

/// Catalogue chargé et vérifié.
#[derive(Debug, Clone)]
pub struct Catalogue {
    blocs: Vec<Bloc>,
    rubriques: BTreeMap<String, Rubrique>,
    controles: Vec<Controle>,
    constantes: Constantes,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierBlocs {
    bloc: Vec<BlocBrut>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BlocBrut {
    id: String,
    libelle: String,
    parent: String,
    min: usize,
    max: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierRubriques {
    rubrique: Vec<RubriqueBrute>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RubriqueBrute {
    id: String,
    bloc: String,
    #[serde(rename = "type")]
    type_id: String,
    usage_dpae: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierTypes {
    #[serde(rename = "type")]
    types: Vec<TypeBrut>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TypeBrut {
    id: String,
    nature: Nature,
    longueur_min: usize,
    longueur_max: usize,
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    valeurs: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierControles {
    controle: Vec<ControleBrut>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ControleBrut {
    id: String,
    rubrique: String,
    #[serde(rename = "type")]
    type_controle: TypeControle,
    bloquant: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FichierTraitement {
    traitement: Vec<TraitementBrut>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TraitementBrut {
    controle: String,
    statut: String,
    raison: String,
}

fn usage(code: &str, id: &str) -> Result<Usage, ErreurCatalogue> {
    match code {
        "O" => Ok(Usage::Obligatoire),
        "C" => Ok(Usage::Conditionnel),
        "F" => Ok(Usage::Facultatif),
        "I" => Ok(Usage::Interdit),
        _ => Err(incoherent(format!("{id} : usage inconnu"))),
    }
}

fn statut(code: &str, id: &str) -> Result<Option<MotifNonEvalue>, ErreurCatalogue> {
    match code {
        "evalue" => Ok(None),
        "non_implemente" => Ok(Some(MotifNonEvalue::NonImplemente)),
        "table_externe" => Ok(Some(MotifNonEvalue::TableExterne)),
        "historique" => Ok(Some(MotifNonEvalue::Historique)),
        "non_automatisable" => Ok(Some(MotifNonEvalue::NonAutomatisable)),
        "sans_objet" => Ok(Some(MotifNonEvalue::SansObjet)),
        _ => Err(incoherent(format!("{id} : statut de traitement inconnu"))),
    }
}

fn id_rubrique_valide(id: &str) -> bool {
    paie_dsn::physique::identifiant_rubrique_valide(id.as_bytes())
}

impl Catalogue {
    /// Charge et vérifie le catalogue embarqué P27V01.
    ///
    /// # Errors
    /// Catalogue incohérent (ce qui ne doit jamais arriver pour le catalogue livré : un test le
    /// charge).
    pub fn p27v01() -> Result<Self, ErreurCatalogue> {
        Self::charger(
            sources::BLOCS,
            sources::RUBRIQUES,
            sources::TYPES,
            sources::CONTROLES,
            sources::TRAITEMENT,
            sources::CONSTANTES,
        )
    }

    /// Charge un catalogue depuis ses textes (tests de mutation du catalogue).
    ///
    /// # Errors
    /// Voir [`ErreurCatalogue`].
    pub fn charger(
        blocs: &str,
        rubriques: &str,
        types: &str,
        controles: &str,
        traitement: &str,
        constantes: &str,
    ) -> Result<Self, ErreurCatalogue> {
        let fb: FichierBlocs = toml::from_str(blocs).context(TomlSnafu { fichier: "blocs" })?;
        let fr: FichierRubriques = toml::from_str(rubriques).context(TomlSnafu {
            fichier: "rubriques",
        })?;
        let ft: FichierTypes = toml::from_str(types).context(TomlSnafu { fichier: "types" })?;
        let fc: FichierControles = toml::from_str(controles).context(TomlSnafu {
            fichier: "controles",
        })?;
        let ftr: FichierTraitement = toml::from_str(traitement).context(TomlSnafu {
            fichier: "traitement",
        })?;
        let constantes: Constantes = toml::from_str(constantes).context(TomlSnafu {
            fichier: "constantes",
        })?;

        let blocs = charger_blocs(fb.bloc)?;
        let rubriques = charger_rubriques(&blocs, fr.rubrique, ft.types)?;
        let controles = charger_controles(&rubriques, fc.controle, ftr.traitement)?;
        Ok(Self {
            blocs,
            rubriques,
            controles,
            constantes,
        })
    }

    /// Blocs, dans l'ordre du message.
    #[must_use]
    pub fn blocs(&self) -> &[Bloc] {
        &self.blocs
    }

    /// Un bloc.
    #[must_use]
    pub fn bloc(&self, id: &str) -> Option<&Bloc> {
        self.blocs.iter().find(|b| b.id == id)
    }

    /// Une rubrique.
    #[must_use]
    pub fn rubrique(&self, id: &str) -> Option<&Rubrique> {
        self.rubriques.get(id)
    }

    /// Rubriques d'un bloc, dans l'ordre des identifiants.
    pub fn rubriques_du_bloc<'a>(&'a self, bloc: &'a str) -> impl Iterator<Item = &'a Rubrique> {
        self.rubriques.values().filter(move |r| r.bloc == bloc)
    }

    /// Contrôles du cahier et leur traitement.
    #[must_use]
    pub fn controles(&self) -> &[Controle] {
        &self.controles
    }

    /// Constantes de la norme.
    #[must_use]
    pub fn constantes(&self) -> &Constantes {
        &self.constantes
    }
}

fn charger_blocs(brut: Vec<BlocBrut>) -> Result<Vec<Bloc>, ErreurCatalogue> {
    let mut blocs: Vec<Bloc> = Vec::new();
    for b in brut {
        let max = match b.max.as_str() {
            "*" => Maximum::Illimite,
            m => Maximum::Borne(
                m.parse()
                    .map_err(|_| incoherent(format!("{} : maximum illisible", b.id)))?,
            ),
        };
        if b.parent != "DSN" && !blocs.iter().any(|p| p.id == b.parent) {
            return Err(incoherent(format!(
                "{} : parent absent ou placé après lui",
                b.id
            )));
        }
        if blocs.iter().any(|p| p.id == b.id) {
            return Err(incoherent(format!("{} : bloc en double", b.id)));
        }
        if let Maximum::Borne(m) = max
            && (m < b.min || m == 0)
        {
            return Err(incoherent(format!("{} : cardinalité vide", b.id)));
        }
        blocs.push(Bloc {
            id: b.id,
            libelle: b.libelle,
            parent: b.parent,
            min: b.min,
            max,
        });
    }
    // Le validateur lit le message comme une suite plate de blocs : c'est exact tant qu'un bloc
    // répétable n'a pas d'enfant (dans le modèle DPAE, seul le contact chez le déclaré se répète).
    for b in &blocs {
        if b.max != Maximum::Borne(1) && blocs.iter().any(|e| e.parent == b.id) {
            return Err(incoherent(format!(
                "{} : bloc répétable avec des enfants, hors du modèle plat",
                b.id
            )));
        }
    }
    Ok(blocs)
}

fn charger_rubriques(
    blocs: &[Bloc],
    brutes: Vec<RubriqueBrute>,
    types: Vec<TypeBrut>,
) -> Result<BTreeMap<String, Rubrique>, ErreurCatalogue> {
    let types: BTreeMap<String, TypeBrut> = types.into_iter().map(|t| (t.id.clone(), t)).collect();
    let mut rubriques = BTreeMap::new();
    for r in brutes {
        if !id_rubrique_valide(&r.id) || r.id.get(..10) != Some(r.bloc.as_str()) {
            return Err(incoherent(format!(
                "{} : identifiant ou bloc invalide",
                r.id
            )));
        }
        if !blocs.iter().any(|b| b.id == r.bloc) {
            return Err(incoherent(format!("{} : bloc hors du modèle", r.id)));
        }
        let t = types
            .get(&r.type_id)
            .ok_or_else(|| incoherent(format!("{} : type {} absent", r.id, r.type_id)))?;
        if t.longueur_min > t.longueur_max {
            return Err(incoherent(format!("{} : longueurs incohérentes", t.id)));
        }
        let format = t
            .format
            .as_deref()
            .map(compiler_format)
            .transpose()
            .context(FormatSnafu {
                type_id: t.id.clone(),
            })?;
        if t.nature == Nature::Enumeration && t.valeurs.as_ref().is_none_or(Vec::is_empty) {
            return Err(incoherent(format!("{} : énumération sans valeur", t.id)));
        }
        let rubrique = Rubrique {
            id: r.id.clone(),
            bloc: r.bloc,
            usage: usage(&r.usage_dpae, &r.id)?,
            type_id: r.type_id.clone(),
            nature: t.nature,
            longueur_min: t.longueur_min,
            longueur_max: t.longueur_max,
            format,
            valeurs: t.valeurs.clone(),
        };
        if rubriques.insert(r.id.clone(), rubrique).is_some() {
            return Err(incoherent(format!("{} : rubrique en double", r.id)));
        }
    }
    for b in blocs {
        if !rubriques.values().any(|r| r.bloc == b.id) {
            return Err(incoherent(format!("{} : bloc sans rubrique", b.id)));
        }
    }
    Ok(rubriques)
}

fn charger_controles(
    rubriques: &BTreeMap<String, Rubrique>,
    brut: Vec<ControleBrut>,
    traitement: Vec<TraitementBrut>,
) -> Result<Vec<Controle>, ErreurCatalogue> {
    let mut statuts: BTreeMap<String, Option<MotifNonEvalue>> = BTreeMap::new();
    for t in traitement {
        if t.raison.trim().is_empty() {
            return Err(incoherent(format!(
                "{} : traitement sans raison",
                t.controle
            )));
        }
        let s = statut(&t.statut, &t.controle)?;
        if statuts.insert(t.controle.clone(), s).is_some() {
            return Err(incoherent(format!("{} : traitement en double", t.controle)));
        }
    }
    let mut controles = Vec::new();
    let mut vus = BTreeSet::new();
    for c in brut {
        if !rubriques.contains_key(&c.rubrique) || !c.id.starts_with(&c.rubrique) {
            return Err(incoherent(format!("{} : rubrique inconnue", c.id)));
        }
        if !vus.insert(c.id.clone()) {
            return Err(incoherent(format!("{} : contrôle en double", c.id)));
        }
        let non_evalue = statuts
            .remove(&c.id)
            .ok_or_else(|| incoherent(format!("{} : contrôle sans traitement", c.id)))?;
        controles.push(Controle {
            id: c.id,
            rubrique: c.rubrique,
            type_controle: c.type_controle,
            bloquant: c.bloquant,
            non_evalue,
        });
    }
    if let Some(id) = statuts.keys().next() {
        return Err(incoherent(format!(
            "{id} : traitement d'un contrôle inconnu"
        )));
    }
    let declares: BTreeSet<&str> = controles
        .iter()
        .filter(|c| c.non_evalue.is_none())
        .map(|c| c.id.as_str())
        .collect();
    let implementes: BTreeSet<&str> = crate::validation::controles::registre()
        .iter()
        .map(|c| c.id)
        .collect();
    if declares != implementes {
        let manquants: Vec<&&str> = declares.difference(&implementes).collect();
        let en_trop: Vec<&&str> = implementes.difference(&declares).collect();
        return Err(incoherent(format!(
            "contrôles « evalue » non implémentés : {manquants:?} ; implémentés non déclarés : {en_trop:?}"
        )));
    }
    Ok(controles)
}
