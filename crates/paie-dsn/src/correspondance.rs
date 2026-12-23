//! Table de correspondance « lignes du bulletin → codes DSN » : une donnée sourcée
//! (`donnees/correspondance-P27V01.toml`), jamais du code. Voir l'en-tête du fichier pour la
//! grammaire des grandeurs et le sens des statuts.

use std::collections::{BTreeMap, BTreeSet};

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{CheckedAdd, CheckedMul, Signed};
use paie_moteur::{Bulletin, Ligne as LigneBulletin};
use paie_referentiel::time::{Date, OffsetDateTime};
use paie_referentiel::{Cle, Contenu, ErreurResolution, Referentiel, SansSurcharges};
use paie_types::{ModeArrondi, Montant};
use serde::Deserialize;
use snafu::{ResultExt, Snafu, ensure};

use crate::norme::Norme;

/// Texte de la table P27V01 (embarqué).
pub const P27V01: &str = include_str!("../donnees/correspondance-P27V01.toml");

/// Erreur de la table ou de son évaluation.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum ErreurCorrespondance {
    /// TOML illisible.
    #[snafu(display("table de correspondance illisible : {source}"))]
    Toml {
        /// Cause.
        source: toml::de::Error,
    },
    /// Incohérence de la table.
    #[snafu(display("table de correspondance : {motif}"))]
    Table {
        /// Motif.
        motif: String,
    },
    /// Grandeur illisible.
    #[snafu(display("grandeur inconnue : {texte}"))]
    GrandeurInconnue {
        /// Texte.
        texte: String,
    },
    /// Ligne du bulletin présente plusieurs fois.
    #[snafu(display("ligne {rubrique} présente plusieurs fois dans le bulletin"))]
    LigneEnDouble {
        /// Rubrique.
        rubrique: String,
    },
    /// Dépassement arithmétique.
    #[snafu(display("dépassement de capacité en sommant {contexte}"))]
    Depassement {
        /// Contexte.
        contexte: String,
    },
    /// Ventilation (principal + complément) incohérente avec la ligne du bulletin.
    #[snafu(display(
        "ventilation de {rubrique} incohérente avec le taux ou l'assiette du bulletin"
    ))]
    VentilationIncoherente {
        /// Rubrique.
        rubrique: String,
    },
    /// Taux d'une ventilation introuvable dans le référentiel à la date demandée (échec fermé).
    #[snafu(display("paramètre {parametre} du référentiel : {source}"))]
    Referentiel {
        /// Identifiant du paramètre.
        parametre: String,
        /// Cause.
        #[snafu(source(from(ErreurResolution, Box::new)))]
        source: Box<ErreurResolution>,
    },
    /// Paramètre du référentiel d'un autre type qu'un taux décimal.
    #[snafu(display("paramètre {parametre} du référentiel : taux décimal attendu"))]
    TypeParametre {
        /// Identifiant du paramètre.
        parametre: String,
    },
    /// Taux non représentable exactement en pourcentage à deux décimales.
    #[snafu(display("taux de {rubrique} non représentable en pourcentage à deux décimales"))]
    TauxInexact {
        /// Rubrique.
        rubrique: String,
    },
}

/// Statut de relecture d'une entrée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Statut {
    /// Relue sur la source primaire par la revue juridique.
    Validee,
    /// À relire : interdit un envoi réel.
    NonValidee,
}

/// Confiance dans la source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confiance {
    /// Organisme, version en vigueur.
    Primaire,
    /// Organisme, version antérieure.
    PrimaireAncien,
    /// Déduit.
    Infere,
}

/// Organisme d'une ligne du bulletin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrganismeLigne {
    /// Élément de rémunération.
    Remuneration,
    /// Cotisation recouvrée par l'Urssaf.
    Urssaf,
    /// Retraite complémentaire Agirc-Arrco.
    RetraiteComplementaire,
    /// Protection sociale complémentaire (prévoyance, frais de santé) : déclarée à l'organisme
    /// complémentaire du contrat du dossier (adhésion S21.G00.15, affiliation S21.G00.70, base 31
    /// et cotisation individuelle 059), selon une entrée `[[complementaire]]` de la table.
    Complementaire,
    /// Ligne calculée par le moteur que la DSN ne déclare pas encore (blocs ou codes non
    /// sourcés) : elle n'entre dans aucun bloc, le générateur l'écrit en avertissement avec son
    /// motif, ce qui interdit l'envoi réel. Jamais une omission silencieuse.
    NonDeclaree,
}

/// Condition d'application d'une entrée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    /// Entreprise de moins de 50 salariés.
    #[serde(rename = "effectif_moins_de_50")]
    EffectifMoinsDe50,
    /// Entreprise de 50 salariés et plus.
    #[serde(rename = "effectif_50_et_plus")]
    Effectif50EtPlus,
    /// Contrat assujetti à l'assurance chômage.
    AssujettiAssuranceChomage,
}

/// Une source.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Identifiant (`S1`).
    pub id: String,
    /// Référence.
    pub reference: String,
    /// URL.
    pub url: String,
}

/// Ligne du bulletin reconnue.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LigneReconnue {
    /// Code exact de la ligne.
    #[serde(default)]
    pub rubrique: Option<String>,
    /// Ou préfixe (`prime_`).
    #[serde(default)]
    pub prefixe: Option<String>,
    /// Organisme.
    pub organisme: OrganismeLigne,
    /// Déclaration écrite.
    #[serde(default = "vrai")]
    pub prise_en_charge: bool,
    /// Motif du refus.
    #[serde(default)]
    pub motif: Option<String>,
}

fn vrai() -> bool {
    true
}

