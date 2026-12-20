//! Validation des entrées, avant tout calcul : une entrée hors de son domaine est refusée avec le
//! nom du champ en cause, jamais corrigée ni ignorée.

use num_rational::BigRational;
use num_traits::{CheckedAdd, One, Signed, Zero};
use paie_referentiel::rationnel;
use serde_json::Value;

use crate::entrees::EntreesBulletin;
use crate::erreur::{EntreeInvalideSnafu, Resultat};
use paie_types::Montant;

/// Champs numériques qui peuvent **légitimement** être négatifs (chemins, indices de liste
/// remplacés par `[]`).
///
/// La liste est vide : aucun montant de régularisation n'est accepté en entrée tant que les rappels
/// sur période antérieure ne sont pas pris en charge. Les régularisations que le moteur sait faire
/// (RGDU progressive ou annuelle) sont **calculées** à partir de cumuls positifs, jamais saisies.
/// Ajouter un champ ici exige sa justification juridique en commentaire et un test.
pub const CHAMPS_SIGNES: &[&str] = &[];

/// Champs textuels qui ne sont pas des nombres, même s'ils s'écrivent en chiffres (code INSEE,
/// IDCC), ou dont le domaine est contrôlé ailleurs (dates, période).
const CHAMPS_TEXTE: &[&str] = &[
    "periode",
    "date_fait_generateur",
    "dossier.idcc",
    "etablissement.commune",
    "etablissement.territoire",
    "contrat.date_debut",
    "contrat.date_fin",
    "variables.primes[].libelle",
];

fn refus(champ: impl Into<String>, raison: impl Into<String>) -> Resultat<()> {
    EntreeInvalideSnafu {
        champ: champ.into(),
        raison: raison.into(),
    }
    .fail()
}

/// Parcourt la forme JSON des entrées : tout nombre (montant ou rationnel, écrits en texte, ou
/// entier) doit être positif ou nul, sauf les champs de [`CHAMPS_SIGNES`].
fn signes(v: &Value, chemin: &str, generique: &str) -> Resultat<()> {
    let joindre = |a: &str, b: &str| {
        if a.is_empty() {
            b.to_owned()
        } else {
            format!("{a}.{b}")
        }
    };
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                signes(x, &joindre(chemin, k), &joindre(generique, k))?;
            }
        }
        Value::Array(t) => {
            for (i, x) in t.iter().enumerate() {
                signes(x, &format!("{chemin}[{i}]"), &format!("{generique}[]"))?;
            }
        }
        Value::String(s) => {
            if CHAMPS_TEXTE.contains(&generique) || CHAMPS_SIGNES.contains(&generique) {
                return Ok(());
            }
            let texte = s.replace(',', ".");
            if let Some(r) = rationnel(&texte)
                && r.is_negative()
            {
                return refus(chemin, format!("valeur négative ({s}) non admise"));
            }
        }
        Value::Number(n) => {
            if n.as_i64().is_some_and(|i| i < 0) && !CHAMPS_SIGNES.contains(&generique) {
                return refus(chemin, format!("valeur négative ({n}) non admise"));
            }
        }
        Value::Null | Value::Bool(_) => {}
    }
    Ok(())
}

fn positif(champ: &str, r: &BigRational) -> Resultat<()> {
    if r.is_positive() {
        Ok(())
    } else {
        refus(champ, "doit être strictement positif")
    }
}

