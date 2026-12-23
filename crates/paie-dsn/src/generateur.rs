//! Générateur de la DSN mensuelle : bulletins d'un établissement pour un mois → fichier DSN.
//!
//! Fonction **pure et déterministe** : ni horloge (la date de constitution est un paramètre), ni
//! disque, ni aléa ; même entrée, mêmes octets. Elle ne **calcule aucun montant** : elle reprend les
//! montants du bulletin et les additionne selon la table de correspondance
//! ([`crate::correspondance`]), sans arrondi ni taux.
//!
//! **Échec fermé** : une ligne de bulletin inconnue ou non prise en charge, un bulletin calculé
//! sur d'autres entrées ou un autre mois, un paramètre absent, une anomalie bloquante du
//! validateur natif sur le fichier produit : aucune DSN. Un envoi **réel** exige en plus des
//! bulletins émissibles (ADR-0007) et des entrées de table `validee` ; sinon seul un envoi d'essai
//! est produit, avec ses avertissements. Le dossier qui demande le réel
//! ([`DsnMensuelleEntree::demande_envoi_reel`]) sans que ces conditions soient réunies est refusé.
//!
//! **Entrée : des [`BulletinScelle`] seulement.** Le générateur ne lit que la sortie scellée du
//! moteur (`paie_moteur::calculer_scelle`) : son statut d'émissibilité est recalculé par le moteur
//! et lié à l'empreinte des entrées ; un sceau qui ne se vérifie plus bloque la DSN. On ne peut ni
//! déclarer un `Bulletin` nu, ni fabriquer, désérialiser ou modifier un bulletin scellé :
//!
//! ```compile_fail,E0308
//! // Un bulletin non scellé n'est pas une entrée du générateur.
//! fn f(
//!     n: &paie_dsn::Norme,
//!     t: &paie_dsn::Correspondance,
//!     r: &paie_referentiel::Referentiel,
//!     e: &paie_dsn::DsnMensuelleEntree,
//!     b: paie_moteur::Bulletin,
//! ) {
//!     let _ = paie_dsn::generer(n, t, r, e, &[b]);
//! }
//! ```
//!
//! ```compile_fail,E0308
//! // Ni un couple entrées + bulletin assemblé à la main.
//! fn f(
//!     n: &paie_dsn::Norme,
//!     t: &paie_dsn::Correspondance,
//!     r: &paie_referentiel::Referentiel,
//!     e: &paie_dsn::DsnMensuelleEntree,
//!     x: paie_moteur::EntreesBulletin,
//!     b: paie_moteur::Bulletin,
//! ) {
//!     let _ = paie_dsn::generer(n, t, r, e, &[(x, b)]);
//! }
//! ```
//!
//! ```compile_fail,E0277
//! // Un bulletin scellé ne se désérialise pas (pas de sceau forgé depuis un fichier).
//! let s: paie_moteur::BulletinScelle = serde_json::from_str("{}").unwrap();
//! ```
//!
//! ```compile_fail,E0451
//! // Ni ne se construit hors du moteur.
//! let s = paie_moteur::BulletinScelle { emissible: true };
//! ```
//!
//! ```compile_fail,E0594
//! // Ni ne se rend émissible à travers son accès en lecture.
//! fn f(s: &paie_moteur::BulletinScelle) {
//!     s.bulletin().emissible = true;
//! }
//! ```
//!
//! **Seule API de production : [`generer`].** Le modèle, l'assemblage et l'écriture du format
//! physique sont privés à la crate ; le code « essai ou réel » ne vient jamais de l'entrée ; un
//! [`DsnGeneree`] ne se fabrique pas hors de [`generer`] :
//!
//! ```compile_fail,E0603
//! // L'assemblage du modèle est privé.
//! let _ = paie_dsn::generateur::construire;
//! ```
//!
//! ```compile_fail,E0603
//! // Le modèle typé est privé.
//! fn f(_: paie_dsn::modele::DsnMensuelle) {}
//! ```
//!
//! ```compile_fail,E0603
//! // L'écriture du format physique est privée.
//! let _ = paie_dsn::physique::ecrire(&[]);
//! ```
//!
//! ```compile_fail,E0451
//! // Une DSN « produite » ne se construit pas à la main.
//! let _ = paie_dsn::DsnGeneree { octets: Vec::new() };
//! ```
//!
//! ```compile_fail,E0560
//! // L'entrée ne choisit pas le code d'envoi.
//! let _ = paie_dsn::generateur::EnvoiEntree {
//!     essai_ou_reel: "02".to_owned(),
//!     logiciel: String::new(),
//!     editeur: String::new(),
//!     version_logiciel: None,
//!     point_depot: String::new(),
//!     type_envoi: String::new(),
//! };
//! ```

use std::collections::BTreeMap;

use paie_moteur::nombre::date_iso;
use paie_moteur::{BulletinScelle, EntreesBulletin, TempsTravail};
use paie_referentiel::time::{Date, Month, OffsetDateTime};
use paie_referentiel::{Referentiel, instant_exact};
use paie_types::{ModeArrondi, Montant, Periode};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use snafu::Snafu;

use crate::correspondance::{
    Condition, Correspondance, Entree, ErreurCorrespondance, NatureContratComplementaire,
    OrganismeLigne, Statut, Ventiles, ligne, pourcentage,
};
use crate::modele::{
    Activite, Adhesion, Adresse, Affiliation, Anciennete, BaseAssujettie, Bordereau, Composant,
    Contact, Contrat, CotisationAgregee, CotisationIndividuelle, Declaration, DsnMensuelle,
    ElementNet, Emetteur, Entreprise, Envoi, Etablissement, Individu, Remuneration,
    RetraiteComplementaire, UnOuPlus, VersementIndividu, VersementOrganisme,
};
use crate::norme::Norme;
use crate::physique::{self, Ligne};
use crate::rapport::Rapport;
use crate::validation::valider_lignes;

/// Erreur de génération : aucune DSN n'est produite.
#[derive(Debug, Snafu)]
pub enum ErreurGeneration {
    /// Entrée incohérente ou incomplète.
    #[snafu(display("entrée refusée ({champ}) : {motif}"))]
    Entree {
        /// Champ.
        champ: String,
        /// Motif.
        motif: String,
    },
    /// Bulletin non déclarable.
    #[snafu(display("salarié n° {salarie} : {motif}"))]
    NonDeclarable {
        /// Rang du salarié (à partir de 1) : jamais son nom ni son NIR.
        salarie: usize,
        /// Motif.
        motif: String,
    },
    /// Envoi réel refusé : bulletin non émissible ou correspondance non validée.
    #[snafu(display("envoi réel refusé : {}", motifs.join(" ; ")))]
    EnvoiReelRefuse {
        /// Motifs.
        motifs: Vec<String>,
    },
    /// Table de correspondance.
    #[snafu(display("correspondance : {source}"))]
    Correspondance {
        /// Cause.
        source: ErreurCorrespondance,
    },
    /// Les montants ne se réconcilient pas (cotisations individuelles, agrégées, bordereau,
    /// versement).
    #[snafu(display("réconciliation des montants : {detail}"))]
    Reconciliation {
        /// Écart constaté.
        detail: String,
    },
    /// Le fichier produit ne passe pas le validateur natif.
    #[snafu(display("le fichier produit lève des anomalies bloquantes : {}", controles.join(", ")))]
    ValidationNative {
        /// Contrôles levés.
        controles: Vec<String>,
    },
    /// Écriture du format physique.
    #[snafu(display("écriture : {source}"))]
    Ecriture {
        /// Cause.
        source: physique::ErreurPhysique,
    },
}

impl From<ErreurCorrespondance> for ErreurGeneration {
    fn from(source: ErreurCorrespondance) -> Self {
        Self::Correspondance { source }
    }
}

/// Résultat de la génération.
pub type Resultat<T> = Result<T, ErreurGeneration>;

/// Adresse d'entrée : coordonnée, masquée dans un `Debug`.
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdresseEntree {
    /// Voie.
    pub voie: String,
    /// Code postal.
    pub code_postal: String,
    /// Localité.
    pub localite: String,
}

impl std::fmt::Debug for AdresseEntree {
    /// Ni voie, ni code postal, ni localité.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AdresseEntree(<masquée>)")
    }
}

impl From<&AdresseEntree> for Adresse {
    fn from(a: &AdresseEntree) -> Self {
        Self {
            voie: a.voie.clone(),
            code_postal: a.code_postal.clone(),
            localite: a.localite.clone(),
        }
    }
}

/// Paramètres de l'envoi (S10.G00.00). Le code « essai ou réel » n'en fait **pas** partie : il est
/// décidé par le générateur (voir [`generer`]).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnvoiEntree {
    /// Nom du logiciel.
    pub logiciel: String,
    /// Éditeur.
    pub editeur: String,
    /// Version du logiciel.
    #[serde(default)]
    pub version_logiciel: Option<String>,
    /// Point de dépôt.
    pub point_depot: String,
    /// Type d'envoi.
    pub type_envoi: String,
}

/// Émetteur (S10.G00.01).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmetteurEntree {
    /// SIREN.
    pub siren: String,
    /// NIC.
    pub nic: String,
    /// Raison sociale.
    pub raison_sociale: String,
    /// Adresse.
    pub adresse: AdresseEntree,
}

/// Contact (S10.G00.02) : donnée nominative.
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContactEntree {
    /// Nom et prénom.
    pub nom: String,
    /// Adresse mél.
    pub mel: String,
    /// Téléphone.
    pub telephone: String,
}

