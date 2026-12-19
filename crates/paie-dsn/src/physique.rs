//! Format physique d'un fichier DSN (cahier technique, §3.4) : ISO 8859-1, une rubrique par
//! enregistrement `Sxx.Gyy.zz.aaa,'valeur'`, enregistrements de 256 caractères au plus terminés
//! par CR-LF ou LF.
//!
//! Le fichier est une **entrée non fiable** : la lecture ne panique jamais, borne la taille avant
//! toute analyse et refuse toute ligne mal formée par une erreur typée (cible de fuzzing
//! `fuzz_parse_dsn`). Les messages d'erreur ne citent jamais la valeur lue (vie privée) : seulement
//! le numéro de ligne et, s'il est lisible, l'identifiant de rubrique.

use snafu::Snafu;

/// Taille maximale d'un fichier accepté en lecture (64 Mio). Choix technique de libre-paie, pas
/// une limite de la norme : un fichier plus gros est refusé avant analyse.
pub const TAILLE_MAX_FICHIER: usize = 64 * 1024 * 1024;

/// Longueur maximale d'un enregistrement, délimiteur exclu (cahier, §3.4).
pub const LONGUEUR_MAX_LIGNE: usize = 256;

/// Longueur d'un identifiant de rubrique (`S21.G00.30.001`).
pub const LONGUEUR_ID_RUBRIQUE: usize = 14;

/// Erreur de format physique.
#[derive(Debug, Clone, PartialEq, Eq, Snafu)]
pub enum ErreurPhysique {
    /// Fichier vide.
    #[snafu(display("fichier DSN vide"))]
    Vide,
    /// Fichier trop gros.
    #[snafu(display("fichier DSN de {taille} octets : au-delà de la limite de {limite} octets"))]
    TropGros {
        /// Taille lue.
        taille: usize,
        /// Limite.
        limite: usize,
    },
    /// Enregistrement trop long.
    #[snafu(display("ligne {ligne} : plus de {LONGUEUR_MAX_LIGNE} caractères"))]
    LigneTropLongue {
        /// Numéro de ligne (à partir de 1).
        ligne: usize,
    },
    /// Enregistrement vide.
    #[snafu(display("ligne {ligne} : enregistrement vide"))]
    LigneVide {
        /// Numéro de ligne.
        ligne: usize,
    },
    /// Retour chariot isolé, ou fin de fichier sans délimiteur.
    #[snafu(display("ligne {ligne} : délimiteur d'enregistrement invalide (CR-LF ou LF attendu)"))]
    Delimiteur {
        /// Numéro de ligne.
        ligne: usize,
    },
    /// Identifiant de rubrique mal formé.
    #[snafu(display("ligne {ligne} : identifiant de rubrique mal formé"))]
    IdentifiantRubrique {
        /// Numéro de ligne.
        ligne: usize,
    },
    /// Séparateur ou apostrophes manquants.
    #[snafu(display("ligne {ligne} ({rubrique}) : forme `rubrique,'valeur'` attendue"))]
    Forme {
        /// Numéro de ligne.
        ligne: usize,
        /// Rubrique.
        rubrique: String,
    },
    /// Valeur vide.
    #[snafu(display("ligne {ligne} ({rubrique}) : valeur vide"))]
    ValeurVide {
        /// Numéro de ligne.
        ligne: usize,
        /// Rubrique.
        rubrique: String,
    },
    /// Caractère de contrôle dans une valeur.
    #[snafu(display("ligne {ligne} ({rubrique}) : caractère de contrôle dans la valeur"))]
    CaractereControle {
        /// Numéro de ligne.
        ligne: usize,
        /// Rubrique.
        rubrique: String,
    },
    /// Caractère hors ISO 8859-1 à l'écriture.
    #[snafu(display("{rubrique} : caractère hors ISO 8859-1"))]
    HorsLatin1 {
        /// Rubrique.
        rubrique: String,
    },
}

/// Un enregistrement lu ou à écrire.
#[derive(Clone, PartialEq, Eq)]
pub struct Ligne {
    /// Numéro de ligne dans le fichier (à partir de 1 ; 0 pour une ligne engendrée).
    pub numero: usize,
    /// Identifiant de rubrique.
    pub rubrique: String,
    /// Valeur, décodée de l'ISO 8859-1.
    pub valeur: String,
}

impl std::fmt::Debug for Ligne {
    /// La valeur n'est jamais affichée : elle peut contenir un NIR ou un nom.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ligne")
            .field("numero", &self.numero)
            .field("rubrique", &self.rubrique)
            .field("valeur", &"<masquée>")
            .finish()
    }
}

impl Ligne {
    /// Bloc de la rubrique (`S21.G00.30`).
    #[must_use]
    pub fn bloc(&self) -> &str {
        self.rubrique.get(..10).unwrap_or("")
    }

