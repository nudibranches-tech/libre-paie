//! Paramètres du référentiel : ce qu'il faut résoudre, et lecture typée dans l'instantané.

use num_bigint::BigInt;
use num_rational::BigRational;
use paie_referentiel::time::{Date, OffsetDateTime};
use paie_referentiel::{
    Cle, Contenu, ErreurResolution, Instantane, Referentiel, Statut, Surcharges, Tranche,
    ValeurResolue,
};
use serde::Serialize;
use snafu::ResultExt;

use crate::entrees::EntreesBulletin;
use crate::erreur::{
    InstantaneSnafu, ParametreAbsentSnafu, ParametresAbsentsSnafu, ResolutionSnafu, Resultat,
    TypeParametreSnafu,
};

/// Identifiants des paramètres du référentiel lus par le moteur (ADR-0009 ; correspondance avec
/// les `entrée` des règles : `regles/README.md`).
pub mod ids {
    #![allow(missing_docs)]
    pub const PMSS: &str = "pmss";
    pub const DUREE_LEGALE_MENSUELLE: &str = "duree-legale-mensuelle";
    pub const MALADIE_EMPLOYEUR: &str = "maladie-employeur";
    pub const VIEILLESSE_PLAFONNEE_SALARIE: &str = "vieillesse-plafonnee-salarie";
    pub const VIEILLESSE_PLAFONNEE_EMPLOYEUR: &str = "vieillesse-plafonnee-employeur";
    pub const VIEILLESSE_DEPLAFONNEE_SALARIE: &str = "vieillesse-deplafonnee-salarie";
    pub const VIEILLESSE_DEPLAFONNEE_EMPLOYEUR: &str = "vieillesse-deplafonnee-employeur";
    pub const ALLOCATIONS_FAMILIALES_EMPLOYEUR: &str = "allocations-familiales-employeur";
    pub const AT_MP_TAUX: &str = "at-mp-taux";
    pub const CSA_EMPLOYEUR: &str = "csa-employeur";
    pub const FNAL_EMPLOYEUR: &str = "fnal-employeur";
    pub const CHOMAGE_EMPLOYEUR: &str = "chomage-employeur";
    pub const AGS_EMPLOYEUR: &str = "ags-employeur";
    pub const PLAFOND_CHOMAGE_AGS: &str = "plafond-chomage-ags-multiple-pass";
    pub const DIALOGUE_SOCIAL: &str = "contribution-dialogue-social";
    pub const VERSEMENT_MOBILITE: &str = "versement-mobilite";
    pub const AA_T1_SALARIE: &str = "aa-t1-salarie";
    pub const AA_T1_EMPLOYEUR: &str = "aa-t1-employeur";
    pub const AA_T2_SALARIE: &str = "aa-t2-salarie";
    pub const AA_T2_EMPLOYEUR: &str = "aa-t2-employeur";
    pub const AA_CEG_T1_SALARIE: &str = "aa-ceg-t1-salarie";
    pub const AA_CEG_T1_EMPLOYEUR: &str = "aa-ceg-t1-employeur";
    pub const AA_CEG_T2_SALARIE: &str = "aa-ceg-t2-salarie";
    pub const AA_CEG_T2_EMPLOYEUR: &str = "aa-ceg-t2-employeur";
    pub const AA_CET_SALARIE: &str = "aa-cet-salarie";
    pub const AA_CET_EMPLOYEUR: &str = "aa-cet-employeur";
    pub const AA_T1_LIMITE_PASS: &str = "aa-t1-limite-pass";
    pub const AA_T2_LIMITE_PASS: &str = "aa-t2-limite-pass";
    pub const APEC_SALARIE: &str = "apec-salarie";
    pub const APEC_EMPLOYEUR: &str = "apec-employeur";
    pub const APEC_LIMITE_PASS: &str = "apec-limite-pass";
    pub const CSG_DEDUCTIBLE: &str = "csg-deductible";
    pub const CSG_NON_DEDUCTIBLE: &str = "csg-non-deductible";
    pub const CRDS: &str = "crds";
    pub const CSG_ABATTEMENT: &str = "csg-abattement";
    pub const CSG_ABATTEMENT_LIMITE_PASS: &str = "csg-abattement-limite-pass";
    pub const RGDU_TMIN: &str = "rgdu-tmin";
    pub const RGDU_TDELTA: &str = "rgdu-tdelta";
    pub const RGDU_P: &str = "rgdu-p";
    pub const RGDU_SEUIL_SORTIE: &str = "rgdu-seuil-sortie-multiple-smic";
    pub const RGDU_SMIC_REFERENCE_HORAIRE: &str = "rgdu-smic-reference-horaire";
    pub const RGDU_HEURES_ANNUELLES: &str = "rgdu-heures-annuelles-reference";
    pub const RGDU_FORFAIT_JOURS_REFERENCE: &str = "rgdu-forfait-jours-reference";
    pub const RGDU_AT_MP_MAX: &str = "rgdu-at-mp-taux-imputable-max";
    pub const RGDU_PART_RC: &str = "rgdu-part-retraite-complementaire-imputable";
    pub const HS_REDUCTION_TAUX_MAX: &str = "hs-reduction-salariale-taux-max";
    pub const HS_DEDUCTION_PATRONALE: &str = "hs-deduction-forfaitaire-patronale";
    pub const HS_EXONERATION_IR_PLAFOND: &str = "hs-exoneration-ir-plafond";
    pub const PAS_GRILLE: &str = "pas-taux-non-personnalise";
    pub const PAS_ABATTEMENT_CONTRATS_COURTS: &str = "pas-abattement-contrats-courts";
    pub const CONGES_FRACTION: &str = "conges-indemnite-fraction";
    pub const CONGES_PRISE_EN_COMPTE_ARRETS: &str =
        "conges-prise-en-compte-arrets-non-professionnels";
    pub const MAINTIEN_LEGAL_ANCIENNETE: &str = "maintien-legal-anciennete-requise-annees";
    pub const MAINTIEN_LEGAL_ANNEES_PAR_PERIODE: &str = "maintien-legal-annees-par-periode";
    pub const MAINTIEN_LEGAL_CARENCE: &str = "maintien-legal-carence-jours";
    pub const MAINTIEN_LEGAL_JOURS_AJOUTES: &str = "maintien-legal-jours-ajoutes-par-periode";
    pub const MAINTIEN_LEGAL_JOURS_BASE: &str = "maintien-legal-jours-par-taux-base";
    pub const MAINTIEN_LEGAL_JOURS_MAX: &str = "maintien-legal-jours-par-taux-max";
    pub const MAINTIEN_LEGAL_TAUX_1: &str = "maintien-legal-taux-premiere-periode";
    pub const MAINTIEN_LEGAL_TAUX_2: &str = "maintien-legal-taux-seconde-periode";
    pub const MAINTIEN_SYNTEC_ANCIENNETE: &str = "maintien-anciennete-requise-annees";
    pub const MAINTIEN_SYNTEC_PALIER: &str = "maintien-palier-etam-annees";
    pub const MAINTIEN_SYNTEC_ETAM_PLEIN_AVANT: &str = "maintien-etam-jours-plein-avant-palier";
    pub const MAINTIEN_SYNTEC_ETAM_REDUIT_AVANT: &str = "maintien-etam-jours-reduit-avant-palier";
    pub const MAINTIEN_SYNTEC_ETAM_PLEIN_APRES: &str = "maintien-etam-jours-plein-apres-palier";
    pub const MAINTIEN_SYNTEC_ETAM_REDUIT_APRES: &str = "maintien-etam-jours-reduit-apres-palier";
    pub const MAINTIEN_SYNTEC_IC_PLEIN: &str = "maintien-ic-jours-plein";
    pub const MAINTIEN_SYNTEC_IC_REDUIT: &str = "maintien-ic-jours-reduit";
    pub const MAINTIEN_SYNTEC_TAUX_PLEIN: &str = "maintien-taux-plein";
    pub const MAINTIEN_SYNTEC_TAUX_REDUIT: &str = "maintien-taux-reduit";
    pub const PSC_PREVOYANCE_TAUX_SALARIAL: &str = "psc-prevoyance-taux-salarial";
    pub const PSC_PREVOYANCE_TAUX_PATRONAL: &str = "psc-prevoyance-taux-patronal";
    pub const PSC_SANTE_COTISATION_SALARIALE: &str = "psc-sante-cotisation-salariale";
    pub const PSC_SANTE_COTISATION_PATRONALE: &str = "psc-sante-cotisation-patronale";
    pub const PSC_SANTE_PART_EMPLOYEUR_MIN: &str = "psc-sante-part-employeur-min";
    pub const PSC_PREVOYANCE_PART_SALARIE_MAX: &str = "prevoyance-part-salarie-max";
    pub const PSC_PREVOYANCE_CADRE_EMPLOYEUR_T1: &str = "prevoyance-cadre-garantie-employeur-t1";
    pub const PSC_EXCLUSION_FRACTION_PLAFOND: &str = "psc-exclusion-fraction-plafond";
    pub const PSC_EXCLUSION_FRACTION_REMUNERATION: &str = "psc-exclusion-fraction-remuneration";
    pub const PSC_EXCLUSION_PLAFOND_FRACTION: &str = "psc-exclusion-plafond-fraction";
    pub const PSC_DEDUCTION_IR_FRACTION_PLAFOND: &str = "psc-deduction-ir-fraction-plafond";
    pub const PSC_DEDUCTION_IR_FRACTION_REMUNERATION: &str =
        "psc-deduction-ir-fraction-remuneration";
    pub const PSC_DEDUCTION_IR_PLAFOND_FRACTION: &str = "psc-deduction-ir-plafond-fraction";
    pub const PSC_DEDUCTION_IR_PLAFOND_MULTIPLE: &str = "psc-deduction-ir-plafond-multiple";
    pub const VERSEMENT_SANTE_CONTRAT_MOIS_MAX: &str = "versement-sante-contrat-mois-max";
    pub const VERSEMENT_SANTE_HEURES_HEBDOMADAIRES_MAX: &str =
        "versement-sante-heures-hebdomadaires-max";
    pub const FORFAIT_SOCIAL_PREVOYANCE: &str = "forfait-social-prevoyance";
}

