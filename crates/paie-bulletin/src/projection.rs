//! Projection de la sortie du moteur vers le modèle de l'arrêté du 25/02/2016 (art. 1er, 3, 4).

use num_rational::BigRational;
use num_traits::CheckedAdd;
use paie_moteur::{Bulletin, BulletinScelle, EntreesBulletin, Ligne, Nature, Nombre, TempsTravail};
use paie_types::{ErreurTypes, ModeArrondi, Montant};
use snafu::OptionExt;

use crate::erreur::{
    ArithmetiqueSnafu, ErreurBulletin, IncoherenceSnafu, MentionInvalideSnafu,
    MentionManquanteSnafu, Resultat, RubriqueInconnueSnafu,
};
use crate::format;
use crate::mentions::Mentions;
use crate::modele::{
    BulletinClarifie, Composant, Conge, Convention, Emissibilite, Entete, Forfait,
    GroupeCotisations, LigneCotisation, LigneDiverse, LigneHeures, LigneRemuneration,
    MontantEtCumul, PrelevementSource, Totaux, Tracabilite,
};

/// Rubriques de cotisation connues du moteur ; toute autre est refusée.
const COTISATIONS: &[&str] = &[
    "maladie",
    "vieillesse_plafonnee",
    "vieillesse_deplafonnee",
    "allocations_familiales",
    "accidents_du_travail",
    "csa",
    "fnal",
    "chomage",
    "ags",
    "dialogue_social",
    "versement_mobilite",
    "retraite_t1",
    "retraite_t2",
    "ceg_t1",
    "ceg_t2",
    "cet",
    "apec",
    "csg_deductible",
    "csg_non_deductible",
    "crds",
    "prevoyance_t1",
    "prevoyance_t2",
    "frais_sante",
    "forfait_social",
];

/// Rubriques d'allègement connues du moteur.
const ALLEGEMENTS: &[&str] = &[
    "rgdu_urssaf",
    "rgdu_retraite_complementaire",
    "reduction_salariale_heures_supplementaires",
    "deduction_patronale_heures_supplementaires",
];

fn types(_: ErreurTypes) -> ErreurBulletin {
    ArithmetiqueSnafu {
        operation: "opération sur des montants",
    }
    .build()
}

fn plus(a: Montant, b: Montant) -> Resultat<Montant> {
    a.ajouter(b).map_err(types)
}

fn moins(a: Montant, b: Montant) -> Resultat<Montant> {
    a.soustraire(b).map_err(types)
}

fn oppose(a: Montant) -> Resultat<Montant> {
    a.oppose().map_err(types)
}

fn somme(montants: impl IntoIterator<Item = Montant>) -> Resultat<Montant> {
    Montant::somme(montants).map_err(types)
}

fn somme_option(montants: impl Iterator<Item = Option<Montant>>) -> Resultat<Option<Montant>> {
    let presents: Vec<Montant> = montants.flatten().collect();
    if presents.is_empty() {
        Ok(None)
    } else {
        somme(presents).map(Some)
    }
}

fn somme_taux<'a>(taux: impl Iterator<Item = &'a Nombre>) -> Resultat<Option<Nombre>> {
    let mut total: Option<BigRational> = None;
    for t in taux {
        total = Some(match total {
            None => t.valeur().clone(),
            Some(acc) => acc.checked_add(t.valeur()).context(ArithmetiqueSnafu {
                operation: "somme de taux",
            })?,
        });
    }
    Ok(total.map(Nombre))
}

fn composant(l: &Ligne) -> Composant {
    Composant {
        rubrique: l.rubrique.clone(),
        libelle: l.libelle.clone(),
        justification: l.justification.clone(),
    }
}

/// Un morceau de ligne du moteur (ou une part de la CET) qui entre dans une ligne du modèle.
#[derive(Debug, Clone)]
struct Brique {
    base_s: Option<Montant>,
    taux_s: Option<Nombre>,
    montant_s: Option<Montant>,
    base_p: Option<Montant>,
    taux_p: Option<Nombre>,
    montant_p: Option<Montant>,
    composant: Composant,
}

impl Brique {
    fn depuis(l: &Ligne) -> Self {
        Self {
            base_s: l.base,
            taux_s: l.taux_salarial.clone(),
            montant_s: l.retenue_salariale,
            base_p: l.base_patronale,
            taux_p: l.taux_patronal.clone(),
            montant_p: l.part_patronale,
            composant: composant(l),
        }
    }
}