/// Déclaration (S20.G00.05).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclarationEntree {
    /// Nature.
    pub nature: String,
    /// Type.
    pub type_declaration: String,
    /// Fraction.
    pub fraction: String,
    /// Numéro d'ordre.
    pub numero_ordre: String,
    /// Mois principal déclaré.
    pub mois: Periode,
    /// Date de constitution du fichier : paramètre (aucune horloge).
    #[serde(with = "date_iso")]
    pub date_constitution: Date,
    /// Instant de connaissance (UTC, `AAAA-MM-JJThh:mm:ssZ`) auquel le générateur lit dans le
    /// référentiel les paramètres propres à la déclaration (taux des ventilations), chacun à la
    /// date du fait générateur de son bulletin : paramètre (aucune horloge).
    pub referentiel_connu_a: String,
    /// Champ.
    pub champ: String,
    /// Devise.
    pub devise: String,
}

/// Entreprise (S21.G00.06).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntrepriseEntree {
    /// SIREN.
    pub siren: String,
    /// NIC du siège.
    pub nic_siege: String,
    /// Adresse.
    pub adresse: AdresseEntree,
    /// Code IDCC.
    #[serde(default)]
    pub idcc: Option<String>,
}

/// Établissement (S21.G00.11).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EtablissementEntree {
    /// NIC.
    pub nic: String,
    /// Adresse.
    pub adresse: AdresseEntree,
    /// Code IDCC principal.
    pub idcc: String,
}

/// Organisme destinataire d'un versement (S21.G00.20).
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrganismeEntree {
    /// Identifiant de l'organisme (SIRET de l'Urssaf, du groupe de protection sociale…).
    pub identifiant: String,
    /// Entité d'affectation (S21.G00.20.002).
    #[serde(default)]
    pub entite_affectation: Option<String>,
    /// Mode de paiement (S21.G00.20.010).
    pub mode_paiement: String,
    /// BIC (S21.G00.20.003), pour un prélèvement.
    #[serde(default)]
    pub bic: Option<String>,
    /// IBAN (S21.G00.20.004), pour un prélèvement.
    #[serde(default)]
    pub iban: Option<String>,
}

/// Adhésion de l'établissement à un contrat collectif de protection sociale complémentaire
/// (S21.G00.15) : données du contrat saisies au dossier, aucune valeur par défaut.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdhesionEntree {
    /// Nature du contrat (prévoyance ou frais de santé) : une adhésion par nature.
    pub contrat: NatureContratComplementaire,
    /// Référence du contrat chez l'organisme (S21.G00.15.001).
    pub reference: String,
    /// Code de l'organisme complémentaire (S21.G00.15.002 : institution de prévoyance, mutuelle,
    /// société d'assurance ou organisme non fédéré).
    pub organisme: String,
    /// Code du délégataire de gestion (S21.G00.15.003), seulement sur instruction de l'organisme.
    #[serde(default)]
    pub delegataire: Option<String>,
}

/// Affiliation du salarié au contrat d'une nature (S21.G00.70) : le salarié est couvert. L'option
/// et la population ne se déclarent que si l'organisme les a fournies.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AffiliationEntree {
    /// Nature du contrat.
    pub contrat: NatureContratComplementaire,
    /// Code de l'option retenue par le salarié (S21.G00.70.004).
    #[serde(default)]
    pub option: Option<String>,
    /// Code de la population de rattachement (S21.G00.70.005).
    #[serde(default)]
    pub population: Option<String>,
}

/// Identité du salarié (S21.G00.30) : donnée nominative, absente du moteur.
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentiteEntree {
    /// NIR.
    pub nir: String,
    /// Nom de famille.
    pub nom: String,
    /// Prénoms.
    pub prenoms: String,
    /// Date de naissance `JJMMAAAA`.
    pub date_naissance: String,
    /// Lieu de naissance (S21.G00.30.007) : **libellé** de la localité de naissance en toutes
    /// lettres, tel qu'à l'état civil ; jamais un code commune. Une valeur faite de chiffres
    /// seulement est refusée.
    #[serde(default)]
    pub lieu_naissance: Option<String>,
    /// Adresse.
    pub adresse: AdresseEntree,
    /// Codification UE.
    pub codification_ue: String,
    /// Département de naissance.
    pub departement_naissance: String,
    /// Pays de naissance.
    pub pays_naissance: String,
}

impl std::fmt::Debug for ContactEntree {
    /// Ni nom, ni adresse mél, ni téléphone dans un `Debug`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ContactEntree(<masqué>)")
    }
}

impl std::fmt::Debug for OrganismeEntree {
    /// Ni BIC ni IBAN dans un `Debug`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OrganismeEntree")
            .field("identifiant", &self.identifiant)
            .field("entite_affectation", &self.entite_affectation)
            .field("mode_paiement", &self.mode_paiement)
            .field("bic", &crate::modele::masque_option(self.bic.as_ref()))
            .field("iban", &crate::modele::masque_option(self.iban.as_ref()))
            .finish()
    }
}

impl std::fmt::Debug for IdentiteEntree {
    /// Aucune donnée nominative dans un `Debug`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("IdentiteEntree(<masquée>)")
    }
}

/// Données déclaratives du contrat (S21.G00.40) qui ne viennent pas du moteur.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContratEntree {
    /// Numéro du contrat.
    pub numero: String,
    /// Statut conventionnel.
    pub statut_conventionnel: String,
    /// Statut catégoriel de retraite complémentaire.
    pub statut_categoriel: String,
    /// PCS-ESE.
    pub pcs_ese: String,
    /// Libellé de l'emploi.
    pub libelle_emploi: String,
    /// Nature du contrat.
    pub nature: String,
    /// Dispositif de politique publique.
    pub dispositif: String,
    /// Quotité de référence.
    pub quotite_reference: String,
    /// Quotité du contrat.
    pub quotite: String,
    /// Modalité d'exercice du temps de travail.
    pub modalite_temps: String,
    /// Complément de base au régime obligatoire.
    pub complement_regime: String,
    /// Régime maladie.
    pub regime_maladie: String,
    /// Lieu de travail (SIRET).
    pub lieu_travail: String,
    /// Régime vieillesse.
    pub regime_vieillesse: String,
    /// Travailleur à l'étranger.
    pub travailleur_etranger: String,
    /// Statut d'emploi.
    pub statut_emploi: String,
    /// Emplois multiples.
    pub emplois_multiples: String,
    /// Employeurs multiples.
    pub employeurs_multiples: String,
    /// Régime AT.
    pub regime_at: String,
    /// Code risque AT.
    pub code_risque_at: String,
    /// Code régime de retraite complémentaire (S21.G00.71.002).
    pub code_regime_retraite: String,
}

/// Ancienneté (S21.G00.86).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AncienneteEntree {
    /// Type.
    pub type_anciennete: String,
    /// Unité.
    pub unite: String,
    /// Valeur.
    pub valeur: String,
}

/// Salarié : ce que la DSN exige en plus du bulletin.
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SalarieEntree {
    /// Identité.
    pub identite: IdentiteEntree,
    /// Contrat.
    pub contrat: ContratEntree,
    /// Anciennetés.
    #[serde(default)]
    pub anciennetes: Vec<AncienneteEntree>,
    /// Date de versement de la paie.
    #[serde(with = "date_iso")]
    pub date_versement: Date,
    /// Identifiant du taux PAS transmis par la DGFiP (CRM), requis pour un taux personnalisé.
    #[serde(default)]
    pub identifiant_taux_pas: Option<String>,
    /// Heures rémunérées du mois (S21.G00.53), requises pour un contrat en heures.
    #[serde(default)]
    pub heures_remunerees: Option<String>,
    /// Affiliations aux contrats de protection sociale complémentaire : une par nature dont le
    /// bulletin porte une cotisation, et aucune autre.
    #[serde(default)]
    pub affiliations: Vec<AffiliationEntree>,
}

impl std::fmt::Debug for SalarieEntree {
    /// Identité masquée ; identifiant du taux PAS (donnée fiscale individuelle) masqué.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SalarieEntree")
            .field("identite", &self.identite)
            .field("contrat", &self.contrat)
            .field("anciennetes", &self.anciennetes)
            .field("date_versement", &self.date_versement)
            .field(
                "identifiant_taux_pas",
                &crate::modele::masque_option(self.identifiant_taux_pas.as_ref()),
            )
            .field("heures_remunerees", &self.heures_remunerees)
            .field("affiliations", &self.affiliations)
            .finish()
    }
}

/// Entrée du générateur pour un établissement et un mois.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DsnMensuelleEntree {
    /// Envoi.
    pub envoi: EnvoiEntree,
    /// Émetteur.
    pub emetteur: EmetteurEntree,
    /// Contact.
    pub contact: ContactEntree,
    /// Déclaration.
    pub declaration: DeclarationEntree,
    /// Entreprise.
    pub entreprise: EntrepriseEntree,
    /// Établissement.
    pub etablissement: EtablissementEntree,
    /// Urssaf.
    pub urssaf: OrganismeEntree,
    /// Groupe de protection sociale Agirc-Arrco.
    #[serde(default)]
    pub retraite_complementaire: Option<OrganismeEntree>,
    /// Adhésions de l'établissement aux contrats de protection sociale complémentaire (au plus
    /// une par nature).
    #[serde(default)]
    pub adhesions: Vec<AdhesionEntree>,
    /// Le dossier est configuré pour l'envoi réel. Sans cette configuration, le fichier est
    /// toujours un essai ; avec elle, il n'est réel que si toutes les conditions du réel sont
    /// réunies, sinon la génération est refusée.
    #[serde(default)]
    pub demande_envoi_reel: bool,
    /// Salariés, dans l'ordre des paies.
    pub salaries: Vec<SalarieEntree>,
}

