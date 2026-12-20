//! Dépôt PostgreSQL : le trait [`Depot`] sur `paie-stockage` (ADR-0015, ADR-0017).
//!
//! - Chaque opération ouvre une transaction de dossier (`Stockage::ouvrir`) : le contexte
//!   (`lp.utilisateur_id`, `lp.dossier_id`) est posé dans la transaction et la RLS forcée revérifie
//!   en base l'appartenance de l'utilisateur et le mandat du cabinet.
//! - En défense en profondeur, le dépôt vérifie d'abord que le dossier demandé fait partie des
//!   mandats actifs **du cabinet du tenant** (`dossiers_du_cabinet`) : un utilisateur membre de deux
//!   cabinets ne lit pas, depuis l'un, un dossier de l'autre.
//! - Les codes d'URL sont les identifiants techniques (UUID) : un code mal formé est
//!   « introuvable », exactement comme un dossier d'un autre cabinet.
//! - L'identifiant de l'utilisateur de l'annuaire doit être l'UUID de `paie.utilisateur` : sinon,
//!   le dépôt refuse (échec fermé), il ne devine aucune correspondance.
//! - Nom, prénoms et NIR sont chiffrés par la clé du dossier (`paie-stockage`). Les entrées de paie
//!   (contrat, variables, cumuls) sont stockées en clair, sous RLS (ADR-0017, risques).

use std::collections::BTreeMap;
use std::future::Future;

use paie_moteur::{
    CategorieEffectif, CategorieEffectifHs, Contrat, Cumuls, Nombre, Regularisation, Variables,
};
use paie_referentiel::rationnel;
use paie_stockage::{
    ContexteDossier, DonneeSensible, ErreurStockage, NouveauSalarie, PaieSalarie,
    ParametresDossier, ParametresEtablissement, SalarieId, SalarieLu, Stockage,
    TransactionDossier, UtilisateurId,
};
use paie_types::{DossierId, EtablissementId, Periode};
use serde::{Deserialize, Serialize};

use super::depot::{
    Cabinet, Cycle, Depot, Dossier, ErreurDepot, Etablissement, IdentiteSaisie, ResultatDepot,
    Salarie, SaisieDossier, SaisieEtablissement, SaisieSalarie, Tenant,
};

/// Dépôt PostgreSQL.
#[derive(Debug, Clone)]
pub(crate) struct DepotPostgres {
    stockage: Stockage,
}

impl DepotPostgres {
    /// Dépôt sur ce stockage (pool `lp_execution` connecté, rôle vérifié par l'appelant).
    pub(crate) fn nouveau(stockage: Stockage) -> Self {
        Self { stockage }
    }
}

/// Parties de salarié des entrées du moteur, stockées dans `salarie_paie.entrees`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Parties {
    salarie: paie_moteur::Salarie,
    contrat: Contrat,
    variables: Variables,
    cumuls: Cumuls,
}

const INCOHERENT: &str = "données du dossier incohérentes en base";

fn introuvable(quoi: impl Into<String>) -> ErreurDepot {
    ErreurDepot::Introuvable { quoi: quoi.into() }
}

fn indisponible(raison: impl Into<String>) -> ErreurDepot {
    ErreurDepot::Indisponible {
        raison: raison.into(),
    }
}

fn refuse(motif: impl Into<String>) -> ErreurDepot {
    ErreurDepot::Refuse {
        motif: motif.into(),
    }
}

/// Traduction des erreurs du stockage : un contexte refusé est « introuvable » (on ne révèle pas
/// l'existence d'un dossier) ; une erreur de base n'est jamais affichée telle quelle (elle peut
/// citer une valeur) : elle est écrite sur la sortie d'erreur du serveur.
fn depuis(e: ErreurStockage) -> ErreurDepot {
    match e {
        ErreurStockage::ContexteRefuse => introuvable("dossier"),
        ErreurStockage::SirenDejaEnregistre => refuse("SIREN déjà enregistré dans libre-paie"),
        ErreurStockage::Base { .. } => {
            eprintln!("libre-paie : stockage : {e}");
            indisponible("erreur de la base de données")
        }
        autre => indisponible(autre.to_string()),
    }
}

