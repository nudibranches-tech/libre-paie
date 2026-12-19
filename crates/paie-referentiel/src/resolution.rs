//! Résolution bitemporelle d'un paramètre (ADR-0007, ADR-0009).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use snafu::ResultExt;
use time::{Date, OffsetDateTime};

use crate::chargement::{FichierBrut, valide};
use crate::erreur::{
    CleInvalideSnafu, ErreurChargement, ErreurResolution, ErreurSurcharges, InvalideSnafu,
    LectureAmbigueSnafu, LectureSnafu, NombreTropLongSnafu, ParametreInconnuSnafu,
    SurchargesIllisiblesSnafu, TypeIncoherentSnafu, ValeurAbsenteSnafu, ValeurAnnuleeSnafu,
};
use crate::modele::{Cle, Contenu, Entree, Parametre, Portee, Statut, Unite, Valeur};

/// Fournisseur des valeurs de portée `tenant` ou `etablissement`, stockées en base.
///
/// `paie-stockage` l'implémente dans un contexte tenant déjà ouvert. Les entrées ont **le même
/// schéma** que celles des fichiers et se lisent selon la même règle. Une panne de lecture est une
/// erreur : elle ne doit jamais se traduire par une liste vide, ce qui ferait retomber le calcul
/// sur une portée moins prioritaire.
pub trait Surcharges {
    /// Toutes les entrées (valeurs et annulations) de `identifiant` pour la portée demandée,
    /// c'est-à-dire `Tenant` ou `Etablissement`.
    ///
    /// # Errors
    /// Retourne [`ErreurSurcharges`] si la couche de stockage ne peut pas répondre.
    fn entrees(&self, identifiant: &str, portee: Portee) -> Result<Vec<Entree>, ErreurSurcharges>;
}

/// Aucune surcharge : seules les valeurs des fichiers du référentiel comptent.
#[derive(Debug, Clone, Copy, Default)]
pub struct SansSurcharges;

impl Surcharges for SansSurcharges {
    fn entrees(
        &self,
        _identifiant: &str,
        _portee: Portee,
    ) -> Result<Vec<Entree>, ErreurSurcharges> {
        Ok(Vec::new())
    }
}

/// Valeur résolue, avec tout ce qu'il faut pour la citer et la rejouer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValeurResolue {
    /// Identifiant du paramètre.
    pub identifiant: String,
    /// Clé demandée.
    pub cle: Cle,
    /// Date d'effet (fait générateur) demandée.
    pub date_effet: Date,
    /// Instant de connaissance demandé (UTC).
    pub connu_a: OffsetDateTime,
    /// Portée qui a fourni la valeur.
    pub portee: Portee,
    /// Unité de la valeur.
    pub unite: Unite,
    /// Unité des bornes (barème).
    pub unite_borne: Option<Unite>,
    /// Entrée retenue : identifiant de valeur, contenu, source, validations.
    pub valeur: Valeur,
}

impl ValeurResolue {
    /// Statut dérivé de la valeur retenue.
    #[must_use]
    pub fn statut(&self) -> Statut {
        self.valeur.statut()
    }

    /// Contenu typé.
    #[must_use]
    pub fn contenu(&self) -> &Contenu {
        &self.valeur.contenu
    }
}

/// Le référentiel chargé et validé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Referentiel {
    parametres: BTreeMap<String, Parametre>,
}

impl Referentiel {
    /// Lit et valide tous les fichiers `.toml` sous `racine`.
    ///
    /// # Errors
    /// [`ErreurChargement::Lecture`] si un fichier est illisible ; [`ErreurChargement::Invalide`]
    /// avec toutes les règles de l'ADR-0009 violées.
    pub fn charge(racine: &Path) -> Result<Self, ErreurChargement> {
        let mut chemins = Vec::new();
        collecte(racine, &mut chemins)?;
        let mut fichiers: Vec<FichierBrut> = Vec::new();
        for chemin in chemins {
            let octets = std::fs::read(&chemin).context(LectureSnafu {
                chemin: chemin.clone(),
            })?;
            let rel = chemin.strip_prefix(racine).unwrap_or(&chemin);
            let rel = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            fichiers.push((rel, octets));
        }
        Self::depuis_fichiers(&fichiers)
    }

