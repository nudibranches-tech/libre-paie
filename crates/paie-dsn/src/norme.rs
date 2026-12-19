//! Catalogue de la norme DSN d'un millésime (blocs, rubriques, types, contrôles), chargé depuis
//! les fichiers de `fixtures/dsn/<millésime>/` et vérifié avant tout usage (ADR-0010).
//!
//! Le catalogue est une **donnée** : changer de millésime revient à fournir d'autres fichiers. Le
//! catalogue P27V01 est embarqué dans le binaire ([`Norme::p27v01`]) : aucune lecture de disque.

use std::collections::{BTreeMap, BTreeSet};

use paie_referentiel::time::Date;
use regex::{Regex, RegexBuilder};
use serde::Deserialize;
use snafu::{ResultExt, Snafu, ensure};

/// Texte des fichiers du catalogue P27V01 (embarqués à la compilation).
pub mod p27v01 {
    /// `blocs.toml`.
    pub const BLOCS: &str = include_str!("../../../fixtures/dsn/P27V01/blocs.toml");
    /// `rubriques.toml`.
    pub const RUBRIQUES: &str = include_str!("../../../fixtures/dsn/P27V01/rubriques.toml");
    /// `types.toml`.
    pub const TYPES: &str = include_str!("../../../fixtures/dsn/P27V01/types.toml");
    /// `controles.toml`.
    pub const CONTROLES: &str = include_str!("../../../fixtures/dsn/P27V01/controles.toml");
    /// Constantes de la norme employées par les contrôles (`donnees/constantes-P27V01.toml`).
    pub const CONSTANTES: &str = include_str!("../donnees/constantes-P27V01.toml");
}

/// Constantes de la norme employées par les contrôles (bornes, dates de bascule, tolérances).
/// Montants et quantités en centièmes ; chaque champ cite son contrôle dans le fichier de données.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Constantes {
    pub quotite_max_jours: i128,
    pub quotite_max_heures: i128,
    pub date_forme_convention_gestion: Date,
    pub date_motifs_suspension: Date,
    pub date_supplements: Date,
    pub date_fin_prime_902: Date,
    pub mesure_max_heures: i128,
    pub mesure_max_jours: i128,
    pub anciennete_max_annees: u32,
    pub anciennete_max_mois: u32,
    pub anciennete_max_jours: u32,
    pub annee_departements_corse: i32,
    pub annee_fin_departement_96: i32,
    pub montant_max_versement_dgfip: i128,
    pub tolerance_montant_pas: i128,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConstantesBrutes {
    quotite_max_jours: String,
    quotite_max_heures: String,
    date_forme_convention_gestion: String,
    date_motifs_suspension: String,
    date_supplements: String,
    date_fin_prime_902: String,
    mesure_max_heures: String,
    mesure_max_jours: String,
    anciennete_max_annees: u32,
    anciennete_max_mois: u32,
    anciennete_max_jours: u32,
    annee_departements_corse: i32,
    annee_fin_departement_96: i32,
    montant_max_versement_dgfip: String,
    tolerance_montant_pas: String,
}

