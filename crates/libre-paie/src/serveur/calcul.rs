//! Bordure de calcul : résout l'instantané du référentiel, appelle `paie-moteur`, puis projette
//! le résultat avec `paie-bulletin`. L'interface n'additionne, ne multiplie ni n'arrondit aucun
//! montant : elle affiche ce que ces deux crates produisent.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use paie_bulletin::{
    BulletinClarifie, Classification, ConventionCollective, Employeur, EtablissementMentions,
    IdentiteSalarie, Mentions, PeriodeConge,
};
use paie_moteur::{
    BulletinScelle, TempsTravail, besoins, calculer_scelle, empreinte_entrees, resoudre_instantane,
};
use paie_referentiel::time::format_description::well_known::Iso8601;
use paie_referentiel::time::{Date, Month};
use paie_referentiel::{
    Cle, Contenu, Entree, ErreurSurcharges, Portee, Referentiel, Source, Surcharges, Valeur,
    instant_exact, rationnel,
};

use super::depot::{Cycle, Dossier, Etablissement, Salarie};

/// Le résultat d'un calcul réussi.
#[derive(Debug)]
pub(crate) struct Calcul {
    /// Sortie scellée du moteur (entrées, lignes, justification, émissibilité, rejeu) : seule
    /// source des montants affichés par le contrôle et par le bulletin.
    pub(crate) scelle: BulletinScelle,
    /// Bulletin clarifié (arrêté du 25/02/2016).
    pub(crate) clarifie: BulletinClarifie,
}

/// Issue du calcul d'un salarié.
#[derive(Debug)]
pub(crate) enum Issue {
    /// Bulletin calculé (émissible ou non).
    Calcule(Box<Calcul>),
    /// Calcul refusé : le moteur ou la projection ont échoué fermé.
    Refuse {
        /// Où le refus est survenu.
        etape: &'static str,
        /// Message de l'erreur.
        motif: String,
    },
}

/// État de la paie d'un dossier ou d'un salarié, dans l'ordre du cycle du mois.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EtatPaie {
    /// Saisie en cours, rien n'est calculé.
    APreparer,
    /// Calculée (le bulletin existe).
    Calculee,
    /// Validée par le gestionnaire (impossible tant qu'un bulletin n'est pas émissible).
    Validee,
    /// Calcul refusé pour au moins un salarié.
    Bloquee,
}

impl EtatPaie {
    /// Libellé affiché.
    pub(crate) fn libelle(self) -> &'static str {
        match self {
            Self::APreparer => "À préparer",
            Self::Calculee => "Calculée",
            Self::Validee => "Validée",
            Self::Bloquee => "Bloquée",
        }
    }

    /// Classe CSS de l'état.
    pub(crate) fn classe(self) -> &'static str {
        match self {
            Self::APreparer => "etat-preparer",
            Self::Calculee => "etat-calculee",
            Self::Validee => "etat-validee",
            Self::Bloquee => "etat-bloquee",
        }
    }

    /// Pictogramme : l'état n'est jamais porté par la seule couleur.
    pub(crate) fn picto(self) -> &'static str {
        match self {
            Self::APreparer => "○",
            Self::Calculee => "∑",
            Self::Validee => "●",
            Self::Bloquee => "✕",
        }
    }
}

/// Bilan d'un dossier : état et issue par salarié.
#[derive(Debug)]
pub(crate) struct Bilan {
    /// État de la paie du dossier.
    pub(crate) etat: EtatPaie,
    /// Issue par salarié, dans l'ordre des salariés (vide si rien n'est calculé).
    pub(crate) issues: Vec<(Salarie, Arc<Issue>)>,
    /// Nombre de bulletins calculés non émissibles.
    pub(crate) non_emissibles: usize,
}

/// Taux AT/MP notifié d'un établissement, porté au moteur comme surcharge de portée
/// établissement. Sans taux, aucune valeur n'est fournie : la résolution échoue fermé.
#[derive(Debug, Clone)]
struct SurchargeAtMp<'a> {
    etablissement: &'a Etablissement,
    /// Contrats de protection sociale du dossier (portée tenant).
    contrats_psc: Option<&'a paie_moteur::ContratsPsc>,
}