/// Lit un UUID hyphéné (`8-4-4-4-12` chiffres hexadécimaux minuscules) en 16 octets.
pub(crate) fn uuid_octets(v: &str) -> Option<[u8; 16]> {
    let tirets = [8_usize, 13, 18, 23];
    if v.len() != 36
        || v.char_indices().any(|(i, c)| {
            (c == '-') != tirets.contains(&i)
                || (c != '-' && !(c.is_ascii_digit() || ('a'..='f').contains(&c)))
        })
    {
        return None;
    }
    let hex: Vec<u8> = v.bytes().filter(|b| *b != b'-').collect();
    let mut octets = [0_u8; 16];
    for (o, paire) in octets.iter_mut().zip(hex.chunks(2)) {
        let s = std::str::from_utf8(paire).ok()?;
        *o = u8::from_str_radix(s, 16).ok()?;
    }
    Some(octets)
}

fn utilisateur(t: &Tenant) -> ResultatDepot<UtilisateurId> {
    UtilisateurId::depuis_texte(t.utilisateur().as_str()).ok_or_else(|| {
        indisponible(
            "identifiant d'utilisateur de l'annuaire non conforme au stockage (UUID attendu)",
        )
    })
}

fn periode(texte: &str) -> ResultatDepot<Periode> {
    let (a, m) = texte.split_once('-').ok_or_else(|| indisponible(INCOHERENT))?;
    let a: u16 = a.parse().map_err(|_| indisponible(INCOHERENT))?;
    let m: u8 = m.parse().map_err(|_| indisponible(INCOHERENT))?;
    Periode::new(a, m).map_err(|_| indisponible(INCOHERENT))
}

fn texte_periode(p: Periode) -> String {
    format!("{:04}-{:02}", p.annee(), p.mois())
}

fn texte_cycle(c: Cycle) -> &'static str {
    match c {
        Cycle::Saisie => "saisie",
        Cycle::Calcule => "calcule",
    }
}

fn parametres_dossier(s: &SaisieDossier, cycle: Cycle) -> ParametresDossier {
    ParametresDossier {
        adresse: s.adresse.clone(),
        idcc: s.paie.idcc.clone(),
        convention: s.convention.clone(),
        categorie_effectif: s.paie.categorie_effectif.cle().to_owned(),
        categorie_effectif_hs: s
            .paie
            .categorie_effectif_heures_supplementaires
            .cle()
            .to_owned(),
        regularisation_rgdu: match s.paie.regularisation_rgdu {
            Regularisation::Progressive => "progressive",
            Regularisation::Annuelle => "annuelle",
        }
        .to_owned(),
        periode: texte_periode(s.periode),
        cycle: texte_cycle(cycle).to_owned(),
    }
}

fn parametres_etablissement(s: &SaisieEtablissement) -> ResultatDepot<ParametresEtablissement> {
    let horaire = match &s.paie.horaire_collectif_mensuel {
        Some(h) => Some(
            super::saisie::decimal(h.valeur())
                .ok_or_else(|| refuse("horaire collectif trop précis"))?,
        ),
        None => None,
    };
    Ok(ParametresEtablissement {
        nom: s.nom.clone(),
        naf: s.naf.clone(),
        commune_libelle: s.commune.clone(),
        commune_insee: s.paie.commune.clone(),
        territoire: s.paie.territoire.clone(),
        assujetti_versement_mobilite: s.paie.assujetti_versement_mobilite,
        horaire_collectif_mensuel: horaire,
        at_mp_taux: s.at_mp.clone(),
        at_mp_source: s.at_mp_source.clone(),
    })
}

fn paie_salarie(s: &SaisieSalarie, confirmees: bool) -> ResultatDepot<PaieSalarie> {
    let parties = Parties {
        salarie: s.salarie.clone(),
        contrat: s.contrat.clone(),
        variables: s.variables.clone(),
        cumuls: s.cumuls.clone(),
    };
    Ok(PaieSalarie {
        emploi: s.emploi.clone(),
        position: s.position.clone(),
        coefficient: i32::from(s.coefficient),
        entrees: serde_json::to_value(&parties)
            .map_err(|_| indisponible("entrées du salarié non sérialisables"))?,
        connu_a: s.connu_a,
        variables_confirmees: confirmees,
    })
}

