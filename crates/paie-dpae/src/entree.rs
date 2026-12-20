//! Données d'embauche fournies au générateur : employeur (émetteur, entreprise, établissement,
//! contacts), salarié et contrat.
//!
//! Aucun champ obligatoire n'est optionnel dans ces types : une donnée manquante ne compile pas.
//! Une donnée présente mais invalide (format, longueur, clé, cohérence) est refusée par le
//! validateur natif qui relit le fichier produit (échec fermé, aucune valeur par défaut).
//!
//! **Vie privée** : tout type qui porte une donnée personnelle (NIR, numéro technique temporaire,
//! nom, prénoms, sexe, date et lieu de naissance, adresse, coordonnées d'un contact) a un `Debug`
//! écrit à la main qui ne l'affiche jamais. Un test formate chaque type, seul et dans ses parents.

use std::fmt;

use paie_referentiel::time::Date;

/// Texte qui contient une donnée personnelle : jamais affiché par `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct DonneePersonnelle(String);

impl DonneePersonnelle {
    /// Enveloppe une valeur.
    #[must_use]
    pub fn nouvelle(valeur: impl Into<String>) -> Self {
        Self(valeur.into())
    }

    /// Valeur en clair, pour l'écriture du fichier seulement.
    #[must_use]
    pub fn valeur(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for DonneePersonnelle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<masquée>")
    }
}

/// Date de naissance : jamais affichée par `Debug`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DateNaissance(Date);

impl DateNaissance {
    /// Enveloppe une date de naissance complète.
    #[must_use]
    pub fn nouvelle(date: Date) -> Self {
        Self(date)
    }

    /// Date en clair, pour l'écriture du fichier seulement.
    #[must_use]
    pub fn date(&self) -> Date {
        self.0
    }
}

impl fmt::Debug for DateNaissance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DateNaissance(<masquée>)")
    }
}

/// Logiciel qui produit l'envoi (`S10.G00.00.001` à `003`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Logiciel {
    /// Nom du logiciel.
    pub nom: String,
    /// Nom de l'éditeur.
    pub editeur: String,
    /// Version du logiciel.
    pub version: String,
}

/// Paramètres de la déclaration (`S20.G00.05`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    /// Numéro d'ordre de la déclaration, attribué par l'émetteur (`S20.G00.05.004`).
    pub numero_ordre: u64,
    /// Date de constitution du fichier (`S20.G00.05.007`) : la date du jour, lue par l'appelant
    /// (le générateur est pur et ne lit pas l'horloge). C'est la date de la déclaration au sens du
    /// délai légal.
    pub date_constitution: Date,
    /// Heure de constitution, lue par l'appelant. Elle n'est pas écrite dans le fichier (la norme
    /// n'a pas de rubrique pour elle) : elle sert seulement à vérifier qu'une déclaration du jour
    /// de l'embauche précède l'heure prévisible d'embauche.
    pub heure_constitution: Heure,
}

/// Coordonnées d'une personne à contacter : personnelles, jamais affichées.
#[derive(Clone, PartialEq, Eq)]
pub struct Coordonnees {
    /// Nom et prénom.
    pub nom: DonneePersonnelle,
    /// Adresse électronique.
    pub courriel: DonneePersonnelle,
    /// Téléphone.
    pub telephone: DonneePersonnelle,
}

impl fmt::Debug for Coordonnees {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Coordonnees(<masquées>)")
    }
}

/// Adresse en France de l'employeur ou de l'émetteur (émetteur, établissement). L'employeur peut
/// être une personne physique : jamais affichée par `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct AdresseEntreprise {
    /// Numéro, extension, nature et libellé de la voie.
    pub voie: String,
    /// Code postal.
    pub code_postal: String,
    /// Localité.
    pub localite: String,
}

impl fmt::Debug for AdresseEntreprise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdresseEntreprise(<masquée>)")
    }
}

/// Émetteur de l'envoi (`S10.G00.01`) et son contact (`S10.G00.02`). La raison sociale peut être
/// le nom d'une personne physique : jamais affichée par `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct Emetteur {
    /// SIREN.
    pub siren: String,
    /// NIC.
    pub nic: String,
    /// Nom ou raison sociale.
    pub raison_sociale: String,
    /// Adresse.
    pub adresse: AdresseEntreprise,
    /// Personne à contacter chez l'émetteur.
    pub contact: Coordonnees,
}

impl fmt::Debug for Emetteur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Emetteur")
            .field("siren", &self.siren)
            .field("nic", &self.nic)
            .field("raison_sociale", &"<masquée>")
            .field("adresse", &self.adresse)
            .field("contact", &self.contact)
            .finish()
    }
}