/// DSN produite : ne se construit que par [`generer`] (champs privés).
#[derive(Clone)]
pub struct DsnGeneree {
    octets: Vec<u8>,
    empreinte: String,
    essai: bool,
    avertissements: Vec<String>,
    rapport: Rapport,
}

impl std::fmt::Debug for DsnGeneree {
    /// Aucun octet du fichier (NIR, noms, IBAN) : sa taille et son empreinte seulement.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DsnGeneree")
            .field(
                "octets",
                &format_args!("<{} octets masqués>", self.octets.len()),
            )
            .field("empreinte", &self.empreinte)
            .field("essai", &self.essai)
            .field("avertissements", &self.avertissements)
            .field("rapport", &self.rapport)
            .finish()
    }
}

impl DsnGeneree {
    /// Fichier (ISO 8859-1).
    #[must_use]
    pub fn octets(&self) -> &[u8] {
        &self.octets
    }

    /// SHA-256 du fichier (hexadécimal).
    #[must_use]
    pub fn empreinte(&self) -> &str {
        &self.empreinte
    }

    /// Envoi d'essai (vrai sauf si toutes les conditions du réel sont réunies).
    #[must_use]
    pub fn essai(&self) -> bool {
        self.essai
    }

    /// Avertissements : ce qui interdit l'envoi réel (bulletins non émissibles, entrées de
    /// correspondance non validées).
    #[must_use]
    pub fn avertissements(&self) -> &[String] {
        &self.avertissements
    }

    /// Rapport du validateur natif sur le fichier produit.
    #[must_use]
    pub fn rapport(&self) -> &Rapport {
        &self.rapport
    }
}

fn entree_err(champ: &str, motif: impl Into<String>) -> ErreurGeneration {
    ErreurGeneration::Entree {
        champ: champ.to_owned(),
        motif: motif.into(),
    }
}

fn jour(p: Periode, j: u8) -> Resultat<Date> {
    let m =
        Month::try_from(p.mois()).map_err(|_| entree_err("declaration.mois", "mois invalide"))?;
    Date::from_calendar_date(i32::from(p.annee()), m, j)
        .map_err(|_| entree_err("declaration.mois", "date invalide"))
}

fn condition_ok(c: Option<Condition>, e: &EntreesBulletin) -> bool {
    match c {
        None => true,
        Some(Condition::EffectifMoinsDe50) => e.dossier.categorie_effectif.cle() == "moins_de_50",
        Some(Condition::Effectif50EtPlus) => e.dossier.categorie_effectif.cle() == "50_et_plus",
        Some(Condition::AssujettiAssuranceChomage) => e.contrat.assujetti_assurance_chomage,
    }
}