/// Lit un dossier complet (identité, paramètres, établissements) dans sa transaction.
async fn lire_dossier(tx: &mut TransactionDossier) -> ResultatDepot<Dossier> {
    let lu = tx
        .lire_dossier()
        .await
        .map_err(depuis)?
        .ok_or_else(|| introuvable("dossier"))?;
    let p = tx
        .lire_parametres_dossier()
        .await
        .map_err(depuis)?
        .ok_or_else(|| indisponible("paramètres de paie du dossier absents"))?;
    let choix = |v: &str, options: &[(&str, u8)]| {
        options
            .iter()
            .find(|(k, _)| *k == v)
            .map(|(_, x)| *x)
            .ok_or_else(|| indisponible(INCOHERENT))
    };
    let categorie_effectif = match choix(&p.categorie_effectif, &[("moins_de_50", 0), ("50_et_plus", 1)])? {
        0 => CategorieEffectif::MoinsDe50,
        _ => CategorieEffectif::CinquanteEtPlus,
    };
    let categorie_hs = match choix(&p.categorie_effectif_hs, &[("moins_de_20", 0), ("20_et_plus", 1)])? {
        0 => CategorieEffectifHs::MoinsDe20,
        _ => CategorieEffectifHs::VingtEtPlus,
    };
    let regularisation = match choix(&p.regularisation_rgdu, &[("progressive", 0), ("annuelle", 1)])? {
        0 => Regularisation::Progressive,
        _ => Regularisation::Annuelle,
    };
    let cycle = match choix(&p.cycle, &[("saisie", 0), ("calcule", 1)])? {
        0 => Cycle::Saisie,
        _ => Cycle::Calcule,
    };
    let mut etablissements = Vec::new();
    for (e, params) in tx.etablissements_detailles().await.map_err(depuis)? {
        let code = e.id.to_string();
        etablissements.push(match params {
            Some(x) => {
                let horaire = match &x.horaire_collectif_mensuel {
                    Some(h) => Some(Nombre(rationnel(h).ok_or_else(|| indisponible(INCOHERENT))?)),
                    None => None,
                };
                Etablissement {
                    code,
                    nom: x.nom,
                    siret: e.siret,
                    naf: x.naf,
                    commune: x.commune_libelle,
                    at_mp: x.at_mp_taux,
                    at_mp_source: x.at_mp_source,
                    paie: Some(paie_moteur::Etablissement {
                        commune: x.commune_insee,
                        territoire: x.territoire,
                        assujetti_versement_mobilite: x.assujetti_versement_mobilite,
                        horaire_collectif_mensuel: horaire,
                    }),
                }
            }
            // Établissement créé hors de l'application, sans paramètres : affiché, mais aucun
            // salarié ne peut y être affecté ni calculé (échec fermé).
            None => Etablissement {
                code,
                nom: e.siret.clone(),
                siret: e.siret,
                naf: String::new(),
                commune: String::new(),
                at_mp: None,
                at_mp_source: None,
                paie: None,
            },
        });
    }
    Ok(Dossier {
        code: lu.id.to_string(),
        raison_sociale: lu.raison_sociale,
        siren: lu.siren,
        adresse: p.adresse,
        convention: p.convention,
        periode: periode(&p.periode)?,
        cycle,
        etablissements,
        paie: Some(paie_moteur::Dossier {
            idcc: p.idcc,
            categorie_effectif,
            categorie_effectif_heures_supplementaires: categorie_hs,
            regularisation_rgdu: regularisation,
        }),
    })
}

fn salarie(d: &Dossier, lu: SalarieLu, p: PaieSalarie) -> ResultatDepot<Salarie> {
    let parties: Parties = serde_json::from_value(p.entrees)
        .map_err(|_| indisponible("entrées de paie du salarié illisibles"))?;
    let coefficient = u16::try_from(p.coefficient).map_err(|_| indisponible(INCOHERENT))?;
    let saisie = SaisieSalarie {
        matricule: lu.matricule.clone(),
        emploi: p.emploi.clone(),
        position: p.position,
        coefficient,
        etablissement: lu.etablissement.to_string(),
        salarie: parties.salarie,
        contrat: parties.contrat,
        variables: parties.variables,
        cumuls: parties.cumuls,
        connu_a: p.connu_a,
    };
    let entrees = saisie
        .entrees(d)
        .ok_or_else(|| indisponible("entrées du salarié incomplètes (établissement sans paramètres)"))?;
    Ok(Salarie {
        code: lu.id.to_string(),
        nom: format!("{} {}", lu.nom.exposer().to_uppercase(), lu.prenoms.exposer()),
        matricule: lu.matricule,
        emploi: p.emploi,
        classification: Some(saisie.classification()),
        etablissement: saisie.etablissement.clone(),
        entrees,
        connu_a: p.connu_a,
        conge: None,
        variables_confirmees: p.variables_confirmees,
        cas_reference: None,
        saisie: Some(saisie),
    })
}