fn base_unique(bases: impl Iterator<Item = Option<Montant>>) -> Resultat<Option<Montant>> {
    let mut vue: Option<Montant> = None;
    for b in bases.flatten() {
        match vue {
            None => vue = Some(b),
            Some(v) if v == b => {}
            Some(_) => {
                return IncoherenceSnafu {
                    raison: "bases différentes dans une ligne regroupée du modèle".to_owned(),
                }
                .fail();
            }
        }
    }
    Ok(vue)
}

/// Regroupe des briques en une ligne du modèle (taux additionnés, montants additionnés).
fn ligne(libelle: &'static str, briques: &[Brique]) -> Resultat<Option<LigneCotisation>> {
    if briques.is_empty() {
        return Ok(None);
    }
    let base_s = base_unique(briques.iter().map(|b| b.base_s))?;
    let base_p = base_unique(briques.iter().map(|b| b.base_p))?;
    Ok(Some(LigneCotisation {
        libelle,
        base: base_s.or(base_p),
        base_employeur: match (base_s, base_p) {
            (Some(s), Some(p)) if s != p => Some(p),
            _ => None,
        },
        taux_salarie: somme_taux(briques.iter().filter_map(|b| b.taux_s.as_ref()))?,
        montant_salarie: somme_option(briques.iter().map(|b| b.montant_s))?,
        taux_employeur: somme_taux(briques.iter().filter_map(|b| b.taux_p.as_ref()))?,
        montant_employeur: somme_option(briques.iter().map(|b| b.montant_p))?,
        composants: briques.iter().map(|b| b.composant.clone()).collect(),
    }))
}

/// Ligne sans base ni taux (arrêté art. 3 : « Autres contributions dues par l'employeur »).
fn ligne_agregee(libelle: &'static str, briques: &[Brique]) -> Resultat<Option<LigneCotisation>> {
    if briques.is_empty() {
        return Ok(None);
    }
    Ok(Some(LigneCotisation {
        libelle,
        base: None,
        base_employeur: None,
        taux_salarie: None,
        montant_salarie: None,
        taux_employeur: None,
        montant_employeur: somme_option(briques.iter().map(|b| b.montant_p))?,
        composants: briques.iter().map(|b| b.composant.clone()).collect(),
    }))
}

/// Ligne sans base ni taux communs, avec les montants salarié et employeur additionnés : la
/// cotisation forfaitaire de frais de santé, et la prévoyance dont les tranches 1 et 2 ont des
/// bases différentes (le détail de chaque tranche, base et taux, reste dans les composants).
fn ligne_montants(libelle: &'static str, briques: &[Brique]) -> Resultat<Option<LigneCotisation>> {
    if briques.is_empty() {
        return Ok(None);
    }
    Ok(Some(LigneCotisation {
        libelle,
        base: None,
        base_employeur: None,
        taux_salarie: None,
        montant_salarie: somme_option(briques.iter().map(|b| b.montant_s))?,
        taux_employeur: None,
        montant_employeur: somme_option(briques.iter().map(|b| b.montant_p))?,
        composants: briques.iter().map(|b| b.composant.clone()).collect(),
    }))
}