impl Constantes {
    /// Lit et vérifie les constantes : tout champ manquant, en trop ou illisible refuse le fichier.
    ///
    /// # Errors
    /// Fichier illisible ou valeur mal formée.
    pub fn charger(texte: &str) -> Result<Self, ErreurNorme> {
        let b: ConstantesBrutes = toml::from_str(texte).context(TomlSnafu {
            fichier: "constantes",
        })?;
        let c = |nom: &str, v: &str| {
            crate::validation::outils::centimes(v).ok_or_else(|| ErreurNorme::Incoherent {
                id: nom.to_owned(),
                motif: "décimal à deux chiffres attendu".to_owned(),
            })
        };
        let d = |nom: &str, v: &str| {
            paie_moteur::nombre::lire_date(v).ok_or_else(|| ErreurNorme::Incoherent {
                id: nom.to_owned(),
                motif: "date AAAA-MM-JJ attendue".to_owned(),
            })
        };
        Ok(Self {
            quotite_max_jours: c("quotite_max_jours", &b.quotite_max_jours)?,
            quotite_max_heures: c("quotite_max_heures", &b.quotite_max_heures)?,
            date_forme_convention_gestion: d(
                "date_forme_convention_gestion",
                &b.date_forme_convention_gestion,
            )?,
            date_motifs_suspension: d("date_motifs_suspension", &b.date_motifs_suspension)?,
            date_supplements: d("date_supplements", &b.date_supplements)?,
            date_fin_prime_902: d("date_fin_prime_902", &b.date_fin_prime_902)?,
            mesure_max_heures: c("mesure_max_heures", &b.mesure_max_heures)?,
            mesure_max_jours: c("mesure_max_jours", &b.mesure_max_jours)?,
            anciennete_max_annees: b.anciennete_max_annees,
            anciennete_max_mois: b.anciennete_max_mois,
            anciennete_max_jours: b.anciennete_max_jours,
            annee_departements_corse: b.annee_departements_corse,
            annee_fin_departement_96: b.annee_fin_departement_96,
            montant_max_versement_dgfip: c(
                "montant_max_versement_dgfip",
                &b.montant_max_versement_dgfip,
            )?,
            tolerance_montant_pas: c("tolerance_montant_pas", &b.tolerance_montant_pas)?,
        })
    }
}

/// Identifiant du parent des blocs de premier niveau.
pub const RACINE: &str = "DSN";

/// Erreur de chargement ou de cohérence du catalogue : le catalogue est refusé en entier.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum ErreurNorme {
    /// Fichier TOML illisible.
    #[snafu(display("catalogue {fichier} illisible : {source}"))]
    Toml {
        /// Fichier.
        fichier: &'static str,
        /// Cause.
        source: toml::de::Error,
    },
    /// Identifiant en double.
    #[snafu(display("identifiant en double dans {fichier} : {id}"))]
    Doublon {
        /// Fichier.
        fichier: &'static str,
        /// Identifiant.
        id: String,
    },
    /// Référence vers un élément inconnu.
    #[snafu(display("{id} : {champ} inconnu ({valeur})"))]
    ReferenceInconnue {
        /// Élément.
        id: String,
        /// Champ.
        champ: &'static str,
        /// Valeur.
        valeur: String,
    },
    /// Valeur incohérente.
    #[snafu(display("{id} : {motif}"))]
    Incoherent {
        /// Élément.
        id: String,
        /// Motif.
        motif: String,
    },
    /// Expression régulière qui ne compile pas.
    #[snafu(display("type {id} : expression régulière refusée : {source}"))]
    Expression {
        /// Type.
        id: String,
        /// Cause.
        source: regex::Error,
    },
}

/// Nature d'une rubrique ou d'un type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Nature {
    /// Texte.
    Alphanumeric,
    /// Nombre.
    Numeric,
    /// Date `JJMMAAAA`.
    Date,
    /// Liste fermée de codes.
    Enumeration,
    /// Table de référence externe (non capturée).
    ExternalReferential,
}

/// Usage d'une rubrique en DSN mensuelle (tableau des usages).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Usage {
    /// `O` : obligatoire dès que le bloc est présent.
    Obligatoire,
    /// `C` : conditionnel (contrôles CCH).
    Conditionnel,
    /// `F` : facultatif.
    Facultatif,
    /// `I` : interdit.
    Interdit,
}

/// Cardinalité maximale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Maximum {
    /// Borne finie.
    Borne(u32),
    /// Non borné (`*`).
    NonBorne,
}

impl Maximum {
    /// Vrai si `n` dépasse la borne.
    #[must_use]
    pub fn depasse(self, n: usize) -> bool {
        match self {
            Self::NonBorne => false,
            Self::Borne(b) => u32::try_from(n).map_or(true, |n| n > b),
        }
    }
}

/// Un bloc de la norme.
#[derive(Debug, Clone)]
pub struct Bloc {
    /// Identifiant (`S21.G00.30`).
    pub id: String,
    /// Parent (`DSN` pour les blocs de premier niveau).
    pub parent: String,
    /// Cardinalité minimale dans le parent.
    pub min: u32,
    /// Cardinalité maximale dans le parent.
    pub max: Maximum,
}