/// Salariés du dossier, dans l'ordre des matricules.
async fn lire_salaries(tx: &mut TransactionDossier, d: &Dossier) -> ResultatDepot<Vec<Salarie>> {
    let mut paies: BTreeMap<SalarieId, PaieSalarie> = tx
        .paies_salaries()
        .await
        .map_err(depuis)?
        .into_iter()
        .collect();
    let mut v = Vec::new();
    for lu in tx.salaries().await.map_err(depuis)? {
        let p = paies
            .remove(&lu.id)
            .ok_or_else(|| indisponible("fiche de paie d'un salarié absente"))?;
        v.push(salarie(d, lu, p)?);
    }
    Ok(v)
}

fn etablissement_id(code: &str) -> Option<EtablissementId> {
    uuid_octets(code).map(EtablissementId::depuis_octets)
}

impl DepotPostgres {
    /// Ouvre la transaction d'un dossier **du cabinet du tenant**. Code mal formé, dossier hors
    /// des mandats du cabinet ou contexte refusé par la base : introuvable.
    async fn ouvrir(&self, t: &Tenant, code: &str) -> ResultatDepot<TransactionDossier> {
        let u = utilisateur(t)?;
        let id = uuid_octets(code)
            .map(DossierId::depuis_octets)
            .ok_or_else(|| introuvable("dossier"))?;
        let mandats = self
            .stockage
            .dossiers_du_cabinet(u, t.cabinet())
            .await
            .map_err(depuis)?;
        if !mandats.contains(&id) {
            return Err(introuvable("dossier"));
        }
        self.stockage
            .ouvrir(ContexteDossier {
                utilisateur: u,
                dossier: id,
            })
            .await
            .map_err(depuis)
    }

    /// Transaction du dossier et le dossier lu.
    async fn ouvrir_lire(
        &self,
        t: &Tenant,
        code: &str,
    ) -> ResultatDepot<(TransactionDossier, Dossier)> {
        let mut tx = self.ouvrir(t, code).await?;
        let d = lire_dossier(&mut tx).await?;
        Ok((tx, d))
    }
}

/// Termine une lecture : la transaction est annulée (rien n'a été écrit).
async fn fin_lecture<T>(tx: TransactionDossier, r: T) -> ResultatDepot<T> {
    tx.annuler().await.map_err(depuis)?;
    Ok(r)
}

/// Termine une écriture : validée si `r` est un succès, annulée sinon.
async fn fin_ecriture<T>(tx: TransactionDossier, r: ResultatDepot<T>) -> ResultatDepot<T> {
    match r {
        Ok(v) => {
            tx.valider().await.map_err(depuis)?;
            Ok(v)
        }
        Err(e) => {
            tx.annuler().await.map_err(depuis)?;
            Err(e)
        }
    }
}

fn salarie_id(code: &str) -> ResultatDepot<SalarieId> {
    SalarieId::depuis_texte(code).ok_or_else(|| introuvable(format!("salarié {code}")))
}

fn matricule_libre(salaries: &[SalarieLu], matricule: &str, sauf: Option<SalarieId>) -> ResultatDepot<()> {
    if salaries
        .iter()
        .any(|s| s.matricule.eq_ignore_ascii_case(matricule) && Some(s.id) != sauf)
    {
        Err(refuse("matricule déjà présent dans le dossier"))
    } else {
        Ok(())
    }
}

fn affectation(d: &Dossier, saisie: &SaisieSalarie) -> ResultatDepot<EtablissementId> {
    match d.etablissement(&saisie.etablissement) {
        Some(e) if e.paie.is_some() => {
            etablissement_id(&e.code).ok_or_else(|| refuse("établissement d'affectation inconnu"))
        }
        _ => Err(refuse("établissement d'affectation inconnu")),
    }
}

impl Depot for DepotPostgres {
    fn cabinet(&self, t: &Tenant) -> impl Future<Output = ResultatDepot<Cabinet>> + Send {
        async move {
            let u = utilisateur(t)?;
            let nom = self
                .stockage
                .cabinet(u, t.cabinet())
                .await
                .map_err(depuis)?
                .ok_or_else(|| introuvable("cabinet"))?;
            Ok(Cabinet {
                id: t.cabinet(),
                nom,
            })
        }
    }