/// Répartit la CET entre les lignes T1 et T2 du modèle, au prorata des bases de tranche, le reste
/// au centime allant à T2 : la somme est celle du moteur. Présentation seulement.
fn repartir_cet(cet: &Ligne, t1: &Ligne, t2: &Ligne) -> Resultat<(Brique, Brique)> {
    let part = |montant: Option<Montant>,
                b1: Option<Montant>,
                b2: Option<Montant>|
     -> Resultat<(Option<Montant>, Option<Montant>)> {
        let Some(m) = montant else {
            return Ok((None, None));
        };
        let (c1, c2) = (
            b1.map_or(0, Montant::centimes),
            b2.map_or(0, Montant::centimes),
        );
        let total = i128::from(c1)
            .checked_add(i128::from(c2))
            .context(ArithmetiqueSnafu {
                operation: "bases de tranche",
            })?;
        if total <= 0 {
            return Ok((Some(m), Some(Montant::ZERO)));
        }
        let numerateur = i128::from(m.centimes())
            .checked_mul(i128::from(c1))
            .context(ArithmetiqueSnafu {
                operation: "répartition de la CET",
            })?;
        let denominateur = total.checked_mul(100).context(ArithmetiqueSnafu {
            operation: "répartition de la CET",
        })?;
        let p1 = Montant::depuis_rationnel_arrondi(
            numerateur,
            denominateur,
            ModeArrondi::PlusProcheDemiHorsZero,
        )
        .map_err(types)?;
        Ok((Some(p1), Some(moins(m, p1)?)))
    };
    let (s1, s2) = part(cet.retenue_salariale, t1.base, t2.base)?;
    let (p1, p2) = part(cet.part_patronale, t1.base_patronale, t2.base_patronale)?;
    let brique = |s: Option<Montant>, p: Option<Montant>, tranche: &Ligne| Brique {
        base_s: tranche.base,
        taux_s: cet.taux_salarial.clone(),
        montant_s: s,
        base_p: tranche.base_patronale,
        taux_p: cet.taux_patronal.clone(),
        montant_p: p,
        composant: composant(cet),
    };
    Ok((brique(s1, p1, t1), brique(s2, p2, t2)))
}

fn rubrique_inconnue(rubrique: &str) -> ErreurBulletin {
    RubriqueInconnueSnafu {
        rubrique: rubrique.to_owned(),
    }
    .build()
}

fn mention_invalide(mention: &'static str, raison: &str) -> ErreurBulletin {
    MentionInvalideSnafu {
        mention,
        raison: raison.to_owned(),
    }
    .build()
}

fn texte_non_vide(mention: &'static str, valeur: &str) -> Resultat<String> {
    if valeur.trim().is_empty() {
        return MentionManquanteSnafu { mention }.fail();
    }
    Ok(valeur.trim().to_owned())
}