/// Paramètres nationaux de la protection sociale complémentaire, sans dimension.
pub(crate) const PSC_NATIONAUX: [&str; 9] = [
    ids::PSC_SANTE_PART_EMPLOYEUR_MIN,
    ids::PSC_PREVOYANCE_CADRE_EMPLOYEUR_T1,
    ids::PSC_EXCLUSION_FRACTION_PLAFOND,
    ids::PSC_EXCLUSION_FRACTION_REMUNERATION,
    ids::PSC_EXCLUSION_PLAFOND_FRACTION,
    ids::PSC_DEDUCTION_IR_FRACTION_PLAFOND,
    ids::PSC_DEDUCTION_IR_FRACTION_REMUNERATION,
    ids::PSC_DEDUCTION_IR_PLAFOND_FRACTION,
    ids::PSC_DEDUCTION_IR_PLAFOND_MULTIPLE,
];

/// Paramètres du maintien de salaire Syntec (CCN art. 9.2), de dimension `idcc`.
const MAINTIEN_SYNTEC: [&str; 10] = [
    ids::MAINTIEN_SYNTEC_ANCIENNETE,
    ids::MAINTIEN_SYNTEC_PALIER,
    ids::MAINTIEN_SYNTEC_ETAM_PLEIN_AVANT,
    ids::MAINTIEN_SYNTEC_ETAM_REDUIT_AVANT,
    ids::MAINTIEN_SYNTEC_ETAM_PLEIN_APRES,
    ids::MAINTIEN_SYNTEC_ETAM_REDUIT_APRES,
    ids::MAINTIEN_SYNTEC_IC_PLEIN,
    ids::MAINTIEN_SYNTEC_IC_REDUIT,
    ids::MAINTIEN_SYNTEC_TAUX_PLEIN,
    ids::MAINTIEN_SYNTEC_TAUX_REDUIT,
];