    fn dossiers(&self, t: &Tenant) -> impl Future<Output = ResultatDepot<Vec<Dossier>>> + Send {
        async move {
            let u = utilisateur(t)?;
            let ids = self
                .stockage
                .dossiers_du_cabinet(u, t.cabinet())
                .await
                .map_err(depuis)?;
            let mut v = Vec::new();
            for id in ids {
                let mut tx = self
                    .stockage
                    .ouvrir(ContexteDossier {
                        utilisateur: u,
                        dossier: id,
                    })
                    .await
                    .map_err(depuis)?;
                v.push(lire_dossier(&mut tx).await?);
                tx.annuler().await.map_err(depuis)?;
            }
            v.sort_by(|a, b| a.raison_sociale.cmp(&b.raison_sociale).then(a.code.cmp(&b.code)));
            Ok(v)
        }
    }

    fn dossier(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Dossier>> + Send {
        async move {
            let (tx, d) = self.ouvrir_lire(t, dossier).await?;
            fin_lecture(tx, d).await
        }
    }

    fn salaries(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Vec<Salarie>>> + Send {
        async move {
            let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
            let v = lire_salaries(&mut tx, &d).await?;
            fin_lecture(tx, v).await
        }
    }

    fn salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        code: &str,
    ) -> impl Future<Output = ResultatDepot<Salarie>> + Send {
        async move {
            let id = salarie_id(code)?.to_string();
            let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
            let s = lire_salaries(&mut tx, &d)
                .await?
                .into_iter()
                .find(|s| s.code == id)
                .ok_or_else(|| introuvable(format!("salarié {code}")))?;
            fin_lecture(tx, s).await
        }
    }

    fn confirmer_variables(
        &self,
        t: &Tenant,
        dossier: &str,
        code: &str,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        async move {
            let (mut tx, _d) = self.ouvrir_lire(t, dossier).await?;
            let r = async {
            let id = salarie_id(code)?;
            if tx.confirmer_variables(id).await.map_err(depuis)? {
                Ok(())
            } else {
                Err(introuvable(format!("salarié {code}")))
            }}
            .await;
            fin_ecriture(tx, r).await
        }
    }

    fn changer_cycle(
        &self,
        t: &Tenant,
        dossier: &str,
        cycle: Cycle,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        async move {
            let (mut tx, _d) = self.ouvrir_lire(t, dossier).await?;
            let r = async {
            if tx.changer_cycle(texte_cycle(cycle)).await.map_err(depuis)? {
                Ok(())
            } else {
                Err(indisponible("paramètres de paie du dossier absents"))
            }}
            .await;
            fin_ecriture(tx, r).await
        }
    }

    fn creer_dossier(
        &self,
        t: &Tenant,
        saisie: &SaisieDossier,
    ) -> impl Future<Output = ResultatDepot<String>> + Send {
        async move {
            let u = utilisateur(t)?;
            let mut tx = self
                .stockage
                .creer_dossier(u, t.cabinet(), &saisie.siren, &saisie.raison_sociale)
                .await
                .map_err(depuis)?;
            tx.creer_cle().await.map_err(depuis)?;
            tx.ecrire_parametres_dossier(&parametres_dossier(saisie, Cycle::Saisie))
                .await
                .map_err(depuis)?;
            let code = tx.dossier().to_string();
            tx.valider().await.map_err(depuis)?;
            Ok(code)
        }
    }

    fn modifier_dossier(
        &self,
        t: &Tenant,
        dossier: &str,
        saisie: &SaisieDossier,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        async move {
            let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
            let r = async {
            if saisie.siren != d.siren {
                return Err(refuse("le SIREN d'un dossier ne se modifie pas"));
            }
            tx.modifier_raison_sociale(&saisie.raison_sociale)
                .await
                .map_err(depuis)?;
            tx.ecrire_parametres_dossier(&parametres_dossier(saisie, d.cycle))
                .await
                .map_err(depuis)?;
            if saisie.periode != d.periode {
                for (id, mut p) in tx.paies_salaries().await.map_err(depuis)? {
                    p.variables_confirmees = false;
                    tx.ecrire_paie_salarie(id, &p).await.map_err(depuis)?;
                }
            }
            Ok(())}
            .await;
            fin_ecriture(tx, r).await
        }
    }

    fn creer_etablissement(
        &self,
        t: &Tenant,
        dossier: &str,
        saisie: &SaisieEtablissement,
    ) -> impl Future<Output = ResultatDepot<String>> + Send {
        async move {
            let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
            let r = async {
            if d.etablissements.iter().any(|e| e.siret == saisie.siret) {
                return Err(refuse("SIRET déjà présent dans le dossier"));
            }
            let params = parametres_etablissement(saisie)?;
            let id = tx
                .ajouter_etablissement(&saisie.siret)
                .await
                .map_err(depuis)?;
            tx.ecrire_parametres_etablissement(id, &params)
                .await
                .map_err(depuis)?;
            Ok(id.to_string())}
            .await;
            fin_ecriture(tx, r).await
        }
    }

    fn modifier_etablissement(
        &self,
        t: &Tenant,
        dossier: &str,
        code: &str,
        saisie: &SaisieEtablissement,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        async move {
            let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
            let r = async {
            let e = d
                .etablissement(code)
                .ok_or_else(|| introuvable(format!("établissement {code}")))?;
            if e.siret != saisie.siret {
                return Err(refuse("le SIRET d'un établissement ne se modifie pas"));
            }
            let id = etablissement_id(code).ok_or_else(|| introuvable("établissement"))?;
            tx.ecrire_parametres_etablissement(id, &parametres_etablissement(saisie)?)
                .await
                .map_err(depuis)}
            .await;
            fin_ecriture(tx, r).await
        }
    }

    fn creer_salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        identite: &IdentiteSaisie,
        saisie: &SaisieSalarie,
    ) -> impl Future<Output = ResultatDepot<String>> + Send {
        async move {
            let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
            let r = async {
            let etab = affectation(&d, saisie)?;
            if saisie.entrees(&d).is_none() {
                return Err(refuse("entrées du salarié incomplètes"));
            }
            let existants = tx.salaries().await.map_err(depuis)?;
            matricule_libre(&existants, &saisie.matricule, None)?;
            let id = tx
                .ajouter_salarie(&NouveauSalarie {
                    etablissement: etab,
                    matricule: saisie.matricule.clone(),
                    nom: DonneeSensible::new(identite.nom.clone()),
                    prenoms: DonneeSensible::new(identite.prenoms.clone()),
                    nir: DonneeSensible::new(identite.nir.clone()),
                    iban: None,
                })
                .await
                .map_err(depuis)?;
            tx.ecrire_paie_salarie(id, &paie_salarie(saisie, false)?)
                .await
                .map_err(depuis)?;
            Ok(id.to_string())}
            .await;
            fin_ecriture(tx, r).await
        }
    }