/// Vrai si l'entrée s'applique : condition remplie et, si elle cite des lignes, au moins l'une est
/// présente dans le bulletin.
fn applicable(e: &Entree, p: &BulletinScelle) -> Result<bool, ErreurCorrespondance> {
    if !condition_ok(e.condition, p.entrees()) {
        return Ok(false);
    }
    if e.lignes.is_empty() {
        return Ok(true);
    }
    for l in &e.lignes {
        if ligne(p.bulletin(), l)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn noter(avert: &mut Vec<String>, m: String) {
    if !avert.contains(&m) {
        avert.push(m);
    }
}

fn noter_statut(avert: &mut Vec<String>, statut: Statut, quoi: &str, code: &str) {
    if statut == Statut::NonValidee {
        noter(avert, format!("correspondance non validée : {quoi} {code}"));
    }
}

fn ajouter(a: Montant, b: Montant, quoi: &str) -> Resultat<Montant> {
    a.ajouter(b)
        .map_err(|_| entree_err(quoi, "dépassement de capacité"))
}

/// Cumul d'une cotisation agrégée sur les salariés.
#[derive(Debug)]
struct Agregat {
    assiette: Option<Montant>,
    montant: Montant,
    taux: Option<String>,
}

struct Generation<'a> {
    table: &'a Correspondance,
    referentiel: &'a Referentiel,
    connu_a: OffsetDateTime,
    entree: &'a DsnMensuelleEntree,
    debut_mois: Date,
    fin_mois: Date,
    avertissements: Vec<String>,
    agregats: BTreeMap<usize, Agregat>,
    versement_aa: Montant,
    /// Rangs (dans `entree.adhesions`) des adhésions auxquelles au moins un salarié est affilié.
    adhesions_couvertes: std::collections::BTreeSet<usize>,
}

impl Default for Agregat {
    fn default() -> Self {
        Self {
            assiette: None,
            montant: Montant::ZERO,
            taux: None,
        }
    }
}

impl Generation<'_> {
    fn verifier_bulletin(&mut self, rang: usize, p: &BulletinScelle) -> Resultat<()> {
        let refus = |motif: String| ErreurGeneration::NonDeclarable {
            salarie: rang,
            motif,
        };
        let b = p.bulletin();
        if b.periode != self.entree.declaration.mois || p.entrees().periode != b.periode {
            return Err(refus("bulletin d'un autre mois".to_owned()));
        }
        if !p.emissible() {
            for m in p.motifs() {
                noter(
                    &mut self.avertissements,
                    format!("salarié n° {rang} : bulletin non émissible : {m}"),
                );
            }
        }
        for l in &b.lignes {
            let r = self.table.reconnaitre(&l.rubrique).ok_or_else(|| {
                refus(format!(
                    "ligne {} inconnue de la correspondance",
                    l.rubrique
                ))
            })?;
            if !r.prise_en_charge {
                return Err(refus(format!(
                    "ligne {} non prise en charge : {}",
                    l.rubrique,
                    r.motif.as_deref().unwrap_or_default()
                )));
            }
            if r.organisme == OrganismeLigne::NonDeclaree {
                noter(
                    &mut self.avertissements,
                    format!(
                        "salarié n° {rang} : ligne {} non déclarée : {}",
                        l.rubrique,
                        r.motif.as_deref().unwrap_or_default()
                    ),
                );
            }
        }
        if let Some(fin) = p.entrees().contrat.date_fin
            && fin <= self.fin_mois
        {
            return Err(refus(
                "fin de contrat dans le mois : bloc S21.G00.62 non pris en charge".to_owned(),
            ));
        }
        if p.entrees().contrat.date_debut > self.fin_mois {
            return Err(refus("contrat commencé après le mois déclaré".to_owned()));
        }
        Ok(())
    }

    fn reconcilier_avec_bulletin(
        &self,
        rang: usize,
        b: &paie_moteur::Bulletin,
        bases: &[BaseAssujettie],
    ) -> Resultat<()> {
        let ecart = |detail: String| ErreurGeneration::Reconciliation {
            detail: format!("salarié n° {rang} : {detail}"),
        };
        let mut attendu_urssaf = Montant::ZERO;
        let mut attendu_aa = Montant::ZERO;
        let mut attendu_oc = Montant::ZERO;
        for l in &b.lignes {
            let Some(r) = self.table.reconnaitre(&l.rubrique) else {
                continue;
            };
            let total = l
                .retenue_salariale
                .unwrap_or(Montant::ZERO)
                .ajouter(l.part_patronale.unwrap_or(Montant::ZERO))
                .map_err(|_| ecart("dépassement".to_owned()))?;
            match r.organisme {
                OrganismeLigne::Urssaf => {
                    attendu_urssaf = ajouter(attendu_urssaf, total, "réconciliation")?
                }
                OrganismeLigne::RetraiteComplementaire => {
                    attendu_aa = ajouter(attendu_aa, total, "réconciliation")?;
                }
                OrganismeLigne::Complementaire => {
                    attendu_oc = ajouter(attendu_oc, total, "réconciliation")?;
                }
                OrganismeLigne::Remuneration | OrganismeLigne::NonDeclaree => {}
            }
        }
        let mut urssaf = Montant::ZERO;
        let mut aa = Montant::ZERO;
        let mut oc = Montant::ZERO;
        for base in bases {
            if base.affiliation.is_some() {
                // Base d'une affiliation : sa seule cotisation est celle du contrat.
                for c in &base.cotisations {
                    oc = ajouter(oc, c.montant.unwrap_or(Montant::ZERO), "réconciliation")?;
                }
                continue;
            }
            for c in &base.cotisations {
                let Some(e) =
                    self.table.individuelles.iter().find(|e| {
                        e.code == c.code && e.base.as_deref() == Some(base.code.as_str())
                    })
                else {
                    return Err(ecart(format!("cotisation {} inconnue", c.code)));
                };
                let m = c.montant.unwrap_or(Montant::ZERO);
                if e.ventilation {
                    // Part patronale des lignes de la cotisation ventilée (même base).
                    let mut patronal = Montant::ZERO;
                    if let Some(v) = self
                        .table
                        .individuelles
                        .iter()
                        .find(|x| Some(&x.code) == e.ventile.as_ref() && x.base == e.base)
                    {
                        for l in &v.lignes {
                            if let Some(lb) = ligne(b, l)? {
                                patronal = ajouter(
                                    patronal,
                                    lb.part_patronale.unwrap_or(Montant::ZERO),
                                    "réconciliation",
                                )?;
                            }
                        }
                    } else {
                        return Err(ecart(format!(
                            "ventilation {} sans cotisation ventilée",
                            c.code
                        )));
                    }
                    if m != patronal {
                        return Err(ecart(format!(
                            "ventilation {} : {m} ≠ part patronale {patronal}",
                            c.code
                        )));
                    }
                } else if c.organisme.is_some() {
                    urssaf = ajouter(urssaf, m, "réconciliation")?;
                } else {
                    aa = ajouter(aa, m, "réconciliation")?;
                }
            }
        }
        if urssaf != attendu_urssaf {
            return Err(ecart(format!(
                "Urssaf : cotisations individuelles {urssaf} ≠ lignes du bulletin {attendu_urssaf}"
            )));
        }
        if aa != attendu_aa {
            return Err(ecart(format!(
                "Agirc-Arrco : cotisations individuelles {aa} ≠ lignes du bulletin {attendu_aa}"
            )));
        }
        if oc != attendu_oc {
            return Err(ecart(format!(
                "organismes complémentaires : cotisations individuelles {oc} ≠ lignes du bulletin \
                 {attendu_oc}"
            )));
        }
        Ok(())
    }

    /// Affiliations et bases 31 d'un salarié, une par contrat dont le bulletin porte une ligne
    /// (cahier technique, § 2.2.4.1 et 2.2.4.2). Échec fermé : contrat sans adhésion de
    /// l'établissement, cotisation sans affiliation du salarié, affiliation sans cotisation,
    /// affiliation en double, aucun composant.
    fn complementaires(
        &mut self,
        rang: usize,
        s: &SalarieEntree,
        b: &paie_moteur::Bulletin,
        debut: Date,
        fin: Date,
        ventiles: &Ventiles,
    ) -> Resultat<(Vec<Affiliation>, Vec<BaseAssujettie>)> {
        let refus = |motif: String| ErreurGeneration::NonDeclarable {
            salarie: rang,
            motif,
        };
        let mut natures = std::collections::BTreeSet::new();
        for a in &s.affiliations {
            if !natures.insert(a.contrat) {
                return Err(refus(format!(
                    "affiliation {} déclarée deux fois",
                    a.contrat.libelle()
                )));
            }
        }
        let mut affiliations = Vec::new();
        let mut bases = Vec::new();
        for e in &self.table.complementaires {
            let quoi = e.contrat.libelle();
            let mut present = false;
            for l in &e.lignes {
                present |= ligne(b, l)?.is_some();
            }
            let affiliation = s.affiliations.iter().find(|a| a.contrat == e.contrat);
            let affiliation = match (present, affiliation) {
                (false, None) => continue,
                (false, Some(_)) => {
                    return Err(refus(format!(
                        "affiliation {quoi} sans cotisation au bulletin"
                    )));
                }
                (true, None) => {
                    return Err(refus(format!(
                        "cotisation {quoi} au bulletin sans affiliation du salarié"
                    )));
                }
                (true, Some(a)) => a,
            };
            let mut rangs = self
                .entree
                .adhesions
                .iter()
                .enumerate()
                .filter(|(_, a)| a.contrat == e.contrat)
                .map(|(i, _)| i);
            let (Some(i), None) = (rangs.next(), rangs.next()) else {
                return Err(refus(format!(
                    "cotisation {quoi} sans adhésion unique de l'établissement au contrat"
                )));
            };
            self.adhesions_couvertes.insert(i);
            noter_statut(&mut self.avertissements, e.statut, quoi, &e.code);
            let identifiant = affiliations.len().saturating_add(1).to_string();
            let mut composants = Vec::new();
            for k in &e.composants {
                let mut present = false;
                for l in &k.lignes {
                    present |= ligne(b, l)?.is_some();
                }
                if !present {
                    continue;
                }
                noter_statut(&mut self.avertissements, k.statut, "composant", &k.code);
                composants.push(Composant {
                    type_composant: k.code.clone(),
                    montant: self.table.evaluer(b, &k.montant, ventiles)?,
                });
            }
            if composants.is_empty() {
                return Err(refus(format!("{quoi} : aucun composant de base")));
            }
            affiliations.push(Affiliation {
                option: affiliation.option.clone(),
                population: affiliation.population.clone(),
                identifiant: identifiant.clone(),
                adhesion: i.saturating_add(1).to_string(),
            });
            // Organisme complémentaire : base toujours à zéro (définition de S21.G00.78.004) ;
            // la cotisation 059 porte le montant total, sans organisme, assiette ni taux.
            bases.push(BaseAssujettie {
                code: e.base.clone(),
                debut,
                fin,
                montant: Montant::ZERO,
                affiliation: Some(identifiant),
                composants,
                cotisations: vec![CotisationIndividuelle {
                    code: e.code.clone(),
                    organisme: None,
                    assiette: None,
                    montant: Some(self.table.evaluer(b, &e.montant, ventiles)?),
                    commune: None,
                    taux: None,
                }],
            });
        }
        if let Some(a) = s.affiliations.iter().find(|a| {
            !self
                .table
                .complementaires
                .iter()
                .any(|e| e.contrat == a.contrat)
        }) {
            return Err(refus(format!(
                "affiliation {} sans déclaration dans la table",
                a.contrat.libelle()
            )));
        }
        Ok((affiliations, bases))
    }

    #[allow(clippy::too_many_lines)] // une étape par bloc, dans l'ordre du message
    fn individu(
        &mut self,
        rang: usize,
        s: &SalarieEntree,
        p: &BulletinScelle,
    ) -> Resultat<Individu> {
        self.verifier_bulletin(rang, p)?;
        let refus = |motif: String| ErreurGeneration::NonDeclarable {
            salarie: rang,
            motif,
        };
        let b = p.bulletin();
        // Taux des ventilations : référentiel à la date du fait générateur du bulletin.
        let (ventiles, non_validees): (Ventiles, Vec<String>) = self.table.resoudre_ventilations(
            self.referentiel,
            p.entrees().date_fait_generateur,
            self.connu_a,
        )?;
        for v in non_validees {
            noter(
                &mut self.avertissements,
                format!("référentiel : valeur non validée {v}"),
            );
        }
        let debut = p.entrees().contrat.date_debut.max(self.debut_mois);
        let fin = self.fin_mois;

        // Contrat.
        let temps = match p.entrees().contrat.temps_travail {
            TempsTravail::Heures { .. } => "heures",
            TempsTravail::ForfaitJours { .. } => "forfait_jours",
        };
        let unite = self
            .table
            .unites
            .iter()
            .find(|u| u.temps_travail == temps)
            .ok_or_else(|| refus(format!("unité de mesure inconnue pour {temps}")))?;
        noter_statut(&mut self.avertissements, unite.statut, "unité", &unite.code);
        let c = &s.contrat;
        let mut contrat = Contrat {
            date_debut: p.entrees().contrat.date_debut,
            statut_conventionnel: c.statut_conventionnel.clone(),
            statut_categoriel: c.statut_categoriel.clone(),
            pcs_ese: c.pcs_ese.clone(),
            libelle_emploi: c.libelle_emploi.clone(),
            nature: c.nature.clone(),
            dispositif: c.dispositif.clone(),
            numero: c.numero.clone(),
            unite_mesure: unite.code.clone(),
            quotite_reference: c.quotite_reference.clone(),
            quotite: c.quotite.clone(),
            modalite_temps: c.modalite_temps.clone(),
            complement_regime: c.complement_regime.clone(),
            idcc: p
                .entrees()
                .dossier
                .idcc
                .clone()
                .ok_or_else(|| refus("code IDCC absent du dossier".to_owned()))?,
            regime_maladie: c.regime_maladie.clone(),
            lieu_travail: c.lieu_travail.clone(),
            regime_vieillesse: c.regime_vieillesse.clone(),
            travailleur_etranger: c.travailleur_etranger.clone(),
            statut_emploi: c.statut_emploi.clone(),
            emplois_multiples: c.emplois_multiples.clone(),
            employeurs_multiples: c.employeurs_multiples.clone(),
            regime_at: c.regime_at.clone(),
            code_risque_at: c.code_risque_at.clone(),
            taux_at: self.table.taux(
                b,
                &["accidents_du_travail.taux_patronal".to_owned()],
                2,
                &ventiles,
            )?,
            affiliations: Vec::new(),
            retraites: UnOuPlus {
                premier: RetraiteComplementaire {
                    code_regime: c.code_regime_retraite.clone(),
                },
                suivants: Vec::new(),
            },
        };

        // Rémunérations (S21.G00.51) et activité (S21.G00.53). L'activité d'un contrat en heures
        // va sous la rémunération que la table désigne (`porte_activite`), choisie par son entrée
        // et jamais par son rang.
        let activite = if temps == "heures" {
            let mesure = s.heures_remunerees.clone().ok_or_else(|| {
                refus("heures rémunérées absentes (contrat en heures)".to_owned())
            })?;
            Some(Activite {
                type_activite: "01".to_owned(),
                mesure,
            })
        } else {
            if s.heures_remunerees.is_some() {
                return Err(refus(
                    "heures rémunérées fournies pour un contrat qui n'est pas en heures".to_owned(),
                ));
            }
            None
        };
        let mut activite_placee = activite.is_none();
        let mut remunerations = Vec::new();
        for e in &self.table.remunerations {
            if !applicable(e, p)? {
                continue;
            }
            noter_statut(&mut self.avertissements, e.statut, "rémunération", &e.code);
            let activites = match (&activite, e.porte_activite) {
                (Some(a), true) => {
                    activite_placee = true;
                    vec![a.clone()]
                }
                _ => Vec::new(),
            };
            remunerations.push(Remuneration {
                debut,
                fin,
                contrat: c.numero.clone(),
                type_remuneration: e.code.clone(),
                montant: self.table.evaluer(b, &e.montant, &ventiles)?,
                activites,
            });
        }
        if !activite_placee {
            return Err(refus(
                "aucune rémunération déclarée ne peut porter l'activité (contrat en heures)"
                    .to_owned(),
            ));
        }
        let remunerations = UnOuPlus::depuis(remunerations)
            .ok_or_else(|| refus("aucune rémunération déclarable".to_owned()))?;

        // Éléments nets (S21.G00.58).
        let mut elements_nets = Vec::new();
        for e in &self.table.nets {
            if !applicable(e, p)? {
                continue;
            }
            noter_statut(&mut self.avertissements, e.statut, "élément net", &e.code);
            elements_nets.push(ElementNet {
                type_element: e.code.clone(),
                montant: self.table.evaluer(b, &e.montant, &ventiles)?,
            });
        }

        // Contrat marqué court (deux mois au plus) d'une nature à durée indéterminée : entrée
        // contradictoire, refusée quel que soit le type de taux PAS.
        if p.entrees().contrat.contrat_court_premiers_mois
            && self
                .table
                .contrat
                .natures_sans_terme
                .contains(&s.contrat.nature)
        {
            return Err(refus(format!(
                "contrat marqué court avec la nature {} (durée indéterminée) : entrée \
                 contradictoire",
                s.contrat.nature
            )));
        }

        // Montant net versé (S21.G00.50.004).
        noter_statut(
            &mut self.avertissements,
            self.table.versement.statut,
            "versement",
            "S21.G00.50.004",
        );
        let net_verse = self
            .table
            .evaluer(b, &self.table.versement.net_verse, &ventiles)?;
        verifier_net_verse(
            &NetsDuBulletin {
                net_imposable: b.net_imposable,
                net_avant_impot: b.net_a_payer_avant_impot,
                pas: b.pas.montant,
                net_a_payer: b.net_a_payer,
            },
            net_verse,
        )
        .map_err(|motif| refus(motif.to_owned()))?;

        // PAS.
        let territoire = p.entrees().etablissement.territoire.as_str();
        let type_pas = self
            .table
            .pas
            .iter()
            .find(|x| {
                x.type_taux == b.pas.type_taux
                    && x.territoire.as_deref().is_none_or(|t| t == territoire)
            })
            .ok_or_else(|| refus(format!("type de taux PAS {} sans code", b.pas.type_taux)))?;
        noter_statut(
            &mut self.avertissements,
            type_pas.statut,
            "type de taux PAS",
            &type_pas.code,
        );
        // Identifiant du taux (S21.G00.50.008) : avec le seul type de taux qui l'exige.
        match (
            type_pas.identifiant_requis,
            s.identifiant_taux_pas.is_some(),
        ) {
            (true, false) => {
                return Err(refus(format!(
                    "identifiant du taux PAS absent (type de taux {})",
                    type_pas.code
                )));
            }
            (false, true) => {
                return Err(refus(format!(
                    "identifiant du taux PAS fourni pour un type de taux {} qui n'en a pas",
                    type_pas.code
                )));
            }
            _ => {}
        }
        // Hors du type de taux transmis par la DGFiP, la définition de S21.G00.50.008 prévoit une
        // valeur convenue pour un CDD court ou à terme imprécis, et son usage au barème n'est pas
        // tranché (question juridique « DSN, identifiant du taux PAS (S21.G00.50.008) hors du
        // taux transmis par la DGFiP ») : ce cas est refusé, jamais émis sans la rubrique.
        if !type_pas.identifiant_requis {
            if p.entrees().contrat.contrat_court_premiers_mois {
                return Err(refus(format!(
                    "contrat court au type de taux PAS {} : identifiant du taux (S21.G00.50.008) \
                     non tranché, DSN refusée",
                    type_pas.code
                )));
            }
            if let Some(natures) = &type_pas.natures_contrat
                && !natures.contains(&s.contrat.nature)
            {
                return Err(refus(format!(
                    "nature de contrat {} au type de taux PAS {} : un CDD court ou à terme \
                     imprécis appelle un identifiant du taux (S21.G00.50.008) non tranché, DSN \
                     refusée",
                    s.contrat.nature, type_pas.code
                )));
            }
        }
        let taux_pas = pourcentage(b.pas.taux.valeur())
            .ok_or_else(|| refus("taux PAS non représentable à deux décimales".to_owned()))?;

        // Bases (S21.G00.78), composants (79), cotisations individuelles (81).
        let mut bases: Vec<BaseAssujettie> = Vec::new();
        for e in &self.table.bases {
            if !applicable(e, p)? {
                continue;
            }
            noter_statut(&mut self.avertissements, e.statut, "base", &e.code);
            bases.push(BaseAssujettie {
                code: e.code.clone(),
                debut,
                fin,
                montant: self.table.evaluer(b, &e.montant, &ventiles)?,
                affiliation: None,
                composants: Vec::new(),
                cotisations: Vec::new(),
            });
        }
        for e in &self.table.composants {
            if !applicable(e, p)? {
                continue;
            }
            noter_statut(&mut self.avertissements, e.statut, "composant", &e.code);
            let base = e.base.as_deref().unwrap_or_default();
            let cible = bases
                .iter_mut()
                .find(|x| x.code == base)
                .ok_or_else(|| refus(format!("composant {} sans base {base}", e.code)))?;
            cible.composants.push(Composant {
                type_composant: e.code.clone(),
                montant: self.table.evaluer(b, &e.montant, &ventiles)?,
            });
        }
        for e in &self.table.individuelles {
            if !applicable(e, p)? {
                continue;
            }
            noter_statut(
                &mut self.avertissements,
                e.statut,
                "cotisation individuelle",
                &e.code,
            );
            let base = e.base.as_deref().unwrap_or_default();
            let montant = self.table.evaluer(b, &e.montant, &ventiles)?;
            let organisme = match e.organisme.as_deref() {
                Some("urssaf") => Some(self.entree.urssaf.identifiant.clone()),
                Some(autre) => {
                    return Err(refus(format!(
                        "organisme {autre} inconnu (code {})",
                        e.code
                    )));
                }
                None => {
                    if !e.ventilation {
                        self.versement_aa =
                            ajouter(self.versement_aa, montant, "versement Agirc-Arrco")?;
                    }
                    None
                }
            };
            let assiette = if e.assiette.is_empty() {
                None
            } else {
                Some(self.table.evaluer(b, &e.assiette, &ventiles)?)
            };
            let taux = self
                .table
                .taux(b, &e.taux, DECIMALES_TAUX_INDIVIDUEL, &ventiles)?;
            if let Some(exige) = &e.taux_exige
                && taux.as_deref() != Some(exige.as_str())
            {
                return Err(refus(format!(
                    "cotisation {} : taux {} différent du taux {exige} de son code",
                    e.code,
                    taux.as_deref().unwrap_or("absent")
                )));
            }
            let cible = bases
                .iter_mut()
                .find(|x| x.code == base)
                .ok_or_else(|| refus(format!("cotisation {} sans base {base}", e.code)))?;
            cible.cotisations.push(CotisationIndividuelle {
                code: e.code.clone(),
                organisme,
                assiette,
                montant: Some(montant),
                commune: e.commune.then(|| p.entrees().etablissement.commune.clone()),
                taux,
            });
        }

        // Protection sociale complémentaire : affiliations (S21.G00.70) et bases 31.
        let (affiliations, bases_oc) = self.complementaires(rang, s, b, debut, fin, &ventiles)?;
        contrat.affiliations = affiliations;
        bases.extend(bases_oc);

        // Réconciliation avec le bulletin : pour chaque organisme, les cotisations individuelles
        // (hors ventilations) = somme des lignes du bulletin de cet organisme (salarial +
        // patronal) ; chaque ventilation (142) = part patronale des lignes de la cotisation
        // ventilée. Un écart est une erreur de la table : refus.
        self.reconcilier_avec_bulletin(rang, b, &bases)?;

        // Cotisations agrégées : cumul sur les salariés de l'établissement.
        for (i, e) in self.table.agregees.iter().enumerate() {
            if !applicable(e, p)? {
                continue;
            }
            noter_statut(&mut self.avertissements, e.statut, "CTP", &e.code);
            let montant = self.table.evaluer(b, &e.montant, &ventiles)?;
            if e.sens.as_deref() == Some("deduction") && montant > Montant::ZERO {
                return Err(refus(format!(
                    "CTP {} : réduction de signe inverse (régularisation non prise en charge)",
                    e.code
                )));
            }
            let assiette = if e.assiette.is_empty() {
                None
            } else {
                Some(self.table.evaluer(b, &e.assiette, &ventiles)?)
            };
            let taux = self
                .table
                .taux(b, &e.taux, DECIMALES_TAUX_AGREGE, &ventiles)?;
            let a = self.agregats.entry(i).or_default();
            a.montant = ajouter(a.montant, montant, "cotisation agrégée")?;
            if let Some(v) = assiette {
                a.assiette = Some(ajouter(a.assiette.unwrap_or(Montant::ZERO), v, "assiette")?);
            }
            if !e.taux.is_empty() {
                match (&a.taux, taux) {
                    (None, t) => a.taux = t,
                    (Some(x), Some(y)) if *x == y => {}
                    _ => {
                        return Err(refus(format!(
                            "CTP {} : taux différent d'un salarié à l'autre",
                            e.code
                        )));
                    }
                }
            }
        }

        let id = &s.identite;
        if id
            .lieu_naissance
            .as_deref()
            .is_some_and(|l| !l.is_empty() && l.bytes().all(|o| o.is_ascii_digit()))
        {
            return Err(refus(
                "lieu de naissance : un libellé en toutes lettres est attendu, pas un code"
                    .to_owned(),
            ));
        }
        Ok(Individu {
            nir: id.nir.clone(),
            nom: id.nom.clone(),
            prenoms: id.prenoms.clone(),
            date_naissance: id.date_naissance.clone(),
            lieu_naissance: id.lieu_naissance.clone(),
            adresse: (&id.adresse).into(),
            codification_ue: id.codification_ue.clone(),
            departement_naissance: id.departement_naissance.clone(),
            pays_naissance: id.pays_naissance.clone(),
            contrats: UnOuPlus {
                premier: contrat,
                suivants: Vec::new(),
            },
            versements: UnOuPlus {
                premier: VersementIndividu {
                    date: s.date_versement,
                    net_fiscal: b.net_imposable,
                    net_verse,
                    taux_pas,
                    type_taux_pas: type_pas.code.clone(),
                    identifiant_taux_pas: s.identifiant_taux_pas.clone(),
                    montant_pas: b.pas.montant,
                    soumis_pas: b.pas.base,
                    remunerations,
                    elements_nets,
                    bases,
                },
                suivants: Vec::new(),
            },
            anciennetes: s
                .anciennetes
                .iter()
                .map(|a| Anciennete {
                    type_anciennete: a.type_anciennete.clone(),
                    unite: a.unite.clone(),
                    valeur: a.valeur.clone(),
                    contrat: c.numero.clone(),
                })
                .collect(),
        })
    }
}

