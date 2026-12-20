//! Le pipeline : entrées + instantané → bulletin. Pur : ni E/S, ni horloge, ni aléa.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{CheckedAdd, CheckedDiv, CheckedMul, One, ToPrimitive, Zero};
use paie_referentiel::Instantane;
use paie_referentiel::time::{Date, Month};
use paie_regles::runtime::{self as rt, Money};
use paie_regles::{
    assiettes, conges_payes, cotisations, heures_supplementaires, nets, pas,
    protection_sociale as psc_regles, rgdu, syntec_maintien_maladie as maintien, syntec_modalites,
    versement_sante as vs_regles,
};
use paie_types::{ModeArrondi, Montant};
use sha2::{Digest, Sha256};
use snafu::ResultExt;

use crate::bulletin::{Bulletin, Ligne, Nature, Pas, Rejeu, Rgdu};
use crate::entrees::{
    CategorieEffectif, Cumuls, EntreesBulletin, NatureAbsence, NatureContrat, OrigineArret,
    Regularisation, Statut, TempsTravail,
};
use crate::erreur::{
    DateInstantaneSnafu, EntreeInvalideSnafu, MontantSnafu, NonPrisEnChargeSnafu, RegleSnafu,
    Resultat,
};
use crate::justification::{
    ARRONDI_CATALA, ARRONDI_MOTEUR, EtapeMoteur, Justification, Origine, regle,
};
use crate::nombre::{Nombre, ecrire_date};
use crate::parametres::{Lecteur, Lu, PSC_NATIONAUX, ParametreUtilise, b0, b1, bn, ids};
use crate::protection_sociale::CategoriePrevoyance;

const F_COTISATIONS: &str = "regles/legal/cotisations.catala_fr";
const F_RGDU: &str = "regles/legal/rgdu.catala_fr";
const F_HS: &str = "regles/legal/heures_supplementaires.catala_fr";
const F_NETS: &str = "regles/legal/nets.catala_fr";
const F_PAS: &str = "regles/legal/pas.catala_fr";
const F_MAINTIEN: &str = "regles/syntec/syntec_maintien_maladie.catala_fr";
const F_CONGES: &str = "regles/conges/conges_payes.catala_fr";
const F_PSC: &str = "regles/legal/protection_sociale.catala_fr";

/// IDCC de la convention Syntec : seule convention dont le maintien de salaire est formalisé.
const IDCC_SYNTEC: &str = "1486";

// ---------------------------------------------------------------------------------------------
// Conversions (aucun arrondi implicite : un arrondi est toujours nommé)
// ---------------------------------------------------------------------------------------------

fn vers_catala(m: Montant) -> Money {
    rt::money_of_cents_i64(m.centimes())
}

fn depuis_catala(m: &Money, contexte: &'static str) -> Resultat<Montant> {
    let centimes = m
        .cents()
        .to_i128()
        .ok_or(paie_types::ErreurTypes::DepassementMontant)
        .context(MontantSnafu { contexte })?;
    Montant::depuis_centimes_larges(centimes).context(MontantSnafu { contexte })
}

fn rationnel_i128(r: &BigRational, contexte: &'static str) -> Resultat<(i128, i128)> {
    let n = r.numer().to_i128();
    let d = r.denom().to_i128();
    n.zip(d)
        .ok_or(paie_types::ErreurTypes::DepassementMontant)
        .context(MontantSnafu { contexte })
}

/// Arrondi nommé du moteur : centime le plus proche, demi-centime s'éloignant de zéro, la même
/// convention que `Arrondis.montant_au_taux` de `regles/legal/arrondis.catala_fr` (ADR-0008).
fn arrondi_centime(euros: &BigRational, contexte: &'static str) -> Resultat<Montant> {
    let (n, d) = rationnel_i128(euros, contexte)?;
    Montant::depuis_rationnel_arrondi(n, d, ModeArrondi::PlusProcheDemiHorsZero)
        .context(MontantSnafu { contexte })
}

/// Montant en euros du référentiel, exact au centime (sinon erreur : aucun arrondi silencieux).
fn euros_exacts(euros: &BigRational, contexte: &'static str) -> Resultat<Money> {
    let (n, d) = rationnel_i128(euros, contexte)?;
    let m = Montant::depuis_rationnel_exact(n, d).context(MontantSnafu { contexte })?;
    Ok(vers_catala(m))
}

fn euros(m: Montant) -> BigRational {
    BigRational::new(BigInt::from(m.centimes()), BigInt::from(100))
}

fn date_catala(d: Date) -> Resultat<rt::Date> {
    rt::Date::from_ymd(
        i64::from(d.year()),
        i64::from(u8::from(d.month())),
        i64::from(d.day()),
    )
    .ok_or_else(|| {
        EntreeInvalideSnafu {
            champ: "(date)",
            raison: format!("date hors du calendrier Catala : {d}"),
        }
        .build()
    })
}

// Arithmétique exacte vérifiée : les rationnels ne débordent pas, mais une division par zéro est
// une erreur, jamais une panique.
fn r_err() -> crate::erreur::ErreurCalcul {
    EntreeInvalideSnafu {
        champ: "(calcul)",
        raison: "opération rationnelle impossible (division par zéro)".to_owned(),
    }
    .build()
}

fn r_add(a: &BigRational, b: &BigRational) -> Resultat<BigRational> {
    a.checked_add(b).ok_or_else(r_err)
}

fn r_mul(a: &BigRational, b: &BigRational) -> Resultat<BigRational> {
    a.checked_mul(b).ok_or_else(r_err)
}

fn r_div(a: &BigRational, b: &BigRational) -> Resultat<BigRational> {
    a.checked_div(b).ok_or_else(r_err)
}

fn r_somme<'a>(termes: impl IntoIterator<Item = &'a BigRational>) -> Resultat<BigRational> {
    termes
        .into_iter()
        .try_fold(BigRational::zero(), |acc, t| r_add(&acc, t))
}

fn entier(n: u32) -> rt::Integer {
    BigInt::from(n)
}

fn somme(montants: impl IntoIterator<Item = Montant>, contexte: &'static str) -> Resultat<Montant> {
    Montant::somme(montants).context(MontantSnafu { contexte })
}

fn moins(a: Montant, b: Montant, contexte: &'static str) -> Resultat<Montant> {
    a.soustraire(b).context(MontantSnafu { contexte })
}

fn plus(a: Montant, b: Montant, contexte: &'static str) -> Resultat<Montant> {
    a.ajouter(b).context(MontantSnafu { contexte })
}

fn oppose(a: Montant, contexte: &'static str) -> Resultat<Montant> {
    a.oppose().context(MontantSnafu { contexte })
}

// ---------------------------------------------------------------------------------------------
// Justifications
// ---------------------------------------------------------------------------------------------

fn just_regle(
    fichier: &'static str,
    scope: &'static str,
    variable: &'static str,
    parametres: Vec<ParametreUtilise>,
    arrondi: Option<&'static str>,
) -> Resultat<Justification> {
    let mut parametres = parametres;
    parametres.sort();
    parametres.dedup();
    Ok(Justification {
        origine: Origine::Regle(regle(fichier, scope, variable)?),
        parametres,
        arrondi,
    })
}

fn just_moteur(
    fonction: &'static str,
    methode: &'static str,
    arrondi: Option<&'static str>,
) -> Justification {
    Justification {
        origine: Origine::Moteur(EtapeMoteur { fonction, methode }),
        parametres: Vec::new(),
        arrondi,
    }
}

fn ligne_gain(
    rubrique: impl Into<String>,
    libelle: impl Into<String>,
    base: Option<Montant>,
    gain: Montant,
    justification: Justification,
) -> Ligne {
    Ligne {
        rubrique: rubrique.into(),
        libelle: libelle.into(),
        nature: Nature::Remuneration,
        base,
        taux_salarial: None,
        gain: Some(gain),
        retenue_salariale: None,
        base_patronale: None,
        taux_patronal: None,
        part_patronale: None,
        justification,
    }
}

// ---------------------------------------------------------------------------------------------
// Pipeline
// ---------------------------------------------------------------------------------------------

/// Champs d'application Catala appelés directement par le calcul, notés à chaque appel.
type Appels = std::cell::RefCell<std::collections::BTreeSet<&'static str>>;

/// Nom du champ d'application Catala : celui du type de son résultat dans le code engendré
/// (`paie_regles::nets::Nets` → `Nets`), donc jamais écrit à la main.
fn nom_scope<O>() -> &'static str {
    let complet = std::any::type_name::<O>();
    complet.rsplit("::").next().unwrap_or(complet)
}

/// Appelle un champ d'application engendré, note son nom, et rattache une erreur Catala au
/// champ d'application qui l'a produite.
fn appeler<I, O>(appels: &Appels, f: fn(I) -> rt::Result<O>, entree: I) -> Resultat<O> {
    let scope = nom_scope::<O>();
    appels.borrow_mut().insert(scope);
    f(entree).context(RegleSnafu { scope })
}

/// Version du moteur : version de la crate et empreinte SHA-256 du code engendré des règles.
#[must_use]
pub fn version_moteur() -> String {
    let mut h = Sha256::new();
    for (nom, texte) in paie_regles::SOURCES_ENGENDREES {
        h.update(nom.as_bytes());
        h.update([0]);
        h.update(texte.as_bytes());
        h.update([0]);
    }
    let empreinte: String = h.finalize().iter().map(|o| format!("{o:02x}")).collect();
    format!(
        "paie-moteur {} ; regles sha256:{empreinte}",
        env!("CARGO_PKG_VERSION")
    )
}

/// Empreinte SHA-256 de la forme JSON canonique des entrées.
///
/// # Errors
/// Sérialisation impossible (n'arrive pas pour des entrées valides).
pub fn empreinte_entrees(e: &EntreesBulletin) -> Resultat<String> {
    let json = serde_json::to_vec(e).map_err(|err| {
        EntreeInvalideSnafu {
            champ: "(entrées)",
            raison: format!("sérialisation des entrées : {err}"),
        }
        .build()
    })?;
    Ok(Sha256::digest(&json)
        .iter()
        .map(|o| format!("{o:02x}"))
        .collect())
}

struct Taux<'a> {
    l: Lecteur<'a>,
}

impl Taux<'_> {
    fn n(&self, id: &'static str) -> Resultat<Lu<BigRational>> {
        self.l.nombre(&b0(id))
    }
}

