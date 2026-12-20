//! Générateur du signalement DPAE, en **essai** seulement.
//!
//! [`generer`] est pur : mêmes données, mêmes octets ; ni horloge, ni disque, ni réseau. Il écrit
//! le fichier (`S10.G00.00.005` vaut toujours `01`, envoi d'essai : aucune variante « réel »
//! n'existe dans l'API), puis le relit avec le validateur natif ; la moindre anomalie bloquante
//! refuse la déclaration (échec fermé). Aucune transmission : l'envoi réel est une action humaine
//! future, hors de cette crate.

use std::fmt;

use paie_dsn::physique::Ligne;
use sha2::{Digest, Sha256};
use snafu::Snafu;

use crate::catalogue::Catalogue;
use crate::entree::{
    AdresseSalarie, Embauche, Heure, IdentifiantSalarie, LieuNaissance, ServiceSanteTravail, Sexe,
};
use crate::outils::ecrire_date;
use crate::rapport::{Anomalie, Origine, Rapport};
use crate::validation::{self, ParametresDpae};

/// Code d'envoi d'essai (`S10.G00.00.005`). libre-paie n'émet que des essais.
const ENVOI_ESSAI: &str = "01";
/// Norme (`S10.G00.00.006`).
const NORME: &str = "P27V01";
/// Point de dépôt net-entreprises (`S10.G00.00.007`) : le seul admis pour le signalement DPAE.
const DEPOT_NET_ENTREPRISES: &str = "01";
/// Envoi normal (`S10.G00.00.008`).
const ENVOI_NORMAL: &str = "01";
/// Déclaration normale (`S20.G00.05.002`).
const DECLARATION_NORMALE: &str = "01";
/// Département de naissance d'une personne née à l'étranger (`S21.G00.30.014`).
const DEPARTEMENT_ETRANGER: &str = "99";
/// Code pays de la France (`S21.G00.30.015`).
const PAYS_FRANCE: &str = "FR";
/// Médecine du travail interne (`S21.G00.30.030`).
const SPST_INTERNE: &str = "MT01";

/// Refus de produire la déclaration.
#[derive(Debug, Snafu)]
pub enum ErreurGeneration {
    /// Le fichier produit ne passe pas le validateur natif : la liste dit quels contrôles sont
    /// levés, sur quelles rubriques, sans aucune valeur.
    #[snafu(display("signalement DPAE refusé : {} anomalie(s) bloquante(s)", anomalies.len()))]
    Refusee {
        /// Anomalies bloquantes.
        anomalies: Vec<Anomalie>,
    },
    /// Une valeur ne s'écrit pas au format physique (caractère hors ISO 8859-1 ou de contrôle,
    /// valeur vide, ligne trop longue).
    #[snafu(display("signalement DPAE refusé : rubrique {rubrique} impossible à écrire"))]
    Ecriture {
        /// Rubrique en cause.
        rubrique: String,
    },
}

/// Signalement DPAE d'essai produit et validé. Non constructible hors de la crate : seul
/// [`generer`] en produit.
#[derive(Clone)]
pub struct DpaeEssai {
    octets: Vec<u8>,
    empreinte: [u8; 32],
    rapport: Rapport,
}

impl DpaeEssai {
    /// Octets du fichier (ISO 8859-1, une rubrique par ligne).
    #[must_use]
    pub fn octets(&self) -> &[u8] {
        &self.octets
    }

    /// SHA-256 des octets, en hexadécimal.
    #[must_use]
    pub fn empreinte_hex(&self) -> String {
        self.empreinte.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Rapport du validateur natif sur le fichier : sans anomalie bloquante, avec la liste des
    /// contrôles non évalués.
    #[must_use]
    pub fn rapport(&self) -> &Rapport {
        &self.rapport
    }
}

impl fmt::Debug for DpaeEssai {
    /// Ni les octets ni le rapport détaillé : le fichier contient un NIR, des noms, une date de
    /// naissance.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DpaeEssai")
            .field("taille", &self.octets.len())
            .field("empreinte", &self.empreinte_hex())
            .finish_non_exhaustive()
    }
}

struct Ecrivain {
    lignes: Vec<Ligne>,
}

impl Ecrivain {
    fn r(&mut self, rubrique: &str, valeur: &str) {
        self.lignes.push(Ligne {
            numero: 0,
            rubrique: rubrique.to_owned(),
            valeur: valeur.to_owned(),
        });
    }

    fn opt(&mut self, rubrique: &str, valeur: Option<&str>) {
        if let Some(v) = valeur {
            self.r(rubrique, v);
        }
    }
}

fn heure(h: Heure) -> String {
    format!("{:02}{:02}", h.heure, h.minute)
}