/// Métadonnées communes d'une entrée.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entree {
    /// Code DSN (type de rémunération, code de base, code de cotisation, CTP…).
    #[serde(alias = "type", alias = "ctp")]
    pub code: String,
    /// Base de rattachement (cotisations individuelles, composants).
    #[serde(default)]
    pub base: Option<String>,
    /// Qualifiant d'assiette (cotisations agrégées).
    #[serde(default)]
    pub qualifiant: Option<String>,
    /// Lignes dont la présence déclenche l'entrée (vide : toujours émise).
    #[serde(default)]
    pub lignes: Vec<String>,
    /// Assiette.
    #[serde(default)]
    pub assiette: Vec<String>,
    /// Montant.
    pub montant: Vec<String>,
    /// Taux : somme de termes `<ligne>.taux_patronal`, `.taux_salarial`, `.taux_principal`,
    /// `.taux_complement`, écrite en pourcentage exact (aucun arrondi).
    #[serde(default)]
    pub taux: Vec<String>,
    /// Cotisation agrégée : écrire le montant (S21.G00.23.005). Réservé aux réductions (formats
    /// F et R du guide Urssaf v5.2, § 1.1) ; sinon seul l'assiette (et le taux) est écrite.
    #[serde(default)]
    pub montant_declare: bool,
    /// Code INSEE de la commune de l'établissement.
    #[serde(default)]
    pub commune: bool,
    /// Organisme de la cotisation individuelle (`urssaf`).
    #[serde(default)]
    pub organisme: Option<String>,
    /// Taux exigé (pourcentage écrit, `8.00`) : le taux calculé depuis `taux` doit lui être égal,
    /// sinon la DSN est refusée. Pour un code dont le libellé fixe le taux (CTP « forfait social
    /// 8 % ») : un taux du bulletin qui change ne se déclare jamais sous l'ancien code.
    #[serde(default)]
    pub taux_exige: Option<String>,
    /// Ventilation d'une autre cotisation : exclue des versements.
    #[serde(default)]
    pub ventilation: bool,
    /// Code de la cotisation ventilée (même base) : la ventilation doit valoir la part patronale
    /// de ses lignes.
    #[serde(default)]
    pub ventile: Option<String>,
    /// `deduction` : montant écrit sans signe, retranché du bordereau.
    #[serde(default)]
    pub sens: Option<String>,
    /// Condition.
    #[serde(default)]
    pub condition: Option<Condition>,
    /// Rémunération (S21.G00.51) qui porte le bloc activité (S21.G00.53) d'un contrat en heures :
    /// exactement une rémunération de la table, aucune autre entrée.
    #[serde(default)]
    pub porte_activite: bool,
    /// Statut.
    pub statut: Statut,
    /// Confiance.
    pub confiance: Confiance,
    /// Sources.
    pub sources: Vec<String>,
    /// Note.
    #[serde(default)]
    pub note: Option<String>,
}

/// Type du taux PAS.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntreePas {
    /// `personnalise` ou `non_personnalise`.
    pub type_taux: String,
    /// Territoire (taux non personnalisé).
    #[serde(default)]
    pub territoire: Option<String>,
    /// Code S21.G00.50.007.
    pub code: String,
    /// L'identifiant du taux (S21.G00.50.008, retour CRM de la DGFiP) accompagne ce type de taux,
    /// et lui seul.
    #[serde(default)]
    pub identifiant_requis: bool,
    /// Natures de contrat (S21.G00.40.007) admises avec ce type de taux, en liste fermée. Une
    /// autre nature refuse la DSN. Obligatoire, au chargement, pour tout type de taux sans
    /// identifiant (barème) ; absente pour un type à identifiant, toutes les natures sont admises.
    #[serde(default)]
    pub natures_contrat: Option<Vec<String>>,
    /// Statut.
    pub statut: Statut,
    /// Confiance.
    pub confiance: Confiance,
    /// Sources.
    pub sources: Vec<String>,
    /// Note.
    #[serde(default)]
    pub note: Option<String>,
}

/// Versement individu (S21.G00.50).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntreeVersement {
    /// Montant net versé (S21.G00.50.004) : somme de grandeurs du bulletin, selon la définition
    /// de la rubrique. Le générateur refuse le bulletin si ce montant diffère du net à payer avant
    /// impôt (élément que la définition ne place pas) ou si le net à payer n'est pas ce net moins
    /// le prélèvement à la source (versement non soumis, autre retenue).
    pub net_verse: Vec<String>,
    /// Statut.
    pub statut: Statut,
    /// Confiance.
    pub confiance: Confiance,
    /// Sources.
    pub sources: Vec<String>,
    /// Note.
    #[serde(default)]
    pub note: Option<String>,
}

/// Règles de cohérence du contrat (S21.G00.40).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntreeContrat {
    /// Natures de contrat (S21.G00.40.007) à durée indéterminée : un contrat marqué court (deux
    /// mois au plus) avec l'une d'elles est une entrée contradictoire, refusée.
    pub natures_sans_terme: Vec<String>,
    /// Statut.
    pub statut: Statut,
    /// Confiance.
    pub confiance: Confiance,
    /// Sources.
    pub sources: Vec<String>,
    /// Note.
    #[serde(default)]
    pub note: Option<String>,
}

/// Unité de mesure.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntreeUnite {
    /// `heures` ou `forfait_jours`.
    pub temps_travail: String,
    /// Code S21.G00.40.011.
    pub code: String,
    /// Statut.
    pub statut: Statut,
    /// Confiance.
    pub confiance: Confiance,
    /// Sources.
    pub sources: Vec<String>,
    /// Note.
    #[serde(default)]
    pub note: Option<String>,
}

/// Ventilation déclarative d'une cotisation du bulletin entre une part « principale » et un
/// « complément » déclarés sous des codes distincts (complément maladie et allocations familiales
/// sous les CTP 635 et 430 depuis 2026). Les deux taux sont des paramètres datés du référentiel
/// (ADR-0009), résolus à la date du fait générateur du bulletin ; la table ne porte que leurs
/// identifiants. Leur somme doit être exactement le taux patronal de la ligne du bulletin, sinon
/// la DSN est refusée.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ventilation {
    /// Ligne du bulletin.
    pub ligne: String,
    /// Identifiant du paramètre du référentiel : taux de la part principale.
    pub parametre_principal: String,
    /// Identifiant du paramètre du référentiel : taux du complément.
    pub parametre_complement: String,
    /// Statut.
    pub statut: Statut,
    /// Confiance.
    pub confiance: Confiance,
    /// Sources.
    pub sources: Vec<String>,
    /// Note.
    #[serde(default)]
    pub note: Option<String>,
}

/// Taux d'une ventilation, résolus dans le référentiel (fractions exactes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TauxVentiles {
    /// Part principale.
    pub principal: BigRational,
    /// Complément.
    pub complement: BigRational,
}

/// Taux ventilés d'un bulletin, par ligne du bulletin.
pub type Ventiles = BTreeMap<String, TauxVentiles>;

/// Nature d'un contrat collectif de protection sociale complémentaire souscrit par l'employeur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NatureContratComplementaire {
    /// Prévoyance (incapacité, invalidité, décès).
    Prevoyance,
    /// Frais de santé.
    Sante,
}

impl NatureContratComplementaire {
    /// Libellé court, pour les messages.
    #[must_use]
    pub fn libelle(self) -> &'static str {
        match self {
            Self::Prevoyance => "prévoyance",
            Self::Sante => "frais de santé",
        }
    }
}

