//! Bordure de la DSN mensuelle **d'essai** : assemble l'entrée du générateur de `paie-dsn` à
//! partir des données déclaratives du dossier et des bulletins scellés du [`Calculateur`], puis
//! l'appelle.
//!
//! - Essai seulement : `demande_envoi_reel` est forcé à faux, quelles que soient les données, et
//!   un fichier qui ne serait pas un essai est refusé. L'interface n'offre aucun mode réel.
//! - Rien n'est transmis : ce serveur n'a aucun client de dépôt. Le dépôt sur net-entreprises est
//!   une action humaine (`docs/dsn/depot.md`).
//! - Échec fermé : un bulletin refusé, une donnée déclarative manquante ou un refus du générateur
//!   empêchent le fichier, avec un motif en français.
//!
//! [`Calculateur`]: super::calcul::Calculateur

use std::sync::Arc;

use paie_dsn::generateur::{DeclarationEntree, ErreurGeneration, SalarieEntree};
use paie_dsn::rapport::MotifNonEvalue;
use paie_dsn::{Correspondance, DsnGeneree, DsnMensuelleEntree, Norme, generer};
use paie_moteur::nombre::ecrire_instant;
use paie_moteur::{BulletinScelle, PERIMETRE_INCOMPLET};
use paie_referentiel::Referentiel;
use paie_referentiel::time::OffsetDateTime;

use super::calcul::{Bilan, Issue};
use super::depot::{Dossier, Etablissement, ParametresDsn, Salarie};

/// Catalogue de la norme et table de correspondance, chargés une fois au démarrage.
#[derive(Debug)]
pub(crate) struct OutilsDsn {
    norme: Norme,
    table: Correspondance,
}

impl OutilsDsn {
    /// Charge le catalogue P27V01 et la table de correspondance embarqués.
    ///
    /// # Errors
    /// Catalogue ou table incohérents : le serveur refuse de démarrer.
    pub(crate) fn p27v01() -> Result<Self, String> {
        let norme = Norme::p27v01().map_err(|e| format!("catalogue DSN : {e}"))?;
        let table =
            Correspondance::p27v01(&norme).map_err(|e| format!("correspondance DSN : {e}"))?;
        Ok(Self { norme, table })
    }

    /// Catalogue de la norme (contrôle des codes saisis).
    pub(crate) fn norme(&self) -> &Norme {
        &self.norme
    }

    /// Table de correspondance (règles du contrat : natures à terme, motifs de recours).
    pub(crate) fn table(&self) -> &Correspondance {
        &self.table
    }
}

/// Issue de la DSN d'essai d'un établissement.
#[derive(Debug)]
pub(crate) enum IssueDsn {
    /// Aucun salarié rattaché à l'établissement ce mois-ci : rien à déclarer ici.
    SansSalarie,
    /// Données déclaratives manquantes (établissement ou salariés).
    DonneesManquantes(Vec<String>),
    /// Des bulletins de l'établissement n'ont pas pu être calculés : (salarié, motif).
    BulletinsRefuses(Vec<(String, String)>),
    /// Le générateur a refusé : motif en français, et le salarié en cause s'il est désigné.
    Refusee {
        /// Explication.
        motif: String,
        /// Salarié en cause (nom affiché).
        salarie: Option<String>,
    },
    /// Fichier d'essai produit.
    Generee(Box<DsnGeneree>),
}

/// DSN d'essai d'un établissement.
#[derive(Debug)]
pub(crate) struct DsnEtablissement {
    /// Établissement.
    pub(crate) etablissement: Etablissement,
    /// Salariés déclarés (dans l'ordre des paies).
    pub(crate) salaries: Vec<Salarie>,
    /// Issue.
    pub(crate) issue: IssueDsn,
}

/// Explication d'un groupe d'avertissements du générateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Explication {
    /// Titre court.
    pub(crate) titre: &'static str,
    /// Ce que cela veut dire, en français clair.
    pub(crate) texte: &'static str,
    /// Avertissements bruts du générateur.
    pub(crate) details: Vec<String>,
}

fn nom_fichier_siret(p: &ParametresDsn, e: &DsnEtablissement) -> String {
    let nic = p
        .etablissements
        .get(&e.etablissement.code)
        .map_or("", |x| x.entree.nic.as_str());
    format!("{}{}", p.entreprise.siren, nic)
}

/// Nom du fichier téléchargé : il porte « ESSAI ».
pub(crate) fn nom_fichier(p: &ParametresDsn, d: &Dossier, e: &DsnEtablissement) -> String {
    format!(
        "DSN-ESSAI-{}-{:04}{:02}.dsn",
        nom_fichier_siret(p, e),
        d.periode.annee(),
        d.periode.mois()
    )
}