/// Une rubrique de la norme.
#[derive(Debug, Clone)]
pub struct Rubrique {
    /// Identifiant (`S21.G00.30.001`).
    pub id: String,
    /// Bloc.
    pub bloc: String,
    /// Type (clé de [`Norme::type_donnee`]).
    pub type_id: String,
    /// Nature.
    pub nature: Nature,
    /// Longueur minimale.
    pub longueur_min: usize,
    /// Longueur maximale.
    pub longueur_max: usize,
    /// Usage en DSN mensuelle, s'il est donné.
    pub usage: Option<Usage>,
}

/// Un type de donnée.
#[derive(Debug, Clone)]
pub struct TypeDonnee {
    /// Identifiant.
    pub id: String,
    /// Nature.
    pub nature: Nature,
    /// Longueur minimale.
    pub longueur_min: usize,
    /// Longueur maximale.
    pub longueur_max: usize,
    /// Expression régulière du cahier, ancrée sur toute la valeur.
    pub format: Option<Regex>,
    /// Codes autorisés d'une énumération.
    pub valeurs: Option<BTreeSet<String>>,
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
    /// Métier (SIRENE).
    #[serde(rename = "CME")]
    Cme,
    /// Inter-déclarations.
    #[serde(rename = "CID")]
    Cid,
    /// Structure.
    #[serde(rename = "CST")]
    Cst,
    /// Signalement non bloquant.
    #[serde(rename = "SIG")]
    Sig,
}

/// Classement d'un contrôle (`controles.toml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Classement {
    /// Décidable à partir du seul fichier.
    Deterministe,
    /// Exige une table de référence externe.
    TableExterne,
    /// Exige les déclarations antérieures.
    Historique,
    /// Règle éditoriale.
    NonAutomatisable,
}

/// Priorité d'un contrôle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Priorite {
    /// Socle DSN mensuelle.
    P1,
    /// Hors socle.
    P2,
}

/// Un contrôle du cahier (identifiant et classement, sans le texte).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Controle {
    /// Identifiant (`S21.G00.30.001/CCH-11`).
    pub id: String,
    /// Rubrique.
    pub rubrique: String,
    /// Bloc.
    pub bloc: String,
    /// Type.
    #[serde(rename = "type")]
    pub type_controle: TypeControle,
    /// Bloquant.
    pub bloquant: bool,
    /// Classement.
    pub classement: Classement,
    /// Priorité.
    pub priorite: Priorite,
    /// Classement relu par un second agent.
    pub classement_relu: bool,
}

/// Catalogue vérifié d'un millésime.
#[derive(Debug, Clone)]
pub struct Norme {
    blocs: Vec<Bloc>,
    index_blocs: BTreeMap<String, usize>,
    rubriques: BTreeMap<String, Rubrique>,
    types: BTreeMap<String, TypeDonnee>,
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
    #[allow(dead_code)]
    libelle: String,
    parent: String,
    min: u32,
    max: String,
    #[allow(dead_code)]
    perimetre: String,
    #[allow(dead_code)]
    #[serde(default)]
    justification_ajout: Option<String>,
    #[allow(dead_code)]
    source: String,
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
    nature: Nature,
    longueur_min: usize,
    longueur_max: usize,
    #[serde(default)]
    usage_dsn_mensuelle: Option<String>,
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
    controle: Vec<Controle>,
}

/// Compile une expression du cahier (syntaxe Java, `matches` : toute la valeur). Les classes
/// `\d` et `\s` sont prises au sens ASCII, comme en Java.
///
/// # Errors
/// Expression refusée par le moteur `regex`.
pub fn compiler_format(source: &str) -> Result<Regex, regex::Error> {
    RegexBuilder::new(&format!("^(?:{source})$"))
        .unicode(false)
        .build()
}

fn id_rubrique_valide(id: &str) -> bool {
    let b = id.as_bytes();
    b.len() == 14
        && b.iter().enumerate().all(|(i, c)| match i {
            0 => *c == b'S',
            4 => *c == b'G',
            3 | 7 | 10 => *c == b'.',
            _ => c.is_ascii_digit(),
        })
}