fn entete(entrees: &EntreesBulletin, m: &Mentions) -> Resultat<Entete> {
    let employeur_nom = texte_non_vide("R. 3243-1 1° : nom de l'employeur", &m.employeur.nom)?;
    let adresse: Vec<String> = m
        .employeur
        .adresse
        .iter()
        .map(|l| l.trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect();
    if adresse.is_empty() {
        return MentionManquanteSnafu {
            mention: "R. 3243-1 1° : adresse de l'employeur",
        }
        .fail();
    }
    let siret = m.etablissement.siret.trim().to_owned();
    if siret.len() != 14 || !siret.bytes().all(|b| b.is_ascii_digit()) {
        return Err(mention_invalide(
            "R. 3243-1 2° : SIRET",
            "14 chiffres attendus",
        ));
    }
    let naf = m.etablissement.code_activite.trim().to_owned();
    let octets = naf.as_bytes();
    let naf_valide = octets.len() == 5
        && octets.iter().take(4).all(u8::is_ascii_digit)
        && octets.last().is_some_and(u8::is_ascii_uppercase);
    if !naf_valide {
        return Err(mention_invalide(
            "R. 3243-1 2° : code d'activité",
            "quatre chiffres et une lettre majuscule attendus (par exemple 6202A)",
        ));
    }
    let convention = match (&entrees.dossier.idcc, &m.convention) {
        (Some(idcc), Some(c)) if &c.idcc == idcc => Convention::Branche {
            intitule: texte_non_vide("R. 3243-1 3° : intitulé de la convention", &c.intitule)?,
            idcc: idcc.clone(),
        },
        (Some(_), Some(_)) => {
            return Err(mention_invalide(
                "R. 3243-1 3° : convention collective",
                "l'IDCC de la mention n'est pas celui du dossier calculé par le moteur",
            ));
        }
        (Some(_), None) => {
            return MentionManquanteSnafu {
                mention: "R. 3243-1 3° : intitulé de la convention collective applicable",
            }
            .fail();
        }
        (None, None) => Convention::CodeDuTravail,
        (None, Some(_)) => {
            return Err(mention_invalide(
                "R. 3243-1 3° : convention collective",
                "le dossier calculé par le moteur n'applique aucune convention",
            ));
        }
    };
    let classification = match (&convention, &m.salarie.classification) {
        (Convention::Branche { .. }, Some(c)) => Some(texte_non_vide(
            "R. 3243-1 4° : position dans la classification",
            &c.position,
        )?),
        (Convention::Branche { .. }, None) => {
            return MentionManquanteSnafu {
                mention: "R. 3243-1 4° : position dans la classification conventionnelle",
            }
            .fail();
        }
        (Convention::CodeDuTravail, _) => None,
    };
    let (debut, fin) = format::bornes(entrees.periode).context(IncoherenceSnafu {
        raison: "période de paie invalide".to_owned(),
    })?;
    Ok(Entete {
        employeur_nom,
        employeur_adresse: adresse,
        etablissement_designation: m
            .etablissement
            .designation
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
            .map(str::to_owned),
        siret,
        code_activite: naf,
        convention,
        salarie_nom: texte_non_vide("R. 3243-1 4° : nom du salarié", &m.salarie.nom)?,
        matricule: m
            .salarie
            .matricule
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
            .map(str::to_owned),
        emploi: texte_non_vide("R. 3243-1 4° : emploi du salarié", &m.salarie.emploi)?,
        classification,
        periode: entrees.periode,
        debut,
        fin,
        date_paiement: m.date_paiement,
    })
}

fn heures_et_forfait(
    entrees: &EntreesBulletin,
    m: &Mentions,
) -> Resultat<(Vec<LigneHeures>, Option<Forfait>)> {
    let mut heures = Vec::new();
    let mut forfait = None;
    match &entrees.contrat.temps_travail {
        TempsTravail::Heures { .. } => {
            let normales = m
                .heures_taux_normal
                .clone()
                .context(MentionManquanteSnafu {
                    mention: "R. 3243-1 5° : heures rémunérées au taux normal",
                })?;
            if normales.est_negatif() {
                return Err(mention_invalide(
                    "R. 3243-1 5° : heures au taux normal",
                    "nombre d'heures négatif",
                ));
            }
            heures.push(LigneHeures {
                libelle: "Heures rémunérées au taux normal".to_owned(),
                heures: normales,
                majoration: None,
                taux_horaire: None,
            });
        }
        TempsTravail::ForfaitJours { jours_annuels } => {
            if m.heures_taux_normal.is_some() {
                return Err(mention_invalide(
                    "R. 3243-1 5° : heures au taux normal",
                    "salarié au forfait en jours : aucune heure à déclarer",
                ));
            }
            forfait = Some(Forfait {
                nature: "Forfait annuel en jours",
                volume: jours_annuels.clone(),
                unite: "jours par an",
            });
        }
    }
    for lot in &entrees.variables.heures_supplementaires {
        heures.push(LigneHeures {
            libelle: "Heures majorées pour heures supplémentaires".to_owned(),
            heures: lot.heures.clone(),
            majoration: Some(lot.majoration.clone()),
            taux_horaire: Some(lot.taux_horaire),
        });
    }
    Ok((heures, forfait))
}

fn remuneration(entrees: &EntreesBulletin, b: &Bulletin) -> Vec<LigneRemuneration> {
    b.lignes
        .iter()
        .filter(|l| l.nature == Nature::Remuneration)
        .filter_map(|l| {
            let montant = l.gain?;
            let lot = l
                .rubrique
                .strip_prefix("heures_supplementaires_")
                .and_then(|i| i.parse::<usize>().ok())
                .and_then(|i| i.checked_sub(1))
                .and_then(|i| entrees.variables.heures_supplementaires.get(i));
            Some(LigneRemuneration {
                libelle: l.libelle.clone(),
                quantite: lot.map(|lot| lot.heures.clone()),
                taux_horaire: lot.map(|lot| lot.taux_horaire),
                montant,
                composant: composant(l),
            })
        })
        .collect()
}

#[allow(clippy::too_many_lines)]
fn cotisations(
    b: &Bulletin,
    motifs: &mut Vec<String>,
) -> Resultat<(Vec<GroupeCotisations>, Totaux, Totaux)> {
    let cots: Vec<&Ligne> = b
        .lignes
        .iter()
        .filter(|l| l.nature == Nature::Cotisation)
        .collect();
    let allegements: Vec<&Ligne> = b
        .lignes
        .iter()
        .filter(|l| l.nature == Nature::Allegement)
        .collect();
    for l in &cots {
        if !COTISATIONS.contains(&l.rubrique.as_str()) {
            return Err(rubrique_inconnue(&l.rubrique));
        }
    }
    for l in &allegements {
        if !ALLEGEMENTS.contains(&l.rubrique.as_str()) {
            return Err(rubrique_inconnue(&l.rubrique));
        }
    }
    let trouve = |r: &str| cots.iter().find(|l| l.rubrique == r).copied();
    let briques = |rubriques: &[&str]| -> Vec<Brique> {
        rubriques
            .iter()
            .filter_map(|r| trouve(r))
            .map(Brique::depuis)
            .collect()
    };

    let mut t1 = briques(&["retraite_t1", "ceg_t1"]);
    let mut t2 = briques(&["retraite_t2", "ceg_t2"]);
    if let Some(cet) = trouve("cet") {
        match (trouve("retraite_t1"), trouve("retraite_t2")) {
            (Some(l1), Some(l2)) => {
                let (c1, c2) = repartir_cet(cet, l1, l2)?;
                t1.push(c1);
                t2.push(c2);
                motifs.push(
                    "répartition de la CET entre les lignes « Retraite complémentaire, CEG et CET » T1 et T2 : l'arrêté du 25/02/2016 (art. 1er I) n'en donne pas la règle, la répartition au prorata des bases de tranche est une présentation du bulletin, à faire valider (question juridique ouverte : répartition de la CET)".to_owned(),
                );
            }
            (_, None) => t1.push(Brique::depuis(cet)),
            (None, Some(_)) => t2.push(Brique::depuis(cet)),
        }
    }

    let mut groupes = Vec::new();
    let mut ajoute = |titre: Option<&'static str>, lignes: Vec<Option<LigneCotisation>>| {
        let lignes: Vec<LigneCotisation> = lignes.into_iter().flatten().collect();
        if !lignes.is_empty() {
            groupes.push(GroupeCotisations { titre, lignes });
        }
    };
    ajoute(
        Some("Santé"),
        vec![
            ligne(
                "Sécurité Sociale Maladie Maternité Invalidité Décès",
                &briques(&["maladie"]),
            )?,
            ligne_montants(
                crate::libelles::SANTE_COMPLEMENTAIRE,
                &briques(&["frais_sante"]),
            )?,
            ligne_montants(
                crate::libelles::PREVOYANCE,
                &briques(&["prevoyance_t1", "prevoyance_t2"]),
            )?,
        ],
    );
    ajoute(
        None,
        vec![ligne(
            "Accidents du travail & maladies professionnelles",
            &briques(&["accidents_du_travail"]),
        )?],
    );
    ajoute(
        Some("Retraite"),
        vec![
            ligne(
                "Sécurité Sociale Vieillesse plafonnée",
                &briques(&["vieillesse_plafonnee"]),
            )?,
            ligne(
                "Sécurité Sociale Vieillesse déplafonnée",
                &briques(&["vieillesse_deplafonnee"]),
            )?,
            ligne("Retraite complémentaire, CEG et CET T1", &t1)?,
            ligne("Retraite complémentaire, CEG et CET T2", &t2)?,
        ],
    );
    ajoute(
        None,
        vec![ligne("Famille", &briques(&["allocations_familiales"]))?],
    );
    ajoute(
        None,
        vec![ligne("Assurance chômage", &briques(&["chomage", "ags"]))?],
    );
    ajoute(None, vec![ligne("Apec", &briques(&["apec"]))?]);
    ajoute(
        None,
        vec![ligne_agregee(
            "Autres charges dues par l'employeur",
            &briques(&[
                "csa",
                "fnal",
                "versement_mobilite",
                "dialogue_social",
                "forfait_social",
            ]),
        )?],
    );
    ajoute(
        None,
        vec![ligne(
            "CSG déductible de l'impôt sur le revenu",
            &briques(&["csg_deductible"]),
        )?],
    );
    ajoute(
        None,
        vec![ligne(
            "CSG/ CRDS non déductible de l'impôt sur le revenu",
            &briques(&["csg_non_deductible", "crds"]),
        )?],
    );

    let affichees = |f: fn(&LigneCotisation) -> Option<Montant>| {
        somme(groupes.iter().flat_map(|g| &g.lignes).filter_map(f))
    };
    let total_salarie = somme(cots.iter().filter_map(|l| l.retenue_salariale))?;
    let total_employeur = somme(cots.iter().filter_map(|l| l.part_patronale))?;
    recoupe(
        "somme des lignes affichées, part salariale",
        affichees(|l| l.montant_salarie)?,
        total_salarie,
    )?;
    recoupe(
        "somme des lignes affichées, part employeur",
        affichees(|l| l.montant_employeur)?,
        total_employeur,
    )?;
    let total_cotisations = Totaux {
        salarie: total_salarie,
        employeur: total_employeur,
        composants: cots.iter().map(|l| composant(l)).collect(),
    };
    let exonerations = Totaux {
        salarie: oppose(somme(
            allegements.iter().filter_map(|l| l.retenue_salariale),
        )?)?,
        employeur: oppose(somme(allegements.iter().filter_map(|l| l.part_patronale))?)?,
        composants: allegements.iter().map(|l| composant(l)).collect(),
    };
    Ok((groupes, total_cotisations, exonerations))
}