/// Explique en français un refus du générateur. Le générateur ne nomme jamais un salarié (seul
/// son rang) : le serveur, qui connaît l'ordre des paies, le retrouve pour l'affichage.
fn expliquer_refus(e: &ErreurGeneration, salaries: &[Salarie]) -> (String, Option<String>) {
    match e {
        ErreurGeneration::NonDeclarable { salarie, motif } => (
            format!("ce bulletin n'est pas déclarable par le générateur : {motif}"),
            salarie
                .checked_sub(1)
                .and_then(|i| salaries.get(i))
                .map(|s| s.nom.clone()),
        ),
        ErreurGeneration::Entree { champ, motif } => (
            format!("donnée déclarative refusée ({champ}) : {motif}"),
            None,
        ),
        ErreurGeneration::EnvoiReelRefuse { motifs } => (
            format!(
                "envoi réel refusé : {} (l'interface ne demande jamais le réel)",
                motifs.join(" ; ")
            ),
            None,
        ),
        ErreurGeneration::Correspondance { source } => (
            format!("table de correspondance des cotisations : {source}"),
            None,
        ),
        ErreurGeneration::Reconciliation { detail } => (
            format!(
                "les montants ne se réconcilient pas entre bulletins, cotisations et versements ({detail}) : \
                 aucun fichier n'est écrit"
            ),
            None,
        ),
        ErreurGeneration::ValidationNative { controles } => (
            format!(
                "le fichier produit lève des anomalies bloquantes du validateur natif ({}) : il n'est pas écrit",
                controles.join(", ")
            ),
            None,
        ),
        ErreurGeneration::Ecriture { source } => {
            (format!("écriture du fichier impossible : {source}"), None)
        }
    }
}

/// Prépare la DSN d'essai de chaque établissement du dossier.
///
/// `bilan` doit venir d'un dossier dont la saisie est close (sinon il est vide et chaque
/// établissement est sans bulletin). `maintenant` donne la date de constitution et l'instant
/// de connaissance des paramètres propres à la déclaration.
pub(crate) fn preparer(
    outils: &OutilsDsn,
    referentiel: &Referentiel,
    d: &Dossier,
    bilan: &Bilan,
    p: &ParametresDsn,
    maintenant: OffsetDateTime,
) -> Vec<DsnEtablissement> {
    d.etablissements
        .iter()
        .map(|e| {
            let issues: Vec<&(Salarie, Arc<Issue>)> = bilan
                .issues
                .iter()
                .filter(|(s, _)| s.etablissement == e.code)
                .collect();
            let salaries: Vec<Salarie> = issues.iter().map(|(s, _)| s.clone()).collect();
            let issue = preparer_un(outils, referentiel, d, e, &issues, p, maintenant);
            DsnEtablissement {
                etablissement: e.clone(),
                salaries,
                issue,
            }
        })
        .collect()
}

fn preparer_un(
    outils: &OutilsDsn,
    referentiel: &Referentiel,
    d: &Dossier,
    e: &Etablissement,
    issues: &[&(Salarie, Arc<Issue>)],
    p: &ParametresDsn,
    maintenant: OffsetDateTime,
) -> IssueDsn {
    if issues.is_empty() {
        return IssueDsn::SansSalarie;
    }
    let mut manquants = Vec::new();
    let etab = p.etablissements.get(&e.code);
    if etab.is_none() {
        manquants.push(format!("établissement {} ({})", e.nom, e.code));
    }
    let mut declares: Vec<SalarieEntree> = Vec::new();
    for (s, _) in issues {
        match p.salaries.get(&s.code) {
            Some(x) => declares.push(x.clone()),
            None => manquants.push(format!("salarié {} ({})", s.nom, s.code)),
        }
    }
    let Some(etab) = etab else {
        return IssueDsn::DonneesManquantes(manquants);
    };
    if !manquants.is_empty() {
        return IssueDsn::DonneesManquantes(manquants);
    }
    let mut paies: Vec<BulletinScelle> = Vec::new();
    let mut refuses = Vec::new();
    for (s, i) in issues {
        match &**i {
            Issue::Calcule(c) => paies.push(c.scelle.clone()),
            Issue::Refuse { etape, motif } => {
                refuses.push((
                    s.nom.clone(),
                    format!("calcul refusé à l'étape « {etape} » : {motif}"),
                ));
            }
        }
    }
    if !refuses.is_empty() {
        return IssueDsn::BulletinsRefuses(refuses);
    }
    let entree = DsnMensuelleEntree {
        envoi: p.envoi.clone(),
        emetteur: p.emetteur.clone(),
        contact: p.contact.clone(),
        declaration: DeclarationEntree {
            nature: p.declaration.nature.clone(),
            type_declaration: p.declaration.type_declaration.clone(),
            fraction: p.declaration.fraction.clone(),
            numero_ordre: p.declaration.numero_ordre.clone(),
            mois: d.periode,
            date_constitution: maintenant.date(),
            referentiel_connu_a: ecrire_instant(maintenant),
            champ: p.declaration.champ.clone(),
            devise: p.declaration.devise.clone(),
        },
        entreprise: p.entreprise.clone(),
        etablissement: etab.entree.clone(),
        urssaf: etab.urssaf.clone(),
        retraite_complementaire: etab.retraite_complementaire.clone(),
        // Essai seulement : jamais le réel depuis l'interface.
        demande_envoi_reel: false,
        salaries: declares,
    };
    let salaries: Vec<Salarie> = issues.iter().map(|(s, _)| s.clone()).collect();
    match generer(&outils.norme, &outils.table, referentiel, &entree, &paies) {
        Ok(dsn) if dsn.essai() => IssueDsn::Generee(Box::new(dsn)),
        Ok(_) => IssueDsn::Refusee {
            motif: "le générateur a produit un fichier réel : refusé, ce serveur ne produit que des essais"
                .to_owned(),
            salarie: None,
        },
        Err(err) => {
            let (motif, salarie) = expliquer_refus(&err, &salaries);
            IssueDsn::Refusee { motif, salarie }
        }
    }
}