/// Calcule le bulletin.
///
/// # Errors
/// Échec fermé ([`ErreurCalcul`](crate::ErreurCalcul)) : instantané d'une autre date, paramètre
/// absent ou mal typé, situation non prise en charge, entrée incohérente, règle Catala en échec,
/// dépassement de montant.
#[allow(clippy::too_many_lines)]
pub fn calculer(e: &EntreesBulletin, instantane: &Instantane) -> Resultat<Bulletin> {
    if instantane.date_effet() != e.date_fait_generateur {
        return DateInstantaneSnafu {
            attendue: ecrire_date(e.date_fait_generateur),
            recue: ecrire_date(instantane.date_effet()),
        }
        .fail();
    }
    crate::validation::valider(e)?;
    controler(e)?;
    let appels_notes = Appels::default();
    let appels = &appels_notes;
    let l = Lecteur::new(instantane);
    versement_sante(appels, &l, e)?;
    let t = Taux { l };
    let zero = Montant::ZERO;
    let base = e.contrat.salaire_base_mensuel;
    let mut lignes: Vec<Ligne> = Vec::new();

    // 1. Salaire de base.
    lignes.push(ligne_gain(
        "salaire_base",
        "Salaire de base",
        None,
        base,
        just_moteur(
            "calcul::salaire_base",
            "salaire de base mensuel du contrat, pour un mois complet",
            None,
        ),
    ));

    // 2. Absences : méthode des unités réelles.
    let theoriques = e.variables.unites_theoriques_mois.valeur().clone();
    let mut retenues_affectant_smic = zero;
    for (nature, rubrique, libelle) in [
        (
            NatureAbsence::NonRemuneree,
            "absence_non_remuneree",
            "Absence non rémunérée",
        ),
        (
            NatureAbsence::HorsContrat,
            "absence_hors_contrat",
            "Entrée ou sortie en cours de mois",
        ),
        (NatureAbsence::Maladie, "absence_maladie", "Absence maladie"),
    ] {
        let unites = r_somme(
            e.variables
                .absences
                .iter()
                .filter(|a| a.nature == nature)
                .map(|a| a.unites.valeur()),
        )?;
        if unites.is_zero() {
            continue;
        }
        let retenue = arrondi_centime(
            &r_div(&r_mul(&euros(base), &unites)?, &theoriques)?,
            "retenue d'absence",
        )?;
        retenues_affectant_smic = plus(retenues_affectant_smic, retenue, "retenues d'absence")?;
        lignes.push(Ligne {
            taux_salarial: None,
            ..ligne_gain(
                rubrique,
                format!("{libelle} ({} unités)", Nombre(unites).canonique()),
                Some(base),
                oppose(retenue, "retenue d'absence")?,
                just_moteur(
                    "calcul::absences",
                    "salaire de base × unités d'absence ÷ unités du mois complet (méthode des unités réelles : aucune méthode légale imposée, jurisprudence ; recherche préalable sur la valorisation des absences)",
                    Some(ARRONDI_MOTEUR),
                ),
            )
        });
    }

    // 3 et 4. Congés payés.
    let indemnite_conges = |jours: &Nombre,
                            jours_droit: &Nombre,
                            reference: Montant,
                            arrets: Montant,
                            maintien_cp: Montant|
     -> Resultat<(Montant, Vec<ParametreUtilise>)> {
        let fraction = t.n(ids::CONGES_FRACTION)?;
        let prise = t.n(ids::CONGES_PRISE_EN_COMPTE_ARRETS)?;
        let r = appeler(
            appels,
            conges_payes::indemnite_conges,
            conges_payes::IndemniteCongesIn {
                remuneration_reference_in: vers_catala(reference),
                remuneration_arrets_non_professionnels_in: vers_catala(arrets),
                fraction_indemnite_in: fraction.valeur,
                prise_en_compte_arrets_non_professionnels_in: prise.valeur,
                jours_indemnises_in: jours.valeur().clone(),
                jours_droit_in: jours_droit.valeur().clone(),
                jours_fractionnement_in: BigRational::zero(),
                remuneration_maintien_in: vers_catala(maintien_cp),
            },
        )?;
        Ok((
            depuis_catala(&r.indemnite, "indemnité de congés payés")?,
            vec![fraction.cite, prise.cite],
        ))
    };
    if let Some(cp) = &e.variables.conges_pris {
        let (indemnite, params) = indemnite_conges(
            &cp.jours,
            &cp.jours_droit,
            cp.remuneration_reference,
            cp.remuneration_arrets_non_professionnels,
            cp.remuneration_maintien,
        )?;
        lignes.push(ligne_gain(
            "absence_conges_payes",
            format!("Absence congés payés ({} jours)", cp.jours.canonique()),
            None,
            oppose(cp.remuneration_maintien, "absence congés payés")?,
            just_moteur(
                "calcul::conges_payes",
                "retenue égale au salaire qui aurait été perçu pendant le congé (C. trav. L. 3141-24 II), fourni en entrée",
                None,
            ),
        ));
        lignes.push(ligne_gain(
            "indemnite_conges_payes",
            "Indemnité de congés payés",
            None,
            indemnite,
            just_regle(
                F_CONGES,
                "IndemniteConges",
                "indemnite",
                params,
                Some(ARRONDI_CATALA),
            )?,
        ));
    }
    if let Some(ic) = &e.variables.indemnite_compensatrice {
        let (indemnite, params) = indemnite_conges(
            &ic.jours,
            &ic.jours_droit,
            ic.remuneration_reference,
            ic.remuneration_arrets_non_professionnels,
            ic.remuneration_maintien,
        )?;
        lignes.push(ligne_gain(
            "indemnite_compensatrice_conges_payes",
            format!(
                "Indemnité compensatrice de congés payés ({} jours)",
                ic.jours.canonique()
            ),
            None,
            indemnite,
            just_regle(
                F_CONGES,
                "IndemniteConges",
                "indemnite",
                params,
                Some(ARRONDI_CATALA),
            )?,
        ));
    }

    // 5. Heures supplémentaires.
    let mut remuneration_heures = zero;
    let mut total_heures = BigRational::zero();
    for (i, lot) in e.variables.heures_supplementaires.iter().enumerate() {
        let montant = arrondi_centime(
            &r_mul(
                &r_mul(&euros(lot.taux_horaire), lot.heures.valeur())?,
                &r_add(&BigRational::one(), lot.majoration.valeur())?,
            )?,
            "heures supplémentaires",
        )?;
        remuneration_heures = plus(remuneration_heures, montant, "heures supplémentaires")?;
        total_heures = r_add(&total_heures, lot.heures.valeur())?;
        lignes.push(ligne_gain(
            format!("heures_supplementaires_{}", i.saturating_add(1)),
            format!(
                "Heures supplémentaires ({} h majorées de {})",
                lot.heures.canonique(),
                lot.majoration.canonique()
            ),
            Some(lot.taux_horaire),
            montant,
            just_moteur(
                "calcul::heures_supplementaires",
                "taux horaire × heures × (1 + majoration de l'accord ou du contrat) (C. trav. L. 3121-33, L. 3121-36)",
                Some(ARRONDI_MOTEUR),
            ),
        ));
    }

    // 6. Primes.
    for (i, p) in e.variables.primes.iter().enumerate() {
        lignes.push(ligne_gain(
            format!("prime_{}", i.saturating_add(1)),
            p.libelle.clone(),
            None,
            p.montant,
            just_moteur(
                "calcul::primes",
                "prime soumise à cotisations, fournie en entrée",
                None,
            ),
        ));
    }

    // 7. Maintien de salaire.
    let mut complement_maladie = zero;
    // Jours calendaires d'arrêt sans aucune rémunération (réduction du plafond, R. 242-2 I ;
    // BOSS Assiette § 840 à 900) : un maintien même partiel n'en est pas un.
    let mut jours_sans_remuneration = BigInt::zero();
    if let Some(a) = &e.variables.arret_maladie {
        let (loi, syntec, params) = parametres_maintien(&l, e)?;
        let r = appeler(
            appels,
            maintien::maintien_salaire,
            maintien::MaintienSalaireIn {
                categorie_in: match e.contrat.statut {
                    Statut::Etam => syntec_modalites::Categorie::Etam(()),
                    Statut::IngenieurCadre => syntec_modalites::Categorie::IngenieurCadre(()),
                },
                origine_in: match a.origine {
                    OrigineArret::AccidentDuTravailOuMaladieProfessionnelle => {
                        maintien::OrigineArret::AccidentDuTravailOuMaladieProfessionnelle(())
                    }
                    OrigineArret::AccidentDeTrajet => maintien::OrigineArret::AccidentDeTrajet(()),
                    OrigineArret::MaladieOuAccidentNonProfessionnel => {
                        maintien::OrigineArret::MaladieOuAccidentNonProfessionnel(())
                    }
                },
                annees_anciennete_in: entier(e.salarie.anciennete_annees),
                conditions_legales_remplies_in: a.conditions_legales_remplies,
                convention_syntec_applicable_in: e.dossier.idcc.as_deref() == Some(IDCC_SYNTEC),
                parametres_loi_in: loi,
                parametres_syntec_in: syntec,
                jours_arret_periode_in: entier(a.jours_arret_periode),
                jours_meme_arret_anterieurs_in: entier(a.jours_meme_arret_anterieurs),
                jours_indemnises_douze_mois_loi_in: entier(a.jours_indemnises_douze_mois_loi),
                jours_indemnises_douze_mois_convention_in: entier(
                    a.jours_indemnises_douze_mois_convention,
                ),
                salaire_journalier_reference_loi_in: vers_catala(
                    a.salaire_journalier_reference_loi,
                ),
                salaire_journalier_reference_convention_in: vers_catala(
                    a.salaire_journalier_reference_convention,
                ),
                ijss_brutes_jours_indemnises_loi_in: vers_catala(
                    a.ijss_brutes_jours_indemnises_loi,
                ),
                prevoyance_employeur_jours_indemnises_loi_in: vers_catala(
                    a.prevoyance_employeur_jours_indemnises_loi,
                ),
                ijss_brutes_jours_indemnises_convention_in: vers_catala(
                    a.ijss_brutes_jours_indemnises_convention,
                ),
                prevoyance_jours_indemnises_convention_in: vers_catala(
                    a.prevoyance_jours_indemnises_convention,
                ),
                plafond_net_convention_in: vers_catala(a.plafond_net_convention),
                complement_contractuel_in: a.complement_contractuel.map(vers_catala),
                subrogation_in: a.subrogation,
                ijss_nettes_periode_in: vers_catala(a.ijss_nettes_periode),
            },
        )?;
        complement_maladie = depuis_catala(&r.indemnite_complementaire, "maintien de salaire")?;
        let jours_arret = BigInt::from(a.jours_arret_periode);
        let couverts = if complement_maladie == zero {
            BigInt::zero()
        } else {
            match r.source {
                maintien::SourceIndemnite::AucuneIndemnite(()) => BigInt::zero(),
                maintien::SourceIndemnite::Loi(()) => r
                    .jours_loi_premier_taux
                    .checked_add(&r.jours_loi_second_taux)
                    .ok_or_else(r_err)?,
                maintien::SourceIndemnite::Convention(()) => r
                    .jours_convention_taux_plein
                    .checked_add(&r.jours_convention_taux_reduit)
                    .ok_or_else(r_err)?,
                maintien::SourceIndemnite::Contrat(()) => {
                    return NonPrisEnChargeSnafu {
                        quoi: "complément contractuel : jours couverts inconnus, réduction du plafond (R. 242-2 I) impossible",
                    }
                    .fail();
                }
            }
        };
        jours_sans_remuneration = if couverts >= jours_arret {
            BigInt::zero()
        } else {
            jours_arret.checked_sub(&couverts).ok_or_else(r_err)?
        };
        if complement_maladie != zero {
            lignes.push(ligne_gain(
                "maintien_maladie",
                "Indemnité complémentaire maladie",
                None,
                complement_maladie,
                just_regle(
                    F_MAINTIEN,
                    "MaintienSalaire",
                    "indemnite_complementaire",
                    params,
                    Some(ARRONDI_CATALA),
                )?,
            ));
        }
    }

    // 8. Brut.
    let brut = somme(lignes.iter().filter_map(|l| l.gain), "brut")?;
    if brut.centimes() < 0 {
        return EntreeInvalideSnafu {
            champ: "(brut)",
            raison: "salaire brut négatif".to_owned(),
        }
        .fail();
    }
    refuser_mois_sans_remuneration(brut)?;

    // 9. Plafond de la période.
    let pmss = t.n(ids::PMSS)?;
    let duree_legale = t.n(ids::DUREE_LEGALE_MENSUELLE)?;
    let (temps_partiel, proratiser, duree_contractuelle) = match &e.contrat.temps_travail {
        TempsTravail::Heures {
            heures_mensuelles,
            temps_partiel,
            proratiser_plafond,
        } => (
            *temps_partiel,
            *proratiser_plafond,
            heures_mensuelles.valeur().clone(),
        ),
        TempsTravail::ForfaitJours { .. } => (false, false, duree_legale.valeur.clone()),
    };
    let (premier, dernier) = bornes_periode(e)?;
    let plafond_r = appeler(
        appels,
        assiettes::plafond_periode,
        assiettes::PlafondPeriodeIn {
            pmss_in: euros_exacts(&pmss.valeur, "PMSS")?,
            premier_jour_du_mois_in: date_catala(premier)?,
            dernier_jour_du_mois_in: date_catala(dernier)?,
            date_debut_contrat_in: date_catala(e.contrat.date_debut)?,
            date_fin_contrat_in: e.contrat.date_fin.map(date_catala).transpose()?,
            temps_partiel_in: temps_partiel,
            option_proratisation_temps_partiel_in: proratiser,
            duree_contractuelle_mensuelle_in: duree_contractuelle.clone(),
            heures_complementaires_in: if temps_partiel {
                total_heures.clone()
            } else {
                BigRational::zero()
            },
            horaire_collectif_mensuel_in: e
                .etablissement
                .horaire_collectif_mensuel
                .as_ref()
                .map(|h| h.valeur().clone()),
            duree_legale_mensuelle_in: duree_legale.valeur.clone(),
            jours_absence_non_remuneree_in: BigRational::from_integer(jours_sans_remuneration),
        },
    )?;
    let plafond = depuis_catala(&plafond_r.plafond, "plafond de la période")?;

    // 10. Cotisations.
    let p = |id| t.n(id);
    let maladie_e = p(ids::MALADIE_EMPLOYEUR)?;
    let vps = p(ids::VIEILLESSE_PLAFONNEE_SALARIE)?;
    let vpe = p(ids::VIEILLESSE_PLAFONNEE_EMPLOYEUR)?;
    let vds = p(ids::VIEILLESSE_DEPLAFONNEE_SALARIE)?;
    let vde = p(ids::VIEILLESSE_DEPLAFONNEE_EMPLOYEUR)?;
    let af = p(ids::ALLOCATIONS_FAMILIALES_EMPLOYEUR)?;
    let at = p(ids::AT_MP_TAUX)?;
    let csa = p(ids::CSA_EMPLOYEUR)?;
    let effectif = e.dossier.categorie_effectif.cle();
    let fnal = l.nombre(&b1(ids::FNAL_EMPLOYEUR, "categorie_effectif", effectif))?;
    let chom = p(ids::CHOMAGE_EMPLOYEUR)?;
    let ags = p(ids::AGS_EMPLOYEUR)?;
    let dial = p(ids::DIALOGUE_SOCIAL)?;
    let vm = l.nombre(&b1(
        ids::VERSEMENT_MOBILITE,
        "commune",
        &e.etablissement.commune,
    ))?;
    let t1s = p(ids::AA_T1_SALARIE)?;
    let t1e = p(ids::AA_T1_EMPLOYEUR)?;
    let t2s = p(ids::AA_T2_SALARIE)?;
    let t2e = p(ids::AA_T2_EMPLOYEUR)?;
    let c1s = p(ids::AA_CEG_T1_SALARIE)?;
    let c1e = p(ids::AA_CEG_T1_EMPLOYEUR)?;
    let c2s = p(ids::AA_CEG_T2_SALARIE)?;
    let c2e = p(ids::AA_CEG_T2_EMPLOYEUR)?;
    let cets = p(ids::AA_CET_SALARIE)?;
    let cete = p(ids::AA_CET_EMPLOYEUR)?;
    let apecs = p(ids::APEC_SALARIE)?;
    let apece = p(ids::APEC_EMPLOYEUR)?;
    let csgd = p(ids::CSG_DEDUCTIBLE)?;
    let csgn = p(ids::CSG_NON_DEDUCTIBLE)?;
    let crds = p(ids::CRDS)?;
    let csg_ab = p(ids::CSG_ABATTEMENT)?;
    let csg_ab_lim = p(ids::CSG_ABATTEMENT_LIMITE_PASS)?;
    let lim_chom = p(ids::PLAFOND_CHOMAGE_AGS)?;
    let lim_apec = p(ids::APEC_LIMITE_PASS)?;
    let lim_t1 = p(ids::AA_T1_LIMITE_PASS)?;
    let lim_t2 = p(ids::AA_T2_LIMITE_PASS)?;
    let taux = cotisations::TauxCotisations {
        maladie_employeur: maladie_e.valeur.clone(),
        vieillesse_plafonnee_salarie: vps.valeur.clone(),
        vieillesse_plafonnee_employeur: vpe.valeur.clone(),
        vieillesse_deplafonnee_salarie: vds.valeur.clone(),
        vieillesse_deplafonnee_employeur: vde.valeur.clone(),
        allocations_familiales_employeur: af.valeur.clone(),
        at_mp_taux: at.valeur.clone(),
        csa_employeur: csa.valeur.clone(),
        fnal_employeur: fnal.valeur.clone(),
        chomage_employeur: chom.valeur.clone(),
        ags_employeur: ags.valeur.clone(),
        contribution_dialogue_social: dial.valeur.clone(),
        versement_mobilite_taux: vm.valeur.clone(),
        aa_t1_salarie: t1s.valeur.clone(),
        aa_t1_employeur: t1e.valeur.clone(),
        aa_t2_salarie: t2s.valeur.clone(),
        aa_t2_employeur: t2e.valeur.clone(),
        aa_ceg_t1_salarie: c1s.valeur.clone(),
        aa_ceg_t1_employeur: c1e.valeur.clone(),
        aa_ceg_t2_salarie: c2s.valeur.clone(),
        aa_ceg_t2_employeur: c2e.valeur.clone(),
        aa_cet_salarie: cets.valeur.clone(),
        aa_cet_employeur: cete.valeur.clone(),
        apec_salarie: apecs.valeur.clone(),
        apec_employeur: apece.valeur.clone(),
        csg_deductible: csgd.valeur.clone(),
        csg_non_deductible: csgn.valeur.clone(),
        crds: crds.valeur.clone(),
        csg_abattement: csg_ab.valeur.clone(),
        csg_abattement_limite_pass: csg_ab_lim.valeur.clone(),
        plafond_chomage_ags_multiple_pass: lim_chom.valeur.clone(),
        apec_limite_plafonds: lim_apec.valeur.clone(),
        aa_t1_limite_pass: lim_t1.valeur.clone(),
        aa_t2_limite_pass: lim_t2.valeur.clone(),
    };
    let c = &e.cumuls;
    let entree_cotisations = cotisations::CotisationsLegalesIn {
        remuneration_brute_in: vers_catala(brut),
        plafond_periode_in: vers_catala(plafond),
        cumuls_anterieurs_in: cotisations::CumulsAnnuels {
            remuneration: vers_catala(c.remuneration),
            plafond: vers_catala(c.plafond),
            tranche_1: vers_catala(c.tranche_1),
            tranche_2: vers_catala(c.tranche_2),
            chomage: vers_catala(c.chomage),
            apec: vers_catala(c.apec),
            cet: vers_catala(c.cet),
            revenus_csg: vers_catala(c.revenus_csg),
            csg_dans_la_limite: vers_catala(c.csg_dans_la_limite),
        },
        taux_in: taux,
        categorie_effectif_in: match e.dossier.categorie_effectif {
            CategorieEffectif::MoinsDe50 => cotisations::CategorieEffectif::MoinsDe50(()),
            CategorieEffectif::CinquanteEtPlus => {
                cotisations::CategorieEffectif::CinquanteEtPlus(())
            }
        },
        cadre_in: e.contrat.statut == Statut::IngenieurCadre,
        assujetti_assurance_chomage_in: e.contrat.assujetti_assurance_chomage,
        assujetti_versement_mobilite_in: e.etablissement.assujetti_versement_mobilite,
        // Apprentis refusés (étape 0) : l'exception apprenti ne s'applique pas, ce montant n'est
        // pas lu par la règle.
        apprenti_in: false,
        plafond_exoneration_apprenti_in: vers_catala(zero),
        // Premier passage : sans les contributions patronales de protection sociale
        // complémentaire, qui dépendent des tranches calculées ici.
        elements_csg_sans_reduction_in: vers_catala(zero),
    };
    let cot_salaire = appeler(
        appels,
        cotisations::cotisations_legales,
        entree_cotisations.clone(),
    )?;

    // 10 bis. Protection sociale complémentaire : contrats du dossier, planchers et limites.
    let psc = protection_sociale(appels, &l, e, brut, plafond, &cot_salaire)?;
    // Second passage : les contributions patronales de prévoyance et de santé entrent dans
    // l'assiette de la CSG et de la CRDS sans la réduction pour frais professionnels (CSS
    // L. 136-1-1 I, L. 136-2 I 1°, L. 242-1 II 4°). Les tranches et les cotisations ne changent
    // pas : seule l'assiette de la CSG en dépend.
    let cot = appeler(
        appels,
        cotisations::cotisations_legales,
        cotisations::CotisationsLegalesIn {
            elements_csg_sans_reduction_in: vers_catala(psc.total_patronal),
            ..entree_cotisations
        },
    )?;
    let pmss_c = pmss.cite.clone();
    // Le PMSS n'est cité que pour les lignes dont l'assiette est plafonnée (tranches, quatre
    // plafonds, FNAL de moins de 50 salariés).
    let plafonnee = |v: &[&Lu<BigRational>]| -> Vec<ParametreUtilise> {
        let mut out: Vec<ParametreUtilise> = v.iter().map(|x| x.cite.clone()).collect();
        out.push(pmss_c.clone());
        out
    };
    let cites = |v: &[&Lu<BigRational>]| -> Vec<ParametreUtilise> {
        v.iter().map(|x| x.cite.clone()).collect()
    };
    let lignes_cot: [(
        &str,
        &str,
        &cotisations::LigneCotisation,
        Vec<ParametreUtilise>,
    ); 17] = [
        (
            "maladie",
            "Sécurité sociale maladie, maternité, invalidité, décès",
            &cot.maladie,
            cites(&[&maladie_e]),
        ),
        (
            "vieillesse_plafonnee",
            "Sécurité sociale vieillesse plafonnée",
            &cot.vieillesse_plafonnee,
            plafonnee(&[&vps, &vpe]),
        ),
        (
            "vieillesse_deplafonnee",
            "Sécurité sociale vieillesse déplafonnée",
            &cot.vieillesse_deplafonnee,
            cites(&[&vds, &vde]),
        ),
        (
            "allocations_familiales",
            "Allocations familiales",
            &cot.allocations_familiales,
            cites(&[&af]),
        ),
        (
            "accidents_du_travail",
            "Accidents du travail et maladies professionnelles",
            &cot.accidents_du_travail,
            cites(&[&at]),
        ),
        (
            "csa",
            "Contribution solidarité autonomie",
            &cot.csa,
            cites(&[&csa]),
        ),
        (
            "fnal",
            "FNAL",
            &cot.fnal,
            if e.dossier.categorie_effectif == CategorieEffectif::MoinsDe50 {
                plafonnee(&[&fnal])
            } else {
                cites(&[&fnal])
            },
        ),
        (
            "chomage",
            "Assurance chômage",
            &cot.chomage,
            plafonnee(&[&chom, &lim_chom]),
        ),
        ("ags", "AGS", &cot.ags, plafonnee(&[&ags, &lim_chom])),
        (
            "dialogue_social",
            "Contribution au dialogue social",
            &cot.dialogue_social,
            cites(&[&dial]),
        ),
        (
            "versement_mobilite",
            "Versement mobilité",
            &cot.versement_mobilite,
            cites(&[&vm]),
        ),
        (
            "retraite_t1",
            "Retraite complémentaire tranche 1",
            &cot.retraite_t1,
            plafonnee(&[&t1s, &t1e, &lim_t1]),
        ),
        (
            "retraite_t2",
            "Retraite complémentaire tranche 2",
            &cot.retraite_t2,
            plafonnee(&[&t2s, &t2e, &lim_t1, &lim_t2]),
        ),
        (
            "ceg_t1",
            "Contribution d'équilibre général tranche 1",
            &cot.ceg_t1,
            plafonnee(&[&c1s, &c1e, &lim_t1]),
        ),
        (
            "ceg_t2",
            "Contribution d'équilibre général tranche 2",
            &cot.ceg_t2,
            plafonnee(&[&c2s, &c2e, &lim_t1, &lim_t2]),
        ),
        (
            "cet",
            "Contribution d'équilibre technique",
            &cot.cet,
            plafonnee(&[&cets, &cete, &lim_t1, &lim_t2]),
        ),
        (
            "apec",
            "APEC",
            &cot.apec,
            plafonnee(&[&apecs, &apece, &lim_apec]),
        ),
    ];
    for (rubrique, libelle, lc, params) in lignes_cot {
        let assiette_s = depuis_catala(&lc.assiette_salariale, "assiette salariale")?;
        let montant_s = depuis_catala(&lc.montant_salarial, "cotisation salariale")?;
        let assiette_p = depuis_catala(&lc.assiette_patronale, "assiette patronale")?;
        let montant_p = depuis_catala(&lc.montant_patronal, "cotisation patronale")?;
        if [assiette_s, montant_s, assiette_p, montant_p]
            .iter()
            .all(|m| *m == zero)
        {
            continue;
        }
        let salariale = !lc.taux_salarial.is_zero();
        let patronale = !lc.taux_patronal.is_zero();
        lignes.push(Ligne {
            rubrique: rubrique.to_owned(),
            libelle: libelle.to_owned(),
            nature: Nature::Cotisation,
            base: salariale.then_some(assiette_s),
            taux_salarial: salariale.then(|| Nombre(lc.taux_salarial.clone())),
            gain: None,
            retenue_salariale: salariale.then_some(montant_s),
            base_patronale: patronale.then_some(assiette_p),
            taux_patronal: patronale.then(|| Nombre(lc.taux_patronal.clone())),
            part_patronale: patronale.then_some(montant_p),
            justification: just_regle(
                F_COTISATIONS,
                "CotisationsLegales",
                variable_cotisation(rubrique),
                params,
                Some(ARRONDI_CATALA),
            )?,
        });
    }
    let assiette_csg = depuis_catala(&cot.assiette_csg_crds, "assiette CSG")?;
    for (rubrique, libelle, montant, lu) in [
        (
            "csg_deductible",
            "CSG déductible de l'impôt sur le revenu",
            &cot.csg_deductible,
            &csgd,
        ),
        (
            "csg_non_deductible",
            "CSG non déductible de l'impôt sur le revenu",
            &cot.csg_non_deductible,
            &csgn,
        ),
        (
            "crds",
            "CRDS non déductible de l'impôt sur le revenu",
            &cot.crds,
            &crds,
        ),
    ] {
        let m = depuis_catala(montant, "CSG et CRDS")?;
        if m == zero && assiette_csg == zero {
            continue;
        }
        lignes.push(Ligne {
            rubrique: rubrique.to_owned(),
            libelle: libelle.to_owned(),
            nature: Nature::Cotisation,
            base: Some(assiette_csg),
            taux_salarial: Some(Nombre(lu.valeur.clone())),
            gain: None,
            retenue_salariale: Some(m),
            base_patronale: None,
            taux_patronal: None,
            part_patronale: None,
            justification: just_regle(
                F_COTISATIONS,
                "CotisationsLegales",
                variable_cotisation(rubrique),
                vec![
                    lu.cite.clone(),
                    csg_ab.cite.clone(),
                    csg_ab_lim.cite.clone(),
                    pmss.cite.clone(),
                ],
                Some(ARRONDI_CATALA),
            )?,
        });
    }
    lignes.extend(psc.lignes.iter().cloned());
    let csg_ded = depuis_catala(&cot.csg_deductible, "CSG déductible")?;
    // CSG déductible sur le seul salaire (premier passage) : celle qu'on proratise au titre des
    // heures supplémentaires ; la CSG sur les contributions patronales de protection sociale
    // complémentaire ne porte pas sur les heures.
    let csg_ded_salaire = depuis_catala(&cot_salaire.csg_deductible, "CSG déductible")?;
    let csg_non_ded = depuis_catala(&cot.csg_non_deductible, "CSG non déductible")?;
    let crds_m = depuis_catala(&cot.crds, "CRDS")?;
    let total_cot_sal = depuis_catala(&cot.total_cotisations_salariales, "cotisations salariales")?;
    let total_cot_pat = depuis_catala(&cot.total_cotisations_patronales, "cotisations patronales")?;

    // 11. RGDU.
    let tmin = t.n(ids::RGDU_TMIN)?;
    let tdelta = l.nombre(&b1(ids::RGDU_TDELTA, "categorie_effectif", effectif))?;
    let rp = t.n(ids::RGDU_P)?;
    let seuil = t.n(ids::RGDU_SEUIL_SORTIE)?;
    let smic_h = t.n(ids::RGDU_SMIC_REFERENCE_HORAIRE)?;
    let heures_an = t.n(ids::RGDU_HEURES_ANNUELLES)?;
    let jours_ref = t.n(ids::RGDU_FORFAIT_JOURS_REFERENCE)?;
    let at_max = t.n(ids::RGDU_AT_MP_MAX)?;
    let part_rc = t.n(ids::RGDU_PART_RC)?;
    let (forfait, jours_forfait, heures_contrat) = match &e.contrat.temps_travail {
        TempsTravail::ForfaitJours { jours_annuels } => (
            true,
            jours_annuels.valeur().clone(),
            duree_legale.valeur.clone(),
        ),
        TempsTravail::Heures {
            heures_mensuelles, ..
        } => (
            false,
            jours_ref.valeur.clone(),
            heures_mensuelles.valeur().clone(),
        ),
    };
    let affectee_due = plus(
        moins(base, retenues_affectant_smic, "rémunération affectée")?,
        complement_maladie,
        "rémunération affectée",
    )?;
    let smic_r = appeler(
        appels,
        rgdu::smic_reference_mois,
        rgdu::SmicReferenceMoisIn {
            rgdu_smic_reference_horaire_in: euros_exacts(&smic_h.valeur, "SMIC de référence")?,
            minimum_branche_horaire_in: None,
            rgdu_heures_annuelles_reference_in: heures_an.valeur.clone(),
            heures_contractuelles_mensuelles_in: heures_contrat,
            forfait_jours_in: forfait,
            jours_forfait_annuel_in: jours_forfait,
            jours_forfait_reference_in: jours_ref.valeur.clone(),
            heures_supplementaires_et_complementaires_in: total_heures.clone(),
            remuneration_affectee_due_in: vers_catala(affectee_due),
            remuneration_affectee_si_present_in: vers_catala(base),
        },
    )?;
    let smic_mois = depuis_catala(&smic_r.smic_mois, "SMIC de référence du mois")?;
    // Somme des taux du périmètre (D. 241-7 III et VI A) : règle `TauxRgdu`. Le chômage n'y entre
    // que pour un salarié assujetti ; hors assujettissement la RGDU n'est pas due (RgduMois).
    let taux_rgdu = appeler(
        appels,
        rgdu::taux_rgdu,
        rgdu::TauxRgduIn {
            maladie_employeur_in: maladie_e.valeur.clone(),
            vieillesse_plafonnee_employeur_in: vpe.valeur.clone(),
            vieillesse_deplafonnee_employeur_in: vde.valeur.clone(),
            allocations_familiales_employeur_in: af.valeur.clone(),
            fnal_employeur_in: fnal.valeur.clone(),
            csa_employeur_in: csa.valeur.clone(),
            chomage_employeur_in: chom.valeur.clone(),
            at_mp_taux_in: at.valeur.clone(),
            rgdu_at_mp_taux_imputable_max_in: at_max.valeur.clone(),
            rgdu_part_retraite_complementaire_imputable_in: part_rc.valeur.clone(),
            rgdu_tmin_in: tmin.valeur.clone(),
            rgdu_tdelta_in: tdelta.valeur.clone(),
        },
    )?;
    let somme_eff = taux_rgdu.somme_taux_effectifs.clone();
    let dernier_mois = e.periode.mois() == 12
        || e.contrat
            .date_fin
            .is_some_and(|f| f >= premier && f <= dernier);
    let rg = appeler(
        appels,
        rgdu::rgdu_mois,
        rgdu::RgduMoisIn {
            eligible_in: e.contrat.assujetti_assurance_chomage,
            mode_in: match e.dossier.regularisation_rgdu {
                Regularisation::Progressive => rgdu::ModeRegularisation::Progressive(()),
                Regularisation::Annuelle => rgdu::ModeRegularisation::Annuelle(()),
            },
            dernier_mois_in: dernier_mois,
            rgdu_tmin_in: tmin.valeur.clone(),
            rgdu_tdelta_in: tdelta.valeur.clone(),
            rgdu_p_in: rp.valeur.clone(),
            rgdu_seuil_sortie_multiple_smic_in: seuil.valeur.clone(),
            somme_taux_effectifs_in: somme_eff.clone(),
            remuneration_mois_in: vers_catala(brut),
            smic_mois_in: smic_r.smic_mois.clone(),
            cumul_remuneration_anterieure_in: vers_catala(c.remuneration),
            cumul_smic_anterieur_in: vers_catala(c.smic_rgdu),
            cumul_reduction_anterieure_in: vers_catala(c.reduction_rgdu),
        },
    )?;
    let reduction = depuis_catala(&rg.reduction_mois, "RGDU")?;
    let vent = appeler(
        appels,
        rgdu::ventilation_rgdu,
        rgdu::VentilationRgduIn {
            reduction_in: rg.reduction_mois.clone(),
            valeur_maximale_coefficient_in: taux_rgdu.valeur_maximale_coefficient.clone(),
            somme_taux_urssaf_in: taux_rgdu.somme_taux_urssaf.clone(),
        },
    )?;
    let part_urssaf = depuis_catala(&vent.part_urssaf, "RGDU Urssaf")?;
    let part_rc_m = depuis_catala(&vent.part_retraite_complementaire, "RGDU retraite")?;
    let params_rgdu: Vec<ParametreUtilise> = [
        &tmin, &tdelta, &rp, &seuil, &smic_h, &heures_an, &jours_ref, &at_max, &part_rc,
        &maladie_e, &vpe, &vde, &af, &fnal, &csa, &at, &t1e, &c1e, &chom,
    ]
    .iter()
    .map(|x| x.cite.clone())
    .collect();
    if reduction != zero {
        for (rubrique, libelle, montant, variable) in [
            (
                "rgdu_urssaf",
                "Réduction générale des cotisations (Urssaf)",
                part_urssaf,
                "part_urssaf",
            ),
            (
                "rgdu_retraite_complementaire",
                "Réduction générale des cotisations (retraite complémentaire)",
                part_rc_m,
                "part_retraite_complementaire",
            ),
        ] {
            if montant == zero {
                continue;
            }
            let justification = just_regle(
                F_RGDU,
                "VentilationRgdu",
                variable,
                params_rgdu.clone(),
                Some(if variable == "part_urssaf" {
                    ARRONDI_CATALA
                } else {
                    "aucun : différence exacte entre la réduction du mois et la part Urssaf"
                }),
            )?;
            lignes.push(Ligne {
                rubrique: rubrique.to_owned(),
                libelle: libelle.to_owned(),
                nature: Nature::Allegement,
                base: None,
                taux_salarial: None,
                gain: None,
                retenue_salariale: None,
                base_patronale: Some(brut),
                taux_patronal: Some(Nombre(rg.coefficient.clone())),
                part_patronale: Some(oppose(montant, "RGDU")?),
                justification,
            });
        }
    }

    // 12. Heures supplémentaires : réduction, déduction, exonération.
    let hs_taux_max = t.n(ids::HS_REDUCTION_TAUX_MAX)?;
    let hs_plafond_ir = t.n(ids::HS_EXONERATION_IR_PLAFOND)?;
    let hs_deduction = l.nombre(&b1(
        ids::HS_DEDUCTION_PATRONALE,
        "categorie_effectif",
        e.dossier.categorie_effectif_heures_supplementaires.cle(),
    ))?;
    let (mut reduction_hs, mut deduction_hs, mut exonere_hs) = (zero, zero, zero);
    if !e.variables.heures_supplementaires.is_empty() {
        let lots = rt::array(
            e.variables
                .heures_supplementaires
                .iter()
                .map(|lot| heures_supplementaires::LotHeures {
                    heures: lot.heures.valeur().clone(),
                    taux_horaire: vers_catala(lot.taux_horaire),
                    majoration_appliquee: lot.majoration.valeur().clone(),
                    majoration_limite: lot.majoration_limite.valeur().clone(),
                })
                .collect(),
        );
        let somme_vieillesse = r_somme([&vps.valeur, &vds.valeur, &t1s.valeur, &c1s.valeur])?;
        let m = |x: &Money| depuis_catala(x, "cotisations vieillesse");
        let vieillesse_totale = somme(
            [
                m(&cot.vieillesse_plafonnee.montant_salarial)?,
                m(&cot.vieillesse_deplafonnee.montant_salarial)?,
                m(&cot.retraite_t1.montant_salarial)?,
                m(&cot.retraite_t2.montant_salarial)?,
                m(&cot.ceg_t1.montant_salarial)?,
                m(&cot.ceg_t2.montant_salarial)?,
                m(&cot.cet.montant_salarial)?,
            ],
            "cotisations vieillesse",
        )?;
        let vieillesse_legale = somme(
            [
                m(&cot.vieillesse_plafonnee.montant_salarial)?,
                m(&cot.vieillesse_deplafonnee.montant_salarial)?,
            ],
            "cotisations vieillesse",
        )?;
        let dues_heures = arrondi_centime(
            &r_mul(&euros(remuneration_heures), &somme_vieillesse)?,
            "cotisations au titre des heures",
        )?;
        let red = appeler(
            appels,
            heures_supplementaires::reduction_salariale,
            heures_supplementaires::ReductionSalarialeIn {
                lots_in: lots,
                vieillesse_plafonnee_salarie_in: vps.valeur.clone(),
                vieillesse_deplafonnee_salarie_in: vds.valeur.clone(),
                aa_t1_salarie_in: t1s.valeur.clone(),
                aa_ceg_t1_salarie_in: c1s.valeur.clone(),
                remuneration_totale_in: vers_catala(brut),
                plafond_periode_in: vers_catala(plafond),
                cotisations_vieillesse_salariales_totales_in: vers_catala(vieillesse_totale),
                hs_reduction_salariale_taux_max_in: hs_taux_max.valeur.clone(),
                cotisations_dues_au_titre_des_heures_in: vers_catala(dues_heures),
                cotisations_vieillesse_legales_dues_in: vers_catala(vieillesse_legale),
            },
        )?;
        reduction_hs = depuis_catala(&red.reduction, "réduction salariale HS")?;
        let eligible = depuis_catala(&red.remuneration_eligible, "rémunération éligible HS")?;
        let urssaf_patronal = somme(
            [
                &cot.maladie,
                &cot.vieillesse_plafonnee,
                &cot.vieillesse_deplafonnee,
                &cot.allocations_familiales,
                &cot.accidents_du_travail,
                &cot.csa,
                &cot.fnal,
                &cot.chomage,
                &cot.ags,
                &cot.dialogue_social,
                &cot.versement_mobilite,
            ]
            .iter()
            .map(|x| depuis_catala(&x.montant_patronal, "sommes dues à l'Urssaf"))
            .collect::<Resultat<Vec<_>>>()?,
            "sommes dues à l'Urssaf",
        )?;
        let ded = appeler(
            appels,
            heures_supplementaires::deduction_patronale,
            heures_supplementaires::DeductionPatronaleIn {
                // L. 241-18 I et L. 241-18-1 I : heures supplémentaires (1° à 3° du I de L. 241-17),
                // pas les heures complémentaires (BOSS HS § 570), et salariés du champ de la RGDU
                // (II de L. 241-13).
                eligible_in: !temps_partiel && e.contrat.assujetti_assurance_chomage,
                heures_in: total_heures.clone(),
                hs_deduction_forfaitaire_patronale_in: euros_exacts(
                    &hs_deduction.valeur,
                    "déduction forfaitaire HS",
                )?,
                sommes_dues_urssaf_in: vers_catala(moins(
                    urssaf_patronal,
                    part_urssaf,
                    "sommes dues à l'Urssaf",
                )?),
            },
        )?;
        deduction_hs = depuis_catala(&ded.deduction, "déduction patronale HS")?;
        let prorata = |x: Montant| -> Resultat<Montant> {
            if brut == zero {
                return Ok(zero);
            }
            arrondi_centime(
                &r_div(&r_mul(&euros(x), &euros(eligible))?, &euros(brut))?,
                "prorata des heures",
            )
        };
        let exo = appeler(
            appels,
            heures_supplementaires::exoneration_impot,
            heures_supplementaires::ExonerationImpotIn {
                remuneration_eligible_in: red.remuneration_eligible.clone(),
                // Arrêté du 25/02/2016, art. 1er IV : le montant net des heures exonérées est leur
                // brut réduit de la seule CSG déductible ; les cotisations au titre des heures sont
                // celles que la réduction compense.
                cotisations_salariales_deductibles_au_titre_des_heures_in: red.reduction.clone(),
                reduction_salariale_in: red.reduction.clone(),
                csg_deductible_au_titre_des_heures_in: vers_catala(prorata(csg_ded_salaire)?),
                hs_exoneration_ir_plafond_in: euros_exacts(
                    &hs_plafond_ir.valeur,
                    "plafond d'exonération HS",
                )?,
                cumul_exonere_anterieur_in: vers_catala(c.heures_supplementaires_exonerees),
            },
        )?;
        exonere_hs = depuis_catala(&exo.montant_exonere, "exonération d'impôt HS")?;
        let params_red = vec![
            hs_taux_max.cite.clone(),
            vps.cite.clone(),
            vds.cite.clone(),
            t1s.cite.clone(),
            c1s.cite.clone(),
        ];
        if reduction_hs != zero {
            lignes.push(Ligne {
                rubrique: "reduction_salariale_heures_supplementaires".to_owned(),
                libelle: "Réduction de cotisations salariales sur heures supplémentaires"
                    .to_owned(),
                nature: Nature::Allegement,
                base: Some(eligible),
                taux_salarial: None,
                gain: None,
                retenue_salariale: Some(oppose(reduction_hs, "réduction HS")?),
                base_patronale: None,
                taux_patronal: None,
                part_patronale: None,
                justification: just_regle(
                    F_HS,
                    "ReductionSalariale",
                    "reduction",
                    params_red,
                    Some(ARRONDI_CATALA),
                )?,
            });
        }
        if deduction_hs != zero {
            lignes.push(Ligne {
                rubrique: "deduction_patronale_heures_supplementaires".to_owned(),
                libelle: "Déduction forfaitaire patronale sur heures supplémentaires".to_owned(),
                nature: Nature::Allegement,
                base: None,
                taux_salarial: None,
                gain: None,
                retenue_salariale: None,
                base_patronale: None,
                taux_patronal: None,
                part_patronale: Some(oppose(deduction_hs, "déduction HS")?),
                justification: just_regle(
                    F_HS,
                    "DeductionPatronale",
                    "deduction",
                    vec![hs_deduction.cite.clone()],
                    Some(ARRONDI_CATALA),
                )?,
            });
        }
    }

    // 13 à 15. Nets et PAS. Les cotisations salariales de prévoyance et de santé sont dues au
    // titre de garanties collectives obligatoires (L. 911-1 CSS) et déductibles du revenu
    // imposable (CGI 83 1° quater, dans la limite contrôlée par `ProtectionSocialeComplementaire`).
    let cotisations_salariales = plus(total_cot_sal, psc.total_salarial, "cotisations salariales")?;
    let nets_avec = |prelevement: Montant| {
        appeler(
            appels,
            nets::nets,
            nets::NetsIn {
                remuneration_brute_in: vers_catala(brut),
                cotisations_salariales_in: vers_catala(cotisations_salariales),
                cotisations_salariales_facultatives_in: vers_catala(zero),
                cotisations_salariales_non_deductibles_in: vers_catala(zero),
                reduction_salariale_heures_supplementaires_in: vers_catala(reduction_hs),
                csg_deductible_in: vers_catala(csg_ded),
                csg_non_deductible_in: vers_catala(csg_non_ded),
                crds_in: vers_catala(crds_m),
                sommes_brutes_hors_remuneration_in: vers_catala(psc.total_patronal),
                part_patronale_frais_de_sante_in: vers_catala(psc.part_patronale_sante),
                heures_supplementaires_exonerees_impot_in: vers_catala(exonere_hs),
                salaire_apprenti_exonere_impot_in: vers_catala(zero),
                prelevement_a_la_source_in: vers_catala(prelevement),
                versements_non_soumis_in: vers_catala(e.variables.versements_non_soumis),
                autres_retenues_in: vers_catala(e.variables.autres_retenues),
            },
        )
    };
    let avant_pas = nets_avec(zero)?;
    let grille = l.bareme(&b1(
        ids::PAS_GRILLE,
        "territoire",
        &e.etablissement.territoire,
    ))?;
    let abattement = t.n(ids::PAS_ABATTEMENT_CONTRATS_COURTS)?;
    let tranches = grille
        .valeur
        .iter()
        .map(|tr| {
            Ok(pas::TranchePas {
                borne_inf: euros_exacts(&tr.borne_inf, "borne de la grille PAS")?,
                borne_sup: tr
                    .borne_sup
                    .as_ref()
                    .map(|b| euros_exacts(b, "borne de la grille PAS"))
                    .transpose()?,
                taux: tr.valeur.clone(),
            })
        })
        .collect::<Resultat<Vec<_>>>()?;
    let pas_r = appeler(
        appels,
        pas::prelevement_source,
        pas::PrelevementSourceIn {
            assiette_in: avant_pas.net_imposable.clone(),
            taux_personnalise_in: e.salarie.taux_pas.as_ref().map(|t| t.valeur().clone()),
            option_taux_non_personnalise_in: e.salarie.option_taux_non_personnalise,
            pas_taux_non_personnalise_in: rt::array(tranches),
            coefficient_periode_in: BigRational::one(),
            contrat_court_premiers_mois_in: e.contrat.contrat_court_premiers_mois,
            pas_abattement_contrats_courts_in: euros_exacts(
                &abattement.valeur,
                "abattement contrats courts",
            )?,
        },
    )?;
    let pas_montant = depuis_catala(&pas_r.montant, "PAS")?;
    let n = nets_avec(pas_montant)?;

    // 16. Totaux et cumuls.
    let net_imposable = depuis_catala(&n.net_imposable, "net imposable")?;
    let total_retenues = depuis_catala(&n.total_retenues_sociales, "retenues")?;
    let total_patronal = moins(
        somme(
            [total_cot_pat, psc.total_patronal, psc.forfait_social],
            "parts patronales",
        )?,
        somme([part_urssaf, part_rc_m, deduction_hs], "allègements")?,
        "parts patronales",
    )?;
    let post = &cot.cumuls_posterieurs;
    let cumuls = Cumuls {
        remuneration: depuis_catala(&post.remuneration, "cumul")?,
        plafond: depuis_catala(&post.plafond, "cumul")?,
        tranche_1: depuis_catala(&post.tranche_1, "cumul")?,
        tranche_2: depuis_catala(&post.tranche_2, "cumul")?,
        chomage: depuis_catala(&post.chomage, "cumul")?,
        apec: depuis_catala(&post.apec, "cumul")?,
        cet: depuis_catala(&post.cet, "cumul")?,
        revenus_csg: depuis_catala(&post.revenus_csg, "cumul")?,
        csg_dans_la_limite: depuis_catala(&post.csg_dans_la_limite, "cumul")?,
        smic_rgdu: plus(c.smic_rgdu, smic_mois, "cumul")?,
        reduction_rgdu: plus(c.reduction_rgdu, reduction, "cumul")?,
        heures_supplementaires_exonerees: plus(
            c.heures_supplementaires_exonerees,
            exonere_hs,
            "cumul",
        )?,
        net_imposable: plus(c.net_imposable, net_imposable, "cumul")?,
        prelevement_source: plus(c.prelevement_source, pas_montant, "cumul")?,
    };
    let non_validees = l.non_validees();
    let directs: Vec<&str> = appels_notes.borrow().iter().copied().collect();
    let regles_utilisees = crate::statut_regles::fermeture(&directs);
    let mut motifs = crate::statut_regles::motifs_regles_non_validees(&regles_utilisees);
    motifs.extend(
        crate::statut_regles::PERIMETRE_INCOMPLET
            .iter()
            .map(|m| (*m).to_owned()),
    );
    if !non_validees.is_empty() {
        motifs.push(format!(
            "{} valeur(s) du référentiel non validée(s) (ADR-0007)",
            non_validees.len()
        ));
    }
    Ok(Bulletin {
        periode: e.periode,
        lignes,
        brut,
        plafond_periode: plafond,
        total_retenues_salariales: total_retenues,
        total_part_patronale: total_patronal,
        cout_employeur: plus(brut, total_patronal, "coût employeur")?,
        net_a_payer_avant_impot: depuis_catala(&n.net_a_payer_avant_impot, "net avant impôt")?,
        montant_net_social: depuis_catala(&n.montant_net_social, "net social")?,
        net_imposable,
        pas: Pas {
            type_taux: match pas_r.type_taux {
                pas::TypeTaux::Personnalise(()) => "personnalise",
                pas::TypeTaux::NonPersonnalise(()) => "non_personnalise",
            },
            taux: Nombre(pas_r.taux.clone()),
            base: depuis_catala(&pas_r.base, "base PAS")?,
            montant: pas_montant,
            justification: just_regle(
                F_PAS,
                "PrelevementSource",
                "montant",
                vec![grille.cite.clone(), abattement.cite.clone()],
                Some(ARRONDI_CATALA),
            )?,
        },
        net_a_payer: depuis_catala(&n.net_a_payer, "net à payer")?,
        rgdu: Rgdu {
            coefficient: Nombre(rg.coefficient.clone()),
            smic_mois,
            montant: reduction,
        },
        justification_nets: just_regle(F_NETS, "Nets", "net_a_payer", Vec::new(), None)?,
        cumuls,
        emissible: motifs.is_empty(),
        motifs_non_emissible: motifs,
        regles_utilisees,
        valeurs_non_validees: non_validees,
        rejeu: Rejeu {
            version_moteur: version_moteur(),
            empreinte_entrees: empreinte_entrees(e)?,
            empreinte_instantane: instantane.empreinte().to_string(),
            date_effet: ecrire_date(instantane.date_effet()),
            connu_a: crate::nombre::ecrire_instant(instantane.connu_a()),
        },
    })
}

