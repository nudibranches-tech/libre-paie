//! Forme stockée des documents chiffrés du dépôt PostgreSQL (ADR-0018) : fiche de paie d'un
//! salarié, paramétrage et comptes de congés. Le dépôt les sérialise en JSON, puis `paie-stockage`
//! les chiffre par la DEK du dossier ; ici, seulement la correspondance avec les types du serveur.
//!
//! Lecture en échec fermé : un champ inconnu, une date ou une valeur codée illisible, un journal
//! de congés incohérent (rejoué par `Journal::rejouer`) refusent le document entier. `Debug` est
//! masqué sur chaque forme stockée.

use std::collections::BTreeSet;
use std::fmt;

use paie_conges::demande::{Demande, Etat, Role, TypeConge};
use paie_conges::{ConfigConges, Journal, Mouvement, PeriodeConge, UniteJours};
use paie_moteur::nombre::{ecrire_date, ecrire_instant, lire_date};
use paie_moteur::{Contrat, Cumuls, Nombre, Variables};
use paie_referentiel::instant_exact;
use paie_referentiel::time::OffsetDateTime;
use serde::{Deserialize, Serialize};

use super::depot::{
    AcquisitionRefusee, Cloture, ClotureSalarie, CompteConges, DemandeConge, Geste,
    OrigineRemuneration, ParametrageConges, PartsMois, Regularisation, RemunerationReference,
    SaisieSalarie, Trace,
};
use paie_conges::Exercice;
use paie_types::{Montant, Periode};

/// Document illisible ou incohérent : le dépôt refuse (jamais de valeur par défaut).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Illisible(pub(crate) &'static str);

macro_rules! debug_masque {
    ($t:ty) => {
        impl fmt::Debug for $t {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($t), " { .. }"))
            }
        }
    };
}

// ---------- Fiche de paie ----------

/// Fiche de paie d'un salarié (document `paie_salarie`) : tout sauf l'identité (chiffrée à part)
/// et l'affectation (matricule, établissement : colonnes de `salarie`).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Fiche {
    pub(crate) emploi: String,
    pub(crate) position: String,
    pub(crate) coefficient: u16,
    pub(crate) salarie: paie_moteur::Salarie,
    pub(crate) contrat: Contrat,
    pub(crate) variables: Variables,
    pub(crate) cumuls: Cumuls,
    /// Instant de connaissance (`AAAA-MM-JJTHH:MM:SSZ`).
    pub(crate) connu_a: String,
    pub(crate) variables_confirmees: bool,
}
debug_masque!(Fiche);

impl Fiche {
    /// Fiche d'une saisie.
    pub(crate) fn depuis(s: &SaisieSalarie, confirmees: bool) -> Self {
        Self {
            emploi: s.emploi.clone(),
            position: s.position.clone(),
            coefficient: s.coefficient,
            salarie: s.salarie.clone(),
            contrat: s.contrat.clone(),
            variables: s.variables.clone(),
            cumuls: s.cumuls.clone(),
            connu_a: ecrire_instant(s.connu_a),
            variables_confirmees: confirmees,
        }
    }

    /// Saisie reconstituée, avec le matricule et l'établissement de la ligne `salarie`.
    pub(crate) fn saisie(
        &self,
        matricule: String,
        etablissement: String,
    ) -> Result<SaisieSalarie, Illisible> {
        Ok(SaisieSalarie {
            matricule,
            emploi: self.emploi.clone(),
            position: self.position.clone(),
            coefficient: self.coefficient,
            etablissement,
            salarie: self.salarie.clone(),
            contrat: self.contrat.clone(),
            variables: self.variables.clone(),
            cumuls: self.cumuls.clone(),
            connu_a: self.instant()?,
        })
    }

    /// Instant de connaissance.
    pub(crate) fn instant(&self) -> Result<OffsetDateTime, Illisible> {
        instant_exact(&self.connu_a).map_err(|_| Illisible("instant de connaissance"))
    }
}

// ---------- Paramétrage des congés ----------

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ParametrageStocke {
    config: ConfigConges,
    annees_calendrier: Vec<i32>,
    feries_chomes: Vec<String>,
}
debug_masque!(ParametrageStocke);

