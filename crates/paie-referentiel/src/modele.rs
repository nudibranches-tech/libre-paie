//! Modèle typé du référentiel (ADR-0009, révision 1).

use std::collections::BTreeMap;
use std::fmt;

use num_bigint::BigInt;
use time::{Date, OffsetDateTime};

use crate::decimal::Rationnel;

/// Portée d'un paramètre. L'ordre de priorité va de `National` (la plus faible) à
/// `Etablissement` (la plus forte).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Portee {
    /// Loi ou règlement national.
    National,
    /// Convention collective.
    Conventionnel,
    /// Spécifique à un dossier employeur (stocké en base).
    Tenant,
    /// Spécifique à un établissement (stocké en base).
    Etablissement,
}

impl Portee {
    /// Nom dans les fichiers TOML.
    #[must_use]
    pub fn nom(self) -> &'static str {
        match self {
            Self::National => "national",
            Self::Conventionnel => "conventionnel",
            Self::Tenant => "tenant",
            Self::Etablissement => "etablissement",
        }
    }

    pub(crate) fn depuis_nom(s: &str) -> Option<Self> {
        [
            Self::National,
            Self::Conventionnel,
            Self::Tenant,
            Self::Etablissement,
        ]
        .into_iter()
        .find(|p| p.nom() == s)
    }

    /// Vrai si les valeurs de cette portée vivent en base et non dans les fichiers.
    #[must_use]
    pub fn est_en_base(self) -> bool {
        matches!(self, Self::Tenant | Self::Etablissement)
    }
}

/// Type de la valeur d'un paramètre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeParametre {
    /// Décimal exact.
    Decimal,
    /// Entier.
    Entier,
    /// Booléen (`vrai` ou `faux`).
    Booleen,
    /// Texte libre.
    Texte,
    /// Barème à tranches semi-ouvertes.
    Bareme,
}

impl TypeParametre {
    pub(crate) fn depuis_nom(s: &str) -> Option<Self> {
        match s {
            "decimal" => Some(Self::Decimal),
            "entier" => Some(Self::Entier),
            "booleen" => Some(Self::Booleen),
            "texte" => Some(Self::Texte),
            "bareme" => Some(Self::Bareme),
            _ => None,
        }
    }
}

/// Unité d'un paramètre ou des bornes d'un barème.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unite {
    /// Euros.
    Euro,
    /// Euros par heure.
    EuroParHeure,
    /// Euros par jour.
    EuroParJour,
    /// Euros par mois.
    EuroParMois,
    /// Euros par an.
    EuroParAn,
    /// Taux (fraction : `0.069` pour 6,90 %).
    Taux,
    /// Heures.
    Heures,
    /// Jours.
    Jours,
    /// Nombre sans unité particulière.
    Nombre,
    /// Coefficient.
    Coefficient,
    /// Sans unité.
    Sans,
}

impl Unite {
    pub(crate) fn depuis_nom(s: &str) -> Option<Self> {
        match s {
            "euro" => Some(Self::Euro),
            "euro_par_heure" => Some(Self::EuroParHeure),
            "euro_par_jour" => Some(Self::EuroParJour),
            "euro_par_mois" => Some(Self::EuroParMois),
            "euro_par_an" => Some(Self::EuroParAn),
            "taux" => Some(Self::Taux),
            "heures" => Some(Self::Heures),
            "jours" => Some(Self::Jours),
            "nombre" => Some(Self::Nombre),
            "coefficient" => Some(Self::Coefficient),
            "sans" => Some(Self::Sans),
            _ => None,
        }
    }

    /// Nom dans les fichiers TOML.
    #[must_use]
    pub fn nom(self) -> &'static str {
        match self {
            Self::Euro => "euro",
            Self::EuroParHeure => "euro_par_heure",
            Self::EuroParJour => "euro_par_jour",
            Self::EuroParMois => "euro_par_mois",
            Self::EuroParAn => "euro_par_an",
            Self::Taux => "taux",
            Self::Heures => "heures",
            Self::Jours => "jours",
            Self::Nombre => "nombre",
            Self::Coefficient => "coefficient",
            Self::Sans => "sans",
        }
    }
}

/// Clé de sélection d'une valeur : une valeur par dimension déclarée par le paramètre.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Cle(BTreeMap<String, String>);