    /// Valide des fichiers déjà lus : chemin relatif à la racine (séparateur `/`) et contenu.
    ///
    /// # Errors
    /// [`ErreurChargement::Invalide`] avec toutes les règles violées.
    pub fn depuis_fichiers(fichiers: &[(String, Vec<u8>)]) -> Result<Self, ErreurChargement> {
        valide(fichiers)
            .map(|parametres| Self { parametres })
            .map_err(|erreurs| InvalideSnafu { erreurs }.build())
    }

    /// Un paramètre par son identifiant.
    #[must_use]
    pub fn parametre(&self, identifiant: &str) -> Option<&Parametre> {
        self.parametres.get(identifiant)
    }

    /// Tous les paramètres, triés par identifiant.
    pub fn parametres(&self) -> impl Iterator<Item = &Parametre> {
        self.parametres.values()
    }

    /// Statut dérivé de chaque valeur (hors annulations), par identifiant de valeur.
    #[must_use]
    pub fn statuts(&self) -> BTreeMap<String, Statut> {
        self.parametres
            .values()
            .flat_map(|p| p.entrees.iter())
            .filter_map(|e| match e {
                Entree::Valeur(v) => Some((v.id.clone(), v.statut())),
                Entree::Annulation(_) => None,
            })
            .collect()
    }

    /// Résout `identifiant` pour `cle`, « à la date d'effet D, telle que connue à l'instant C ».
    ///
    /// On choisit d'abord la portée la plus prioritaire (`etablissement` > `tenant` >
    /// `conventionnel` > `national`) parmi la portée propre du paramètre et celles de
    /// `surchargeable_par`, qui a une entrée lisible. À l'intérieur d'une portée, on retient
    /// l'entrée dont l'effet couvre D, dont `saisi_le` est inférieur ou égal à C et dont
    /// `saisi_le` est le plus grand, après avoir écarté les entrées annulées par une annulation
    /// saisie au plus tard à C. Pour une portée en base, ses surcharges priment sur la valeur par
    /// défaut du fichier.
    ///
    /// # Errors
    /// Échec fermé : paramètre ou clé invalide, valeur absente, valeur annulée sans antécédent,
    /// lecture ambiguë, valeur de type incohérent, surcharges illisibles. Aucune valeur par défaut.
    pub fn resoudre<S: Surcharges + ?Sized>(
        &self,
        identifiant: &str,
        cle: &Cle,
        date_effet: Date,
        connu_a: OffsetDateTime,
        surcharges: &S,
    ) -> Result<ValeurResolue, ErreurResolution> {
        let parametre = self
            .parametres
            .get(identifiant)
            .ok_or_else(|| ParametreInconnuSnafu { identifiant }.build())?;
        let recues = cle.dimensions();
        let attendues: BTreeSet<&String> = parametre.dimensions.iter().collect();
        if recues.iter().collect::<BTreeSet<_>>() != attendues {
            return CleInvalideSnafu {
                identifiant,
                attendues: parametre.dimensions.clone(),
                recues,
            }
            .fail();
        }
        let connu_a = crate::temps::normalise(connu_a);
        let mut portees: BTreeSet<Portee> = parametre.surchargeable_par.iter().copied().collect();
        portees.insert(parametre.portee);
        let mut annulee = false;
        for portee in portees.into_iter().rev() {
            let mut couches: Vec<Vec<Entree>> = Vec::new();
            if portee.est_en_base() {
                couches.push(surcharges.entrees(identifiant, portee).context(
                    SurchargesIllisiblesSnafu {
                        identifiant,
                        portee,
                    },
                )?);
            }
            if portee == parametre.portee {
                couches.push(parametre.entrees.clone());
            }
            for entrees in &couches {
                let lecture = lit_couche(parametre, entrees, cle, date_effet, connu_a)?;
                annulee |= lecture.annulee;
                if let Some(valeur) = lecture.retenue {
                    return Ok(ValeurResolue {
                        identifiant: parametre.identifiant.clone(),
                        cle: cle.clone(),
                        date_effet,
                        connu_a,
                        portee,
                        unite: parametre.unite,
                        unite_borne: parametre.unite_borne,
                        valeur,
                    });
                }
            }
        }
        let (cle, date_effet, connu_a) = (
            cle.to_string(),
            date_effet.to_string(),
            crate::instantane::iso(connu_a),
        );
        if annulee {
            ValeurAnnuleeSnafu {
                identifiant,
                cle,
                date_effet,
                connu_a,
            }
            .fail()
        } else {
            ValeurAbsenteSnafu {
                identifiant,
                cle,
                date_effet,
                connu_a,
            }
            .fail()
        }
    }
}