impl Surcharges for SurchargeAtMp<'_> {
    fn entrees(&self, identifiant: &str, portee: Portee) -> Result<Vec<Entree>, ErreurSurcharges> {
        if portee == Portee::Tenant {
            return match self.contrats_psc {
                Some(c) => c.entrees(identifiant, portee),
                None => Ok(Vec::new()),
            };
        }
        if identifiant != "at-mp-taux" || portee != Portee::Etablissement {
            return Ok(Vec::new());
        }
        let (Some(taux), Some(source)) =
            (&self.etablissement.at_mp, &self.etablissement.at_mp_source)
        else {
            return Ok(Vec::new());
        };
        let illisible = |quoi: &str| ErreurSurcharges {
            motif: format!("taux AT/MP de {} : {quoi}", self.etablissement.code),
        };
        let debut =
            Date::parse(DEBUT_EFFET, &Iso8601::DATE).map_err(|_| illisible("date d'effet"))?;
        Ok(vec![Entree::Valeur(Valeur {
            id: format!("etablissement-{}-at-mp", self.etablissement.code),
            cle: Cle::default(),
            effet_debut: debut,
            effet_fin: None,
            publie_le: debut,
            saisi_le: instant_exact(SAISI_LE).map_err(|_| illisible("instant de saisie"))?,
            saisi_par: "gestionnaire:demonstration".to_owned(),
            contenu: Contenu::Decimal(rationnel(taux).ok_or_else(|| illisible("taux"))?),
            source: Source {
                reference: source.clone(),
                url: "https://exemple.invalid/notification-at-mp".to_owned(),
                consulte_le: debut,
            },
            validations: Vec::new(),
        })])
    }
}

/// Clé de la mémoire des issues : tout ce dont l'issue dépend, écrit champ par champ (jamais par
/// `Debug`, masqué pour les données personnelles). Entrées du moteur (empreinte), instant de
/// connaissance, mentions du dossier, de l'établissement et du salarié, contrats de protection
/// sociale du dossier.
fn cle_de_calcul(empreinte: &str, d: &Dossier, s: &Salarie) -> String {
    let etab = d.etablissement(&s.etablissement);
    let mut morceaux: Vec<String> = vec![
        empreinte.to_owned(),
        s.connu_a.to_string(),
        d.code.clone(),
        d.raison_sociale.clone(),
        d.adresse.join("\n"),
        d.convention.clone(),
        format!("{}-{}", d.periode.annee(), d.periode.mois()),
        s.code.clone(),
        s.nom.clone(),
        s.matricule.clone(),
        s.emploi.clone(),
        s.classification.clone().unwrap_or_default(),
        s.etablissement.clone(),
        s.conge
            .map(|(du, au)| format!("{du}/{au}"))
            .unwrap_or_default(),
    ];
    // Contrats de protection sociale du dossier : surcharges lues par le calcul.
    morceaux.push(
        d.contrats_psc
            .as_ref()
            .map(|c| serde_json::to_string(c).unwrap_or_else(|_| "illisible".to_owned()))
            .unwrap_or_default(),
    );
    if let Some(e) = etab {
        morceaux.extend([
            e.code.clone(),
            e.nom.clone(),
            e.siret.clone(),
            e.naf.clone(),
            e.commune.clone(),
            e.at_mp.clone().unwrap_or_default(),
            e.at_mp_source.clone().unwrap_or_default(),
        ]);
    }
    // Longueurs préfixées : aucune ambiguïté entre deux découpages.
    morceaux
        .iter()
        .map(|m| format!("{}:{m}", m.len()))
        .collect::<Vec<_>>()
        .join("|")
}

/// Début d'effet de la notification fictive (démonstration).
const DEBUT_EFFET: &str = "2020-01-01";
/// Instant de saisie de la notification fictive, antérieur à tout instant de connaissance.
const SAISI_LE: &str = "2020-01-01T00:00:00Z";

/// La bordure de calcul : le référentiel chargé une fois au démarrage.
///
/// Le moteur est pur : mêmes entrées, même instantané, même résultat. Les issues sont donc
/// gardées en mémoire, indexées par tout ce dont elles dépendent (empreinte des entrées, instant
/// de connaissance, établissement et son taux AT/MP, mentions du dossier et du salarié).
#[derive(Debug, Clone)]
pub(crate) struct Calculateur {
    referentiel: Arc<Referentiel>,
    memoire: Arc<Mutex<HashMap<String, Arc<Issue>>>>,
}

fn dernier_jour(d: &Dossier) -> Option<Date> {
    let mois = Month::try_from(d.periode.mois()).ok()?;
    Date::from_calendar_date(
        i32::from(d.periode.annee()),
        mois,
        d.periode.nombre_de_jours(),
    )
    .ok()
}