impl Cle {
    /// Construit une clé à partir de couples (dimension, valeur).
    #[must_use]
    pub fn nouvelle<I, D, V>(couples: I) -> Self
    where
        I: IntoIterator<Item = (D, V)>,
        D: Into<String>,
        V: Into<String>,
    {
        Self(
            couples
                .into_iter()
                .map(|(d, v)| (d.into(), v.into()))
                .collect(),
        )
    }

    /// Couples (dimension, valeur), triés par dimension.
    pub fn couples(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(d, v)| (d.as_str(), v.as_str()))
    }

    pub(crate) fn dimensions(&self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }
}

impl fmt::Display for Cle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("{")?;
        for (i, (d, v)) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{d}={v}")?;
        }
        f.write_str("}")
    }
}

/// Source citée d'une valeur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// Référence (texte juridique, rubrique BOSS…).
    pub reference: String,
    /// URL de la source.
    pub url: String,
    /// Date de consultation.
    pub consulte_le: Date,
}

/// Une tranche d'un barème : bornes semi-ouvertes `[borne_inf, borne_sup[`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tranche {
    /// Borne inférieure, incluse.
    pub borne_inf: Rationnel,
    /// Borne supérieure, exclue ; absente pour la dernière tranche.
    pub borne_sup: Option<Rationnel>,
    /// Valeur de la tranche.
    pub valeur: Rationnel,
}

/// Contenu typé d'une valeur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Contenu {
    /// Rationnel exact (écrit en décimal ou en fraction).
    Decimal(Rationnel),
    /// Entier.
    Entier(BigInt),
    /// Booléen.
    Booleen(bool),
    /// Texte.
    Texte(String),
    /// Barème.
    Bareme(Vec<Tranche>),
}

impl Contenu {
    /// Écriture lisible et canonique : rationnel irréductible (`4075`, `2/3`), `vrai`/`faux`, texte,
    /// ou tranches `[inf, sup[ = valeur` séparées par `;`.
    #[must_use]
    pub fn canonique(&self) -> String {
        match self {
            Self::Decimal(r) => crate::decimal::canonique(r),
            Self::Entier(n) => n.to_string(),
            Self::Booleen(b) => if *b { "vrai" } else { "faux" }.to_owned(),
            Self::Texte(t) => t.clone(),
            Self::Bareme(tranches) => tranches
                .iter()
                .map(|t| {
                    let sup = t
                        .borne_sup
                        .as_ref()
                        .map_or_else(String::new, crate::decimal::canonique);
                    format!(
                        "[{}, {sup}[ = {}",
                        crate::decimal::canonique(&t.borne_inf),
                        crate::decimal::canonique(&t.valeur)
                    )
                })
                .collect::<Vec<_>>()
                .join("; "),
        }
    }

    /// Vrai si l'écriture canonique de chaque nombre fait au plus 64 caractères (ADR-0009,
    /// révision 2). Contrôle les valeurs qui ne viennent pas des fichiers (surcharges en base).
    #[must_use]
    pub fn taille_valide(&self) -> bool {
        use crate::decimal::{TAILLE_MAX, canonique};
        match self {
            Self::Decimal(r) => canonique(r).len() <= TAILLE_MAX,
            Self::Entier(n) => n.to_string().len() <= TAILLE_MAX,
            Self::Bareme(tranches) => tranches.iter().all(|t| {
                canonique(&t.borne_inf).len() <= TAILLE_MAX
                    && t.borne_sup
                        .as_ref()
                        .is_none_or(|b| canonique(b).len() <= TAILLE_MAX)
                    && canonique(&t.valeur).len() <= TAILLE_MAX
            }),
            Self::Booleen(_) | Self::Texte(_) => true,
        }
    }

    pub(crate) fn correspond_a(&self, type_: TypeParametre) -> bool {
        matches!(
            (self, type_),
            (Self::Decimal(_), TypeParametre::Decimal)
                | (Self::Entier(_), TypeParametre::Entier)
                | (Self::Booleen(_), TypeParametre::Booleen)
                | (Self::Texte(_), TypeParametre::Texte)
                | (Self::Bareme(_), TypeParametre::Bareme)
        )
    }
}