fn variable_cotisation(rubrique: &'static str) -> &'static str {
    rubrique
}

fn bornes_periode(e: &EntreesBulletin) -> Resultat<(Date, Date)> {
    let mois = Month::try_from(e.periode.mois()).ok();
    let annee = i32::from(e.periode.annee());
    let premier = mois.and_then(|m| Date::from_calendar_date(annee, m, 1).ok());
    let dernier =
        mois.and_then(|m| Date::from_calendar_date(annee, m, e.periode.nombre_de_jours()).ok());
    premier.zip(dernier).ok_or_else(|| {
        EntreeInvalideSnafu {
            champ: "periode",
            raison: format!("période invalide : {}", e.periode),
        }
        .build()
    })
}

/// Situations que le moteur ne sait pas calculer : refus typé avant tout appel aux règles.
fn controler(e: &EntreesBulletin) -> Resultat<()> {
    let refus = |quoi: &str| NonPrisEnChargeSnafu { quoi }.fail();
    if e.contrat.apprenti {
        return refus("contrat d'apprentissage (plafond d'exonération D. 6243-5 non branché)");
    }
    if let Some(a) = &e.variables.arret_maladie {
        if a.subrogation {
            return refus("subrogation des IJSS (IJSS hors du net imposable dans la règle Nets)");
        }
        let absence_maladie = e
            .variables
            .absences
            .iter()
            .any(|x| x.nature == NatureAbsence::Maladie && !x.unites.valeur().is_zero());
        if !absence_maladie {
            return refus("arrêt de travail sans absence maladie retenue sur le salaire");
        }
        if e.dossier.idcc.as_deref() != Some(IDCC_SYNTEC) {
            return refus(
                "maintien de salaire hors convention Syntec (seul le maintien conventionnel Syntec est formalisé)",
            );
        }
    }
    if e.variables.arret_maladie.is_none()
        && e.variables
            .absences
            .iter()
            .any(|a| a.nature == NatureAbsence::Maladie && !a.unites.valeur().is_zero())
    {
        return refus(
            "absence maladie sans données d'arrêt : le maintien de salaire (L. 1226-1, article 9-2 de la CCN Syntec) et la réduction du plafond (R. 242-2 I) ne peuvent pas être calculés",
        );
    }
    if e.variables
        .absences
        .iter()
        .any(|a| a.nature == NatureAbsence::NonRemuneree && !a.unites.valeur().is_zero())
    {
        return refus(
            "absence non rémunérée : réduction du plafond (CSS R. 242-2) non formalisée, voir regles/legal/assiettes.catala_fr",
        );
    }
    let v = &e.variables;
    let absences = r_somme(v.absences.iter().map(|a| a.unites.valeur()))?;
    let sans_salaire = e.contrat.salaire_base_mensuel == Montant::ZERO
        || &absences >= v.unites_theoriques_mois.valeur();
    let sans_autre_element = v.heures_supplementaires.is_empty()
        && v.primes.iter().all(|p| p.montant == Montant::ZERO)
        && v.conges_pris.is_none()
        && v.indemnite_compensatrice.is_none()
        && v.arret_maladie.is_none();
    if sans_salaire && sans_autre_element {
        refuser_mois_sans_remuneration(Montant::ZERO)?;
    }
    Ok(())
}

/// Mois sans rémunération : `CoefficientRgdu` divise par la rémunération du mois (mois sans rémunération, non pris en charge). Refusé
/// avant d'appeler la RGDU, même si une autre règle donnerait un résultat.
fn refuser_mois_sans_remuneration(brut: Montant) -> Resultat<()> {
    if brut == Montant::ZERO {
        return NonPrisEnChargeSnafu {
            quoi: "mois sans rémunération : la RGDU divise par la rémunération du mois (non pris en charge)",
        }
        .fail();
    }
    Ok(())
}

type ParamsMaintien = (
    maintien::ParametresLoi,
    maintien::ParametresSyntec,
    Vec<ParametreUtilise>,
);

fn parametres_maintien(l: &Lecteur<'_>, e: &EntreesBulletin) -> Resultat<ParamsMaintien> {
    let idcc = e.dossier.idcc.clone().unwrap_or_default();
    let mut cites = Vec::new();
    let mut ent = |id: &'static str, syntec: bool| -> Resultat<rt::Integer> {
        let lu = if syntec {
            l.entier(&b1(id, "idcc", &idcc))?
        } else {
            l.entier(&b0(id))?
        };
        cites.push(lu.cite);
        Ok(lu.valeur)
    };
    let loi_j_base = ent(ids::MAINTIEN_LEGAL_JOURS_BASE, false)?;
    let loi_j_ajoutes = ent(ids::MAINTIEN_LEGAL_JOURS_AJOUTES, false)?;
    let loi_annees_periode = ent(ids::MAINTIEN_LEGAL_ANNEES_PAR_PERIODE, false)?;
    let loi_anciennete = ent(ids::MAINTIEN_LEGAL_ANCIENNETE, false)?;
    let loi_j_max = ent(ids::MAINTIEN_LEGAL_JOURS_MAX, false)?;
    let loi_carence = ent(ids::MAINTIEN_LEGAL_CARENCE, false)?;
    let s_anciennete = ent(ids::MAINTIEN_SYNTEC_ANCIENNETE, true)?;
    let s_palier = ent(ids::MAINTIEN_SYNTEC_PALIER, true)?;
    let s_pa = ent(ids::MAINTIEN_SYNTEC_ETAM_PLEIN_AVANT, true)?;
    let s_ra = ent(ids::MAINTIEN_SYNTEC_ETAM_REDUIT_AVANT, true)?;
    let s_pp = ent(ids::MAINTIEN_SYNTEC_ETAM_PLEIN_APRES, true)?;
    let s_rp = ent(ids::MAINTIEN_SYNTEC_ETAM_REDUIT_APRES, true)?;
    let s_icp = ent(ids::MAINTIEN_SYNTEC_IC_PLEIN, true)?;
    let s_icr = ent(ids::MAINTIEN_SYNTEC_IC_REDUIT, true)?;
    let mut dec = |id: &'static str, syntec: bool| -> Resultat<rt::Decimal> {
        let lu = if syntec {
            l.nombre(&b1(id, "idcc", &idcc))?
        } else {
            l.nombre(&b0(id))?
        };
        cites.push(lu.cite);
        Ok(lu.valeur)
    };
    let loi_t1 = dec(ids::MAINTIEN_LEGAL_TAUX_1, false)?;
    let loi_t2 = dec(ids::MAINTIEN_LEGAL_TAUX_2, false)?;
    let s_tp = dec(ids::MAINTIEN_SYNTEC_TAUX_PLEIN, true)?;
    let s_tr = dec(ids::MAINTIEN_SYNTEC_TAUX_REDUIT, true)?;
    Ok((
        maintien::ParametresLoi {
            jours_par_taux_de_base: loi_j_base,
            jours_ajoutes_par_periode: loi_j_ajoutes,
            annees_par_periode: loi_annees_periode,
            annees_anciennete_requises: loi_anciennete,
            jours_par_taux_maximum: loi_j_max,
            jours_de_carence: loi_carence,
            taux_premiere_periode: loi_t1,
            taux_seconde_periode: loi_t2,
        },
        maintien::ParametresSyntec {
            annees_anciennete_requises: s_anciennete,
            annees_palier_etam: s_palier,
            etam_jours_plein_avant_palier: s_pa,
            etam_jours_reduit_avant_palier: s_ra,
            etam_jours_plein_apres_palier: s_pp,
            etam_jours_reduit_apres_palier: s_rp,
            ic_jours_plein: s_icp,
            ic_jours_reduit: s_icr,
            taux_plein: s_tp,
            taux_reduit: s_tr,
        },
        cites,
    ))
}