impl Calculateur {
    /// Calculateur sur ce référentiel.
    pub(crate) fn nouveau(referentiel: Referentiel) -> Self {
        Self {
            referentiel: Arc::new(referentiel),
            memoire: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Le référentiel (pour citer la source d'une valeur).
    pub(crate) fn referentiel(&self) -> &Referentiel {
        &self.referentiel
    }

    fn mentions(d: &Dossier, s: &Salarie, e: &Etablissement) -> Option<Mentions> {
        let entrees = &s.entrees;
        Some(Mentions {
            employeur: Employeur {
                nom: d.raison_sociale.clone(),
                adresse: d.adresse.clone(),
            },
            etablissement: EtablissementMentions {
                designation: Some(e.nom.clone()),
                siret: e.siret.clone(),
                code_activite: e.naf.clone(),
            },
            convention: entrees
                .dossier
                .idcc
                .as_ref()
                .map(|idcc| ConventionCollective {
                    intitule: d.convention.clone(),
                    idcc: idcc.clone(),
                }),
            salarie: IdentiteSalarie {
                nom: s.nom.clone(),
                matricule: Some(s.matricule.clone()),
                emploi: s.emploi.clone(),
                classification: s.classification.as_ref().map(|c| Classification {
                    position: c.clone(),
                }),
            },
            date_paiement: dernier_jour(d)?,
            heures_taux_normal: match &entrees.contrat.temps_travail {
                TempsTravail::Heures {
                    heures_mensuelles, ..
                } => Some(heures_mensuelles.clone()),
                TempsTravail::ForfaitJours { .. } => None,
            },
            conge: s.conge.map(|(du, au)| PeriodeConge { du, au }),
        })
    }

    /// Issue du calcul d'un salarié, calculée une fois par jeu d'entrées.
    pub(crate) fn issue(&self, d: &Dossier, s: &Salarie) -> Arc<Issue> {
        let Ok(empreinte) = empreinte_entrees(&s.entrees) else {
            return Arc::new(self.calculer(d, s));
        };
        let cle = cle_de_calcul(&empreinte.to_string(), d, s);
        if let Ok(m) = self.memoire.lock()
            && let Some(i) = m.get(&cle)
        {
            return Arc::clone(i);
        }
        let issue = Arc::new(self.calculer(d, s));
        if let Ok(mut m) = self.memoire.lock() {
            m.insert(cle, Arc::clone(&issue));
        }
        issue
    }

    /// Calcule le bulletin d'un salarié.
    pub(crate) fn calculer(&self, d: &Dossier, s: &Salarie) -> Issue {
        let Some(e) = d.etablissement(&s.etablissement) else {
            return Issue::Refuse {
                etape: "dossier",
                motif: format!("établissement inconnu : {}", s.etablissement),
            };
        };
        let surcharges = SurchargeAtMp {
            etablissement: e,
            contrats_psc: d.contrats_psc.as_ref(),
        };
        let instantane = match resoudre_instantane(
            &self.referentiel,
            &besoins(&s.entrees),
            s.entrees.date_fait_generateur,
            s.connu_a,
            &surcharges,
        ) {
            Ok(i) => i,
            Err(err) => {
                return Issue::Refuse {
                    etape: "référentiel",
                    motif: err.to_string(),
                };
            }
        };
        let scelle = match calculer_scelle(&s.entrees, &instantane) {
            Ok(b) => b,
            Err(err) => {
                return Issue::Refuse {
                    etape: "moteur",
                    motif: err.to_string(),
                };
            }
        };
        let Some(mentions) = Self::mentions(d, s, e) else {
            return Issue::Refuse {
                etape: "bulletin",
                motif: "date de paiement illisible".to_owned(),
            };
        };
        match paie_bulletin::produire(&scelle, &mentions) {
            Ok(clarifie) => Issue::Calcule(Box::new(Calcul { scelle, clarifie })),
            Err(err) => Issue::Refuse {
                etape: "bulletin",
                motif: err.to_string(),
            },
        }
    }

    /// Bilan d'un dossier : rien n'est calculé tant que la saisie n'est pas close.
    ///
    /// `bloques` donne, par code de salarié, un motif qui interdit son calcul (congé validé que
    /// le bulletin ne sait pas reprendre) : son issue est un refus à l'étape « congés ».
    pub(crate) fn bilan(
        &self,
        d: &Dossier,
        salaries: Vec<Salarie>,
        bloques: &BTreeMap<String, String>,
    ) -> Bilan {
        if d.cycle == Cycle::Saisie {
            return Bilan {
                etat: EtatPaie::APreparer,
                issues: Vec::new(),
                non_emissibles: 0,
            };
        }
        let issues: Vec<(Salarie, Arc<Issue>)> = salaries
            .into_iter()
            .map(|s| {
                let i = match bloques.get(&s.code) {
                    Some(motif) => Arc::new(Issue::Refuse {
                        etape: "congés",
                        motif: motif.clone(),
                    }),
                    None => self.issue(d, &s),
                };
                (s, i)
            })
            .collect();
        let bloquee = issues
            .iter()
            .any(|(_, i)| matches!(**i, Issue::Refuse { .. }));
        let non_emissibles = issues
            .iter()
            .filter(|(_, i)| match &**i {
                Issue::Calcule(c) => !c.clarifie.motifs().is_empty(),
                Issue::Refuse { .. } => false,
            })
            .count();
        Bilan {
            etat: if bloquee {
                EtatPaie::Bloquee
            } else {
                EtatPaie::Calculee
            },
            issues,
            non_emissibles,
        }
    }
}