/// Déclaration d'un contrat de protection sociale complémentaire (cahier technique, § 2.2.4) :
/// pour chaque salarié dont le bulletin porte l'une des `lignes`, une affiliation (S21.G00.70)
/// à l'adhésion du contrat de cette nature (S21.G00.15), une base assujettie `base` de montant
/// nul qui porte l'identifiant de l'affiliation (S21.G00.78.005), ses composants (S21.G00.79) et
/// une seule cotisation individuelle `code` (S21.G00.81, sans organisme ni assiette).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntreeComplementaire {
    /// Nature du contrat (une entrée par nature).
    pub contrat: NatureContratComplementaire,
    /// Code de base assujettie (S21.G00.78.001).
    pub base: String,
    /// Code de cotisation individuelle (S21.G00.81.001).
    pub code: String,
    /// Lignes du bulletin de ce contrat (organisme `complementaire`).
    pub lignes: Vec<String>,
    /// Montant de la cotisation individuelle (S21.G00.81.004) : grandeurs des seules `lignes`.
    pub montant: Vec<String>,
    /// Composants de base (S21.G00.79) : `type`, lignes, montant.
    #[serde(rename = "composant")]
    pub composants: Vec<Entree>,
    /// Statut.
    pub statut: Statut,
    /// Confiance.
    pub confiance: Confiance,
    /// Sources.
    pub sources: Vec<String>,
    /// Note.
    #[serde(default)]
    pub note: Option<String>,
}

/// Codes du bloc « adhésion » (S21.G00.15.004 : au moins un salarié couvert, ou aucun).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntreeAdhesion {
    /// Au moins un salarié de l'établissement est couvert ce mois.
    pub personnel_couvert: String,
    /// Aucun salarié de l'établissement n'est couvert ce mois.
    pub personnel_non_couvert: String,
    /// Statut.
    pub statut: Statut,
    /// Confiance.
    pub confiance: Confiance,
    /// Sources.
    pub sources: Vec<String>,
    /// Note.
    #[serde(default)]
    pub note: Option<String>,
}

/// Codes de l'envoi (S10.G00.00.005) : données de la norme, jamais de l'entrée.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntreeEnvoi {
    /// Code d'un envoi d'essai.
    pub code_essai: String,
    /// Code d'un envoi réel.
    pub code_reel: String,
    /// Statut.
    pub statut: Statut,
    /// Confiance.
    pub confiance: Confiance,
    /// Sources.
    pub sources: Vec<String>,
}

/// Règles propres à l'Urssaf.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntreeUrssaf {
    /// Modes de paiement (S21.G00.20.010) sans bloc de versement Urssaf (virement).
    pub modes_sans_versement: Vec<String>,
    /// Statut.
    pub statut: Statut,
    /// Confiance.
    pub confiance: Confiance,
    /// Sources.
    pub sources: Vec<String>,
    /// Note.
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Meta {
    norme: String,
    #[allow(dead_code)]
    consulte_le: String,
}

/// Table chargée et vérifiée.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Correspondance {
    meta: Meta,
    /// Sources.
    #[serde(rename = "source")]
    pub sources: Vec<Source>,
    /// Codes de l'envoi.
    pub envoi: EntreeEnvoi,
    /// Règles Urssaf.
    pub urssaf: EntreeUrssaf,
    /// Versement individu (S21.G00.50).
    pub versement: EntreeVersement,
    /// Cohérence du contrat (S21.G00.40).
    pub contrat: EntreeContrat,
    /// Ventilations déclaratives.
    #[serde(rename = "ventilation", default)]
    pub ventilations: Vec<Ventilation>,
    /// Lignes reconnues.
    #[serde(rename = "ligne")]
    pub lignes: Vec<LigneReconnue>,
    /// Rémunérations (S21.G00.51).
    #[serde(rename = "remuneration")]
    pub remunerations: Vec<Entree>,
    /// Éléments nets (S21.G00.58).
    #[serde(rename = "net")]
    pub nets: Vec<Entree>,
    /// Types de taux PAS.
    pub pas: Vec<EntreePas>,
    /// Unités de mesure.
    #[serde(rename = "unite")]
    pub unites: Vec<EntreeUnite>,
    /// Bases assujetties (S21.G00.78).
    #[serde(rename = "base")]
    pub bases: Vec<Entree>,
    /// Composants (S21.G00.79).
    #[serde(rename = "composant")]
    pub composants: Vec<Entree>,
    /// Cotisations individuelles (S21.G00.81).
    #[serde(rename = "individuelle")]
    pub individuelles: Vec<Entree>,
    /// Cotisations agrégées (S21.G00.23).
    #[serde(rename = "agregee")]
    pub agregees: Vec<Entree>,
    /// Codes du bloc adhésion (S21.G00.15).
    pub adhesion: EntreeAdhesion,
    /// Contrats de protection sociale complémentaire.
    #[serde(rename = "complementaire")]
    pub complementaires: Vec<EntreeComplementaire>,
}

/// Champ d'une ligne du bulletin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Champ {
    /// Base patronale, à défaut salariale.
    Assiette,
    /// Base salariale.
    Base,
    /// Retenue salariale.
    Salarial,
    /// Part patronale.
    Patronal,
    /// Salarial + patronal.
    Total,
    /// Gain.
    Gain,
    /// Part principale d'une ligne ventilée : total moins complément.
    Principal,
    /// Complément d'une ligne ventilée : assiette × taux du complément, arrondi au centime.
    Complement,
}

/// Une grandeur lue dans le bulletin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Grandeur {
    /// Salaire brut.
    Brut,
    /// Plafond de la période.
    Plafond,
    /// Net imposable.
    NetImposable,
    /// Net à payer.
    NetAPayer,
    /// Montant net social.
    MontantNetSocial,
    /// Base du PAS.
    PasBase,
    /// Montant du PAS.
    PasMontant,
    /// SMIC de référence de la RGDU.
    RgduSmic,
    /// Champ d'une ligne.
    Ligne(String, Champ),
}