/// Enregistrements du signalement, dans l'ordre de la norme (pied compris).
fn assembler(catalogue: &Catalogue, e: &Embauche) -> Vec<Ligne> {
    let mut w = Ecrivain { lignes: Vec::new() };
    // Envoi.
    w.r("S10.G00.00.001", &e.logiciel.nom);
    w.r("S10.G00.00.002", &e.logiciel.editeur);
    w.r("S10.G00.00.003", &e.logiciel.version);
    w.r("S10.G00.00.005", ENVOI_ESSAI);
    w.r("S10.G00.00.006", NORME);
    w.r("S10.G00.00.007", DEPOT_NET_ENTREPRISES);
    w.r("S10.G00.00.008", ENVOI_NORMAL);
    // Émetteur.
    let em = &e.emetteur;
    w.r("S10.G00.01.001", &em.siren);
    w.r("S10.G00.01.002", &em.nic);
    w.r("S10.G00.01.003", &em.raison_sociale);
    w.r("S10.G00.01.004", &em.adresse.voie);
    w.r("S10.G00.01.005", &em.adresse.code_postal);
    w.r("S10.G00.01.006", &em.adresse.localite);
    w.r("S10.G00.02.002", em.contact.nom.valeur());
    w.r("S10.G00.02.004", em.contact.courriel.valeur());
    w.r("S10.G00.02.005", em.contact.telephone.valeur());
    // Déclaration.
    w.r("S20.G00.05.001", validation::NATURE_DPAE);
    w.r("S20.G00.05.002", DECLARATION_NORMALE);
    w.r(
        "S20.G00.05.003",
        &catalogue.constantes().fraction_signalement,
    );
    w.r("S20.G00.05.004", &e.declaration.numero_ordre.to_string());
    w.r(
        "S20.G00.05.007",
        &ecrire_date(e.declaration.date_constitution),
    );
    for c in e.contacts.tous() {
        w.r("S20.G00.07.001", c.coordonnees.nom.valeur());
        w.r("S20.G00.07.002", c.coordonnees.telephone.valeur());
        w.r("S20.G00.07.003", c.coordonnees.courriel.valeur());
        w.r("S20.G00.07.004", c.objet.code());
    }
    // Entreprise et établissement.
    w.r("S21.G00.06.001", &e.entreprise.siren);
    w.r("S21.G00.06.005", &e.entreprise.code_postal);
    w.r("S21.G00.06.006", &e.entreprise.localite);
    let et = &e.etablissement;
    w.r("S21.G00.11.001", &et.nic);
    w.r("S21.G00.11.003", &et.adresse.voie);
    w.r("S21.G00.11.004", &et.adresse.code_postal);
    w.r("S21.G00.11.005", &et.adresse.localite);
    // Salarié.
    let s = &e.salarie;
    if let IdentifiantSalarie::Nir(nir) = &s.identifiant {
        w.r("S21.G00.30.001", nir.valeur());
    }
    w.r("S21.G00.30.002", s.nom_famille.valeur());
    w.opt("S21.G00.30.003", s.nom_usage.as_ref().map(|n| n.valeur()));
    w.r("S21.G00.30.004", s.prenoms.valeur());
    w.r(
        "S21.G00.30.005",
        match s.sexe {
            Sexe::Masculin => "01",
            Sexe::Feminin => "02",
        },
    );
    w.r("S21.G00.30.006", &ecrire_date(s.date_naissance.date()));
    let (lieu, departement, pays, libelle_pays) = match &s.lieu_naissance {
        LieuNaissance::France {
            departement,
            commune,
        } => (commune.valeur(), departement.valeur(), PAYS_FRANCE, None),
        LieuNaissance::Etranger {
            code_pays,
            libelle_pays,
            localite,
        } => (
            localite.valeur(),
            DEPARTEMENT_ETRANGER,
            code_pays.valeur(),
            Some(libelle_pays.valeur()),
        ),
    };
    w.r("S21.G00.30.007", lieu);
    match &s.adresse {
        AdresseSalarie::France {
            voie,
            code_postal,
            localite,
        } => {
            w.r("S21.G00.30.008", voie.valeur());
            w.r("S21.G00.30.009", code_postal.valeur());
            w.r("S21.G00.30.010", localite.valeur());
        }
        AdresseSalarie::Etranger {
            voie,
            localite,
            code_pays,
            code_distribution,
        } => {
            w.r("S21.G00.30.008", voie.valeur());
            w.r("S21.G00.30.010", localite.valeur());
            w.r("S21.G00.30.011", code_pays.valeur());
            w.opt(
                "S21.G00.30.012",
                code_distribution.as_ref().map(|c| c.valeur()),
            );
        }
    }
    w.r("S21.G00.30.014", departement);
    w.r("S21.G00.30.015", pays);
    if let IdentifiantSalarie::NumeroTechniqueTemporaire(ntt) = &s.identifiant {
        w.r("S21.G00.30.020", ntt.valeur());
    }
    w.opt("S21.G00.30.029", libelle_pays);
    w.r(
        "S21.G00.30.030",
        match &s.sante_travail {
            ServiceSanteTravail::Externe(id) => id,
            ServiceSanteTravail::Interne => SPST_INTERNE,
        },
    );
    // Contrat.
    let c = &e.contrat;
    w.r("S21.G00.40.001", &ecrire_date(c.date_embauche));
    w.opt("S21.G00.40.006", c.libelle_emploi.as_deref());
    w.r("S21.G00.40.007", c.nature.code());
    w.opt("S21.G00.40.008", c.dispositif_politique_publique.as_deref());
    if let Some(fin) = c.nature.fin_previsionnelle() {
        w.r("S21.G00.40.010", &ecrire_date(fin));
    }
    w.opt(
        "S21.G00.40.082",
        c.periode_essai_jours.map(|j| j.to_string()).as_deref(),
    );
    w.r("S21.G00.40.083", &heure(c.heure_embauche));
    // Pied : le total compte ses propres deux rubriques.
    let total = w.lignes.len().saturating_add(2);
    w.r("S90.G00.90.001", &total.to_string());
    w.r("S90.G00.90.002", "1");
    w.lignes
}