/// Valide les entrées. Appelée par [`calculer`](crate::calculer) avant tout calcul.
///
/// # Errors
/// [`ErreurCalcul::EntreeInvalide`](crate::ErreurCalcul::EntreeInvalide), avec le champ en cause :
/// nombre négatif hors [`CHAMPS_SIGNES`], taux PAS hors de [0, 1], dénominateur nul (unités du mois,
/// jours de droit), modalité hors de 1 à 3, absences supérieures au mois, contrat hors de la
/// période ou qui finit avant de commencer.
pub fn valider(e: &EntreesBulletin) -> Resultat<()> {
    let json = serde_json::to_value(e).map_err(|err| {
        EntreeInvalideSnafu {
            champ: "(entrées)",
            raison: format!("sérialisation : {err}"),
        }
        .build()
    })?;
    signes(&json, "", "")?;
    if let Some(t) = &e.salarie.taux_pas
        && (t.est_negatif() || t.valeur() > &BigRational::one())
    {
        return refus("salarie.taux_pas", format!("taux {t} hors de [0, 1]"));
    }
    if !(1..=3).contains(&e.contrat.modalite) {
        return refus("contrat.modalite", "modalité Syntec 1, 2 ou 3");
    }
    // ANI du 17/11/2017, art. 2.1 : les ingénieurs et cadres relèvent obligatoirement du régime de
    // prévoyance des cadres (pour Syntec, accord du 24/10/2023, art. 1.1 : positions 1.1 à 3.3).
    if e.contrat.statut == crate::entrees::Statut::IngenieurCadre
        && e.contrat.categorie_prevoyance != crate::protection_sociale::CategoriePrevoyance::Cadre
    {
        return refus(
            "contrat.categorie_prevoyance",
            "un ingénieur ou cadre relève de la catégorie « cadre » (ANI du 17/11/2017, article 2, paragraphe 1)",
        );
    }
    let v = &e.variables;
    positif(
        "variables.unites_theoriques_mois",
        v.unites_theoriques_mois.valeur(),
    )?;
    let absences = v
        .absences
        .iter()
        .try_fold(BigRational::zero(), |acc, a| {
            acc.checked_add(a.unites.valeur())
        })
        .ok_or_else(|| {
            EntreeInvalideSnafu {
                champ: "variables.absences",
                raison: "somme impossible".to_owned(),
            }
            .build()
        })?;
    if &absences > v.unites_theoriques_mois.valeur() {
        return refus("variables.absences", "unités d'absence supérieures au mois");
    }
    if let Some(c) = &v.conges_pris {
        positif("variables.conges_pris.jours_droit", c.jours_droit.valeur())?;
    }
    if let Some(c) = &v.indemnite_compensatrice {
        positif(
            "variables.indemnite_compensatrice.jours_droit",
            c.jours_droit.valeur(),
        )?;
    }
    if let crate::entrees::TempsTravail::Heures {
        heures_mensuelles, ..
    } = &e.contrat.temps_travail
    {
        positif(
            "contrat.temps_travail.heures_mensuelles",
            heures_mensuelles.valeur(),
        )?;
    }
    if let crate::entrees::TempsTravail::ForfaitJours { jours_annuels } = &e.contrat.temps_travail {
        positif(
            "contrat.temps_travail.jours_annuels",
            jours_annuels.valeur(),
        )?;
    }
    if let Some(h) = &e.contrat.heures_hebdomadaires {
        if matches!(
            e.contrat.temps_travail,
            crate::entrees::TempsTravail::ForfaitJours { .. }
        ) {
            return refus(
                "contrat.heures_hebdomadaires",
                "durée hebdomadaire en heures sans objet pour un forfait en jours",
            );
        }
        positif("contrat.heures_hebdomadaires", h.valeur())?;
    }
    let premier = paie_referentiel::time::Date::from_calendar_date(
        i32::from(e.periode.annee()),
        paie_referentiel::time::Month::try_from(e.periode.mois()).map_err(|_| {
            EntreeInvalideSnafu {
                champ: "periode",
                raison: "mois invalide".to_owned(),
            }
            .build()
        })?,
        1,
    )
    .ok();
    let dernier = premier.and_then(|p| p.replace_day(e.periode.nombre_de_jours()).ok());
    let (Some(premier), Some(dernier)) = (premier, dernier) else {
        return refus("periode", "période invalide");
    };
    if e.contrat.date_debut > dernier || e.contrat.date_fin.is_some_and(|f| f < premier) {
        return refus("contrat.date_debut", "contrat hors de la période de paie");
    }
    if e.contrat.date_fin.is_some_and(|f| f < e.contrat.date_debut) {
        return refus("contrat.date_fin", "fin de contrat avant son début");
    }
    if let Some(h) = &e.etablissement.horaire_collectif_mensuel {
        positif("etablissement.horaire_collectif_mensuel", h.valeur())?;
    }
    if let Some(a) = &v.arret_maladie {
        // Jours calendaires entiers : au plus les jours d'emploi du mois, et, pour les compteurs
        // sur douze mois, au plus les jours calendaires des douze mois qui précèdent la fin du mois.
        let debut = premier.max(e.contrat.date_debut);
        let fin = e.contrat.date_fin.map_or(dernier, |f| f.min(dernier));
        let jours_emploi =
            i64::from(fin.to_julian_day().saturating_sub(debut.to_julian_day())).saturating_add(1);
        if a.jours_arret_periode == 0 || i64::from(a.jours_arret_periode) > jours_emploi {
            return refus(
                "variables.arret_maladie.jours_arret_periode",
                format!(
                    "jours calendaires d'arrêt hors de [1, {jours_emploi}] (jours d'emploi du mois)"
                ),
            );
        }
        let un_an_avant = dernier
            .replace_year(dernier.year().saturating_sub(1))
            .or_else(|_| {
                dernier
                    .replace_day(28)
                    .and_then(|d| d.replace_year(d.year().saturating_sub(1)))
            })
            .map_err(|_| {
                EntreeInvalideSnafu {
                    champ: "periode",
                    raison: "date invalide".to_owned(),
                }
                .build()
            })?;
        let douze_mois = i64::from(
            dernier
                .to_julian_day()
                .saturating_sub(un_an_avant.to_julian_day()),
        );
        for (champ, jours) in [
            (
                "variables.arret_maladie.jours_indemnises_douze_mois_loi",
                a.jours_indemnises_douze_mois_loi,
            ),
            (
                "variables.arret_maladie.jours_indemnises_douze_mois_convention",
                a.jours_indemnises_douze_mois_convention,
            ),
        ] {
            if i64::from(jours) > douze_mois {
                return refus(champ, format!("plus de {douze_mois} jours sur douze mois"));
            }
        }
    }
    cumuls_coherents(&e.cumuls)
}