/// Entreprise déclarée (`S21.G00.06`). Code postal et localité du siège peuvent être ceux du
/// domicile d'une personne physique : jamais affichés par `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct Entreprise {
    /// SIREN.
    pub siren: String,
    /// Code postal du siège.
    pub code_postal: String,
    /// Localité du siège.
    pub localite: String,
}

impl fmt::Debug for Entreprise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entreprise")
            .field("siren", &self.siren)
            .field("code_postal", &"<masqué>")
            .field("localite", &"<masquée>")
            .finish()
    }
}

/// Établissement d'affectation du salarié (`S21.G00.11`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Etablissement {
    /// NIC.
    pub nic: String,
    /// Adresse.
    pub adresse: AdresseEntreprise,
}

/// Objet d'un contact chez le déclaré (`S20.G00.07.004`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjetContact {
    /// Identification des salariés (code 06).
    IdentificationSalaries,
    /// Identification de l'établissement (code 07).
    IdentificationEtablissement,
    /// Tout organisme (code 08).
    TousOrganismes,
    /// Service de médecine du travail interne (code 17), exigé si et seulement si le salarié
    /// relève d'une médecine du travail interne.
    MedecineInterne,
}

impl ObjetContact {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::IdentificationSalaries => "06",
            Self::IdentificationEtablissement => "07",
            Self::TousOrganismes => "08",
            Self::MedecineInterne => "17",
        }
    }
}

/// Contact chez le déclaré (`S20.G00.07`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactDeclare {
    /// Coordonnées.
    pub coordonnees: Coordonnees,
    /// Objet du contact.
    pub objet: ObjetContact,
}

/// Contacts chez le déclaré : au moins un (cardinalité `1..*` du modèle DPAE).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contacts {
    /// Premier contact, obligatoire.
    pub premier: ContactDeclare,
    /// Contacts suivants.
    pub autres: Vec<ContactDeclare>,
}

impl Contacts {
    pub(crate) fn tous(&self) -> impl Iterator<Item = &ContactDeclare> {
        std::iter::once(&self.premier).chain(self.autres.iter())
    }
}

/// Identifiant du salarié : NIR, ou à défaut numéro technique temporaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdentifiantSalarie {
    /// Numéro d'inscription au répertoire, 13 caractères (`S21.G00.30.001`).
    Nir(DonneePersonnelle),
    /// Numéro technique temporaire (`S21.G00.30.020`), quand le NIR n'est pas connu.
    NumeroTechniqueTemporaire(DonneePersonnelle),
}

/// Sexe (`S21.G00.30.005`) : jamais affiché par `Debug`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sexe {
    /// Code 01.
    Masculin,
    /// Code 02.
    Feminin,
}

impl fmt::Debug for Sexe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sexe(<masqué>)")
    }
}

/// Lieu de naissance : jamais affiché par `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub enum LieuNaissance {
    /// En France : code du département (`S21.G00.30.014`) et commune (`S21.G00.30.007`).
    France {
        /// Code du département de naissance.
        departement: DonneePersonnelle,
        /// Commune de naissance.
        commune: DonneePersonnelle,
    },
    /// À l'étranger : département `99`, code pays ISO (`S21.G00.30.015`), libellé du pays
    /// (`S21.G00.30.029`) et localité de naissance (`S21.G00.30.007`, obligatoire en nature 10).
    Etranger {
        /// Code pays ISO 3166-1 alpha-2.
        code_pays: DonneePersonnelle,
        /// Libellé du pays.
        libelle_pays: DonneePersonnelle,
        /// Localité de naissance.
        localite: DonneePersonnelle,
    },
}

impl fmt::Debug for LieuNaissance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LieuNaissance(<masqué>)")
    }
}

/// Adresse du salarié : jamais affichée par `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub enum AdresseSalarie {
    /// En France.
    France {
        /// Numéro, extension, nature et libellé de la voie.
        voie: DonneePersonnelle,
        /// Code postal.
        code_postal: DonneePersonnelle,
        /// Localité.
        localite: DonneePersonnelle,
    },
    /// À l'étranger.
    Etranger {
        /// Numéro, extension, nature et libellé de la voie.
        voie: DonneePersonnelle,
        /// Localité.
        localite: DonneePersonnelle,
        /// Code pays ISO 3166-1 alpha-2.
        code_pays: DonneePersonnelle,
        /// Code de distribution à l'étranger, s'il existe.
        code_distribution: Option<DonneePersonnelle>,
    },
}

