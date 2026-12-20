//! Embauche synthétique de référence. **FICTIF** : SIREN 999999980 et SIRET 99999998000017
//! absents de l'annuaire public des entreprises (requêtes du 2026-12-20, 0 résultat), NIR de la
//! commune 999 de Paris (inexistante), noms et coordonnées inventés, domaine `.invalid` réservé.
#![allow(
    dead_code,
    unreachable_pub,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use paie_dpae::entree::*;
use paie_dpae::{Catalogue, ParametresDpae};
use paie_referentiel::Statut;
use paie_referentiel::time::{Date, Month};

pub(crate) fn date(j: u8, m: u8, a: i32) -> Date {
    Date::from_calendar_date(a, Month::try_from(m).unwrap(), j).unwrap()
}

pub(crate) fn catalogue() -> Catalogue {
    Catalogue::p27v01().unwrap()
}

/// Paramètre de délai pour les tests unitaires (valeur du référentiel : 8 jours).
pub(crate) fn parametres(jours: u16) -> ParametresDpae {
    ParametresDpae {
        delai_anticipation_max_jours: jours,
        valeur_id: "test".to_owned(),
        statut: Statut::NonValidee,
    }
}

pub(crate) const NIR: &str = "1850375999001";
pub(crate) const NOM: &str = "EXEMPLE";
pub(crate) const PRENOMS: &str = "CAMILLE";
pub(crate) const COMMUNE: &str = "PARIS";
pub(crate) const VOIE: &str = "3 RUE DE LA FIXTURE";

fn coordonnees(nom: &str) -> Coordonnees {
    Coordonnees {
        nom: DonneePersonnelle::nouvelle(nom),
        courriel: DonneePersonnelle::nouvelle("contact@exemple.invalid"),
        telephone: DonneePersonnelle::nouvelle("0100000000"),
    }
}

pub(crate) fn embauche() -> Embauche {
    let adresse = AdresseEntreprise {
        voie: "1 RUE DE L ESSAI".to_owned(),
        code_postal: "75001".to_owned(),
        localite: "PARIS".to_owned(),
    };
    Embauche {
        logiciel: Logiciel {
            nom: "LIBRE-PAIE".to_owned(),
            editeur: "NUDIBRANCHES TECH".to_owned(),
            version: "0.0.0-FICT".to_owned(),
        },
        declaration: Declaration {
            numero_ordre: 1,
            date_constitution: date(5, 1, 2027),
            heure_constitution: Heure {
                heure: 10,
                minute: 0,
            },
        },
        emetteur: Emetteur {
            siren: "999999980".to_owned(),
            nic: "00017".to_owned(),
            raison_sociale: "ENTREPRISE FICTIVE".to_owned(),
            adresse: adresse.clone(),
            contact: coordonnees("CONTACT EMETTEUR"),
        },
        entreprise: Entreprise {
            siren: "999999980".to_owned(),
            code_postal: "75001".to_owned(),
            localite: "PARIS".to_owned(),
        },
        etablissement: Etablissement {
            nic: "00017".to_owned(),
            adresse,
        },
        contacts: Contacts {
            premier: ContactDeclare {
                coordonnees: coordonnees("CONTACT RH"),
                objet: ObjetContact::TousOrganismes,
            },
            autres: Vec::new(),
        },
        salarie: Salarie {
            identifiant: IdentifiantSalarie::Nir(DonneePersonnelle::nouvelle(NIR)),
            nom_famille: DonneePersonnelle::nouvelle(NOM),
            nom_usage: None,
            prenoms: DonneePersonnelle::nouvelle(PRENOMS),
            sexe: Sexe::Masculin,
            date_naissance: DateNaissance::nouvelle(date(15, 3, 1985)),
            lieu_naissance: LieuNaissance::France {
                departement: DonneePersonnelle::nouvelle("75"),
                commune: DonneePersonnelle::nouvelle(COMMUNE),
            },
            adresse: AdresseSalarie::France {
                voie: DonneePersonnelle::nouvelle(VOIE),
                code_postal: DonneePersonnelle::nouvelle("33000"),
                localite: DonneePersonnelle::nouvelle("BORDEAUX"),
            },
            sante_travail: ServiceSanteTravail::Externe("SPST0001".to_owned()),
        },
        contrat: Contrat {
            date_embauche: date(11, 1, 2027),
            heure_embauche: Heure {
                heure: 9,
                minute: 0,
            },
            nature: NatureContrat::CdiPrive,
            periode_essai_jours: Some(120),
            dispositif_politique_publique: None,
            libelle_emploi: Some("INGENIEUR D ETUDES".to_owned()),
        },
    }
}

/// Identifiants des contrôles levés.
pub(crate) fn leves(r: &paie_dpae::Rapport) -> Vec<String> {
    r.anomalies.iter().map(|a| a.controle.clone()).collect()
}