    /// Numéro de la rubrique dans son bloc (`001`).
    #[must_use]
    pub fn numero_rubrique(&self) -> &str {
        self.rubrique.get(11..).unwrap_or("")
    }
}

/// Vrai si `id` a la forme `Sxx.Gyy.zz.aaa`.
#[must_use]
pub fn identifiant_rubrique_valide(id: &[u8]) -> bool {
    id.len() == LONGUEUR_ID_RUBRIQUE
        && id.iter().enumerate().all(|(i, c)| match i {
            0 => *c == b'S',
            4 => *c == b'G',
            3 | 7 | 10 => *c == b'.',
            _ => c.is_ascii_digit(),
        })
}

/// Caractère de contrôle C0, DEL ou C1 (non imprimables de l'ISO 8859-1, cahier §3.5).
fn controle(octet: u8) -> bool {
    octet < 0x20 || (0x7f..0xa0).contains(&octet)
}

/// Lit un fichier DSN.
///
/// # Errors
/// Voir [`ErreurPhysique`] : la première anomalie arrête la lecture (aucun résultat partiel).
pub fn lire(octets: &[u8]) -> Result<Vec<Ligne>, ErreurPhysique> {
    if octets.len() > TAILLE_MAX_FICHIER {
        return Err(ErreurPhysique::TropGros {
            taille: octets.len(),
            limite: TAILLE_MAX_FICHIER,
        });
    }
    if octets.is_empty() {
        return Err(ErreurPhysique::Vide);
    }
    let mut lignes = Vec::new();
    let mut reste = octets;
    let mut numero = 0usize;
    while !reste.is_empty() {
        numero = numero.saturating_add(1);
        let Some(fin) = reste.iter().position(|b| *b == b'\n') else {
            return Err(ErreurPhysique::Delimiteur { ligne: numero });
        };
        let (brut, apres) = reste.split_at(fin);
        reste = apres.get(1..).unwrap_or(&[]);
        let enregistrement = brut.strip_suffix(b"\r").unwrap_or(brut);
        lignes.push(lire_enregistrement(enregistrement, numero)?);
    }
    Ok(lignes)
}

fn lire_enregistrement(e: &[u8], ligne: usize) -> Result<Ligne, ErreurPhysique> {
    if e.is_empty() {
        return Err(ErreurPhysique::LigneVide { ligne });
    }
    if e.len() > LONGUEUR_MAX_LIGNE {
        return Err(ErreurPhysique::LigneTropLongue { ligne });
    }
    if e.contains(&b'\r') {
        return Err(ErreurPhysique::Delimiteur { ligne });
    }
    let (id, suite) = e.split_at(e.len().min(LONGUEUR_ID_RUBRIQUE));
    if !identifiant_rubrique_valide(id) {
        return Err(ErreurPhysique::IdentifiantRubrique { ligne });
    }
    let rubrique: String = id.iter().map(|b| char::from(*b)).collect();
    let forme = || ErreurPhysique::Forme {
        ligne,
        rubrique: rubrique.clone(),
    };
    let valeur = suite
        .strip_prefix(b",'")
        .and_then(|v| v.strip_suffix(b"'"))
        .ok_or_else(forme)?;
    if valeur.is_empty() {
        return Err(ErreurPhysique::ValeurVide { ligne, rubrique });
    }
    if valeur.iter().any(|b| controle(*b)) {
        return Err(ErreurPhysique::CaractereControle { ligne, rubrique });
    }
    // ISO 8859-1 : chaque octet est le point de code Unicode de même valeur.
    let valeur: String = valeur.iter().map(|b| char::from(*b)).collect();
    Ok(Ligne {
        numero: ligne,
        rubrique,
        valeur,
    })
}

