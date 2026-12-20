//! Règles du Code du travail sur le moment de la déclaration (sources :
//! `fixtures/sources/dpae/legi-articles.txt`, base LEGI de la DILA).
//!
//! - L'embauche ne peut intervenir qu'après la déclaration : une déclaration constituée après la
//!   date prévisible d'embauche est **tardive** (`DPAE-DELAI-TARDIVE`, bloquant). Le même jour,
//!   le fichier seul ne dit pas l'heure de la déclaration : le validateur le signale
//!   (`DPAE-DELAI-MEME-JOUR`, non bloquant) ; le générateur, qui reçoit l'heure de constitution,
//!   tranche (`DPAE-DELAI-HEURE`, bloquant si la déclaration n'est pas antérieure à l'heure
//!   prévisible d'embauche).
//! - La déclaration ne peut être faite qu'au plus tôt dans un nombre de jours avant la date
//!   prévisible d'embauche : au-delà, elle est **prématurée** (`DPAE-DELAI-PREMATUREE`, bloquant).
//!   Ce nombre de jours est un paramètre daté du référentiel (`dpae-delai-anticipation-max-jours`),
//!   lu à la date prévisible d'embauche ; sans lui, la règle n'est pas évaluée et le rapport porte
//!   `DPAE-DELAI-PARAMETRE` (bloquant : échec fermé).
//!
//! Date de la déclaration : la date de constitution du fichier (`S20.G00.05.007`). Date de
//! l'embauche : la date de début du contrat, qui vaut date prévisible d'embauche dans un
//! signalement DPAE (`S21.G00.40.001`, cahier CT2027.1.3).

use paie_referentiel::time::{Date, Duration};
use paie_referentiel::{
    Cle, Contenu, ErreurResolution, Referentiel, SansSurcharges, Statut, ValeurResolue,
};
use snafu::Snafu;

use super::message::Message;
use crate::outils;
use crate::rapport::{Anomalie, Origine};

/// Identifiant du paramètre « nombre maximal de jours entre la déclaration et la date prévisible
/// d'embauche » dans le référentiel.
pub const IDENTIFIANT_DELAI: &str = "dpae-delai-anticipation-max-jours";

/// Erreur de lecture des paramètres de la DPAE.
#[derive(Debug, Snafu)]
pub enum ErreurParametres {
    /// Le référentiel ne fournit pas le paramètre à cette date.
    #[snafu(display("paramètre {IDENTIFIANT_DELAI} introuvable : {source}"))]
    Resolution {
        /// Cause.
        source: ErreurResolution,
    },
    /// Le paramètre n'est pas un entier de jours positif et raisonnable.
    #[snafu(display("paramètre {IDENTIFIANT_DELAI} : entier de jours attendu"))]
    Type,
}

/// Paramètres réglementaires de la DPAE, lus dans le référentiel à la date prévisible d'embauche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParametresDpae {
    /// Nombre maximal de jours entre la déclaration et la date prévisible d'embauche.
    pub delai_anticipation_max_jours: u16,
    /// Identifiant de la valeur retenue dans le référentiel.
    pub valeur_id: String,
    /// Statut de la valeur : une valeur `non_validee` interdit tout envoi réel.
    pub statut: Statut,
}

impl ParametresDpae {
    /// Lit les paramètres dans une valeur résolue du référentiel.
    ///
    /// # Errors
    /// [`ErreurParametres::Type`] si la valeur n'est pas un entier entre 0 et 65535, ou n'est
    /// pas celle du bon paramètre.
    pub fn depuis_valeur(v: &ValeurResolue) -> Result<Self, ErreurParametres> {
        if v.identifiant != IDENTIFIANT_DELAI {
            return Err(ErreurParametres::Type);
        }
        let Contenu::Entier(n) = v.contenu() else {
            return Err(ErreurParametres::Type);
        };
        let jours = u16::try_from(n).map_err(|_| ErreurParametres::Type)?;
        Ok(Self {
            delai_anticipation_max_jours: jours,
            valeur_id: v.valeur.id.clone(),
            statut: v.statut(),
        })
    }