impl Norme {
    /// Charge et vérifie le catalogue embarqué de la norme P27V01.
    ///
    /// # Errors
    /// Catalogue incohérent (ce qui ne doit jamais arriver pour le catalogue livré : un test le
    /// vérifie).
    pub fn p27v01() -> Result<Self, ErreurNorme> {
        Self::charger(
            p27v01::BLOCS,
            p27v01::RUBRIQUES,
            p27v01::TYPES,
            p27v01::CONTROLES,
            p27v01::CONSTANTES,
        )
    }

    /// Charge un catalogue depuis le texte de ses quatre fichiers et de ses constantes, et vérifie
    /// ses références croisées. Tout écart refuse le catalogue entier.
    ///
    /// # Errors
    /// Fichier illisible, identifiant en double, référence inconnue, longueurs ou cardinalités
    /// incohérentes, expression régulière refusée, énumération vide.
    pub fn charger(
        blocs: &str,
        rubriques: &str,
        types: &str,
        controles: &str,
        constantes: &str,
    ) -> Result<Self, ErreurNorme> {
        let constantes = Constantes::charger(constantes)?;
        let blocs: FichierBlocs = toml::from_str(blocs).context(TomlSnafu {
            fichier: "blocs.toml",
        })?;
        let rubriques: FichierRubriques = toml::from_str(rubriques).context(TomlSnafu {
            fichier: "rubriques.toml",
        })?;
        let types: FichierTypes = toml::from_str(types).context(TomlSnafu {
            fichier: "types.toml",
        })?;
        let controles: FichierControles = toml::from_str(controles).context(TomlSnafu {
            fichier: "controles.toml",
        })?;

        let mut types_v = BTreeMap::new();
        for t in types.types {
            ensure!(
                t.longueur_min <= t.longueur_max && t.longueur_max > 0,
                IncoherentSnafu {
                    id: t.id.clone(),
                    motif: "longueurs incohérentes".to_owned(),
                }
            );
            let format = match &t.format {
                Some(f) => Some(compiler_format(f).context(ExpressionSnafu { id: t.id.clone() })?),
                None => None,
            };
            let valeurs = match (t.nature, t.valeurs) {
                (Nature::Enumeration, Some(v)) => {
                    ensure!(
                        !v.is_empty(),
                        IncoherentSnafu {
                            id: t.id.clone(),
                            motif: "énumération vide".to_owned(),
                        }
                    );
                    let n = v.len();
                    let ens: BTreeSet<String> = v.into_iter().collect();
                    ensure!(
                        ens.len() == n,
                        DoublonSnafu {
                            fichier: "types.toml",
                            id: t.id.clone(),
                        }
                    );
                    Some(ens)
                }
                (Nature::Enumeration, None) => {
                    return IncoherentSnafu {
                        id: t.id,
                        motif: "énumération sans codes".to_owned(),
                    }
                    .fail();
                }
                (_, Some(_)) => {
                    return IncoherentSnafu {
                        id: t.id,
                        motif: "codes sur un type qui n'est pas une énumération".to_owned(),
                    }
                    .fail();
                }
                (_, None) => None,
            };
            let id = t.id.clone();
            let ancien = types_v.insert(
                id.clone(),
                TypeDonnee {
                    id: t.id,
                    nature: t.nature,
                    longueur_min: t.longueur_min,
                    longueur_max: t.longueur_max,
                    format,
                    valeurs,
                },
            );
            ensure!(
                ancien.is_none(),
                DoublonSnafu {
                    fichier: "types.toml",
                    id
                }
            );
        }

        let mut blocs_v = Vec::new();
        let mut index_blocs = BTreeMap::new();
        for b in blocs.bloc {
            ensure!(
                b.id.len() == 10 && id_rubrique_valide(&format!("{}.000", b.id)),
                IncoherentSnafu {
                    id: b.id.clone(),
                    motif: "identifiant de bloc mal formé".to_owned(),
                }
            );
            let max = if b.max == "*" {
                Maximum::NonBorne
            } else {
                let m: u32 = b.max.parse().map_err(|_| ErreurNorme::Incoherent {
                    id: b.id.clone(),
                    motif: format!("cardinalité maximale illisible : {}", b.max),
                })?;
                ensure!(
                    m >= b.min && m > 0,
                    IncoherentSnafu {
                        id: b.id.clone(),
                        motif: "cardinalité maximale inférieure à la minimale".to_owned(),
                    }
                );
                Maximum::Borne(m)
            };
            ensure!(
                !index_blocs.contains_key(&b.id),
                DoublonSnafu {
                    fichier: "blocs.toml",
                    id: b.id.clone(),
                }
            );
            index_blocs.insert(b.id.clone(), blocs_v.len());
            blocs_v.push(Bloc {
                id: b.id,
                parent: b.parent,
                min: b.min,
                max,
            });
        }
        for b in &blocs_v {
            ensure!(
                b.parent == RACINE || index_blocs.contains_key(&b.parent),
                ReferenceInconnueSnafu {
                    id: b.id.clone(),
                    champ: "parent",
                    valeur: b.parent.clone(),
                }
            );
            // Pas de cycle : la remontée des parents atteint la racine en au plus n pas.
            let mut courant = b.parent.as_str();
            let mut pas = 0usize;
            while courant != RACINE {
                pas = pas.saturating_add(1);
                ensure!(
                    pas <= blocs_v.len(),
                    IncoherentSnafu {
                        id: b.id.clone(),
                        motif: "cycle dans les parents".to_owned(),
                    }
                );
                courant = index_blocs
                    .get(courant)
                    .and_then(|i| blocs_v.get(*i))
                    .map_or(RACINE, |p| p.parent.as_str());
            }
        }

        let mut rubriques_v = BTreeMap::new();
        for r in rubriques.rubrique {
            ensure!(
                id_rubrique_valide(&r.id) && r.id.starts_with(&r.bloc),
                IncoherentSnafu {
                    id: r.id.clone(),
                    motif: "identifiant de rubrique mal formé ou hors de son bloc".to_owned(),
                }
            );
            ensure!(
                index_blocs.contains_key(&r.bloc),
                ReferenceInconnueSnafu {
                    id: r.id.clone(),
                    champ: "bloc",
                    valeur: r.bloc.clone(),
                }
            );
            let t = types_v
                .get(&r.type_id)
                .ok_or_else(|| ErreurNorme::ReferenceInconnue {
                    id: r.id.clone(),
                    champ: "type",
                    valeur: r.type_id.clone(),
                })?;
            ensure!(
                t.nature == r.nature
                    && t.longueur_min == r.longueur_min
                    && t.longueur_max == r.longueur_max,
                IncoherentSnafu {
                    id: r.id.clone(),
                    motif: format!("nature ou longueurs différentes de celles du type {}", t.id),
                }
            );
            let usage = match r.usage_dsn_mensuelle.as_deref() {
                None | Some("") => None,
                Some("O") => Some(Usage::Obligatoire),
                Some("C") => Some(Usage::Conditionnel),
                Some("F") => Some(Usage::Facultatif),
                Some("I") => Some(Usage::Interdit),
                Some(autre) => {
                    return IncoherentSnafu {
                        id: r.id,
                        motif: format!("usage inconnu : {autre}"),
                    }
                    .fail();
                }
            };
            let id = r.id.clone();
            let ancien = rubriques_v.insert(
                id.clone(),
                Rubrique {
                    id: r.id,
                    bloc: r.bloc,
                    type_id: r.type_id,
                    nature: r.nature,
                    longueur_min: r.longueur_min,
                    longueur_max: r.longueur_max,
                    usage,
                },
            );
            ensure!(
                ancien.is_none(),
                DoublonSnafu {
                    fichier: "rubriques.toml",
                    id
                }
            );
        }

        let mut vus = BTreeSet::new();
        for c in &controles.controle {
            ensure!(
                vus.insert(c.id.clone()),
                DoublonSnafu {
                    fichier: "controles.toml",
                    id: c.id.clone(),
                }
            );
            let r = rubriques_v
                .get(&c.rubrique)
                .ok_or_else(|| ErreurNorme::ReferenceInconnue {
                    id: c.id.clone(),
                    champ: "rubrique",
                    valeur: c.rubrique.clone(),
                })?;
            ensure!(
                r.bloc == c.bloc && c.id.starts_with(&format!("{}/", c.rubrique)),
                IncoherentSnafu {
                    id: c.id.clone(),
                    motif: "bloc ou identifiant différent de la rubrique".to_owned(),
                }
            );
        }

        Ok(Self {
            blocs: blocs_v,
            index_blocs,
            rubriques: rubriques_v,
            types: types_v,
            controles: controles.controle,
            constantes,
        })
    }