/// Nets du bulletin lus par les contrôles du montant net versé.
struct NetsDuBulletin {
    net_imposable: Montant,
    net_avant_impot: Montant,
    pas: Montant,
    net_a_payer: Montant,
}

/// Contrôles du montant net versé (S21.G00.50.004) calculé selon la table : la définition de la
/// rubrique (cahier CT2027.1.3, bloc S21.G00.50) part de la rémunération nette fiscale et n'en
/// déduit que la CSG non déductible, la CRDS et la part patronale « frais de santé » réintégrée ;
/// le prélèvement à la source n'est pas déduit. Échec fermé :
/// - revenu intégralement non imposable (net fiscal nul ou négatif) : la définition prévoit une
///   autre formule, non prise en charge ;
/// - montant différent du net à payer avant impôt : le net fiscal porte un élément que la
///   définition ne place pas (part patronale de santé, cotisation non déductible, exonération) ;
/// - net à payer différent du net avant impôt moins le prélèvement à la source : versement non
///   soumis ou autre retenue, dont la place dans la rubrique n'est pas tranchée.
fn verifier_net_verse(b: &NetsDuBulletin, net_verse: Montant) -> Result<(), &'static str> {
    if b.net_imposable <= Montant::ZERO {
        return Err(
            "montant net versé (S21.G00.50.004) : revenu intégralement non imposable, non pris en \
             charge",
        );
    }
    if net_verse != b.net_avant_impot {
        return Err(
            "montant net versé (S21.G00.50.004) : le net fiscal porte un élément que la \
             définition ne place pas (part patronale de santé, cotisation non déductible, \
             exonération)",
        );
    }
    let attendu = b
        .net_avant_impot
        .soustraire(b.pas)
        .map_err(|_| "montant net versé (S21.G00.50.004) : dépassement de capacité")?;
    if b.net_a_payer != attendu {
        return Err(
            "montant net versé (S21.G00.50.004) : versement non soumis ou autre retenue, place \
             dans la rubrique non tranchée",
        );
    }
    Ok(())
}