/// Avis d'une relecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Avis {
    /// La valeur est conforme à la source.
    Conforme,
    /// La valeur n'est pas conforme.
    NonConforme,
}

/// Avis de relecture d'une valeur. Une entrée de valeur n'est jamais modifiée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validation {
    /// Relecteur ; doit différer de l'auteur de la saisie pour valider.
    pub relu_par: String,
    /// Date de la relecture.
    pub relu_le: Date,
    /// Relu sur la source officielle.
    pub primaire: bool,
    /// Avis rendu.
    pub avis: Avis,
}

/// Statut dérivé d'une valeur (jamais stocké).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statut {
    /// Relue sur la source primaire par une autre personne que l'auteur : le bulletin peut être émis.
    Validee,
    /// Non relue ou contestée : le bulletin peut être calculé mais pas émis (ADR-0007).
    NonValidee,
}

impl Statut {
    /// Nom stable (`validee` ou `non_validee`).
    #[must_use]
    pub fn nom(self) -> &'static str {
        match self {
            Self::Validee => "validee",
            Self::NonValidee => "non_validee",
        }
    }
}

/// Une valeur datée et sourcée d'un paramètre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Valeur {
    /// Identifiant unique, jamais réutilisé.
    pub id: String,
    /// Clé de sélection.
    pub cle: Cle,
    /// Début d'effet, inclus.
    pub effet_debut: Date,
    /// Fin d'effet, incluse ; `None` = sans fin.
    pub effet_fin: Option<Date>,
    /// Date de publication de la source.
    pub publie_le: Date,
    /// Instant d'entrée dans le référentiel (UTC) : axe du rejeu.
    pub saisi_le: OffsetDateTime,
    /// Auteur de la saisie.
    pub saisi_par: String,
    /// Contenu typé.
    pub contenu: Contenu,
    /// Source citée.
    pub source: Source,
    /// Relectures, dans l'ordre du fichier.
    pub validations: Vec<Validation>,
}

impl Valeur {
    /// Statut dérivé : la validation la plus récente l'emporte (`relu_le`, puis la dernière du
    /// fichier) ; elle doit être primaire, conforme et faite par une autre personne que l'auteur.
    #[must_use]
    pub fn statut(&self) -> Statut {
        let derniere = self
            .validations
            .iter()
            .enumerate()
            .max_by_key(|(i, v)| (v.relu_le, *i))
            .map(|(_, v)| v);
        match derniere {
            Some(v) if v.primaire && v.avis == Avis::Conforme && v.relu_par != self.saisi_par => {
                Statut::Validee
            }
            _ => Statut::NonValidee,
        }
    }

    pub(crate) fn couvre(&self, date_effet: Date) -> bool {
        self.effet_debut <= date_effet && self.effet_fin.is_none_or(|fin| date_effet <= fin)
    }
}

/// Annulation d'une valeur erronée : valable pour toute lecture faite à un instant supérieur ou
/// égal à `saisi_le`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Annulation {
    /// Identifiant de l'annulation.
    pub id: String,
    /// Identifiant de la valeur annulée.
    pub cible: String,
    /// Instant de saisie (UTC).
    pub saisi_le: OffsetDateTime,
    /// Auteur.
    pub saisi_par: String,
    /// Motif (source).
    pub source: Source,
}

/// Une entrée d'un paramètre : valeur ou annulation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entree {
    /// Valeur datée.
    Valeur(Valeur),
    /// Annulation d'une valeur.
    Annulation(Annulation),
}

/// Un paramètre déclaré par un fichier du référentiel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parametre {
    /// Identifiant kebab-case, jamais modifié.
    pub identifiant: String,
    /// Libellé.
    pub libelle: String,
    /// Type des valeurs.
    pub type_: TypeParametre,
    /// Unité de la valeur.
    pub unite: Unite,
    /// Unité des bornes (barème uniquement).
    pub unite_borne: Option<Unite>,
    /// Portée propre.
    pub portee: Portee,
    /// Portées qui peuvent le surcharger.
    pub surchargeable_par: Vec<Portee>,
    /// Dimensions de la clé, dans l'ordre déclaré.
    pub dimensions: Vec<String>,
    /// Domaine (dossier du fichier).
    pub domaine: String,
    /// Entrées du fichier, dans l'ordre.
    pub entrees: Vec<Entree>,
}