    /// Constantes de la norme employées par les contrôles.
    #[must_use]
    pub fn constantes(&self) -> &Constantes {
        &self.constantes
    }

    /// Blocs, dans l'ordre du catalogue.
    #[must_use]
    pub fn blocs(&self) -> &[Bloc] {
        &self.blocs
    }

    /// Un bloc.
    #[must_use]
    pub fn bloc(&self, id: &str) -> Option<&Bloc> {
        self.index_blocs.get(id).and_then(|i| self.blocs.get(*i))
    }

    /// Une rubrique.
    #[must_use]
    pub fn rubrique(&self, id: &str) -> Option<&Rubrique> {
        self.rubriques.get(id)
    }

    /// Toutes les rubriques, triées par identifiant.
    pub fn rubriques(&self) -> impl Iterator<Item = &Rubrique> {
        self.rubriques.values()
    }

    /// Les rubriques d'un bloc, triées.
    pub fn rubriques_du_bloc<'a>(&'a self, bloc: &'a str) -> impl Iterator<Item = &'a Rubrique> {
        self.rubriques.values().filter(move |r| r.bloc == bloc)
    }

    /// Un type.
    #[must_use]
    pub fn type_donnee(&self, id: &str) -> Option<&TypeDonnee> {
        self.types.get(id)
    }