/// Nombre maximal de décimales d'un taux de cotisation individuelle (S21.G00.81.007, type
/// `NumDec_0.000-100.000`) et d'une cotisation agrégée (S21.G00.23.003, type `TauxCotisation`).
const DECIMALES_TAUX_INDIVIDUEL: u32 = 3;
const DECIMALES_TAUX_AGREGE: u32 = 2;

/// Arrondi à l'euro le plus proche, la fraction égale à 50 centimes comptant pour un euro
/// (s'éloignant de zéro pour un montant négatif). Source : art. L. 130-1 du code de la sécurité
/// sociale ; guide Urssaf « Comment déclarer et régulariser les cotisations Urssaf en DSN »
/// v5.2 du 19/10/2026, § 1.6 : montants des blocs S21.G00.23, S21.G00.22 et S21.G00.20.
/// La méthode du total du bordereau reste une question ouverte.
fn arrondi_euro_plus_proche(m: Montant) -> Resultat<Montant> {
    let err = || entree_err("arrondi à l'euro", "dépassement de capacité");
    // m / 100 euros arrondi au centime = m arrondi à l'euro, divisé par 100.
    Montant::depuis_rationnel_arrondi(
        i128::from(m.centimes()),
        CENTIMES_PAR_EURO_CARRE,
        ModeArrondi::PlusProcheDemiHorsZero,
    )
    .and_then(|x| x.multiplier_par_entier(CENTIMES_PAR_EURO))
    .map_err(|_| err())
}

/// Centimes par euro et son carré : conversion d'unités, pas un paramètre réglementaire.
const CENTIMES_PAR_EURO: i64 = 100;
const CENTIMES_PAR_EURO_CARRE: i128 = 10_000;

/// Résultat interne de la construction : le modèle, les avertissements et le code d'envoi.
pub(crate) struct Construction {
    pub(crate) dsn: DsnMensuelle,
    pub(crate) avertissements: Vec<String>,
    pub(crate) reel: bool,
}

/// Contrôles de cohérence entre la déclaration et les paies scellées qui ne relèvent pas d'un
/// bulletin isolé : une même paie déclarée deux fois, des effectifs ou des conventions mêlés, des
/// établissements de communes différentes.
fn verifier_ensemble(entree: &DsnMensuelleEntree, paies: &[BulletinScelle]) -> Resultat<()> {
    let mut vues = std::collections::BTreeSet::new();
    for (i, p) in paies.iter().enumerate() {
        let rang = i.saturating_add(1);
        let refus = |motif: &str| ErreurGeneration::NonDeclarable {
            salarie: rang,
            motif: motif.to_owned(),
        };
        if !vues.insert(p.empreinte()) {
            return Err(refus("la même paie scellée est déclarée deux fois"));
        }
        if p.entrees().dossier.idcc.as_deref() != Some(entree.etablissement.idcc.as_str()) {
            return Err(refus(
                "convention collective du dossier différente de celle de l'établissement déclaré",
            ));
        }
        if let Some(premiere) = paies.first() {
            let (a, b) = (premiere.entrees(), p.entrees());
            if a.dossier.categorie_effectif != b.dossier.categorie_effectif {
                return Err(refus(
                    "catégories d'effectif différentes dans un même établissement",
                ));
            }
            if a.etablissement.commune != b.etablissement.commune
                || a.etablissement.territoire != b.etablissement.territoire
            {
                return Err(refus(
                    "paies d'établissements différents dans une même déclaration",
                ));
            }
        }
    }
    Ok(())
}