/// Versement santé (CSS L. 911-7-1 III, D. 911-7 ; Syntec : accord du 07/10/2015, art. 3.2,
/// accord du 27/05/2026, art. 4.2) : refuse (échec fermé) le salarié qui peut relever du
/// versement santé au lieu du régime collectif de frais de santé, ou dont le contrat ne dit pas
/// assez pour en juger. Le versement lui-même (D. 911-8) n'est pas calculé.
fn versement_sante(appels: &Appels, l: &Lecteur<'_>, e: &EntreesBulletin) -> Resultat<()> {
    let mois_max = l.entier(&b0(ids::VERSEMENT_SANTE_CONTRAT_MOIS_MAX))?;
    let heures_max = l.nombre(&b0(ids::VERSEMENT_SANTE_HEURES_HEBDOMADAIRES_MAX))?;
    let jours_ref = l.nombre(&b0(ids::RGDU_FORFAIT_JOURS_REFERENCE))?;
    let nature = match (e.contrat.nature, e.contrat.date_fin) {
        (None, _) => vs_regles::NatureContrat::NonRenseignee(()),
        (Some(NatureContrat::Cdi), _) => vs_regles::NatureContrat::DureeIndeterminee(()),
        (Some(NatureContrat::Cdd), Some(fin)) => vs_regles::NatureContrat::DureeDeterminee(
            vs_regles::TermeContrat::TermePrecis(date_catala(fin)?),
        ),
        (Some(NatureContrat::Cdd), None) => {
            vs_regles::NatureContrat::DureeDeterminee(vs_regles::TermeContrat::SansTermePrecis(()))
        }
    };
    let temps = match (&e.contrat.temps_travail, &e.contrat.heures_hebdomadaires) {
        (TempsTravail::ForfaitJours { jours_annuels }, _) => {
            vs_regles::TempsDeTravail::ForfaitJours(jours_annuels.valeur().clone())
        }
        (TempsTravail::Heures { .. }, Some(h)) => {
            vs_regles::TempsDeTravail::HoraireHebdomadaire(h.valeur().clone())
        }
        (TempsTravail::Heures { temps_partiel, .. }, None) => {
            if *temps_partiel {
                vs_regles::TempsDeTravail::TempsPartielSansHoraireHebdomadaire(())
            } else {
                vs_regles::TempsDeTravail::TempsPleinSansHoraireHebdomadaire(())
            }
        }
    };
    let r = appeler(
        appels,
        vs_regles::champ_versement_sante,
        vs_regles::ChampVersementSanteIn {
            nature_contrat_in: nature,
            date_debut_contrat_in: date_catala(e.contrat.date_debut)?,
            temps_de_travail_in: temps,
            contrat_mois_maximum_in: mois_max.valeur.clone(),
            heures_hebdomadaires_maximum_in: heures_max.valeur.clone(),
            jours_forfait_reference_in: jours_ref.valeur.clone(),
        },
    )?;
    if r.regime_collectif_applicable {
        return Ok(());
    }
    const TEXTES: &str = "CSS L. 911-7-1 III et D. 911-7 ; Syntec : accords du 07/10/2015 et du 27/05/2026 relatifs à la complémentaire santé, versement santé";
    let heures = Nombre(heures_max.valeur.clone());
    let quoi = if r.contrat_de_courte_duree {
        format!(
            "versement santé : contrat à durée déterminée de {} mois au plus, le salarié peut relever du versement santé au lieu du régime collectif de frais de santé ({TEXTES}) ; versement non calculé (D. 911-8)",
            mois_max.valeur
        )
    } else if r.temps_de_travail_reduit {
        format!(
            "versement santé : durée du travail prévue au contrat de {heures} heures par semaine au plus, le salarié peut relever du versement santé au lieu du régime collectif de frais de santé ({TEXTES}) ; versement non calculé (D. 911-8)"
        )
    } else if r.duree_du_contrat_inconnue {
        format!(
            "versement santé : nature du contrat ou terme du contrat à durée déterminée inconnu, impossible de dire si le contrat dure {} mois au plus ({TEXTES}) : saisir la nature du contrat et sa date de fin",
            mois_max.valeur
        )
    } else if r.horaire_hebdomadaire_inconnu {
        format!(
            "versement santé : temps partiel sans durée hebdomadaire prévue au contrat, impossible de dire si elle est de {heures} heures par semaine au plus ({TEXTES}) : saisir la durée hebdomadaire"
        )
    } else if r.forfait_jours_reduit {
        format!(
            "versement santé : forfait annuel en jours réduit (moins de {} jours), comparaison au seuil de {heures} heures par semaine non tranchée ({TEXTES})",
            Nombre(jours_ref.valeur.clone())
        )
    } else {
        format!("versement santé : régime collectif non applicable ({TEXTES})")
    };
    NonPrisEnChargeSnafu { quoi }.fail()
}