fn recoupe(libelle: &str, calcule: Montant, moteur: Montant) -> Resultat<()> {
    if calcule == moteur {
        return Ok(());
    }
    IncoherenceSnafu {
        raison: format!("{libelle} : bulletin {calcule}, moteur {moteur}"),
    }
    .fail()
}

fn conge(
    m: &Mentions,
    entrees: &EntreesBulletin,
    remuneration: &[LigneRemuneration],
) -> Resultat<Option<Conge>> {
    let indemnite = remuneration
        .iter()
        .find(|l| l.composant.rubrique == "indemnite_conges_payes")
        .map(|l| l.montant);
    match (entrees.variables.conges_pris.as_ref(), m.conge, indemnite) {
        (Some(_), Some(periode), Some(indemnite)) => {
            if periode.du > periode.au {
                return Err(mention_invalide(
                    "R. 3243-1 12° : dates de congé",
                    "la date de début est postérieure à la date de fin",
                ));
            }
            Ok(Some(Conge {
                du: periode.du,
                au: periode.au,
                indemnite,
            }))
        }
        (Some(_), None, _) => MentionManquanteSnafu {
            mention: "R. 3243-1 12° : dates du congé annuel compris dans la période de paie",
        }
        .fail(),
        (Some(_), Some(_), None) => IncoherenceSnafu {
            raison: "congés payés pris sans ligne d'indemnité dans la sortie du moteur".to_owned(),
        }
        .fail(),
        (None, Some(_), _) => Err(mention_invalide(
            "R. 3243-1 12° : dates de congé",
            "dates de congé fournies sans congé payé pris dans le calcul",
        )),
        (None, None, _) => Ok(None),
    }
}