/// Construit le modèle typé de la DSN mensuelle (privé : seul [`generer`] l'emploie).
#[allow(clippy::too_many_lines)] // assemblage du message, bloc par bloc
fn construire(
    table: &Correspondance,
    referentiel: &Referentiel,
    entree: &DsnMensuelleEntree,
    paies: &[BulletinScelle],
    verifier_sceau: fn(&BulletinScelle) -> bool,
) -> Resultat<Construction> {
    if entree.salaries.is_empty() {
        return Err(entree_err(
            "salaries",
            "aucun salarié : DSN « néant » non prise en charge",
        ));
    }
    if entree.salaries.len() != paies.len() {
        return Err(entree_err(
            "salaries",
            "autant de paies que de salariés attendu",
        ));
    }
    for (i, p) in paies.iter().enumerate() {
        if !verifier_sceau(p) {
            return Err(ErreurGeneration::NonDeclarable {
                salarie: i.saturating_add(1),
                motif: "sceau du bulletin invalide".to_owned(),
            });
        }
    }
    verifier_ensemble(entree, paies)?;
    let mut natures = std::collections::BTreeSet::new();
    for a in &entree.adhesions {
        if !natures.insert(a.contrat) {
            return Err(entree_err(
                "adhesions",
                format!("adhésion {} déclarée deux fois", a.contrat.libelle()),
            ));
        }
    }
    let mois = entree.declaration.mois;
    let debut_mois = jour(mois, 1)?;
    let fin_mois = jour(mois, mois.nombre_de_jours())?;
    let connu_a = instant_exact(&entree.declaration.referentiel_connu_a).map_err(|_| {
        entree_err(
            "declaration.referentiel_connu_a",
            "instant illisible (AAAA-MM-JJThh:mm:ssZ attendu)",
        )
    })?;
    let mut g = Generation {
        table,
        referentiel,
        connu_a,
        entree,
        debut_mois,
        fin_mois,
        avertissements: Vec::new(),
        agregats: BTreeMap::new(),
        versement_aa: Montant::ZERO,
        adhesions_couvertes: std::collections::BTreeSet::new(),
    };
    let mut individus = Vec::new();
    for (i, (s, p)) in entree.salaries.iter().zip(paies).enumerate() {
        individus.push(g.individu(i.saturating_add(1), s, p)?);
    }

    // Adhésions (S21.G00.15), identifiées par leur rang ; personnel couvert si au moins un salarié
    // de la déclaration y est affilié.
    if !entree.adhesions.is_empty() {
        noter_statut(
            &mut g.avertissements,
            table.adhesion.statut,
            "adhésion",
            "S21.G00.15.004",
        );
    }
    let adhesions = entree
        .adhesions
        .iter()
        .enumerate()
        .map(|(i, a)| Adhesion {
            reference: a.reference.clone(),
            organisme: a.organisme.clone(),
            delegataire: a.delegataire.clone(),
            personnel_couvert: if g.adhesions_couvertes.contains(&i) {
                table.adhesion.personnel_couvert.clone()
            } else {
                table.adhesion.personnel_non_couvert.clone()
            },
            identifiant: i.saturating_add(1).to_string(),
        })
        .collect();

    // Essai ou réel : jamais l'entrée seule. Réel si et seulement si le dossier le demande, que
    // toutes les paies sont émissibles et que toute la correspondance employée est validée.
    noter_statut(
        &mut g.avertissements,
        table.envoi.statut,
        "codes d'envoi",
        &table.envoi.code_reel,
    );
    if !table.urssaf.modes_sans_versement.is_empty() {
        noter_statut(
            &mut g.avertissements,
            table.urssaf.statut,
            "versement Urssaf",
            "S21.G00.20",
        );
    }
    let reel_possible = g.avertissements.is_empty() && paies.iter().all(BulletinScelle::emissible);
    if entree.demande_envoi_reel && !reel_possible {
        return Err(ErreurGeneration::EnvoiReelRefuse {
            motifs: g.avertissements,
        });
    }
    let reel = entree.demande_envoi_reel && reel_possible;
    let code_envoi = if reel {
        table.envoi.code_reel.as_str()
    } else {
        table.envoi.code_essai.as_str()
    };

    // Bordereau Urssaf : montants exacts cumulés, puis arrondis à l'euro à l'écriture (blocs 23,
    // 22 et 20). Le montant d'une cotisation agrégée n'est écrit que pour une réduction, sans
    // signe.
    let mut cotisations = Vec::new();
    let mut total = Montant::ZERO;
    for (i, a) in &g.agregats {
        let Some(e) = table.agregees.get(*i) else {
            continue;
        };
        total = ajouter(total, a.montant, "bordereau")?;
        let montant = if e.montant_declare {
            let m = if e.sens.as_deref() == Some("deduction") {
                a.montant
                    .oppose()
                    .map_err(|_| entree_err("bordereau", "dépassement de capacité"))?
            } else {
                a.montant
            };
            Some(arrondi_euro_plus_proche(m)?)
        } else {
            None
        };
        cotisations.push(CotisationAgregee {
            code: e.code.clone(),
            qualifiant: e.qualifiant.clone().unwrap_or_default(),
            taux: a.taux.clone(),
            assiette: match a.assiette {
                Some(x) => Some(arrondi_euro_plus_proche(x)?),
                None => None,
            },
            montant,
            commune: if e.commune {
                paies
                    .first()
                    .map(|p| p.entrees().etablissement.commune.clone())
            } else {
                None
            },
            montant_calcule: a.montant,
        });
    }
    let total_arrondi = arrondi_euro_plus_proche(total)?;
    let mut versements = Vec::new();
    if !table
        .urssaf
        .modes_sans_versement
        .contains(&entree.urssaf.mode_paiement)
    {
        versements.push(VersementOrganisme {
            organisme: entree.urssaf.identifiant.clone(),
            entite_affectation: entree.urssaf.entite_affectation.clone(),
            montant: total_arrondi,
            debut: debut_mois,
            fin: fin_mois,
            bic: entree.urssaf.bic.clone(),
            iban: entree.urssaf.iban.clone(),
            mode_paiement: entree.urssaf.mode_paiement.clone(),
        });
    }
    if g.versement_aa != Montant::ZERO {
        let aa = entree.retraite_complementaire.as_ref().ok_or_else(|| {
            entree_err(
                "retraite_complementaire",
                "cotisations Agirc-Arrco sans organisme destinataire",
            )
        })?;
        versements.push(VersementOrganisme {
            organisme: aa.identifiant.clone(),
            entite_affectation: aa.entite_affectation.clone(),
            montant: g.versement_aa,
            debut: debut_mois,
            fin: fin_mois,
            bic: aa.bic.clone(),
            iban: aa.iban.clone(),
            mode_paiement: aa.mode_paiement.clone(),
        });
    }
    let total = total_arrondi;

    let e = entree;
    let dsn = DsnMensuelle {
        envoi: Envoi {
            logiciel: e.envoi.logiciel.clone(),
            editeur: e.envoi.editeur.clone(),
            version_logiciel: e.envoi.version_logiciel.clone(),
            essai_ou_reel: code_envoi.to_owned(),
            norme: table.norme().to_owned(),
            point_depot: e.envoi.point_depot.clone(),
            type_envoi: e.envoi.type_envoi.clone(),
            emetteur: Emetteur {
                siren: e.emetteur.siren.clone(),
                nic: e.emetteur.nic.clone(),
                raison_sociale: e.emetteur.raison_sociale.clone(),
                adresse: (&e.emetteur.adresse).into(),
            },
            contact: Contact {
                nom: e.contact.nom.clone(),
                mel: e.contact.mel.clone(),
                telephone: e.contact.telephone.clone(),
            },
        },
        declaration: Declaration {
            nature: e.declaration.nature.clone(),
            type_declaration: e.declaration.type_declaration.clone(),
            fraction: e.declaration.fraction.clone(),
            numero_ordre: e.declaration.numero_ordre.clone(),
            mois: debut_mois,
            date_constitution: e.declaration.date_constitution,
            champ: e.declaration.champ.clone(),
            devise: e.declaration.devise.clone(),
            entreprise: Entreprise {
                siren: e.entreprise.siren.clone(),
                nic_siege: e.entreprise.nic_siege.clone(),
                adresse: (&e.entreprise.adresse).into(),
                idcc: e.entreprise.idcc.clone(),
                etablissement: Etablissement {
                    nic: e.etablissement.nic.clone(),
                    adresse: (&e.etablissement.adresse).into(),
                    idcc: e.etablissement.idcc.clone(),
                    adhesions,
                    versements,
                    bordereaux: vec![Bordereau {
                        organisme: e.urssaf.identifiant.clone(),
                        debut: debut_mois,
                        fin: fin_mois,
                        montant: total,
                        cotisations,
                    }],
                    individus,
                },
            },
        },
    };
    Ok(Construction {
        dsn,
        avertissements: g.avertissements,
        reel,
    })
}

/// Réconciliation des montants, vérifiée sur le modèle avant toute écriture :
/// - Urssaf : somme des cotisations individuelles (S21.G00.81 portant le SIRET de l'Urssaf, hors
///   ventilations comme 142) = somme exacte des cotisations agrégées (S21.G00.23, réductions
///   retranchées) ; S21.G00.22.005 = cette somme arrondie à l'euro ; S21.G00.20.005 de l'Urssaf,
///   s'il existe, = S21.G00.22.005 ;
/// - autres organismes : S21.G00.20.005 = somme des cotisations individuelles sans organisme.
///
/// Une égalité rompue est une erreur de la table de correspondance ou du générateur : la DSN est
/// refusée.
fn reconcilier(table: &Correspondance, d: &DsnMensuelle, urssaf: &str) -> Resultat<()> {
    let ecart = |detail: String| ErreurGeneration::Reconciliation { detail };
    let ventilations: std::collections::BTreeSet<&str> = table
        .individuelles
        .iter()
        .filter(|e| e.ventilation)
        .map(|e| e.code.as_str())
        .collect();
    let et = &d.declaration.entreprise.etablissement;
    let mut individuel_urssaf = Montant::ZERO;
    let mut individuel_autres = Montant::ZERO;
    for ind in &et.individus {
        for v in ind.versements.iter() {
            for b in &v.bases {
                if b.affiliation.is_some() {
                    // Organisme complémentaire : réconcilié avec le bulletin, sans versement.
                    continue;
                }
                for c in &b.cotisations {
                    if ventilations.contains(c.code.as_str()) {
                        continue;
                    }
                    let m = c.montant.unwrap_or(Montant::ZERO);
                    if c.organisme.as_deref() == Some(urssaf) {
                        individuel_urssaf = ajouter(individuel_urssaf, m, "réconciliation")?;
                    } else {
                        individuel_autres = ajouter(individuel_autres, m, "réconciliation")?;
                    }
                }
            }
        }
    }
    let mut agrege = Montant::ZERO;
    let mut bordereau = None;
    for b in &et.bordereaux {
        if b.organisme == urssaf {
            for c in &b.cotisations {
                agrege = ajouter(agrege, c.montant_calcule, "réconciliation")?;
            }
            bordereau = Some(b.montant);
        }
    }
    if individuel_urssaf != agrege {
        return Err(ecart(format!(
            "Urssaf : cotisations individuelles {individuel_urssaf} ≠ cotisations agrégées {agrege}"
        )));
    }
    let attendu = arrondi_euro_plus_proche(agrege)?;
    if bordereau != Some(attendu) {
        return Err(ecart(format!("bordereau Urssaf différent de {attendu}")));
    }
    for v in &et.versements {
        if v.organisme == urssaf {
            if v.montant != attendu {
                return Err(ecart("versement Urssaf différent du bordereau".to_owned()));
            }
        } else if v.montant != individuel_autres {
            return Err(ecart(format!(
                "versement {} : {} ≠ cotisations individuelles {individuel_autres}",
                v.organisme, v.montant
            )));
        }
    }
    Ok(())
}

/// Génère le fichier DSN mensuelle d'un établissement pour un mois, à partir des paies
/// **scellées** par le moteur. Seule API de production d'un fichier.
///
/// - Essai ou réel : réel seulement si le dossier le demande, que toutes les paies sont
///   émissibles et que toute la correspondance employée est validée ; sinon essai, ou refus si
///   le réel était demandé.
/// - Réconciliation des montants vérifiée avant l'écriture ; validation native du fichier.
/// - Paramètres propres à la déclaration (taux des ventilations) : lus dans `referentiel` à la
///   date du fait générateur de chaque bulletin, tels que connus à
///   `entree.declaration.referentiel_connu_a` ; une valeur absente refuse la DSN, une valeur non
///   validée interdit le réel.
///
/// # Errors
/// Voir [`ErreurGeneration`] : aucun fichier partiel.
pub fn generer(
    norme: &Norme,
    table: &Correspondance,
    referentiel: &Referentiel,
    entree: &DsnMensuelleEntree,
    paies: &[BulletinScelle],
) -> Resultat<DsnGeneree> {
    generer_avec(
        norme,
        table,
        referentiel,
        entree,
        paies,
        BulletinScelle::verifier,
    )
}

