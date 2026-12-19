//! Instantané immuable d'un ensemble de valeurs résolues, pour rejouer un bulletin.

use std::fmt::{self, Write as _};

use sha2::{Digest, Sha256};
use time::{Date, OffsetDateTime, UtcOffset};

use crate::decimal::canonique;
use crate::erreur::{DatesDifferentesSnafu, DoublonSnafu, ErreurInstantane};
use crate::modele::{Contenu, Tranche};
use crate::resolution::ValeurResolue;

/// Version du format canonique ; elle change si la sérialisation change.
const FORMAT: &str = "libre-paie/instantane/v1";

/// Empreinte SHA-256 d'un instantané.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Empreinte([u8; 32]);

impl Empreinte {
    /// Les 32 octets de l'empreinte.
    #[must_use]
    pub fn octets(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Display for Empreinte {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|o| write!(f, "{o:02x}"))
    }
}

/// Valeurs résolues figées à une date d'effet D et un instant de connaissance C.
///
/// Immuable : aucun accesseur mutable, aucune désérialisation. Rejouer un bulletin consiste à
/// reprendre cet instantané, jamais à relire le référentiel d'aujourd'hui.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instantane {
    date_effet: Date,
    connu_a: OffsetDateTime,
    valeurs: Vec<ValeurResolue>,
    empreinte: Empreinte,
}

impl Instantane {
    /// Fige `valeurs`, qui doivent toutes avoir été résolues à (`date_effet`, `connu_a`).
    ///
    /// # Errors
    /// [`ErreurInstantane::Doublon`] si un (paramètre, clé) apparaît deux fois ;
    /// [`ErreurInstantane::DatesDifferentes`] si une valeur a été résolue à d'autres dates.
    pub fn fige(
        date_effet: Date,
        connu_a: OffsetDateTime,
        mut valeurs: Vec<ValeurResolue>,
    ) -> Result<Self, ErreurInstantane> {
        let connu_a = crate::temps::normalise(connu_a);
        if let Some(v) = valeurs
            .iter()
            .find(|v| v.date_effet != date_effet || v.connu_a != connu_a)
        {
            return DatesDifferentesSnafu {
                identifiant: v.identifiant.as_str(),
            }
            .fail();
        }
        valeurs.sort_by(|a, b| (&a.identifiant, &a.cle).cmp(&(&b.identifiant, &b.cle)));
        if let Some(paire) = valeurs.windows(2).find(|w| {
            w.first()
                .zip(w.get(1))
                .is_some_and(|(a, b)| a.identifiant == b.identifiant && a.cle == b.cle)
        }) && let Some(v) = paire.first()
        {
            return DoublonSnafu {
                identifiant: v.identifiant.as_str(),
                cle: v.cle.to_string(),
            }
            .fail();
        }
        let canonique = forme_canonique(date_effet, connu_a, &valeurs);
        let empreinte = Empreinte(Sha256::digest(canonique.as_bytes()).into());
        Ok(Self {
            date_effet,
            connu_a,
            valeurs,
            empreinte,
        })
    }

    /// Date d'effet (fait générateur).
    #[must_use]
    pub fn date_effet(&self) -> Date {
        self.date_effet
    }

    /// Instant de connaissance (UTC).
    #[must_use]
    pub fn connu_a(&self) -> OffsetDateTime {
        self.connu_a
    }

    /// Valeurs figées, triées par (identifiant, clé).
    #[must_use]
    pub fn valeurs(&self) -> &[ValeurResolue] {
        &self.valeurs
    }

    /// Empreinte stable : SHA-256 de la [forme canonique](Self::forme_canonique).
    #[must_use]
    pub fn empreinte(&self) -> Empreinte {
        self.empreinte
    }

    /// Sérialisation canonique : texte UTF-8, un champ par ligne `nom=<octets>:<texte>`, valeurs
    /// triées, décimaux à l'échelle minimale. Deux instantanés équivalents ont les mêmes octets.
    #[must_use]
    pub fn forme_canonique(&self) -> String {
        forme_canonique(self.date_effet, self.connu_a, &self.valeurs)
    }
}

/// Instant au format `AAAA-MM-JJThh:mm:ssZ` (UTC, sous-secondes écartées).
pub(crate) fn iso(t: OffsetDateTime) -> String {
    let t = t.to_offset(UtcOffset::UTC);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        t.date(),
        t.hour(),
        t.minute(),
        t.second()
    )
}

fn champ(sortie: &mut String, nom: &str, texte: &str) {
    // L'écriture dans un `String` ne peut pas échouer.
    let _ = writeln!(sortie, "{nom}={}:{texte}", texte.len());
}

fn forme_canonique(date_effet: Date, connu_a: OffsetDateTime, valeurs: &[ValeurResolue]) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "{FORMAT}");
    champ(&mut s, "effet", &date_effet.to_string());
    champ(&mut s, "connu", &iso(connu_a));
    champ(&mut s, "nombre", &valeurs.len().to_string());
    for v in valeurs {
        champ(&mut s, "parametre", &v.identifiant);
        for (dimension, valeur) in v.cle.couples() {
            champ(&mut s, "dimension", dimension);
            champ(&mut s, "cle", valeur);
        }
        champ(&mut s, "portee", v.portee.nom());
        champ(&mut s, "unite", v.unite.nom());
        if let Some(u) = v.unite_borne {
            champ(&mut s, "unite_borne", u.nom());
        }
        champ(&mut s, "valeur_id", &v.valeur.id);
        champ(&mut s, "statut", v.statut().nom());
        contenu(&mut s, &v.valeur.contenu);
    }
    s
}

fn contenu(s: &mut String, c: &Contenu) {
    match c {
        Contenu::Decimal(d) => champ(s, "decimal", &canonique(d)),
        Contenu::Entier(n) => champ(s, "entier", &n.to_string()),
        Contenu::Booleen(b) => champ(s, "booleen", if *b { "vrai" } else { "faux" }),
        Contenu::Texte(t) => champ(s, "texte", t),
        Contenu::Bareme(tranches) => {
            champ(s, "bareme", &tranches.len().to_string());
            for Tranche {
                borne_inf,
                borne_sup,
                valeur,
            } in tranches
            {
                champ(s, "borne_inf", &canonique(borne_inf));
                match borne_sup {
                    Some(b) => champ(s, "borne_sup", &canonique(b)),
                    None => champ(s, "borne_sup_ouverte", ""),
                }
                champ(s, "tranche", &canonique(valeur));
            }
        }
    }
}