/// Lit une grandeur et son signe (`-` en tête : soustraite).
///
/// # Errors
/// Grandeur inconnue.
pub fn lire_grandeur(texte: &str) -> Result<(bool, Grandeur), ErreurCorrespondance> {
    let (moins, t) = match texte.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, texte),
    };
    let g = match t {
        "brut" => Grandeur::Brut,
        "plafond" => Grandeur::Plafond,
        "net_imposable" => Grandeur::NetImposable,
        "net_a_payer" => Grandeur::NetAPayer,
        "montant_net_social" => Grandeur::MontantNetSocial,
        "pas.base" => Grandeur::PasBase,
        "pas.montant" => Grandeur::PasMontant,
        "rgdu.smic_mois" => Grandeur::RgduSmic,
        _ => {
            let (l, c) =
                t.split_once('.')
                    .ok_or_else(|| ErreurCorrespondance::GrandeurInconnue {
                        texte: texte.to_owned(),
                    })?;
            let champ = match c {
                "assiette" => Champ::Assiette,
                "base" => Champ::Base,
                "salarial" => Champ::Salarial,
                "patronal" => Champ::Patronal,
                "total" => Champ::Total,
                "gain" => Champ::Gain,
                "principal" => Champ::Principal,
                "complement" => Champ::Complement,
                _ => {
                    return GrandeurInconnueSnafu {
                        texte: texte.to_owned(),
                    }
                    .fail();
                }
            };
            Grandeur::Ligne(l.to_owned(), champ)
        }
    };
    Ok((moins, g))
}

/// Ligne du bulletin par son code (au plus une).
///
/// # Errors
/// Ligne présente plusieurs fois.
pub fn ligne<'a>(
    b: &'a Bulletin,
    rubrique: &str,
) -> Result<Option<&'a LigneBulletin>, ErreurCorrespondance> {
    let mut it = b.lignes.iter().filter(|l| l.rubrique == rubrique);
    let premiere = it.next();
    ensure!(
        it.next().is_none(),
        LigneEnDoubleSnafu {
            rubrique: rubrique.to_owned()
        }
    );
    Ok(premiere)
}

fn somme(a: Montant, b: Montant, contexte: &str) -> Result<Montant, ErreurCorrespondance> {
    a.ajouter(b).map_err(|_| ErreurCorrespondance::Depassement {
        contexte: contexte.to_owned(),
    })
}

/// Facteur d'un pourcentage et base décimale de l'écriture (pas des paramètres réglementaires).
const CENT: i64 = 100;
const DIX: i64 = 10;

/// Fraction écrite en pourcentage, deux décimales au moins et `max` au plus, sans arrondi
/// (`0.112` → `"11.20"`, `0.00016` → `"0.016"`) ; `None` si négative ou si elle demande plus de
/// `max` décimales.
#[must_use]
pub fn pourcentage_decimales(r: &BigRational, max: u32) -> Option<String> {
    if r.is_negative() {
        return None;
    }
    let mut echelle = BigInt::from(CENT);
    let mut decimales = 0u32;
    let mut valeur = r.checked_mul(&BigRational::from_integer(echelle.clone()))?;
    while !valeur.is_integer() || decimales < 2 {
        if decimales >= max {
            return None;
        }
        decimales = decimales.saturating_add(1);
        echelle = echelle.checked_mul(&BigInt::from(DIX))?;
        valeur = r.checked_mul(&BigRational::from_integer(echelle.clone()))?;
    }
    let n = valeur.to_integer().to_string();
    let largeur = usize::try_from(decimales).ok()?;
    let n = format!("{n:0>w$}", w = largeur.saturating_add(1));
    let (e, d) = n.split_at(n.len().saturating_sub(largeur));
    Some(format!("{e}.{d}"))
}

/// Fraction en pourcentage à deux décimales exactes (S21.G00.50.006, S21.G00.23.003).
#[must_use]
pub fn pourcentage(r: &BigRational) -> Option<String> {
    pourcentage_decimales(r, 2)
}

impl Correspondance {
    /// Ventilation d'une ligne, si la table en déclare une.
    #[must_use]
    pub fn ventilation(&self, ligne: &str) -> Option<&Ventilation> {
        self.ventilations.iter().find(|v| v.ligne == ligne)
    }

    /// Résout les taux des ventilations dans le référentiel « à la date d'effet D, tels que
    /// connus à l'instant C » (portée nationale, sans surcharge). Rend aussi les identifiants des
    /// valeurs retenues qui ne sont pas validées (elles interdisent l'envoi réel).
    ///
    /// # Errors
    /// Paramètre inconnu, valeur absente à D ou d'un autre type qu'un décimal : échec fermé.
    pub fn resoudre_ventilations(
        &self,
        referentiel: &Referentiel,
        date_effet: Date,
        connu_a: OffsetDateTime,
    ) -> Result<(Ventiles, Vec<String>), ErreurCorrespondance> {
        let mut ventiles = Ventiles::new();
        let mut non_validees = Vec::new();
        let mut taux = |parametre: &str| -> Result<BigRational, ErreurCorrespondance> {
            let v = referentiel
                .resoudre(
                    parametre,
                    &Cle::default(),
                    date_effet,
                    connu_a,
                    &SansSurcharges,
                )
                .context(ReferentielSnafu { parametre })?;
            if v.statut() != paie_referentiel::Statut::Validee {
                non_validees.push(v.valeur.id.clone());
            }
            match v.contenu() {
                Contenu::Decimal(r) => Ok(r.clone()),
                _ => TypeParametreSnafu { parametre }.fail(),
            }
        };
        for v in &self.ventilations {
            let principal = taux(&v.parametre_principal)?;
            let complement = taux(&v.parametre_complement)?;
            ventiles.insert(
                v.ligne.clone(),
                TauxVentiles {
                    principal,
                    complement,
                },
            );
        }
        Ok((ventiles, non_validees))
    }

    /// Complément d'une ligne ventilée : assiette patronale × taux du complément, arrondi au
    /// centime le plus proche (demi-centime s'éloignant de zéro), comme chaque cotisation du
    /// bulletin (même convention que `Arrondis.montant_au_taux` des règles, ADR-0008). Vérifie que
    /// les deux taux résolus somment exactement au taux patronal de la ligne : un taux total ou
    /// une répartition modifiés d'un seul côté sont refusés.
    fn complement(
        &self,
        l: &LigneBulletin,
        ventiles: &Ventiles,
    ) -> Result<Montant, ErreurCorrespondance> {
        let incoherent = || ErreurCorrespondance::VentilationIncoherente {
            rubrique: l.rubrique.clone(),
        };
        self.ventilation(&l.rubrique).ok_or_else(incoherent)?;
        let v = ventiles.get(&l.rubrique).ok_or_else(incoherent)?;
        let (tp, tc) = (&v.principal, &v.complement);
        let taux_ligne = l.taux_patronal.as_ref().ok_or_else(incoherent)?;
        ensure!(
            tp.checked_add(tc).as_ref() == Some(taux_ligne.valeur()),
            VentilationIncoherenteSnafu {
                rubrique: l.rubrique.clone()
            }
        );
        let assiette = l.base_patronale.ok_or_else(incoherent)?;
        // euros = assiette (centimes) / 100 × tc.
        let numer = BigInt::from(assiette.centimes())
            .checked_mul(tc.numer())
            .ok_or_else(incoherent)?;
        let denom = tc
            .denom()
            .checked_mul(&BigInt::from(CENT))
            .ok_or_else(incoherent)?;
        let (n, d) = (i128::try_from(numer).ok(), i128::try_from(denom).ok());
        let (Some(n), Some(d)) = (n, d) else {
            return Err(incoherent());
        };
        Montant::depuis_rationnel_arrondi(n, d, ModeArrondi::PlusProcheDemiHorsZero)
            .map_err(|_| incoherent())
    }