/// Un paramètre à résoudre : identifiant et clé de sélection.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Besoin {
    /// Identifiant du paramètre.
    pub identifiant: &'static str,
    /// Clé (une valeur par dimension déclarée).
    pub cle: Cle,
}

fn sans_cle(identifiant: &'static str) -> Besoin {
    Besoin {
        identifiant,
        cle: Cle::default(),
    }
}

fn avec_cle(identifiant: &'static str, dimension: &str, valeur: &str) -> Besoin {
    Besoin {
        identifiant,
        cle: Cle::nouvelle([(dimension, valeur)]),
    }
}

/// Paramètres que [`calculer`](crate::calculer) lira pour ces entrées, triés.
#[must_use]
pub fn besoins(e: &EntreesBulletin) -> Vec<Besoin> {
    use ids::*;
    let mut b: Vec<Besoin> = [
        PMSS,
        DUREE_LEGALE_MENSUELLE,
        MALADIE_EMPLOYEUR,
        VIEILLESSE_PLAFONNEE_SALARIE,
        VIEILLESSE_PLAFONNEE_EMPLOYEUR,
        VIEILLESSE_DEPLAFONNEE_SALARIE,
        VIEILLESSE_DEPLAFONNEE_EMPLOYEUR,
        ALLOCATIONS_FAMILIALES_EMPLOYEUR,
        AT_MP_TAUX,
        CSA_EMPLOYEUR,
        CHOMAGE_EMPLOYEUR,
        AGS_EMPLOYEUR,
        PLAFOND_CHOMAGE_AGS,
        DIALOGUE_SOCIAL,
        AA_T1_SALARIE,
        AA_T1_EMPLOYEUR,
        AA_T2_SALARIE,
        AA_T2_EMPLOYEUR,
        AA_CEG_T1_SALARIE,
        AA_CEG_T1_EMPLOYEUR,
        AA_CEG_T2_SALARIE,
        AA_CEG_T2_EMPLOYEUR,
        AA_CET_SALARIE,
        AA_CET_EMPLOYEUR,
        AA_T1_LIMITE_PASS,
        AA_T2_LIMITE_PASS,
        APEC_SALARIE,
        APEC_EMPLOYEUR,
        APEC_LIMITE_PASS,
        CSG_DEDUCTIBLE,
        CSG_NON_DEDUCTIBLE,
        CRDS,
        CSG_ABATTEMENT,
        CSG_ABATTEMENT_LIMITE_PASS,
        RGDU_TMIN,
        RGDU_P,
        RGDU_SEUIL_SORTIE,
        RGDU_SMIC_REFERENCE_HORAIRE,
        RGDU_HEURES_ANNUELLES,
        RGDU_FORFAIT_JOURS_REFERENCE,
        RGDU_AT_MP_MAX,
        RGDU_PART_RC,
        HS_REDUCTION_TAUX_MAX,
        HS_EXONERATION_IR_PLAFOND,
        PAS_ABATTEMENT_CONTRATS_COURTS,
    ]
    .into_iter()
    .map(sans_cle)
    .collect();
    let effectif = e.dossier.categorie_effectif.cle();
    b.push(avec_cle(FNAL_EMPLOYEUR, "categorie_effectif", effectif));
    b.push(avec_cle(RGDU_TDELTA, "categorie_effectif", effectif));
    b.push(avec_cle(
        HS_DEDUCTION_PATRONALE,
        "categorie_effectif",
        e.dossier.categorie_effectif_heures_supplementaires.cle(),
    ));
    b.push(avec_cle(
        VERSEMENT_MOBILITE,
        "commune",
        &e.etablissement.commune,
    ));
    b.push(avec_cle(
        PAS_GRILLE,
        "territoire",
        &e.etablissement.territoire,
    ));
    if e.variables.conges_pris.is_some() || e.variables.indemnite_compensatrice.is_some() {
        b.push(sans_cle(CONGES_FRACTION));
        b.push(sans_cle(CONGES_PRISE_EN_COMPTE_ARRETS));
    }
    if e.variables.arret_maladie.is_some() {
        for id in [
            MAINTIEN_LEGAL_ANCIENNETE,
            MAINTIEN_LEGAL_ANNEES_PAR_PERIODE,
            MAINTIEN_LEGAL_CARENCE,
            MAINTIEN_LEGAL_JOURS_AJOUTES,
            MAINTIEN_LEGAL_JOURS_BASE,
            MAINTIEN_LEGAL_JOURS_MAX,
            MAINTIEN_LEGAL_TAUX_1,
            MAINTIEN_LEGAL_TAUX_2,
        ] {
            b.push(sans_cle(id));
        }
        // Le maintien conventionnel n'est formalisé que pour Syntec : hors Syntec, aucun paramètre
        // conventionnel n'est demandé et `calculer` refuse le cas (`NonPrisEnCharge`).
        let idcc = e.dossier.idcc.clone().unwrap_or_default();
        let syntec = e.dossier.idcc.as_deref() == Some("1486");
        for id in if syntec {
            &MAINTIEN_SYNTEC[..]
        } else {
            &[][..]
        } {
            b.push(avec_cle(id, "idcc", &idcc));
        }
    }
    // Protection sociale complémentaire : contrats du dossier (portée tenant) selon la catégorie
    // du salarié, planchers et limites nationaux, part salariale maximale Syntec.
    let categorie = e.contrat.categorie_prevoyance.cle();
    for id in [PSC_PREVOYANCE_TAUX_SALARIAL, PSC_PREVOYANCE_TAUX_PATRONAL] {
        for tranche in ["t1", "t2"] {
            b.push(Besoin {
                identifiant: id,
                cle: Cle::nouvelle([("categorie", categorie), ("tranche", tranche)]),
            });
        }
    }
    for id in [
        PSC_SANTE_COTISATION_SALARIALE,
        PSC_SANTE_COTISATION_PATRONALE,
    ] {
        b.push(avec_cle(id, "categorie", categorie));
    }
    for id in PSC_NATIONAUX {
        b.push(sans_cle(id));
    }
    b.push(sans_cle(FORFAIT_SOCIAL_PREVOYANCE));
    // Versement santé (CSS D. 911-7) : salariés hors du régime collectif, refusés.
    b.push(sans_cle(VERSEMENT_SANTE_CONTRAT_MOIS_MAX));
    b.push(sans_cle(VERSEMENT_SANTE_HEURES_HEBDOMADAIRES_MAX));
    if e.dossier.idcc.as_deref() == Some("1486") {
        b.push(avec_cle(PSC_PREVOYANCE_PART_SALARIE_MAX, "idcc", "1486"));
    }
    b.sort();
    b.dedup();
    b
}