/// Une rubrique du moteur ne figure qu'une fois : un doublon fausserait les lignes affichées.
fn rubriques_uniques(b: &Bulletin) -> Resultat<()> {
    let mut vues = std::collections::BTreeSet::new();
    for l in &b.lignes {
        if !vues.insert(l.rubrique.as_str()) {
            return IncoherenceSnafu {
                raison: format!(
                    "rubrique en double dans la sortie du moteur : {}",
                    l.rubrique
                ),
            }
            .fail();
        }
    }
    Ok(())
}

/// Lignes du modèle (art. 1er I) que le moteur ne calcule pas encore. Tant que la sortie du moteur
/// n'a pas la rubrique correspondante, le bulletin porte son propre motif de non-émissibilité,
/// quel que soit le statut donné par le moteur.
const NON_CALCULEES: &[(&str, &[&str], &str)] = &[
    (
        crate::libelles::SANTE_COMPLEMENTAIRE,
        &["frais_sante"],
        "cotisations de frais de santé (C. séc. soc. L. 911-7)",
    ),
    (
        crate::libelles::PREVOYANCE,
        &["prevoyance_t1", "prevoyance_t2"],
        "cotisations de prévoyance (incapacité, invalidité, décès)",
    ),
    (
        crate::libelles::STATUTAIRES,
        &["cotisations_statutaires"],
        "cotisations statutaires ou prévues par la convention collective",
    ),
    (
        "Autres charges dues par l'employeur (formation professionnelle)",
        &["formation_professionnelle"],
        "contribution à la formation professionnelle (art. 3 de l'arrêté)",
    ),
    (
        "Autres charges dues par l'employeur (taxe d'apprentissage)",
        &["taxe_apprentissage"],
        "taxe d'apprentissage (art. 3 de l'arrêté)",
    ),
];