    /// Valeur d'une grandeur (zéro si la ligne est absente).
    ///
    /// # Errors
    /// Ligne en double, dépassement, ventilation incohérente.
    pub fn valeur(
        &self,
        b: &Bulletin,
        g: &Grandeur,
        ventiles: &Ventiles,
    ) -> Result<Montant, ErreurCorrespondance> {
        Ok(match g {
            Grandeur::Brut => b.brut,
            Grandeur::Plafond => b.plafond_periode,
            Grandeur::NetImposable => b.net_imposable,
            Grandeur::NetAPayer => b.net_a_payer,
            Grandeur::MontantNetSocial => b.montant_net_social,
            Grandeur::PasBase => b.pas.base,
            Grandeur::PasMontant => b.pas.montant,
            Grandeur::RgduSmic => b.rgdu.smic_mois,
            Grandeur::Ligne(r, c) => {
                let Some(l) = ligne(b, r)? else {
                    return Ok(Montant::ZERO);
                };
                let z = Montant::ZERO;
                let total = somme(
                    l.retenue_salariale.unwrap_or(z),
                    l.part_patronale.unwrap_or(z),
                    r,
                )?;
                match c {
                    Champ::Assiette => l.base_patronale.or(l.base).unwrap_or(z),
                    Champ::Base => l.base.unwrap_or(z),
                    Champ::Salarial => l.retenue_salariale.unwrap_or(z),
                    Champ::Patronal => l.part_patronale.unwrap_or(z),
                    Champ::Gain => l.gain.unwrap_or(z),
                    Champ::Total => total,
                    Champ::Complement => self.complement(l, ventiles)?,
                    Champ::Principal => {
                        total
                            .soustraire(self.complement(l, ventiles)?)
                            .map_err(|_| ErreurCorrespondance::Depassement {
                                contexte: r.clone(),
                            })?
                    }
                }
            }
        })
    }

    /// Somme signée d'une liste de grandeurs.
    ///
    /// # Errors
    /// Grandeur inconnue, ligne en double, dépassement, ventilation incohérente.
    pub fn evaluer(
        &self,
        b: &Bulletin,
        grandeurs: &[String],
        ventiles: &Ventiles,
    ) -> Result<Montant, ErreurCorrespondance> {
        let mut total = Montant::ZERO;
        for t in grandeurs {
            let (moins, g) = lire_grandeur(t)?;
            let v = self.valeur(b, &g, ventiles)?;
            total = if moins {
                total
                    .soustraire(v)
                    .map_err(|_| ErreurCorrespondance::Depassement {
                        contexte: t.clone(),
                    })?
            } else {
                somme(total, v, t)?
            };
        }
        Ok(total)
    }

    /// Taux d'une entrée : somme exacte des termes (`<ligne>.taux_patronal`, `.taux_salarial`,
    /// `.taux_principal`, `.taux_complement`) des lignes présentes, écrite en pourcentage avec au
    /// plus `max` décimales ; `None` si aucune ligne n'est présente.
    ///
    /// # Errors
    /// Terme illisible, taux non représentable exactement, ventilation absente.
    pub fn taux(
        &self,
        b: &Bulletin,
        termes: &[String],
        max: u32,
        ventiles: &Ventiles,
    ) -> Result<Option<String>, ErreurCorrespondance> {
        let mut total: Option<BigRational> = None;
        for terme in termes {
            let inconnu = || ErreurCorrespondance::GrandeurInconnue {
                texte: terme.clone(),
            };
            let (r, champ) = terme.split_once('.').ok_or_else(inconnu)?;
            let Some(l) = ligne(b, r)? else {
                continue;
            };
            let v = match champ {
                "taux_patronal" => l.taux_patronal.as_ref().map(|n| n.valeur().clone()),
                "taux_salarial" => l.taux_salarial.as_ref().map(|n| n.valeur().clone()),
                "taux_principal" | "taux_complement" => {
                    self.ventilation(r).ok_or_else(inconnu)?;
                    let ve = ventiles.get(r).ok_or_else(inconnu)?;
                    Some(if champ == "taux_principal" {
                        ve.principal.clone()
                    } else {
                        ve.complement.clone()
                    })
                }
                _ => return Err(inconnu()),
            };
            let Some(v) = v else {
                continue;
            };
            total = Some(match total {
                Some(x) => x.checked_add(&v).ok_or_else(inconnu)?,
                None => v,
            });
        }
        match total {
            None => Ok(None),
            Some(t) => pourcentage_decimales(&t, max).map(Some).ok_or_else(|| {
                ErreurCorrespondance::TauxInexact {
                    rubrique: termes.join("+"),
                }
            }),
        }
    }
}

impl Correspondance {
    /// Table P27V01 embarquée, vérifiée contre la norme.
    ///
    /// # Errors
    /// Table illisible ou incohérente.
    pub fn p27v01(norme: &Norme) -> Result<Self, ErreurCorrespondance> {
        Self::charger(P27V01, norme)
    }