    /// Résout les paramètres dans le référentiel, à la date prévisible d'embauche (fait
    /// générateur), tels que connus à l'instant `connu_a`.
    ///
    /// # Errors
    /// Paramètre absent ou mal typé : jamais de valeur par défaut.
    pub fn depuis_referentiel(
        referentiel: &Referentiel,
        date_embauche: Date,
        connu_a: paie_referentiel::time::OffsetDateTime,
    ) -> Result<Self, ErreurParametres> {
        let v = referentiel
            .resoudre(
                IDENTIFIANT_DELAI,
                &Cle::default(),
                date_embauche,
                connu_a,
                &SansSurcharges,
            )
            .map_err(|source| ErreurParametres::Resolution { source })?;
        Self::depuis_valeur(&v)
    }
}

/// Verdict du délai, entre la date de la déclaration et la date prévisible d'embauche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delai {
    /// Dans le délai : la veille de l'embauche ou avant, sans dépasser l'anticipation maximale.
    Respecte,
    /// Le jour même : conforme seulement si la déclaration précède l'heure de l'embauche.
    MemeJour,
    /// Après la date prévisible d'embauche.
    Tardive,
    /// Plus tôt que l'anticipation maximale.
    Prematuree,
}

/// Classe une déclaration faite le jour `declaration` pour une embauche le jour `embauche`.
#[must_use]
pub fn delai(declaration: Date, embauche: Date, anticipation_max_jours: u16) -> Delai {
    if declaration > embauche {
        return Delai::Tardive;
    }
    if declaration == embauche {
        return Delai::MemeJour;
    }
    let plus_tot = embauche.checked_sub(Duration::days(i64::from(anticipation_max_jours)));
    match plus_tot {
        Some(limite) if declaration >= limite => Delai::Respecte,
        _ => Delai::Prematuree,
    }
}

fn anomalie(controle: &str, ligne: usize, bloquant: bool, detail: &str) -> Anomalie {
    Anomalie {
        controle: controle.to_owned(),
        rubrique: Some("S21.G00.40.001".to_owned()),
        ligne,
        bloquant,
        origine: Origine::Droit,
        detail: detail.to_owned(),
    }
}

/// Évalue le délai sur le fichier.
pub(crate) fn evaluer(m: &Message<'_>, parametres: Option<&ParametresDpae>) -> Vec<Anomalie> {
    let ligne = m.ligne_de("S21.G00.40.001");
    let (Some(declaration), Some(embauche)) = (
        m.valeur("S20.G00.05.007").and_then(outils::date),
        m.valeur("S21.G00.40.001").and_then(outils::date),
    ) else {
        // Dates absentes ou illisibles : déjà refusées par les contrôles génériques.
        return Vec::new();
    };
    let Some(p) = parametres else {
        return vec![anomalie(
            "DPAE-DELAI-PARAMETRE",
            ligne,
            true,
            "délai de la déclaration non évalué : paramètre du référentiel non fourni",
        )];
    };
    match delai(declaration, embauche, p.delai_anticipation_max_jours) {
        Delai::Respecte => Vec::new(),
        Delai::MemeJour => vec![anomalie(
            "DPAE-DELAI-MEME-JOUR",
            ligne,
            false,
            "déclaration du jour de l'embauche : conforme seulement si elle précède l'heure de l'embauche",
        )],
        Delai::Tardive => vec![anomalie(
            "DPAE-DELAI-TARDIVE",
            ligne,
            true,
            "déclaration constituée après la date prévisible d'embauche",
        )],
        Delai::Prematuree => vec![anomalie(
            "DPAE-DELAI-PREMATUREE",
            ligne,
            true,
            "déclaration constituée avant le délai d'anticipation admis",
        )],
    }
}