/// Protection sociale complémentaire du mois : lignes du bulletin et montants pour la suite.
struct ProtectionSociale {
    lignes: Vec<Ligne>,
    total_salarial: Montant,
    total_patronal: Montant,
    part_patronale_sante: Montant,
    forfait_social: Montant,
}

/// Appelle `ProtectionSocialeComplementaire` et refuse (échec fermé) un contrat sous un plancher
/// ou des contributions au-delà des limites d'exclusion et de déduction.
#[allow(clippy::too_many_lines)]
fn protection_sociale(
    appels: &Appels,
    l: &Lecteur<'_>,
    e: &EntreesBulletin,
    brut: Montant,
    plafond: Montant,
    cot: &cotisations::CotisationsLegales,
) -> Resultat<ProtectionSociale> {
    let categorie = e.contrat.categorie_prevoyance;
    let c = categorie.cle();
    let taux = |id: &'static str, tranche: &str| {
        l.nombre(&bn(id, &[("categorie", c), ("tranche", tranche)]))
    };
    let ts1 = taux(ids::PSC_PREVOYANCE_TAUX_SALARIAL, "t1")?;
    let tp1 = taux(ids::PSC_PREVOYANCE_TAUX_PATRONAL, "t1")?;
    let ts2 = taux(ids::PSC_PREVOYANCE_TAUX_SALARIAL, "t2")?;
    let tp2 = taux(ids::PSC_PREVOYANCE_TAUX_PATRONAL, "t2")?;
    let ss = l.nombre(&b1(ids::PSC_SANTE_COTISATION_SALARIALE, "categorie", c))?;
    let sp = l.nombre(&b1(ids::PSC_SANTE_COTISATION_PATRONALE, "categorie", c))?;
    let mut nationaux = Vec::with_capacity(PSC_NATIONAUX.len());
    for id in PSC_NATIONAUX {
        nationaux.push(l.nombre(&b0(id))?);
    }
    let [
        sante_min,
        cadre_min,
        excl_plafond,
        excl_remuneration,
        excl_max,
        ded_plafond,
        ded_remuneration,
        ded_max,
        ded_multiple,
    ] = <[Lu<BigRational>; 9]>::try_from(nationaux).map_err(|_| r_err())?;
    let fs = l.nombre(&b0(ids::FORFAIT_SOCIAL_PREVOYANCE))?;
    let syntec = e.dossier.idcc.as_deref() == Some(IDCC_SYNTEC);
    let part_max = if syntec {
        Some(l.nombre(&b1(
            ids::PSC_PREVOYANCE_PART_SALARIE_MAX,
            "idcc",
            IDCC_SYNTEC,
        ))?)
    } else {
        None
    };
    let sante_sal = euros_exacts(&ss.valeur, "cotisation salariale de frais de santé")?;
    let sante_pat = euros_exacts(&sp.valeur, "cotisation patronale de frais de santé")?;
    let r = appeler(
        appels,
        psc_regles::protection_sociale_complementaire,
        psc_regles::ProtectionSocialeComplementaireIn {
            categorie_in: match categorie {
                CategoriePrevoyance::Cadre => psc_regles::CategoriePrevoyance::Cadre(()),
                CategoriePrevoyance::NonCadre => psc_regles::CategoriePrevoyance::NonCadre(()),
            },
            convention_syntec_applicable_in: syntec,
            assujetti_forfait_social_in: e.dossier.assujetti_forfait_social,
            remuneration_brute_in: vers_catala(brut),
            plafond_periode_in: vers_catala(plafond),
            assiette_tranche_1_in: cot.retraite_t1.assiette_salariale.clone(),
            assiette_tranche_2_in: cot.retraite_t2.assiette_salariale.clone(),
            taux_prevoyance_in: psc_regles::TauxPrevoyance {
                salarial_tranche_1: ts1.valeur.clone(),
                patronal_tranche_1: tp1.valeur.clone(),
                salarial_tranche_2: ts2.valeur.clone(),
                patronal_tranche_2: tp2.valeur.clone(),
            },
            sante_cotisation_salariale_in: sante_sal.clone(),
            sante_cotisation_patronale_in: sante_pat.clone(),
            prevoyance_part_salariale_maximale_in: part_max.as_ref().map(|x| x.valeur.clone()),
            forfait_social_taux_in: fs.valeur.clone(),
            limites_in: psc_regles::LimitesProtectionSociale {
                sante_part_employeur_minimale: sante_min.valeur.clone(),
                prevoyance_cadre_taux_employeur_minimal: cadre_min.valeur.clone(),
                exclusion_fraction_plafond: excl_plafond.valeur.clone(),
                exclusion_fraction_remuneration: excl_remuneration.valeur.clone(),
                exclusion_plafond_fraction: excl_max.valeur.clone(),
                deduction_fraction_plafond: ded_plafond.valeur.clone(),
                deduction_fraction_remuneration: ded_remuneration.valeur.clone(),
                deduction_plafond_fraction: ded_max.valeur.clone(),
                deduction_plafond_multiple: ded_multiple.valeur.clone(),
            },
        },
    )?;
    let refus = |quoi: &str| NonPrisEnChargeSnafu { quoi }.fail();
    if !r.sante_couverture_presente {
        return refus(
            "frais de santé : aucune cotisation au contrat du dossier pour la catégorie du salarié (couverture obligatoire, CSS L. 911-7)",
        );
    }
    if !r.sante_part_employeur_respectee {
        return refus(
            "frais de santé : part de l'employeur sous le minimum (CSS L. 911-7 ; CCN Syntec, accord du 07/10/2015, art. 1.1.5, puis accord du 27/05/2026 relatif à la complémentaire santé)",
        );
    }
    if !r.prevoyance_regime_branche_present {
        return refus(
            "prévoyance : aucune cotisation sur la tranche 1 au contrat du dossier (régime obligatoire, accord Syntec du 27/03/1997, art. 1er)",
        );
    }
    if !r.prevoyance_part_salariale_respectee {
        return refus(
            "prévoyance : part salariale au-delà du maximum conventionnel (accord Syntec du 27/03/1997, annexe, article 2, point 3)",
        );
    }
    if !r.prevoyance_cadre_minimum_respecte {
        return refus(
            "prévoyance des cadres : cotisation patronale sur la tranche 1 sous le minimum (ANI du 17/11/2017, article 1er)",
        );
    }
    if !r.dans_limite_exclusion_assiette {
        return refus(
            "contributions patronales de prévoyance et de santé au-delà de la limite d'exclusion de l'assiette des cotisations (CSS D. 242-1) : réintégration non formalisée",
        );
    }
    if !r.dans_limite_deduction_impot {
        return refus(
            "cotisations de prévoyance et de santé au-delà de la limite de déduction du revenu imposable (CGI 83 1° quater) : réintégration non formalisée",
        );
    }

    // Paramètres cités par ligne : ceux qui donnent le montant, et le plancher que la ligne
    // respecte. Les limites d'exclusion et de déduction ne changent aucun montant (un dépassement
    // refuse le calcul) : elles ne sont pas citées.
    let mut planchers_prevoyance: Vec<ParametreUtilise> = Vec::new();
    if categorie == CategoriePrevoyance::Cadre {
        planchers_prevoyance.push(cadre_min.cite.clone());
    }
    if let Some(p) = &part_max {
        planchers_prevoyance.push(p.cite.clone());
    }
    let mut lignes = Vec::new();
    for (rubrique, libelle, lc, variable, params) in [
        (
            "prevoyance_t1",
            "Prévoyance (incapacité, invalidité, décès) tranche 1",
            &r.prevoyance_tranche_1,
            "prevoyance_tranche_1",
            vec![ts1.cite.clone(), tp1.cite.clone()],
        ),
        (
            "prevoyance_t2",
            "Prévoyance (incapacité, invalidité, décès) tranche 2",
            &r.prevoyance_tranche_2,
            "prevoyance_tranche_2",
            vec![ts2.cite.clone(), tp2.cite.clone()],
        ),
    ] {
        let assiette_s = depuis_catala(&lc.assiette_salariale, "assiette de prévoyance")?;
        let montant_s = depuis_catala(&lc.montant_salarial, "prévoyance salariale")?;
        let assiette_p = depuis_catala(&lc.assiette_patronale, "assiette de prévoyance")?;
        let montant_p = depuis_catala(&lc.montant_patronal, "prévoyance patronale")?;
        if [assiette_s, montant_s, assiette_p, montant_p]
            .iter()
            .all(|m| *m == Montant::ZERO)
        {
            continue;
        }
        let salariale = !lc.taux_salarial.is_zero();
        let patronale = !lc.taux_patronal.is_zero();
        let mut params = params;
        params.extend(planchers_prevoyance.iter().cloned());
        lignes.push(Ligne {
            rubrique: rubrique.to_owned(),
            libelle: libelle.to_owned(),
            nature: Nature::Cotisation,
            base: salariale.then_some(assiette_s),
            taux_salarial: salariale.then(|| Nombre(lc.taux_salarial.clone())),
            gain: None,
            retenue_salariale: salariale.then_some(montant_s),
            base_patronale: patronale.then_some(assiette_p),
            taux_patronal: patronale.then(|| Nombre(lc.taux_patronal.clone())),
            part_patronale: patronale.then_some(montant_p),
            justification: just_regle(
                F_PSC,
                "ProtectionSocialeComplementaire",
                variable,
                params,
                Some(ARRONDI_CATALA),
            )?,
        });
    }
    let sante_sal_m = depuis_catala(&sante_sal, "frais de santé")?;
    let sante_pat_m = depuis_catala(&sante_pat, "frais de santé")?;
    let params_sante = vec![ss.cite.clone(), sp.cite.clone(), sante_min.cite.clone()];
    lignes.push(Ligne {
        rubrique: "frais_sante".to_owned(),
        libelle: "Complémentaire santé (frais de santé)".to_owned(),
        nature: Nature::Cotisation,
        base: None,
        taux_salarial: None,
        gain: None,
        retenue_salariale: Some(sante_sal_m),
        base_patronale: None,
        taux_patronal: None,
        part_patronale: Some(sante_pat_m),
        justification: just_regle(
            F_PSC,
            "ProtectionSocialeComplementaire",
            "total_sante",
            params_sante,
            Some("aucun : cotisation forfaitaire mensuelle du contrat, en euros"),
        )?,
    });
    let total_patronal = depuis_catala(&r.total_patronal, "protection sociale patronale")?;
    let forfait_social = depuis_catala(&r.forfait_social.montant_patronal, "forfait social")?;
    if forfait_social != Montant::ZERO {
        lignes.push(Ligne {
            rubrique: "forfait_social".to_owned(),
            libelle: "Forfait social sur les contributions de prévoyance et de santé".to_owned(),
            nature: Nature::Cotisation,
            base: None,
            taux_salarial: None,
            gain: None,
            retenue_salariale: None,
            base_patronale: Some(depuis_catala(
                &r.forfait_social.assiette_patronale,
                "assiette du forfait social",
            )?),
            taux_patronal: Some(Nombre(r.forfait_social.taux_patronal.clone())),
            part_patronale: Some(forfait_social),
            justification: just_regle(
                F_PSC,
                "ProtectionSocialeComplementaire",
                "forfait_social",
                vec![fs.cite.clone()],
                Some(ARRONDI_CATALA),
            )?,
        });
    }
    Ok(ProtectionSociale {
        lignes,
        total_salarial: depuis_catala(&r.total_salarial, "protection sociale salariale")?,
        total_patronal,
        part_patronale_sante: depuis_catala(
            &r.part_patronale_frais_de_sante,
            "part patronale de frais de santé",
        )?,
        forfait_social,
    })
}