    /// Charge et vérifie une table : sources connues, grandeurs lisibles, lignes reconnues,
    /// codes présents dans les énumérations du catalogue, couverture des lignes Urssaf et
    /// Agirc-Arrco.
    ///
    /// # Errors
    /// Toute incohérence refuse la table entière.
    pub fn charger(texte: &str, norme: &Norme) -> Result<Self, ErreurCorrespondance> {
        let c: Self = toml::from_str(texte).context(TomlSnafu)?;
        let err = |motif: String| ErreurCorrespondance::Table { motif };
        let sources: BTreeSet<&str> = c.sources.iter().map(|s| s.id.as_str()).collect();
        ensure!(
            sources.len() == c.sources.len(),
            TableSnafu {
                motif: "source en double".to_owned()
            }
        );
        ensure!(
            norme
                .rubrique("S10.G00.00.006")
                .and_then(|r| norme.type_de(r))
                .and_then(|t| t.valeurs.as_ref())
                .is_some_and(|v| v.contains(&c.meta.norme)),
            TableSnafu {
                motif: format!("norme {} inconnue du catalogue", c.meta.norme)
            }
        );
        let mut exactes = BTreeSet::new();
        for l in &c.lignes {
            match (&l.rubrique, &l.prefixe) {
                (Some(r), None) => {
                    ensure!(
                        exactes.insert(r.clone()),
                        TableSnafu {
                            motif: format!("ligne {r} en double")
                        }
                    );
                }
                (None, Some(_)) => {}
                _ => return Err(err("ligne : rubrique ou préfixe, exactement un".to_owned())),
            }
            ensure!(
                l.prise_en_charge || l.motif.is_some(),
                TableSnafu {
                    motif: "ligne non prise en charge sans motif".to_owned()
                }
            );
        }
        let enumeration = |rubrique: &str, code: &str| -> bool {
            norme
                .rubrique(rubrique)
                .and_then(|r| norme.type_de(r))
                .and_then(|t| t.valeurs.as_ref())
                .is_some_and(|v| v.contains(code))
        };
        let verifier = |e: &Entree, rubrique_code: &str| -> Result<(), ErreurCorrespondance> {
            for s in &e.sources {
                ensure!(
                    sources.contains(s.as_str()),
                    TableSnafu {
                        motif: format!("{} : source {s} inconnue", e.code)
                    }
                );
            }
            ensure!(
                !e.sources.is_empty(),
                TableSnafu {
                    motif: format!("{} : aucune source", e.code)
                }
            );
            if rubrique_code != "S21.G00.23.001" {
                ensure!(
                    enumeration(rubrique_code, &e.code),
                    TableSnafu {
                        motif: format!(
                            "{} : code absent de l'énumération de {rubrique_code}",
                            e.code
                        )
                    }
                );
            }
            for g in e.assiette.iter().chain(&e.montant) {
                let (_, g) = lire_grandeur(g)?;
                if let Grandeur::Ligne(r, _) = g {
                    ensure!(
                        exactes.contains(&r),
                        TableSnafu {
                            motif: format!("{} : ligne {r} non reconnue", e.code)
                        }
                    );
                }
            }
            for r in &e.lignes {
                ensure!(
                    exactes.contains(r),
                    TableSnafu {
                        motif: format!("{} : ligne {r} non reconnue", e.code)
                    }
                );
            }
            Ok(())
        };
        let source_connue = |liste: &[String], quoi: &str| -> Result<(), ErreurCorrespondance> {
            ensure!(
                !liste.is_empty() && liste.iter().all(|s| sources.contains(s.as_str())),
                TableSnafu {
                    motif: format!("{quoi} : source absente ou inconnue")
                }
            );
            Ok(())
        };
        source_connue(&c.envoi.sources, "envoi")?;
        source_connue(&c.urssaf.sources, "urssaf")?;
        source_connue(&c.versement.sources, "versement")?;
        source_connue(&c.contrat.sources, "contrat")?;
        ensure!(
            !c.versement.net_verse.is_empty(),
            TableSnafu {
                motif: "versement : montant net versé sans grandeur".to_owned()
            }
        );
        for g in &c.versement.net_verse {
            let (_, g) = lire_grandeur(g)?;
            if let Grandeur::Ligne(r, _) = g {
                ensure!(
                    exactes.contains(&r),
                    TableSnafu {
                        motif: format!("versement : ligne {r} non reconnue")
                    }
                );
            }
        }
        ensure!(
            !c.contrat.natures_sans_terme.is_empty(),
            TableSnafu {
                motif: "contrat : aucune nature sans terme".to_owned()
            }
        );
        for n in &c.contrat.natures_sans_terme {
            ensure!(
                enumeration("S21.G00.40.007", n),
                TableSnafu {
                    motif: format!("contrat : nature {n} hors énumération")
                }
            );
        }
        ensure!(
            enumeration("S10.G00.00.005", &c.envoi.code_essai)
                && enumeration("S10.G00.00.005", &c.envoi.code_reel)
                && c.envoi.code_essai != c.envoi.code_reel,
            TableSnafu {
                motif: "codes d'envoi essai et réel absents de l'énumération ou confondus"
                    .to_owned()
            }
        );
        for m in &c.urssaf.modes_sans_versement {
            ensure!(
                enumeration("S21.G00.20.010", m),
                TableSnafu {
                    motif: format!("mode de paiement {m} hors énumération")
                }
            );
        }
        let mut parametres = BTreeSet::new();
        let mut lignes_ventilees = BTreeSet::new();
        for v in &c.ventilations {
            source_connue(&v.sources, &v.ligne)?;
            let identifiant = |p: &str| {
                !p.is_empty()
                    && p.bytes()
                        .all(|o| o.is_ascii_lowercase() || o.is_ascii_digit() || o == b'-')
            };
            ensure!(
                exactes.contains(&v.ligne)
                    && lignes_ventilees.insert(v.ligne.as_str())
                    && identifiant(&v.parametre_principal)
                    && identifiant(&v.parametre_complement)
                    && parametres.insert(v.parametre_principal.as_str())
                    && parametres.insert(v.parametre_complement.as_str()),
                TableSnafu {
                    motif: format!(
                        "ventilation de {} : ligne inconnue ou en double, paramètre illisible ou partagé",
                        v.ligne
                    )
                }
            );
        }
        for e in c.individuelles.iter().chain(&c.agregees) {
            for terme in &e.taux {
                let ok = terme.split_once('.').is_some_and(|(l, champ)| {
                    exactes.contains(l)
                        && matches!(
                            champ,
                            "taux_patronal"
                                | "taux_salarial"
                                | "taux_principal"
                                | "taux_complement"
                        )
                        && (!champ.starts_with("taux_p")
                            || champ == "taux_patronal"
                            || c.ventilations.iter().any(|v| v.ligne == l))
                });
                ensure!(
                    ok,
                    TableSnafu {
                        motif: format!("{} : terme de taux illisible {terme}", e.code)
                    }
                );
            }
        }
        for e in &c.remunerations {
            verifier(e, "S21.G00.51.011")?;
        }
        ensure!(
            c.remunerations.iter().filter(|e| e.porte_activite).count() == 1
                && c.remunerations
                    .iter()
                    .filter(|e| e.porte_activite)
                    .all(|e| e.condition.is_none())
                && c.nets
                    .iter()
                    .chain(&c.bases)
                    .chain(&c.composants)
                    .chain(&c.individuelles)
                    .chain(&c.agregees)
                    .all(|e| !e.porte_activite),
            TableSnafu {
                motif: "exactement une rémunération sans condition porte l'activité".to_owned()
            }
        );
        for e in &c.nets {
            verifier(e, "S21.G00.58.003")?;
        }
        for e in &c.bases {
            verifier(e, "S21.G00.78.001")?;
        }
        for e in &c.composants {
            verifier(e, "S21.G00.79.001")?;
        }
        for e in &c.individuelles {
            verifier(e, "S21.G00.81.001")?;
            let base = e.base.as_deref().unwrap_or_default();
            ensure!(
                !e.ventilation
                    || e.ventile.as_ref().is_some_and(|v| c
                        .individuelles
                        .iter()
                        .any(|x| &x.code == v && x.base == e.base && !x.ventilation)),
                TableSnafu {
                    motif: format!(
                        "{} : ventilation sans cotisation ventilée de même base",
                        e.code
                    )
                }
            );
            ensure!(
                c.bases.iter().any(|b| b.code == base),
                TableSnafu {
                    motif: format!("{} : base {base} non déclarée", e.code)
                }
            );
        }
        for e in &c.agregees {
            verifier(e, "S21.G00.23.001")?;
            ensure!(
                e.qualifiant
                    .as_deref()
                    .is_some_and(|q| enumeration("S21.G00.23.002", q)),
                TableSnafu {
                    motif: format!("CTP {} : qualifiant absent ou hors énumération", e.code)
                }
            );
        }
        for e in c.individuelles.iter().chain(&c.agregees) {
            if let Some(t) = &e.taux_exige {
                ensure!(
                    !e.taux.is_empty()
                        && t.split_once('.').is_some_and(|(a, b)| {
                            !a.is_empty()
                                && b.len() >= 2
                                && a.bytes().chain(b.bytes()).all(|o| o.is_ascii_digit())
                        }),
                    TableSnafu {
                        motif: format!("{} : taux exigé {t} sans taux ou illisible", e.code)
                    }
                );
            }
        }
        source_connue(&c.adhesion.sources, "adhésion")?;
        ensure!(
            enumeration("S21.G00.15.004", &c.adhesion.personnel_couvert)
                && enumeration("S21.G00.15.004", &c.adhesion.personnel_non_couvert)
                && c.adhesion.personnel_couvert != c.adhesion.personnel_non_couvert,
            TableSnafu {
                motif: "adhésion : codes du personnel couvert hors énumération ou confondus"
                    .to_owned()
            }
        );
        let mut natures = BTreeSet::new();
        let mut lignes_complementaires = BTreeSet::new();
        for e in &c.complementaires {
            let quoi = e.contrat.libelle();
            source_connue(&e.sources, quoi)?;
            ensure!(
                natures.insert(e.contrat),
                TableSnafu {
                    motif: format!("{quoi} : contrat déclaré deux fois")
                }
            );
            ensure!(
                enumeration("S21.G00.78.001", &e.base)
                    && enumeration("S21.G00.81.001", &e.code)
                    && !c.bases.iter().any(|b| b.code == e.base),
                TableSnafu {
                    motif: format!(
                        "{quoi} : base ou code hors énumération, ou base partagée avec [[base]]"
                    )
                }
            );
            ensure!(
                !e.lignes.is_empty() && !e.montant.is_empty() && !e.composants.is_empty(),
                TableSnafu {
                    motif: format!("{quoi} : lignes, montant et composants requis")
                }
            );
            for r in &e.lignes {
                ensure!(
                    c.lignes
                        .iter()
                        .any(|l| l.rubrique.as_deref() == Some(r.as_str())
                            && l.organisme == OrganismeLigne::Complementaire
                            && l.prise_en_charge)
                        && lignes_complementaires.insert(r.clone()),
                    TableSnafu {
                        motif: format!(
                            "{quoi} : ligne {r} non complémentaire, non prise en charge ou partagée"
                        )
                    }
                );
            }
            // Montant et composants ne lisent que les lignes du contrat : la cotisation 059
            // réconcilie exactement avec elles.
            let du_contrat = |g: &String| -> Result<bool, ErreurCorrespondance> {
                Ok(match lire_grandeur(g)?.1 {
                    Grandeur::Ligne(r, _) => e.lignes.contains(&r),
                    _ => false,
                })
            };
            for g in &e.montant {
                ensure!(
                    du_contrat(g)?,
                    TableSnafu {
                        motif: format!("{quoi} : montant {g} hors des lignes du contrat")
                    }
                );
            }
            for k in &e.composants {
                verifier(k, "S21.G00.79.001")?;
                ensure!(
                    !k.lignes.is_empty()
                        && k.lignes.iter().all(|r| e.lignes.contains(r))
                        && k.assiette.is_empty()
                        && k.taux.is_empty()
                        && k.condition.is_none(),
                    TableSnafu {
                        motif: format!("{quoi} : composant {} mal formé", k.code)
                    }
                );
                for g in &k.montant {
                    ensure!(
                        du_contrat(g)?,
                        TableSnafu {
                            motif: format!(
                                "{quoi} : composant {} lit {g} hors des lignes du contrat",
                                k.code
                            )
                        }
                    );
                }
            }
        }
        for p in &c.pas {
            ensure!(
                enumeration("S21.G00.50.007", &p.code),
                TableSnafu {
                    motif: format!("type de taux PAS {} hors énumération", p.code)
                }
            );
            ensure!(
                p.identifiant_requis || p.natures_contrat.as_ref().is_some_and(|n| !n.is_empty()),
                TableSnafu {
                    motif: format!(
                        "type de taux PAS {} sans identifiant : liste natures_contrat obligatoire",
                        p.code
                    )
                }
            );
            for n in p.natures_contrat.iter().flatten() {
                ensure!(
                    enumeration("S21.G00.40.007", n),
                    TableSnafu {
                        motif: format!("type de taux PAS {} : nature {n} hors énumération", p.code)
                    }
                );
            }
        }
        for u in &c.unites {
            ensure!(
                enumeration("S21.G00.40.011", &u.code),
                TableSnafu {
                    motif: format!("unité {} hors énumération", u.code)
                }
            );
        }
        // Couverture : chaque ligne Urssaf prise en charge a une cotisation individuelle et une
        // agrégée ; chaque ligne Agirc-Arrco, une cotisation individuelle.
        for l in &c.lignes {
            let (Some(r), true) = (&l.rubrique, l.prise_en_charge) else {
                continue;
            };
            let dans = |v: &[Entree]| v.iter().any(|e| e.lignes.contains(r));
            match l.organisme {
                OrganismeLigne::Urssaf => ensure!(
                    dans(&c.individuelles) && dans(&c.agregees),
                    TableSnafu {
                        motif: format!("ligne Urssaf {r} sans cotisation individuelle ou agrégée")
                    }
                ),
                OrganismeLigne::RetraiteComplementaire => ensure!(
                    dans(&c.individuelles),
                    TableSnafu {
                        motif: format!("ligne {r} sans cotisation individuelle")
                    }
                ),
                OrganismeLigne::Complementaire => ensure!(
                    lignes_complementaires.contains(r),
                    TableSnafu {
                        motif: format!("ligne complémentaire {r} sans contrat [[complementaire]]")
                    }
                ),
                OrganismeLigne::Remuneration => {}
                OrganismeLigne::NonDeclaree => ensure!(
                    l.motif.is_some(),
                    TableSnafu {
                        motif: format!("ligne non déclarée {r} sans motif")
                    }
                ),
            }
        }
        Ok(c)
    }