pub(crate) fn motifs_lignes_non_calculees(b: &Bulletin, motifs: &mut Vec<String>) {
    for (ligne, rubriques, objet) in NON_CALCULEES {
        if !b
            .lignes
            .iter()
            .any(|l| rubriques.contains(&l.rubrique.as_str()))
        {
            motifs.push(format!(
                "ligne « {ligne} » du modèle non produite : {objet} non calculé(es) par le moteur"
            ));
        }
    }
}

/// Projette la sortie scellée du moteur vers le bulletin clarifié.
///
/// Le sceau lie la sortie à ses entrées et fixe l'émissibilité : ni l'un ni l'autre ne se
/// falsifie par l'API publique. La projection recoupe la somme des lignes affichées avec chaque
/// total, refuse une rubrique en double ou inconnue et un montant du mois négatif, et recoupe
/// brut, retenues, parts patronales, total versé, net à payer et cumuls. **Non recoupés ici** : le
/// montant net social, la base et le taux du PAS, les bases et taux des lignes (calculés par le
/// moteur, qui seul les justifie).
///
/// # Errors
/// [`ErreurBulletin`] si une mention obligatoire manque ou contredit le calcul, si une rubrique
/// du moteur n'a pas de place dans le modèle, ou si les totaux ne se recoupent pas.
pub fn produire(scelle: &BulletinScelle, mentions: &Mentions) -> Resultat<BulletinClarifie> {
    projeter(
        scelle.entrees(),
        scelle.bulletin(),
        scelle.motifs(),
        mentions,
    )
}