impl fmt::Debug for AdresseSalarie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdresseSalarie(<masquée>)")
    }
}

/// Service de prévention et de santé au travail (`S21.G00.30.030`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceSanteTravail {
    /// Service interentreprises, par son identifiant.
    Externe(String),
    /// Médecine du travail interne à l'établissement (code `MT01`) : exige un contact de type 17.
    Interne,
}

/// Salarié embauché (`S21.G00.30`).
#[derive(Clone, PartialEq, Eq)]
pub struct Salarie {
    /// NIR ou numéro technique temporaire.
    pub identifiant: IdentifiantSalarie,
    /// Nom de famille.
    pub nom_famille: DonneePersonnelle,
    /// Nom d'usage.
    pub nom_usage: Option<DonneePersonnelle>,
    /// Prénoms.
    pub prenoms: DonneePersonnelle,
    /// Sexe.
    pub sexe: Sexe,
    /// Date de naissance.
    pub date_naissance: DateNaissance,
    /// Lieu de naissance.
    pub lieu_naissance: LieuNaissance,
    /// Adresse.
    pub adresse: AdresseSalarie,
    /// Service de prévention et de santé au travail.
    pub sante_travail: ServiceSanteTravail,
}

impl fmt::Debug for Salarie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Salarie")
            .field("identifiant", &self.identifiant)
            .field("nom_famille", &self.nom_famille)
            .field("nom_usage", &self.nom_usage)
            .field("prenoms", &self.prenoms)
            .field("sexe", &self.sexe)
            .field("date_naissance", &self.date_naissance)
            .field("lieu_naissance", &self.lieu_naissance)
            .field("adresse", &self.adresse)
            .field("sante_travail", &self.sante_travail)
            .finish()
    }
}

/// Nature du contrat (`S21.G00.40.007`) : seules celles qu'admet le signalement DPAE.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NatureContrat {
    /// CDI de droit privé (code 01).
    CdiPrive,
    /// CDD de droit privé (code 02), avec sa date de fin prévisionnelle.
    CddPrive {
        /// Date de fin prévisionnelle (`S21.G00.40.010`).
        fin_previsionnelle: Date,
    },
    /// CDI de droit public (code 09).
    CdiPublic,
    /// CDD de droit public (code 10), avec sa date de fin prévisionnelle.
    CddPublic {
        /// Date de fin prévisionnelle (`S21.G00.40.010`).
        fin_previsionnelle: Date,
    },
}

impl NatureContrat {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::CdiPrive => "01",
            Self::CddPrive { .. } => "02",
            Self::CdiPublic => "09",
            Self::CddPublic { .. } => "10",
        }
    }

    pub(crate) fn fin_previsionnelle(self) -> Option<Date> {
        match self {
            Self::CddPrive { fin_previsionnelle } | Self::CddPublic { fin_previsionnelle } => {
                Some(fin_previsionnelle)
            }
            Self::CdiPrive | Self::CdiPublic => None,
        }
    }
}

/// Heure et minute prévisibles de l'embauche (`S21.G00.40.083`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Heure {
    /// Heure (0 à 23).
    pub heure: u8,
    /// Minute (0 à 59).
    pub minute: u8,
}

/// Contrat (`S21.G00.40`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contrat {
    /// Date prévisible de l'embauche (`S21.G00.40.001`).
    pub date_embauche: Date,
    /// Heure prévisible de l'embauche (`S21.G00.40.083`).
    pub heure_embauche: Heure,
    /// Nature du contrat.
    pub nature: NatureContrat,
    /// Durée de la période d'essai, en jours (`S21.G00.40.082`).
    pub periode_essai_jours: Option<u16>,
    /// Dispositif de politique publique (`S21.G00.40.008`), code de la norme.
    pub dispositif_politique_publique: Option<String>,
    /// Libellé de l'emploi (`S21.G00.40.006`).
    pub libelle_emploi: Option<String>,
}

/// Données d'une embauche : tout ce que le signalement DPAE déclare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Embauche {
    /// Logiciel émetteur.
    pub logiciel: Logiciel,
    /// Déclaration.
    pub declaration: Declaration,
    /// Émetteur de l'envoi.
    pub emetteur: Emetteur,
    /// Entreprise.
    pub entreprise: Entreprise,
    /// Établissement d'affectation.
    pub etablissement: Etablissement,
    /// Contacts chez le déclaré.
    pub contacts: Contacts,
    /// Salarié.
    pub salarie: Salarie,
    /// Contrat.
    pub contrat: Contrat,
}