    /// Version de la norme de la table (`P27V01`).
    #[must_use]
    pub fn norme(&self) -> &str {
        &self.meta.norme
    }

    /// Ligne reconnue correspondant à un code de ligne du bulletin.
    #[must_use]
    pub fn reconnaitre(&self, rubrique: &str) -> Option<&LigneReconnue> {
        self.lignes.iter().find(|l| {
            l.rubrique.as_deref() == Some(rubrique)
                || l.prefixe
                    .as_deref()
                    .is_some_and(|p| rubrique.starts_with(p))
        })
    }
}

/// Vrai si un montant est nul.
#[must_use]
pub fn nul(m: Montant) -> bool {
    m == Montant::ZERO
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn dsn_correspondance_charge_et_verifiee() {
        let n = Norme::p27v01().unwrap();
        let c = Correspondance::p27v01(&n).unwrap();
        assert!(c.individuelles.iter().any(|e| e.code == "018"));
        // Toutes les entrées sont aujourd'hui non validées : aucun envoi réel possible.
        assert!(
            c.individuelles
                .iter()
                .all(|e| e.statut == Statut::NonValidee)
        );
    }

    #[test]
    fn dsn_correspondance_incoherente_refusee() {
        let n = Norme::p27v01().unwrap();
        // Code de cotisation absent de l'énumération.
        let t = P27V01.replacen("code = \"075\"", "code = \"999\"", 1);
        assert!(Correspondance::charger(&t, &n).is_err());
        // Source inconnue.
        let t = P27V01.replacen("sources = [\"S3\"]", "sources = [\"S99\"]", 1);
        assert!(Correspondance::charger(&t, &n).is_err());
        // Ligne Urssaf sans cotisation agrégée.
        let t = P27V01.replacen("ctp = \"937\"", "ctp = \"938\"", 1).replacen(
            "lignes = [\"ags\"]\nassiette = [\"ags.assiette\"]\nmontant = [\"ags.total\"]\nstatut = \"non_validee\"\nconfiance = \"primaire_ancien\"",
            "lignes = [\"chomage\"]\nassiette = [\"ags.assiette\"]\nmontant = [\"ags.total\"]\nstatut = \"non_validee\"\nconfiance = \"primaire_ancien\"",
            1,
        );
        assert!(Correspondance::charger(&t, &n).is_err());
        // Grandeur inconnue.
        let t = P27V01.replacen(
            "montant = [\"maladie.principal\"]",
            "montant = [\"maladie.principl\"]",
            1,
        );
        assert!(Correspondance::charger(&t, &n).is_err());
        // Champ inconnu.
        let t = P27V01.replacen("confiance = \"primaire\"", "confianse = \"primaire\"", 1);
        assert!(Correspondance::charger(&t, &n).is_err());
        // Codes d'envoi essai et réel confondus.
        let t = P27V01.replacen("code_reel = \"02\"", "code_reel = \"01\"", 1);
        assert!(Correspondance::charger(&t, &n).is_err());
        // Terme de taux d'une ligne inconnue.
        let t = P27V01.replacen(
            "taux = [\"maladie.taux_principal\"]",
            "taux = [\"maladi.taux_principal\"]",
            1,
        );
        assert!(Correspondance::charger(&t, &n).is_err());
        // Ventilation : paramètre illisible, ou même paramètre pour les deux parts.
        let t = P27V01.replacen(
            "parametre_complement = \"maladie-employeur-complement-ctp-635\"",
            "parametre_complement = \"6.00\"",
            1,
        );
        assert!(Correspondance::charger(&t, &n).is_err());
        let t = P27V01.replacen(
            "parametre_complement = \"maladie-employeur-complement-ctp-635\"",
            "parametre_complement = \"maladie-employeur-part-ctp-100\"",
            1,
        );
        assert!(Correspondance::charger(&t, &n).is_err());
        // Complémentaire : composant hors énumération, contrat en double, ligne sans contrat,
        // montant hors des lignes du contrat, taux exigé sans taux.
        let t = P27V01.replacen("type = \"24\"", "type = \"99\"", 1);
        assert!(Correspondance::charger(&t, &n).is_err());
        let t = P27V01.replacen("contrat = \"sante\"", "contrat = \"prevoyance\"", 1);
        assert!(Correspondance::charger(&t, &n).is_err());
        let t = P27V01.replacen(
            "lignes = [\"prevoyance_t1\", \"prevoyance_t2\"]",
            "lignes = [\"prevoyance_t1\"]",
            1,
        );
        assert!(Correspondance::charger(&t, &n).is_err());
        let t = P27V01.replacen(
            "montant = [\"prevoyance_t1.total\", \"prevoyance_t2.total\"]",
            "montant = [\"prevoyance_t1.total\", \"frais_sante.total\"]",
            1,
        );
        assert!(Correspondance::charger(&t, &n).is_err());
        let t = P27V01.replacen(
            "taux = [\"forfait_social.taux_patronal\"]\ntaux_exige",
            "taux_exige",
            1,
        );
        assert!(Correspondance::charger(&t, &n).is_err());
        let t = P27V01.replacen(
            "personnel_non_couvert = \"02\"",
            "personnel_non_couvert = \"01\"",
            1,
        );
        assert!(Correspondance::charger(&t, &n).is_err());
    }
}