struct Lecture {
    retenue: Option<Valeur>,
    annulee: bool,
}

/// Règle bitemporelle sur les entrées d'une même portée.
fn lit_couche(
    parametre: &Parametre,
    entrees: &[Entree],
    cle: &Cle,
    date_effet: Date,
    connu_a: OffsetDateTime,
) -> Result<Lecture, ErreurResolution> {
    let annulees: BTreeSet<&str> = entrees
        .iter()
        .filter_map(|e| match e {
            Entree::Annulation(a) if a.saisi_le <= connu_a => Some(a.cible.as_str()),
            _ => None,
        })
        .collect();
    let mut candidates: Vec<&Valeur> = Vec::new();
    let mut annulee = false;
    for e in entrees {
        let Entree::Valeur(v) = e else { continue };
        if v.cle != *cle || !v.couvre(date_effet) || v.saisi_le > connu_a {
            continue;
        }
        if !v.contenu.correspond_a(parametre.type_) {
            return TypeIncoherentSnafu {
                identifiant: parametre.identifiant.as_str(),
                valeur_id: v.id.as_str(),
            }
            .fail();
        }
        if !v.contenu.taille_valide() {
            return NombreTropLongSnafu {
                identifiant: parametre.identifiant.as_str(),
                valeur_id: v.id.as_str(),
            }
            .fail();
        }
        if annulees.contains(v.id.as_str()) {
            annulee = true;
        } else {
            candidates.push(v);
        }
    }
    let Some(plus_recent) = candidates.iter().map(|v| v.saisi_le).max() else {
        return Ok(Lecture {
            retenue: None,
            annulee,
        });
    };
    let mut gagnantes = candidates.into_iter().filter(|v| v.saisi_le == plus_recent);
    let (Some(premiere), seconde) = (gagnantes.next(), gagnantes.next()) else {
        return Ok(Lecture {
            retenue: None,
            annulee,
        });
    };
    if let Some(seconde) = seconde {
        return LectureAmbigueSnafu {
            identifiant: parametre.identifiant.as_str(),
            cle: cle.to_string(),
            premiere: premiere.id.as_str(),
            seconde: seconde.id.as_str(),
        }
        .fail();
    }
    Ok(Lecture {
        retenue: Some(premiere.clone()),
        annulee,
    })
}

fn collecte(dossier: &Path, chemins: &mut Vec<std::path::PathBuf>) -> Result<(), ErreurChargement> {
    let lecture = |chemin: &Path| LectureSnafu {
        chemin: chemin.to_path_buf(),
    };
    let mut entrees: Vec<_> = std::fs::read_dir(dossier)
        .context(lecture(dossier))?
        .collect::<Result<_, _>>()
        .context(lecture(dossier))?;
    entrees.sort_by_key(std::fs::DirEntry::path);
    for entree in entrees {
        let chemin = entree.path();
        let genre = entree.file_type().context(lecture(&chemin))?;
        if genre.is_dir() {
            collecte(&chemin, chemins)?;
        } else if genre.is_file() && chemin.extension().is_some_and(|e| e == "toml") {
            chemins.push(chemin);
        }
    }
    Ok(())
}