/// Résout tous les besoins « à la date d'effet D, tels que connus à l'instant C », puis fige
/// l'instantané. Toutes les valeurs absentes sont rapportées ensemble.
///
/// # Errors
/// [`ErreurCalcul::ParametresAbsents`](crate::ErreurCalcul::ParametresAbsents) avec la liste
/// triée des identifiants sans valeur ; toute autre erreur de lecture (clé invalide, lecture
/// ambiguë, surcharges illisibles) ; instantané incohérent.
pub fn resoudre_instantane<S: Surcharges + ?Sized>(
    referentiel: &Referentiel,
    besoins: &[Besoin],
    date_effet: Date,
    connu_a: OffsetDateTime,
    surcharges: &S,
) -> Resultat<Instantane> {
    let mut valeurs = Vec::with_capacity(besoins.len());
    let mut absents: Vec<String> = Vec::new();
    for b in besoins {
        match referentiel.resoudre(b.identifiant, &b.cle, date_effet, connu_a, surcharges) {
            Ok(v) => valeurs.push(v),
            Err(
                ErreurResolution::ValeurAbsente { .. } | ErreurResolution::ValeurAnnulee { .. },
            ) => {
                absents.push(b.identifiant.to_owned());
            }
            Err(source) => {
                return Err(source).context(ResolutionSnafu {
                    identifiant: b.identifiant,
                });
            }
        }
    }
    if !absents.is_empty() {
        absents.sort();
        absents.dedup();

        return ParametresAbsentsSnafu {
            identifiants: absents,
            date_effet: crate::nombre::ecrire_date(date_effet),
            connu_a: crate::nombre::ecrire_instant(connu_a),
        }
        .fail();
    }
    Instantane::fige(date_effet, connu_a, valeurs).context(InstantaneSnafu)
}