impl ParametrageStocke {
    pub(crate) fn depuis(p: &ParametrageConges) -> Self {
        Self {
            config: p.config.clone(),
            annees_calendrier: p.annees_calendrier.iter().copied().collect(),
            feries_chomes: p.feries_chomes.iter().map(|d| ecrire_date(*d)).collect(),
        }
    }

    pub(crate) fn vers(self) -> Result<ParametrageConges, Illisible> {
        let mut feries = BTreeSet::new();
        for d in &self.feries_chomes {
            feries.insert(lire_date(d).ok_or(Illisible("jour férié"))?);
        }
        Ok(ParametrageConges {
            config: self.config,
            annees_calendrier: self.annees_calendrier.into_iter().collect(),
            feries_chomes: feries,
        })
    }
}

// ---------- Compte de congés ----------

const ROLES: &[(Role, &str)] = &[
    (Role::Salarie, "salarie"),
    (Role::Manager, "manager"),
    (Role::Gestionnaire, "gestionnaire"),
];
const TYPES: &[(TypeConge, &str)] = &[
    (TypeConge::CongesPayes, "conges_payes"),
    (TypeConge::CongeSansSolde, "conge_sans_solde"),
    (TypeConge::EvenementFamilial, "evenement_familial"),
];
const GESTES: &[(Geste, &str)] = &[
    (Geste::Saisie, "saisie"),
    (Geste::ValideeEmployeur, "validee_employeur"),
    (Geste::RefuseeEmployeur, "refusee_employeur"),
    (Geste::ValideeGestionnaire, "validee_gestionnaire"),
    (Geste::RefuseeGestionnaire, "refusee_gestionnaire"),
    (Geste::Annulee, "annulee"),
];