/// Cohérence des cumuls entre eux (revue du moteur, point 3) : chaque assiette cumulée est une part
/// de la rémunération cumulée, et la CET cumulée vaut zéro ou T1 + T2 cumulées (ANI art. 37).
fn cumuls_coherents(c: &crate::entrees::Cumuls) -> Resultat<()> {
    let somme_t = c.tranche_1.ajouter(c.tranche_2).map_err(|_| {
        EntreeInvalideSnafu {
            champ: "cumuls.tranche_2",
            raison: "dépassement".to_owned(),
        }
        .build()
    })?;
    let regles: [(&str, bool, &str); 8] = [
        (
            "cumuls.tranche_1",
            c.tranche_1 <= c.plafond,
            "tranche 1 cumulée supérieure au plafond cumulé",
        ),
        (
            "cumuls.tranche_2",
            somme_t <= c.remuneration,
            "tranches 1 et 2 cumulées supérieures à la rémunération cumulée",
        ),
        (
            "cumuls.chomage",
            c.chomage <= c.remuneration,
            "assiette chômage cumulée supérieure à la rémunération cumulée",
        ),
        (
            "cumuls.apec",
            c.apec <= c.remuneration,
            "assiette APEC cumulée supérieure à la rémunération cumulée",
        ),
        (
            "cumuls.revenus_csg",
            c.revenus_csg <= c.remuneration,
            "revenus CSG cumulés supérieurs à la rémunération cumulée",
        ),
        (
            "cumuls.csg_dans_la_limite",
            c.csg_dans_la_limite <= c.revenus_csg,
            "part CSG dans la limite supérieure aux revenus CSG cumulés",
        ),
        (
            "cumuls.cet",
            c.cet == Montant::ZERO || c.cet == somme_t,
            "CET cumulée différente de zéro et de T1 + T2 cumulées (ANI art. 37)",
        ),
        (
            "cumuls.cet",
            c.cet == Montant::ZERO || c.remuneration > c.plafond,
            "CET cumulée alors que la rémunération cumulée n'excède pas le plafond cumulé",
        ),
    ];
    for (champ, ok, raison) in regles {
        if !ok {
            return refus(champ, raison);
        }
    }
    Ok(())
}