    /// Type d'une rubrique.
    #[must_use]
    pub fn type_de(&self, rubrique: &Rubrique) -> Option<&TypeDonnee> {
        self.types.get(&rubrique.type_id)
    }

    /// Contrôles du catalogue.
    #[must_use]
    pub fn controles(&self) -> &[Controle] {
        &self.controles
    }

    /// Un contrôle.
    #[must_use]
    pub fn controle(&self, id: &str) -> Option<&Controle> {
        self.controles.iter().find(|c| c.id == id)
    }

    /// Enfants directs d'un bloc (ou de [`RACINE`]), triés par identifiant : c'est l'ordre
    /// d'apparition dans le message (cahier, §8).
    #[must_use]
    pub fn enfants(&self, parent: &str) -> Vec<&Bloc> {
        let mut v: Vec<&Bloc> = self.blocs.iter().filter(|b| b.parent == parent).collect();
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn dsn_catalogue_charge_p27v01() {
        let n = Norme::p27v01().unwrap();
        assert_eq!(n.blocs().len(), 29);
        assert_eq!(n.rubriques().count(), 314);
        assert_eq!(n.controles().len(), 415);
        assert!(n.type_donnee("DSN_Ref_Code_Cotis").is_some());
    }

    #[test]
    fn dsn_catalogue_regex_compilent() {
        // Toutes les expressions du catalogue compilent (sinon `p27v01` échouerait), et l'ancrage
        // porte sur toute la valeur : ni préfixe, ni suffixe, ni saut de ligne final.
        let n = Norme::p27v01().unwrap();
        let siren = n.type_donnee("Identifiant_Siren_strict").unwrap();
        let f = siren.format.as_ref().unwrap();
        assert!(f.is_match("999999980"));
        assert!(!f.is_match("000000000"));
        assert!(!f.is_match("999999980\n"));
        assert!(!f.is_match("x999999980"));
        let decimal = compiler_format("[0-9]{1,2}\\.[0-9]{2}").unwrap();
        assert!(decimal.is_match("12.50"));
        assert!(!decimal.is_match("12.5"));
        assert!(!decimal.is_match("１2.50"), "chiffre pleine chasse refusé");
        let blanc = compiler_format("[A-Za-z0-9\\s]+").unwrap();
        assert!(!blanc.is_match("A\u{a0}B"), "\\s au sens ASCII seulement");
    }

    fn casse(blocs: &str, rubriques: &str, types: &str, controles: &str) -> ErreurNorme {
        Norme::charger(blocs, rubriques, types, controles, p27v01::CONSTANTES).unwrap_err()
    }

    #[test]
    fn dsn_catalogue_incoherent_refuse() {
        use p27v01::{BLOCS, CONTROLES, RUBRIQUES, TYPES};
        // Contrôle positif : le catalogue intact passe.
        Norme::charger(BLOCS, RUBRIQUES, TYPES, CONTROLES, p27v01::CONSTANTES).unwrap();
        // Constante manquante ou mal formée : refus.
        assert!(
            Constantes::charger(&p27v01::CONSTANTES.replace("tolerance_montant_pas", "x")).is_err()
        );
        assert!(Constantes::charger(&p27v01::CONSTANTES.replace("\"31.00\"", "\"31\"")).is_err());
        // Parent inconnu.
        let b = BLOCS.replacen("parent = \"S10.G00.00\"", "parent = \"S10.G00.99\"", 1);
        assert!(matches!(
            casse(&b, RUBRIQUES, TYPES, CONTROLES),
            ErreurNorme::ReferenceInconnue { .. }
        ));
        // Type inconnu.
        let r = RUBRIQUES.replacen(
            "type = \"Type_Alphanumeric_1-20\"",
            "type = \"Type_Inconnu\"",
            1,
        );
        assert!(matches!(
            casse(BLOCS, &r, TYPES, CONTROLES),
            ErreurNorme::ReferenceInconnue { .. }
        ));
        // Rubrique de contrôle inconnue.
        let c = CONTROLES.replacen(
            "rubrique = \"S10.G00.01.001\"",
            "rubrique = \"S10.G00.01.999\"",
            1,
        );
        assert!(matches!(
            casse(BLOCS, RUBRIQUES, TYPES, &c),
            ErreurNorme::ReferenceInconnue { .. }
        ));
        // Identifiant en double.
        let d = format!(
            "{CONTROLES}\n[[controle]]\nid = \"S10.G00.01.001/CSL-11\"\nrubrique = \"S10.G00.01.001\"\nbloc = \"S10.G00.01\"\ntype = \"CSL\"\nbloquant = true\nclassement = \"deterministe\"\npriorite = \"p1\"\nclassement_relu = false\n"
        );
        assert!(matches!(
            casse(BLOCS, RUBRIQUES, TYPES, &d),
            ErreurNorme::Doublon { .. }
        ));
        // Expression régulière invalide.
        let t = TYPES.replacen("format = \"[0-9]*[1-9][0-9]*\"", "format = \"[0-9\"", 1);
        assert!(matches!(
            casse(BLOCS, RUBRIQUES, &t, CONTROLES),
            ErreurNorme::Expression { .. }
        ));
        // Longueur de rubrique différente de son type.
        let l = RUBRIQUES.replacen("longueur_max = 20", "longueur_max = 21", 1);
        assert!(matches!(
            casse(BLOCS, &l, TYPES, CONTROLES),
            ErreurNorme::Incoherent { .. }
        ));
        // Champ inconnu (faute de frappe dans le catalogue).
        let f = BLOCS.replacen("perimetre = ", "perimtre = ", 1);
        assert!(matches!(
            casse(&f, RUBRIQUES, TYPES, CONTROLES),
            ErreurNorme::Toml { .. }
        ));
        // Cardinalité illisible.
        let m = BLOCS.replacen("max = \"1\"", "max = \"un\"", 1);
        assert!(matches!(
            casse(&m, RUBRIQUES, TYPES, CONTROLES),
            ErreurNorme::Incoherent { .. }
        ));
    }
}