fn code<T: PartialEq + Copy>(table: &[(T, &'static str)], v: T) -> &'static str {
    table.iter().find(|(x, _)| *x == v).map_or("", |(_, c)| c)
}

fn valeur<T: Copy>(
    table: &[(T, &'static str)],
    c: &str,
    quoi: &'static str,
) -> Result<T, Illisible> {
    table
        .iter()
        .find(|(_, x)| *x == c)
        .map(|(v, _)| *v)
        .ok_or(Illisible(quoi))
}

fn date(texte: &str) -> Result<paie_referentiel::time::Date, Illisible> {
    lire_date(texte).ok_or(Illisible("date"))
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "etat", rename_all = "snake_case", deny_unknown_fields)]
enum EtatStocke {
    EnAttenteManager,
    EnAttenteGestionnaire,
    Validee,
    Refusee { par: String, motif: String },
    Annulee { par: String },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TraceStockee {
    date: String,
    geste: String,
    role: String,
    utilisateur: String,
    avertissement: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DemandeStockee {
    id: u64,
    type_conge: String,
    debut: String,
    fin: String,
    demi_debut: bool,
    demi_fin: bool,
    jours: Nombre,
    etat: EtatStocke,
    historique: Vec<TraceStockee>,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "origine", rename_all = "snake_case", deny_unknown_fields)]
enum OrigineStockee {
    Reprise {
        jusqu_a: Periode,
        le: String,
        par: String,
        motif: String,
    },
    Cloture {
        mois: Periode,
        refus: Option<String>,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RemunerationStockee {
    exercice: Exercice,
    #[serde(with = "paie_moteur::nombre::euros")]
    brut: Montant,
    #[serde(with = "paie_moteur::nombre::euros")]
    arrets_non_professionnels: Montant,
    origine: OrigineStockee,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PartsStockees {
    travail_effectif: Nombre,
    arret_non_professionnel: Nombre,
    arret_avec_maintien: Nombre,
}

impl PartsStockees {
    fn depuis(p: &PartsMois) -> Self {
        Self {
            travail_effectif: p.travail_effectif.clone(),
            arret_non_professionnel: p.arret_non_professionnel.clone(),
            arret_avec_maintien: p.arret_avec_maintien.clone(),
        }
    }

    fn vers(self) -> PartsMois {
        PartsMois {
            travail_effectif: self.travail_effectif,
            arret_non_professionnel: self.arret_non_professionnel,
            arret_avec_maintien: self.arret_avec_maintien,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RegularisationStockee {
    le: String,
    par: String,
    motif: String,
    parts: PartsStockees,
    jours: Nombre,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RefusStocke {
    mois: Periode,
    exercice: Exercice,
    motif: String,
    debut_contrat: String,
    fin_contrat: Option<String>,
    parts: Option<PartsStockees>,
    regularisation: Option<RegularisationStockee>,
}

impl RefusStocke {
    fn depuis(r: &AcquisitionRefusee) -> Self {
        Self {
            mois: r.mois,
            exercice: r.exercice,
            motif: r.motif.clone(),
            debut_contrat: ecrire_date(r.debut_contrat),
            fin_contrat: r.fin_contrat.map(ecrire_date),
            parts: r.parts.as_ref().map(PartsStockees::depuis),
            regularisation: r.regularisation.as_ref().map(|g| RegularisationStockee {
                le: ecrire_date(g.le),
                par: g.par.clone(),
                motif: g.motif.clone(),
                parts: PartsStockees::depuis(&g.parts),
                jours: g.jours.clone(),
            }),
        }
    }

    fn vers(self) -> Result<AcquisitionRefusee, Illisible> {
        let regularisation = match self.regularisation {
            Some(g) => Some(Regularisation {
                le: date(&g.le)?,
                par: g.par,
                motif: g.motif,
                parts: g.parts.vers(),
                jours: g.jours,
            }),
            None => None,
        };
        Ok(AcquisitionRefusee {
            mois: self.mois,
            exercice: self.exercice,
            motif: self.motif,
            debut_contrat: date(&self.debut_contrat)?,
            fin_contrat: match &self.fin_contrat {
                Some(f) => Some(date(f)?),
                None => None,
            },
            parts: self.parts.map(PartsStockees::vers),
            regularisation,
        })
    }
}

/// Compte de congés d'un salarié (document `compte_conges`). La version est celle du document.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CompteStocke {
    unite: UniteJours,
    mouvements: Vec<Mouvement>,
    demandes: Vec<DemandeStockee>,
    /// Forme antérieure : un refus d'acquisition non rattaché à un mois ni à une période de
    /// référence. Lu pour être refusé (jamais écrit) : un compte qui en porte un est illisible.
    #[serde(default, skip_serializing)]
    acquisition_refusee: Option<String>,
    #[serde(default)]
    acquisitions_refusees: Vec<RefusStocke>,
    date_anciennete: Option<String>,
    remunerations: Vec<RemunerationStockee>,
}
debug_masque!(CompteStocke);

impl CompteStocke {
    pub(crate) fn depuis(c: &CompteConges) -> Self {
        let etat = |e: &Etat| match e {
            Etat::EnAttenteManager => EtatStocke::EnAttenteManager,
            Etat::EnAttenteGestionnaire => EtatStocke::EnAttenteGestionnaire,
            Etat::Validee => EtatStocke::Validee,
            Etat::Refusee { par, motif } => EtatStocke::Refusee {
                par: code(ROLES, *par).to_owned(),
                motif: motif.clone(),
            },
            Etat::Annulee { par } => EtatStocke::Annulee {
                par: code(ROLES, *par).to_owned(),
            },
        };
        Self {
            unite: c.journal.unite(),
            mouvements: c.journal.mouvements().to_vec(),
            demandes: c
                .demandes
                .iter()
                .map(|d| DemandeStockee {
                    id: d.demande.id,
                    type_conge: code(TYPES, d.demande.type_conge).to_owned(),
                    debut: ecrire_date(d.demande.periode.debut),
                    fin: ecrire_date(d.demande.periode.fin),
                    demi_debut: d.demande.periode.demi_debut,
                    demi_fin: d.demande.periode.demi_fin,
                    jours: Nombre(d.demande.jours.clone()),
                    etat: etat(&d.demande.etat),
                    historique: d
                        .historique
                        .iter()
                        .map(|t| TraceStockee {
                            date: ecrire_date(t.date),
                            geste: code(GESTES, t.geste).to_owned(),
                            role: code(ROLES, t.role).to_owned(),
                            utilisateur: t.utilisateur.clone(),
                            avertissement: t.avertissement.clone(),
                        })
                        .collect(),
                })
                .collect(),
            acquisition_refusee: None,
            acquisitions_refusees: c
                .acquisitions_refusees
                .iter()
                .map(RefusStocke::depuis)
                .collect(),
            date_anciennete: c.date_anciennete.map(ecrire_date),
            remunerations: c
                .remunerations
                .iter()
                .map(|r| RemunerationStockee {
                    exercice: r.exercice,
                    brut: r.brut,
                    arrets_non_professionnels: r.arrets_non_professionnels,
                    origine: match &r.origine {
                        OrigineRemuneration::Reprise {
                            jusqu_a,
                            le,
                            par,
                            motif,
                        } => OrigineStockee::Reprise {
                            jusqu_a: *jusqu_a,
                            le: ecrire_date(*le),
                            par: par.clone(),
                            motif: motif.clone(),
                        },
                        OrigineRemuneration::Cloture { mois, refus } => OrigineStockee::Cloture {
                            mois: *mois,
                            refus: refus.clone(),
                        },
                    },
                })
                .collect(),
        }
    }

    pub(crate) fn vers(self, version: u64) -> Result<CompteConges, Illisible> {
        if self.acquisition_refusee.is_some() {
            return Err(Illisible(
                "compte de congés d'une forme antérieure : refus d'acquisition non rattaché à un mois",
            ));
        }
        let mut acquisitions_refusees = Vec::new();
        for r in self.acquisitions_refusees {
            acquisitions_refusees.push(r.vers()?);
        }
        let journal = Journal::rejouer(self.unite, self.mouvements)
            .map_err(|_| Illisible("journal de congés incohérent"))?;
        let mut demandes = Vec::new();
        for d in self.demandes {
            let etat = match d.etat {
                EtatStocke::EnAttenteManager => Etat::EnAttenteManager,
                EtatStocke::EnAttenteGestionnaire => Etat::EnAttenteGestionnaire,
                EtatStocke::Validee => Etat::Validee,
                EtatStocke::Refusee { par, motif } => Etat::Refusee {
                    par: valeur(ROLES, &par, "rôle")?,
                    motif,
                },
                EtatStocke::Annulee { par } => Etat::Annulee {
                    par: valeur(ROLES, &par, "rôle")?,
                },
            };
            let mut historique = Vec::new();
            for t in d.historique {
                historique.push(Trace {
                    date: date(&t.date)?,
                    geste: valeur(GESTES, &t.geste, "geste")?,
                    role: valeur(ROLES, &t.role, "rôle")?,
                    utilisateur: t.utilisateur,
                    avertissement: t.avertissement,
                });
            }
            demandes.push(DemandeConge {
                demande: Demande {
                    id: d.id,
                    type_conge: valeur(TYPES, &d.type_conge, "type de congé")?,
                    periode: PeriodeConge {
                        debut: date(&d.debut)?,
                        fin: date(&d.fin)?,
                        demi_debut: d.demi_debut,
                        demi_fin: d.demi_fin,
                    },
                    jours: d.jours.0,
                    etat,
                },
                historique,
            });
        }
        let date_anciennete = match &self.date_anciennete {
            Some(d) => Some(date(d)?),
            None => None,
        };
        let mut remunerations = Vec::new();
        for r in self.remunerations {
            remunerations.push(RemunerationReference {
                exercice: r.exercice,
                brut: r.brut,
                arrets_non_professionnels: r.arrets_non_professionnels,
                origine: match r.origine {
                    OrigineStockee::Reprise {
                        jusqu_a,
                        le,
                        par,
                        motif,
                    } => OrigineRemuneration::Reprise {
                        jusqu_a,
                        le: date(&le)?,
                        par,
                        motif,
                    },
                    OrigineStockee::Cloture { mois, refus } => {
                        OrigineRemuneration::Cloture { mois, refus }
                    }
                },
            });
        }
        Ok(CompteConges {
            version,
            journal,
            demandes,
            acquisitions_refusees,
            date_anciennete,
            remunerations,
        })
    }
}

// ---------- Clôtures ----------

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClotureSalarieStockee {
    salarie: String,
    empreinte_bulletin: String,
    compte_rendu: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClotureStockee {
    periode: Periode,
    le: String,
    par: String,
    salaries: Vec<ClotureSalarieStockee>,
}

/// Clôtures d'un dossier (document `clotures`, objet : le dossier), de la plus ancienne à la plus
/// récente. Une clôture ajoute une version qui porte toute la liste.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ClotureStockees(Vec<ClotureStockee>);
debug_masque!(ClotureStockees);

impl ClotureStockees {
    pub(crate) fn depuis(v: &[Cloture]) -> Self {
        Self(
            v.iter()
                .map(|c| ClotureStockee {
                    periode: c.periode,
                    le: ecrire_date(c.le),
                    par: c.par.clone(),
                    salaries: c
                        .salaries
                        .iter()
                        .map(|s| ClotureSalarieStockee {
                            salarie: s.salarie.clone(),
                            empreinte_bulletin: s.empreinte_bulletin.clone(),
                            compte_rendu: s.compte_rendu.clone(),
                        })
                        .collect(),
                })
                .collect(),
        )
    }

    pub(crate) fn vers(self) -> Result<Vec<Cloture>, Illisible> {
        self.0
            .into_iter()
            .map(|c| {
                Ok(Cloture {
                    periode: c.periode,
                    le: date(&c.le)?,
                    par: c.par,
                    salaries: c
                        .salaries
                        .into_iter()
                        .map(|s| ClotureSalarie {
                            salarie: s.salarie,
                            empreinte_bulletin: s.empreinte_bulletin,
                            compte_rendu: s.compte_rendu,
                        })
                        .collect(),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::serveur::tests::cabinet;

    /// Aller-retour de chaque compte et paramétrage de congés de la démonstration : la forme
    /// stockée ne perd ni n'invente rien.
    #[test]
    fn conges_aller_retour() {
        let c = cabinet();
        assert!(!c.comptes.is_empty() && !c.conges.is_empty());
        for compte in c.comptes.values() {
            let json = serde_json::to_vec(&CompteStocke::depuis(compte)).unwrap();
            let relu = serde_json::from_slice::<CompteStocke>(&json)
                .unwrap()
                .vers(compte.version)
                .unwrap();
            assert_eq!(&relu, compte);
        }
        for p in c.conges.values() {
            let json = serde_json::to_vec(&ParametrageStocke::depuis(p)).unwrap();
            let relu = serde_json::from_slice::<ParametrageStocke>(&json)
                .unwrap()
                .vers()
                .unwrap();
            assert_eq!(relu.config, p.config);
            assert_eq!(relu.feries_chomes, p.feries_chomes);
            assert_eq!(relu.annees_calendrier, p.annees_calendrier);
        }
    }

    /// Échec fermé : un champ inconnu, une valeur codée inconnue refusent le document.
    #[test]
    fn documents_illisibles_refuses() {
        let c = cabinet();
        let compte = c.comptes.values().next().unwrap();
        let mut v = serde_json::to_value(CompteStocke::depuis(compte)).unwrap();
        v["inconnu"] = serde_json::json!(1);
        assert!(serde_json::from_value::<CompteStocke>(v).is_err());
        let mut v = serde_json::to_value(CompteStocke::depuis(compte)).unwrap();
        if let Some(d) = v["demandes"].as_array_mut().and_then(|d| d.first_mut()) {
            d["type_conge"] = serde_json::json!("vacances");
            let s: CompteStocke = serde_json::from_value(v).unwrap();
            assert_eq!(s.vers(1).unwrap_err(), Illisible("type de congé"));
        }
    }

    /// Aller-retour d'une liste de clôtures fictive.
    #[test]
    fn clotures_aller_retour() {
        let v = vec![Cloture {
            periode: Periode::new(2026, 10).unwrap(),
            le: lire_date("2026-11-02").unwrap(),
            par: "0d0d0d0d-0000-4000-8000-000000000001".to_owned(),
            salaries: vec![ClotureSalarie {
                salarie: "s-1".to_owned(),
                empreinte_bulletin: "abc".to_owned(),
                compte_rendu: vec!["2,5 jours acquis".to_owned()],
            }],
        }];
        let json = serde_json::to_vec(&ClotureStockees::depuis(&v)).unwrap();
        let relu = serde_json::from_slice::<ClotureStockees>(&json)
            .unwrap()
            .vers()
            .unwrap();
        assert_eq!(relu, v);
    }

    #[test]
    fn debug_masque() {
        let c = cabinet();
        let compte = c.comptes.values().next().unwrap();
        let texte = format!("{:?}", CompteStocke::depuis(compte));
        assert_eq!(texte, "CompteStocke { .. }");
    }
}