/// Projection d'une sortie du moteur dont le statut est donné par `motifs_moteur` (ceux du sceau).
/// Interne : seul [`produire`] reçoit un `BulletinScelle` ; les tests internes y passent des
/// sorties altérées pour prouver chaque recoupement.
#[allow(clippy::too_many_lines)]
pub(crate) fn projeter(
    entrees: &EntreesBulletin,
    bulletin: &Bulletin,
    motifs_moteur: &[String],
    mentions: &Mentions,
) -> Resultat<BulletinClarifie> {
    if entrees.periode != bulletin.periode {
        return IncoherenceSnafu {
            raison: "la période des entrées n'est pas celle du bulletin du moteur".to_owned(),
        }
        .fail();
    }
    let entete = entete(entrees, mentions)?;
    let (heures, forfait) = heures_et_forfait(entrees, mentions)?;
    let remuneration = remuneration(entrees, bulletin);
    let mut motifs: Vec<String> = motifs_moteur.to_vec();
    rubriques_uniques(bulletin)?;
    motifs_lignes_non_calculees(bulletin, &mut motifs);
    let (groupes, total_cotisations, exonerations) = cotisations(bulletin, &mut motifs)?;
    let conge = conge(mentions, entrees, &remuneration)?;

    let brut = somme(remuneration.iter().map(|l| l.montant))?;
    recoupe("montant brut", brut, bulletin.brut)?;
    let retenues = moins(total_cotisations.salarie, exonerations.salarie)?;
    recoupe(
        "retenues salariales",
        retenues,
        bulletin.total_retenues_salariales,
    )?;
    let parts = moins(total_cotisations.employeur, exonerations.employeur)?;
    recoupe("parts patronales", parts, bulletin.total_part_patronale)?;
    let total_verse_employeur = plus(brut, parts)?;
    recoupe(
        "total versé par l'employeur",
        total_verse_employeur,
        bulletin.cout_employeur,
    )?;
    recoupe(
        "net avant impôt du moteur",
        moins(brut, retenues)?,
        bulletin.net_a_payer_avant_impot,
    )?;

    let versements = entrees.variables.versements_non_soumis;
    let retenues_diverses = entrees.variables.autres_retenues;
    let mut divers = Vec::new();
    if versements != Montant::ZERO {
        divers.push(LigneDiverse {
            libelle: "Autres (versements non soumis à cotisations)",
            montant: versements,
        });
    }
    if retenues_diverses != Montant::ZERO {
        divers.push(LigneDiverse {
            libelle: "Autres (retenues diverses)",
            montant: oppose(retenues_diverses)?,
        });
    }
    if !divers.is_empty() {
        motifs.push(format!(
            "{} : nature du versement ou de la retenue non fournie (R. 3243-1 8° b) ; le moteur ne la connaît pas (question juridique ouverte : nature du versement)",
            crate::libelles::REMBOURSEMENTS
        ));
    }
    let net_avant_impot = moins(
        plus(bulletin.net_a_payer_avant_impot, versements)?,
        retenues_diverses,
    )?;
    recoupe(
        "net à payer",
        moins(net_avant_impot, bulletin.pas.montant)?,
        bulletin.net_a_payer,
    )?;

    let cumuls_avant = &entrees.cumuls;
    let cumuls = &bulletin.cumuls;
    recoupe(
        "cumul du net imposable",
        plus(cumuls_avant.net_imposable, bulletin.net_imposable)?,
        cumuls.net_imposable,
    )?;
    recoupe(
        "cumul du prélèvement à la source",
        plus(cumuls_avant.prelevement_source, bulletin.pas.montant)?,
        cumuls.prelevement_source,
    )?;
    let heures_exonerees_mois = moins(
        cumuls.heures_supplementaires_exonerees,
        cumuls_avant.heures_supplementaires_exonerees,
    )?;
    for (libelle, m) in [
        ("montant brut", brut),
        ("montant net social", bulletin.montant_net_social),
        ("montant net à payer", bulletin.net_a_payer),
        (
            "montant net des heures exonérées du mois",
            heures_exonerees_mois,
        ),
    ] {
        if m < Montant::ZERO {
            return IncoherenceSnafu {
                raison: format!("{libelle} négatif : {m}"),
            }
            .fail();
        }
    }
    if bulletin.pas.base > bulletin.net_imposable {
        return IncoherenceSnafu {
            raison: "la base du prélèvement à la source dépasse le net imposable".to_owned(),
        }
        .fail();
    }
    if !entrees.variables.heures_supplementaires.is_empty()
        || heures_exonerees_mois != Montant::ZERO
    {
        motifs.push(
            "ligne « CSG/CRDS sur les revenus non imposables » du modèle (arrêté du 25/02/2016, art. 1er I) non calculable : le moteur n'expose pas la CSG/CRDS afférente aux heures supplémentaires exonérées (écart connu : regroupements du modèle absents de la sortie du moteur)".to_owned(),
        );
    }
    let type_taux = match bulletin.pas.type_taux {
        "personnalise" => "personnalisé",
        "non_personnalise" => "non personnalisé",
        autre => {
            return IncoherenceSnafu {
                raison: format!("type de taux du prélèvement à la source inconnu : {autre}"),
            }
            .fail();
        }
    };

    let emissibilite = if motifs.is_empty() {
        Emissibilite::Emissible
    } else {
        Emissibilite::NonEmissible(motifs)
    };
    Ok(BulletinClarifie {
        emissibilite,
        entete,
        heures,
        forfait,
        remuneration,
        brut,
        cotisations: groupes,
        total_cotisations,
        exonerations,
        net_social: bulletin.montant_net_social,
        divers,
        net_avant_impot,
        net_imposable: MontantEtCumul {
            mois: bulletin.net_imposable,
            cumul: cumuls.net_imposable,
        },
        heures_exonerees: MontantEtCumul {
            mois: heures_exonerees_mois,
            cumul: cumuls.heures_supplementaires_exonerees,
        },
        pas: PrelevementSource {
            type_taux,
            base: bulletin.pas.base,
            taux: bulletin.pas.taux.clone(),
            montant: bulletin.pas.montant,
            cumul: cumuls.prelevement_source,
            justification: bulletin.pas.justification.clone(),
        },
        somme_sans_retenue: net_avant_impot,
        net_a_payer: bulletin.net_a_payer,
        total_verse_employeur,
        conge,
        justification_nets: bulletin.justification_nets.clone(),
        tracabilite: Tracabilite {
            version_moteur: bulletin.rejeu.version_moteur.clone(),
            empreinte_entrees: bulletin.rejeu.empreinte_entrees.clone(),
            empreinte_instantane: bulletin.rejeu.empreinte_instantane.clone(),
            date_effet: bulletin.rejeu.date_effet.clone(),
            connu_a: bulletin.rejeu.connu_a.clone(),
        },
    })
}