/// Écrit des enregistrements en ISO 8859-1, terminés par LF.
///
/// # Errors
/// Identifiant mal formé, valeur vide, caractère hors ISO 8859-1 ou de contrôle, ligne trop
/// longue : rien n'est écrit.
pub(crate) fn ecrire(lignes: &[Ligne]) -> Result<Vec<u8>, ErreurPhysique> {
    let mut sortie = Vec::new();
    for (i, l) in lignes.iter().enumerate() {
        let ligne = i.saturating_add(1);
        if !identifiant_rubrique_valide(l.rubrique.as_bytes()) {
            return Err(ErreurPhysique::IdentifiantRubrique { ligne });
        }
        if l.valeur.is_empty() {
            return Err(ErreurPhysique::ValeurVide {
                ligne,
                rubrique: l.rubrique.clone(),
            });
        }
        let mut enregistrement = Vec::with_capacity(l.valeur.len().saturating_add(17));
        enregistrement.extend_from_slice(l.rubrique.as_bytes());
        enregistrement.extend_from_slice(b",'");
        for c in l.valeur.chars() {
            let octet = u8::try_from(u32::from(c)).map_err(|_| ErreurPhysique::HorsLatin1 {
                rubrique: l.rubrique.clone(),
            })?;
            if controle(octet) {
                return Err(ErreurPhysique::CaractereControle {
                    ligne,
                    rubrique: l.rubrique.clone(),
                });
            }
            enregistrement.push(octet);
        }
        enregistrement.push(b'\'');
        if enregistrement.len() > LONGUEUR_MAX_LIGNE {
            return Err(ErreurPhysique::LigneTropLongue { ligne });
        }
        sortie.extend_from_slice(&enregistrement);
        sortie.push(b'\n');
    }
    Ok(sortie)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const FIXTURE: &[u8] =
        include_bytes!("../../../fixtures/dsn/synthetique/dsn_mensuelle_syntec_minimale.dsn");

    #[test]
    fn dsn_parse_fixture_et_aller_retour_octet_pour_octet() {
        let lignes = lire(FIXTURE).unwrap();
        assert_eq!(lignes.len(), 246);
        assert_eq!(lignes[0].rubrique, "S10.G00.00.001");
        assert_eq!(lignes[0].valeur, "LIBRE-PAIE");
        assert_eq!(ecrire(&lignes).unwrap(), FIXTURE);
    }

    #[test]
    fn dsn_parse_crlf_et_latin1() {
        let l = lire(b"S21.G00.30.002,'L\xc9A D''EXEMPLE'\r\n").unwrap();
        assert_eq!(l[0].valeur, "LÉA D''EXEMPLE");
        assert_eq!(ecrire(&l).unwrap(), b"S21.G00.30.002,'L\xc9A D''EXEMPLE'\n");
    }

    #[test]
    fn dsn_parse_refus_types() {
        use ErreurPhysique as E;
        assert_eq!(lire(b""), Err(E::Vide));
        assert!(matches!(
            lire(b"S10.G00.00.001,'A'"),
            Err(E::Delimiteur { .. })
        ));
        assert!(matches!(
            lire(b"S10.G00.00.001,'A'\rS10.G00.00.002,'B'\n"),
            Err(E::Delimiteur { .. })
        ));
        assert!(matches!(lire(b"\n"), Err(E::LigneVide { .. })));
        assert!(matches!(lire(b"S10.G00.00.001,A\n"), Err(E::Forme { .. })));
        assert!(matches!(
            lire(b"S10.G00.00.001,''\n"),
            Err(E::ValeurVide { .. })
        ));
        assert!(matches!(
            lire(b"S10.G0.00.001,'A'\n"),
            Err(E::IdentifiantRubrique { .. })
        ));
        assert!(matches!(
            lire(b"S10.G00.00.001,'A\x01'\n"),
            Err(E::CaractereControle { .. })
        ));
        let longue = format!("S10.G00.00.001,'{}'\n", "A".repeat(LONGUEUR_MAX_LIGNE));
        assert!(matches!(
            lire(longue.as_bytes()),
            Err(E::LigneTropLongue { .. })
        ));
        // Exactement 256 caractères : accepté.
        let pile = format!(
            "S10.G00.00.001,'{}'\n",
            "A".repeat(LONGUEUR_MAX_LIGNE - LONGUEUR_ID_RUBRIQUE - 3)
        );
        assert!(lire(pile.as_bytes()).is_ok());
    }

    #[test]
    fn dsn_parse_limite_de_taille() {
        let gros = vec![b'A'; TAILLE_MAX_FICHIER + 1];
        assert!(matches!(lire(&gros), Err(ErreurPhysique::TropGros { .. })));
    }

    #[test]
    fn dsn_ecriture_refuse_hors_latin1() {
        let l = Ligne {
            numero: 0,
            rubrique: "S21.G00.30.002".to_owned(),
            valeur: "Œ".to_owned(),
        };
        assert!(matches!(
            ecrire(&[l]),
            Err(ErreurPhysique::HorsLatin1 { .. })
        ));
    }

    #[test]
    fn dsn_debug_masque_la_valeur() {
        let l = Ligne {
            numero: 1,
            rubrique: "S21.G00.30.001".to_owned(),
            valeur: "1900375999001".to_owned(),
        };
        assert!(!format!("{l:?}").contains("1900375999001"));
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(2000))]
        #[test]
        fn dsn_parse_jamais_de_panique(octets in proptest::collection::vec(any::<u8>(), 0..600)) {
            let _ = lire(&octets);
        }

        #[test]
        fn dsn_parse_aller_retour(valeurs in proptest::collection::vec("[ -&(-~\u{a0}-\u{ff}]{1,40}", 1..20)) {
            let lignes: Vec<Ligne> = valeurs.into_iter().enumerate().map(|(i, v)| Ligne {
                numero: i.saturating_add(1),
                rubrique: "S21.G00.30.002".to_owned(),
                valeur: v,
            }).collect();
            let octets = ecrire(&lignes).unwrap();
            prop_assert_eq!(lire(&octets).unwrap(), lignes);
        }
    }
}