fn generer_avec(
    norme: &Norme,
    table: &Correspondance,
    referentiel: &Referentiel,
    entree: &DsnMensuelleEntree,
    paies: &[BulletinScelle],
    verifier_sceau: fn(&BulletinScelle) -> bool,
) -> Resultat<DsnGeneree> {
    let c = construire(table, referentiel, entree, paies, verifier_sceau)?;
    reconcilier(table, &c.dsn, &entree.urssaf.identifiant)?;
    let mut lignes: Vec<Ligne> = c.dsn.message().lignes();
    for (i, l) in lignes.iter_mut().enumerate() {
        l.numero = i.saturating_add(1);
    }
    let rapport = valider_lignes(norme, &lignes);
    let bloquants: Vec<String> = rapport.bloquantes().map(|a| a.controle.clone()).collect();
    if !bloquants.is_empty() {
        return Err(ErreurGeneration::ValidationNative {
            controles: bloquants,
        });
    }
    let octets =
        physique::ecrire(&lignes).map_err(|source| ErreurGeneration::Ecriture { source })?;
    let empreinte = Sha256::digest(&octets)
        .iter()
        .map(|o| format!("{o:02x}"))
        .collect();
    Ok(DsnGeneree {
        octets,
        empreinte,
        essai: !c.reel,
        avertissements: c.avertissements,
        rapport,
    })
}

#[cfg(test)]
#[allow(unreachable_pub, missing_docs, clippy::arithmetic_side_effects)]
#[path = "../tests/commun/mod.rs"]
mod commun_tests;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;

    use super::commun_tests as commun;

    /// Aucun octet du fichier, NIR, nom, prénom, date de naissance, coordonnée, IBAN, BIC ni
    /// identifiant du taux PAS dans un `Debug` (checklist de revue, « Vie privée »), pour chaque
    /// type qui contient l'une de ces données, formaté seul et dans ses parents. Contrôle positif :
    /// le fichier contient bien les données personnelles du salarié et du contact.
    #[test]
    fn dsn_debug_sans_donnee_personnelle() {
        let r = commun::referentiel_golden();
        let norme = Norme::p27v01().unwrap();
        let table = Correspondance::p27v01(&norme).unwrap();
        let p = commun::paie_du_cas(&r, "02-etam-35h-au-smic");
        let racine = commun::racine().join("crates/paie-dsn/tests/donnees");
        let mut e: DsnMensuelleEntree =
            toml::from_str(&std::fs::read_to_string(racine.join("etablissement.toml")).unwrap())
                .unwrap();
        let modeles: BTreeMap<String, SalarieEntree> =
            toml::from_str(&std::fs::read_to_string(racine.join("salaries.toml")).unwrap())
                .unwrap();
        let mut s = modeles["etam"].clone();
        s.anciennetes[0].valeur = "1".to_owned();
        e.salaries = vec![s.clone()];
        e.declaration.mois = p.bulletin().periode;
        let paies = [p];
        let dsn = generer(&norme, &table, &r, &e, &paies).unwrap();
        let fichier: String = dsn.octets().iter().map(|o| char::from(*o)).collect();
        let personnelles = [
            s.identite.nir.as_str(),
            s.identite.nom.as_str(),
            s.identite.prenoms.as_str(),
            s.identite.date_naissance.as_str(),
            s.identite.adresse.voie.as_str(),
            s.identite.adresse.code_postal.as_str(),
            s.identite.adresse.localite.as_str(),
            e.contact.nom.as_str(),
            e.contact.mel.as_str(),
            e.contact.telephone.as_str(),
        ];
        for v in personnelles {
            assert!(
                fichier.contains(v),
                "contrôle positif : {v} absent du fichier"
            );
        }
        // Identifiant du taux PAS fictif, marqueur reconnaissable (taux transmis par la DGFiP).
        let marqueur_pas = "987654321012";
        let mut cadre = modeles["cadre"].clone();
        cadre.identifiant_taux_pas = Some(marqueur_pas.to_owned());
        // BIC et IBAN fictifs, marqueurs reconnaissables.
        let mut organisme = e.urssaf.clone();
        organisme.bic = Some("MARQUEURBIC".to_owned());
        organisme.iban = Some("MARQUEURIBAN".to_owned());
        let versement = crate::modele::VersementOrganisme {
            organisme: organisme.identifiant.clone(),
            entite_affectation: None,
            montant: Montant::ZERO,
            debut: e.declaration.date_constitution,
            fin: e.declaration.date_constitution,
            bic: organisme.bic.clone(),
            iban: organisme.iban.clone(),
            mode_paiement: organisme.mode_paiement.clone(),
        };
        let construction = construire(&table, &r, &e, &paies, BulletinScelle::verifier).unwrap();
        let lignes = physique::lire(dsn.octets()).unwrap();
        let (message, _) = crate::message::structurer(&norme, &lignes);
        let etablissement = &construction.dsn.declaration.entreprise.etablissement;
        let mut individu = etablissement.individus[0].clone();
        individu.versements.premier.identifiant_taux_pas = Some(marqueur_pas.to_owned());
        let adresse = crate::modele::Adresse::from(&s.identite.adresse);
        let debug = [
            // Types publics.
            format!("{dsn:?}"),
            format!("{e:?}"),
            format!("{s:?}"),
            format!("{cadre:?}"),
            format!("{:?}", s.identite),
            format!("{:?}", s.identite.adresse),
            format!("{:?}", e.contact),
            format!("{organisme:?}"),
            format!("{lignes:?}"),
            format!("{:?}", lignes[0]),
            format!("{message:?}"),
            format!("{:?}", dsn.rapport()),
            // Types internes au modèle.
            format!("{:?}", construction.dsn),
            format!("{adresse:?}"),
            format!("{:?}", construction.dsn.envoi.contact),
            format!("{versement:?}"),
            format!("{individu:?}"),
            format!("{:?}", individu.versements.premier),
        ];
        assert_eq!(
            cadre.identifiant_taux_pas.as_deref(),
            Some(marqueur_pas),
            "contrôle positif : identifiant du taux PAS présent dans l'entrée"
        );
        for d in &debug {
            for v in personnelles
                .iter()
                .chain(&["MARQUEURBIC", "MARQUEURIBAN", marqueur_pas])
            {
                assert!(!d.contains(v), "donnée personnelle dans un Debug : {d}");
                // Ni sous forme d'octets (`[50, 57, …]`).
                let octets = format!("{:?}", v.as_bytes());
                let octets = octets.trim_start_matches('[').trim_end_matches(']');
                assert!(
                    !d.contains(octets),
                    "octets d'une donnée personnelle dans un Debug"
                );
            }
            assert!(
                !d.contains("S21.G00.30.001,"),
                "octets du fichier dans un Debug"
            );
        }
    }

    /// Un sceau qui ne se vérifie pas bloque la DSN. Le sceau du moteur ne se falsifie pas par son
    /// API : on passe donc par la vérification injectée (`generer_avec`), seule différence avec
    /// [`generer`]. Contrôle positif : avec la vraie vérification, la paie passe.
    #[test]
    fn dsn_generation_sceau_invalide_refuse() {
        let r = commun::referentiel_golden();
        let norme = Norme::p27v01().unwrap();
        let table = Correspondance::p27v01(&norme).unwrap();
        let p = commun::paie_du_cas(&r, "02-etam-35h-au-smic");
        let racine = commun::racine().join("crates/paie-dsn/tests/donnees");
        let mut e: DsnMensuelleEntree =
            toml::from_str(&std::fs::read_to_string(racine.join("etablissement.toml")).unwrap())
                .unwrap();
        let modeles: BTreeMap<String, SalarieEntree> =
            toml::from_str(&std::fs::read_to_string(racine.join("salaries.toml")).unwrap())
                .unwrap();
        let mut s = modeles["etam"].clone();
        s.anciennetes[0].valeur = "1".to_owned();
        e.salaries = vec![s];
        e.declaration.mois = p.bulletin().periode;
        let paies = [p];
        assert!(generer_avec(&norme, &table, &r, &e, &paies, BulletinScelle::verifier).is_ok());
        assert!(matches!(
            generer_avec(&norme, &table, &r, &e, &paies, |_| false),
            Err(ErreurGeneration::NonDeclarable { .. })
        ));
    }

    /// Chaque refus du montant net versé (S21.G00.50.004), avec son contrôle positif. Montants
    /// fictifs en centimes, choisis pour isoler chaque cas.
    #[test]
    fn dsn_net_verse_refus_hors_definition() {
        let m = Montant::depuis_centimes;
        let ok = NetsDuBulletin {
            net_imposable: m(451_925),
            net_avant_impot: m(436_254),
            pas: m(50_616),
            net_a_payer: m(385_638),
        };
        assert_eq!(verifier_net_verse(&ok, m(436_254)), Ok(()));
        // Élément du net fiscal que la définition ne place pas.
        assert!(verifier_net_verse(&ok, m(436_255)).is_err());
        // Versement non soumis ou autre retenue.
        let retenue = NetsDuBulletin {
            net_a_payer: m(385_637),
            ..ok
        };
        assert!(verifier_net_verse(&retenue, m(436_254)).is_err());
        // Revenu intégralement non imposable.
        let non_imposable = NetsDuBulletin {
            net_imposable: Montant::ZERO,
            net_avant_impot: Montant::ZERO,
            pas: Montant::ZERO,
            net_a_payer: Montant::ZERO,
        };
        assert!(verifier_net_verse(&non_imposable, Montant::ZERO).is_err());
    }
}