/// Paramètre utilisé par une ligne : de quoi le citer et le rejouer.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ParametreUtilise {
    /// Identifiant du paramètre.
    pub identifiant: String,
    /// Clé, écrite `{dimension=valeur, …}`.
    pub cle: String,
    /// Identifiant de la valeur retenue.
    pub valeur_id: String,
    /// Valeur canonique.
    pub valeur: String,
    /// Statut dérivé (`validee` ou `non_validee`).
    pub statut: &'static str,
}

impl ParametreUtilise {
    fn depuis(v: &ValeurResolue) -> Self {
        Self {
            identifiant: v.identifiant.clone(),
            cle: v.cle.to_string(),
            valeur_id: v.valeur.id.clone(),
            valeur: v.contenu().canonique(),
            statut: v.statut().nom(),
        }
    }
}

/// Valeur lue avec sa citation.
#[derive(Debug, Clone)]
pub(crate) struct Lu<T> {
    pub(crate) valeur: T,
    pub(crate) cite: ParametreUtilise,
}

/// Lecture typée dans un instantané.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lecteur<'a> {
    instantane: &'a Instantane,
}

impl<'a> Lecteur<'a> {
    pub(crate) fn new(instantane: &'a Instantane) -> Self {
        Self { instantane }
    }

    fn trouve(&self, identifiant: &str, cle: &Cle) -> Resultat<&'a ValeurResolue> {
        self.instantane
            .valeurs()
            .iter()
            .find(|v| v.identifiant == identifiant && &v.cle == cle)
            .ok_or_else(|| {
                ParametreAbsentSnafu {
                    identifiant,
                    cle: cle.to_string(),
                }
                .build()
            })
    }

    /// Nombre exact (décimal ou entier).
    pub(crate) fn nombre(&self, b: &Besoin) -> Resultat<Lu<BigRational>> {
        let v = self.trouve(b.identifiant, &b.cle)?;
        let valeur = match v.contenu() {
            Contenu::Decimal(r) => r.clone(),
            Contenu::Entier(n) => BigRational::from_integer(n.clone()),
            _ => {
                return TypeParametreSnafu {
                    identifiant: b.identifiant,
                    attendu: "nombre",
                }
                .fail();
            }
        };
        Ok(Lu {
            valeur,
            cite: ParametreUtilise::depuis(v),
        })
    }

    /// Entier.
    pub(crate) fn entier(&self, b: &Besoin) -> Resultat<Lu<BigInt>> {
        let v = self.trouve(b.identifiant, &b.cle)?;
        match v.contenu() {
            Contenu::Entier(n) => Ok(Lu {
                valeur: n.clone(),
                cite: ParametreUtilise::depuis(v),
            }),
            _ => TypeParametreSnafu {
                identifiant: b.identifiant,
                attendu: "entier",
            }
            .fail(),
        }
    }

    /// Barème.
    pub(crate) fn bareme(&self, b: &Besoin) -> Resultat<Lu<Vec<Tranche>>> {
        let v = self.trouve(b.identifiant, &b.cle)?;
        match v.contenu() {
            Contenu::Bareme(t) => Ok(Lu {
                valeur: t.clone(),
                cite: ParametreUtilise::depuis(v),
            }),
            _ => TypeParametreSnafu {
                identifiant: b.identifiant,
                attendu: "barème",
            }
            .fail(),
        }
    }

    /// Valeurs `non_validee` de l'instantané (identifiants de valeur, triés).
    pub(crate) fn non_validees(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .instantane
            .valeurs()
            .iter()
            .filter(|v| v.statut() == Statut::NonValidee)
            .map(|v| v.valeur.id.clone())
            .collect();
        v.sort();
        v
    }
}

/// Besoin sans clé (pour la lecture).
pub(crate) fn b0(identifiant: &'static str) -> Besoin {
    sans_cle(identifiant)
}

/// Besoin à plusieurs dimensions (pour la lecture).
pub(crate) fn bn(identifiant: &'static str, couples: &[(&str, &str)]) -> Besoin {
    Besoin {
        identifiant,
        cle: Cle::nouvelle(couples.iter().copied()),
    }
}

/// Besoin à une dimension (pour la lecture).
pub(crate) fn b1(identifiant: &'static str, dimension: &str, valeur: &str) -> Besoin {
    avec_cle(identifiant, dimension, valeur)
}