    fn modifier_salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        code: &str,
        saisie: &SaisieSalarie,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        async move {
            let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
            let r = async {
            let id = salarie_id(code)?;
            let etab = affectation(&d, saisie)?;
            if saisie.entrees(&d).is_none() {
                return Err(refuse("entrées du salarié incomplètes"));
            }
            let existants = tx.salaries().await.map_err(depuis)?;
            if !existants.iter().any(|s| s.id == id) {
                return Err(introuvable(format!("salarié {code}")));
            }
            matricule_libre(&existants, &saisie.matricule, Some(id))?;
            if !tx
                .modifier_affectation(id, etab, &saisie.matricule)
                .await
                .map_err(depuis)?
            {
                return Err(introuvable(format!("salarié {code}")));
            }
            tx.ecrire_paie_salarie(id, &paie_salarie(saisie, false)?)
                .await
                .map_err(depuis)}
            .await;
            fin_ecriture(tx, r).await
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn uuid_stricts() {
        let o = uuid_octets("0d0d0d0d-0d0d-0d0d-0d0d-0d0d0d0d0d0d").unwrap();
        assert_eq!(o, [0x0d; 16]);
        for mauvais in [
            "",
            "0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d0d",
            "0D0D0D0D-0D0D-0D0D-0D0D-0D0D0D0D0D0D",
            "0d0d0d0d-0d0d-0d0d-0d0d-0d0d0d0d0d0g",
            "../../0d-0d0d-0d0d-0d0d-0d0d0d0d0d0d",
            "999999980",
        ] {
            assert!(uuid_octets(mauvais).is_none(), "{mauvais}");
        }
    }
}