/// Remplace le rang « salarié n° k » du générateur par le nom affiché du salarié.
fn nommer(a: &str, salaries: &[Salarie]) -> String {
    let Some(reste) = a.strip_prefix("salarié n° ") else {
        return a.to_owned();
    };
    let Some((rang, suite)) = reste.split_once(" : ") else {
        return a.to_owned();
    };
    match rang
        .parse::<usize>()
        .ok()
        .and_then(|k| k.checked_sub(1))
        .and_then(|i| salaries.get(i))
    {
        Some(s) => format!("{} : {suite}", s.nom),
        None => a.to_owned(),
    }
}

/// Regroupe les avertissements du générateur (ce qui interdit l'envoi réel) et les explique.
/// `salaries` est l'ordre des paies de la déclaration (pour nommer « salarié n° k »).
pub(crate) fn expliquer_avertissements(
    avertissements: &[String],
    salaries: &[Salarie],
) -> Vec<Explication> {
    let mut groupes: Vec<Explication> = vec![
        Explication {
            titre: "Périmètre de calcul incomplet",
            texte: "Le moteur ne calcule pas encore toute la paie obligatoire : protection sociale complémentaire (frais de santé, prévoyance) et certaines contributions patronales (formation professionnelle, taxe d'apprentissage, forfait social). Chaque bulletin est donc marqué non émissible (motif PERIMETRE_INCOMPLET), et la DSN aussi.",
            details: Vec::new(),
        },
        Explication {
            titre: "Règles de calcul non validées",
            texte: "Des règles de paie employées par ces bulletins n'ont pas encore leur revue juridique : elles sont vérifiées sur cas, pas prouvées.",
            details: Vec::new(),
        },
        Explication {
            titre: "Paramètres du référentiel non validés",
            texte: "Des taux, plafonds ou seuils employés n'ont pas été relus sur leur source primaire (statut « non validée ») : le résultat ne peut pas être déclaré pour de vrai.",
            details: Vec::new(),
        },
        Explication {
            titre: "Table de correspondance DSN non validée",
            texte: "Le passage des lignes du bulletin aux codes de la DSN (codes de cotisation, types de rémunération) n'a pas encore sa revue juridique.",
            details: Vec::new(),
        },
        Explication {
            titre: "Autres motifs",
            texte: "Avertissements du générateur.",
            details: Vec::new(),
        },
    ];
    for a in avertissements {
        let rang = if PERIMETRE_INCOMPLET.iter().any(|m| a.contains(m)) {
            0
        } else if a.contains("règle non validée") || a.contains("règle sans statut") {
            1
        } else if a.contains("valeur(s) du référentiel non validée")
            || a.starts_with("référentiel : valeur non validée")
        {
            2
        } else if a.starts_with("correspondance non validée") {
            3
        } else {
            4
        };
        if let Some(g) = groupes.get_mut(rang) {
            g.details.push(nommer(a, salaries));
        }
    }
    groupes.retain(|g| !g.details.is_empty());
    groupes
}

/// Libellé d'un motif de contrôle non évalué.
pub(crate) fn motif_non_evalue(m: MotifNonEvalue) -> &'static str {
    match m {
        MotifNonEvalue::NonImplemente => "pas encore implémentés",
        MotifNonEvalue::TableExterne => "exigent une table de référence externe",
        MotifNonEvalue::Historique => "exigent les déclarations antérieures",
        MotifNonEvalue::NonAutomatisable => "règles éditoriales, à vérifier à la main",
    }
}