/// Écrit les enregistrements en ISO 8859-1, terminés par LF.
fn ecrire(lignes: &[Ligne]) -> Result<Vec<u8>, ErreurGeneration> {
    let mut sortie = Vec::new();
    for l in lignes {
        let refus = || ErreurGeneration::Ecriture {
            rubrique: l.rubrique.clone(),
        };
        if l.valeur.is_empty() {
            return Err(refus());
        }
        let mut octets = Vec::with_capacity(l.valeur.len());
        for ch in l.valeur.chars() {
            let b = u8::try_from(u32::from(ch)).map_err(|_| refus())?;
            if b < 0x20 || (0x7f..0xa0).contains(&b) {
                return Err(refus());
            }
            octets.push(b);
        }
        sortie.extend_from_slice(l.rubrique.as_bytes());
        sortie.extend_from_slice(b",'");
        sortie.extend_from_slice(&octets);
        sortie.extend_from_slice(b"'\n");
    }
    // Relecture du format physique : longueur des lignes, identifiants.
    paie_dsn::physique::lire(&sortie).map_err(|_| ErreurGeneration::Ecriture {
        rubrique: "format physique".to_owned(),
    })?;
    Ok(sortie)
}

fn refus_heure(e: &Embauche) -> Option<Anomalie> {
    let d = &e.declaration;
    let c = &e.contrat;
    let avant = (d.heure_constitution.heure, d.heure_constitution.minute)
        < (c.heure_embauche.heure, c.heure_embauche.minute);
    (d.date_constitution == c.date_embauche && !avant).then(|| Anomalie {
        controle: "DPAE-DELAI-HEURE".to_owned(),
        rubrique: Some("S21.G00.40.083".to_owned()),
        ligne: 0,
        bloquant: true,
        origine: Origine::Droit,
        detail:
            "déclaration du jour de l'embauche constituée à l'heure prévisible d'embauche ou après"
                .to_owned(),
    })
}

/// Produit le signalement DPAE d'essai d'une embauche, puis le valide.
///
/// `parametres` : paramètres du référentiel lus à la date prévisible d'embauche
/// ([`ParametresDpae::depuis_referentiel`]).
///
/// # Errors
/// [`ErreurGeneration::Refusee`] si une donnée est invalide ou incohérente, si le délai légal
/// n'est pas respecté ; [`ErreurGeneration::Ecriture`] si une valeur ne s'écrit pas au format.
pub fn generer(
    catalogue: &Catalogue,
    embauche: &Embauche,
    parametres: &ParametresDpae,
) -> Result<DpaeEssai, ErreurGeneration> {
    let lignes = assembler(catalogue, embauche);
    let octets = ecrire(&lignes)?;
    let rapport = validation::valider(catalogue, &octets, Some(parametres));
    let mut bloquantes: Vec<Anomalie> = rapport.bloquantes().cloned().collect();
    bloquantes.extend(refus_heure(embauche));
    if !bloquantes.is_empty() {
        return Err(ErreurGeneration::Refusee {
            anomalies: bloquantes,
        });
    }
    let empreinte: [u8; 32] = Sha256::digest(&octets).into();
    Ok(DpaeEssai {
        octets,
        empreinte,
        rapport,
    })
}
