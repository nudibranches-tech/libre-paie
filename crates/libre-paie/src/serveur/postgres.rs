//! Dépôt PostgreSQL : le trait [`Depot`] sur `paie-stockage` (ADR-0015, ADR-0018).
//!
//! - Chaque opération ouvre une transaction de dossier (`Stockage::ouvrir`) : le contexte
//!   (utilisateur, dossier) est posé dans la transaction sous la forme d'un jeton signé que la base
//!   vérifie (ADR-0024), et la RLS forcée revérifie en base l'appartenance de l'utilisateur et le
//!   mandat du cabinet.
//! - En défense en profondeur, le dépôt vérifie d'abord que le dossier demandé fait partie des
//!   mandats actifs **du cabinet du tenant** (`dossiers_du_cabinet`) : un utilisateur membre de deux
//!   cabinets ne lit pas, depuis l'un, un dossier de l'autre.
//! - Les codes d'URL sont les identifiants techniques (UUID) : un code mal formé est
//!   « introuvable », exactement comme un dossier d'un autre cabinet.
//! - L'identifiant de l'utilisateur de l'annuaire doit être l'UUID de `paie.utilisateur` : sinon,
//!   le dépôt refuse (échec fermé), il ne devine aucune correspondance.
//! - Toute donnée personnelle est chiffrée par la clé du dossier (`paie-stockage`) : nom, prénoms
//!   et NIR (colonnes de `salarie`) ; fiche de paie, données déclaratives DSN, paramétrage et
//!   comptes de congés (documents chiffrés, versionnés, en ajout seul : `documents.rs`, ADR-0018).
//!   En clair restent les données de l'entreprise (dossier, établissements) et le matricule.
//! - Toute écriture de saisie remet la paie du mois « en saisie » dans la même transaction.

use std::collections::BTreeMap;

use paie_moteur::{CategorieEffectif, CategorieEffectifHs, Nombre, Regularisation};
use paie_referentiel::rationnel;
use paie_stockage::{
    ContexteDossier, DocumentLu, DonneeSensible, ErreurStockage, NatureDocument, NouveauSalarie,
    ParametresDossier, ParametresEtablissement, SalarieId, SalarieLu, Stockage, TransactionDossier,
    UtilisateurId,
};
use paie_types::{DossierId, EtablissementId, Periode};

use super::declaratif::{DonneesDeclaratives, assembler_dsn, change_la_tenue};
use super::depot::{
    Cabinet, Cloture, CompteConges, Cycle, Depot, Dossier, ErreurDepot, Etablissement,
    IdentiteSaisie, ParametrageConges, ParametresDsn, ResultatDepot, SaisieDossier,
    SaisieEtablissement, SaisieSalarie, Salarie, Tenant,
};
use super::documents::{ClotureStockees, CompteStocke, Fiche, Illisible, ParametrageStocke};
use super::memoire::TENUE;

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

    /// Écrit le paramétrage des congés d'un dossier du cabinet du tenant (version suivante du
    /// document chiffré). Aucun écran ne le saisit encore : sert à l'amorçage de la démonstration.
    pub(crate) async fn amorcer_parametrage_conges(
        &self,
        t: &Tenant,
        dossier: &str,
        p: &ParametrageConges,
    ) -> ResultatDepot<()> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            let objet = objet_dossier(&d)?;
            let version = tx
                .lire_document(NatureDocument::ParametrageConges, objet)
                .await
                .map_err(depuis)?
                .map_or(0, |doc| doc.version);
            let contenu = en_json(&ParametrageStocke::depuis(p))?;
            tx.ecrire_document(NatureDocument::ParametrageConges, objet, version, &contenu)
                .await
                .map_err(depuis)?;
            Ok(())
        }
        .await;
        fin_ecriture(tx, r).await
    }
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
        ErreurStockage::SirenDejaEnregistre => refuse("SIREN déjà enregistré dans ce cabinet"),
        ErreurStockage::VersionConcurrente => ErreurDepot::Concurrence {
            quoi: "donnée chiffrée du dossier".to_owned(),
        },
        ErreurStockage::Base { .. } => {
            {
                use std::io::Write as _;
                let _ = writeln!(std::io::stderr().lock(), "libre-paie : stockage : {e}");
            }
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
    let (a, m) = texte
        .split_once('-')
        .ok_or_else(|| indisponible(INCOHERENT))?;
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
        assujetti_forfait_social: s.paie.assujetti_forfait_social,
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

fn illisible(e: Illisible) -> ErreurDepot {
    indisponible(format!("donnée chiffrée illisible : {}", e.0))
}

fn json<T: serde::de::DeserializeOwned>(doc: &DocumentLu) -> ResultatDepot<T> {
    serde_json::from_slice(&doc.contenu).map_err(|_| indisponible("document chiffré illisible"))
}

fn en_json<T: serde::Serialize>(v: &T) -> ResultatDepot<zeroize::Zeroizing<Vec<u8>>> {
    serde_json::to_vec(v)
        .map(zeroize::Zeroizing::new)
        .map_err(|_| indisponible("document non sérialisable"))
}

/// Écrit la fiche de paie du salarié `id`, version suivant `version_lue`.
async fn ecrire_fiche(
    tx: &mut TransactionDossier,
    id: SalarieId,
    version_lue: i64,
    fiche: &Fiche,
) -> ResultatDepot<()> {
    let contenu = en_json(fiche)?;
    tx.ecrire_document(
        NatureDocument::PaieSalarie,
        id.octets(),
        version_lue,
        &contenu,
    )
    .await
    .map_err(depuis)?;
    Ok(())
}

/// Fiche de paie du salarié `id` et sa version ; introuvable sans fiche.
async fn lire_fiche(tx: &mut TransactionDossier, id: SalarieId) -> ResultatDepot<(i64, Fiche)> {
    let doc = tx
        .lire_document(NatureDocument::PaieSalarie, id.octets())
        .await
        .map_err(depuis)?
        .ok_or_else(|| introuvable("fiche de paie"))?;
    Ok((doc.version, json(&doc)?))
}

/// Remet la paie du mois « en saisie », dans la transaction de l'écriture (R1).
async fn rouvrir(tx: &mut TransactionDossier) -> ResultatDepot<()> {
    if tx
        .changer_cycle(texte_cycle(Cycle::Saisie))
        .await
        .map_err(depuis)?
    {
        Ok(())
    } else {
        Err(indisponible("paramètres de paie du dossier absents"))
    }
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
    let categorie_effectif = match choix(
        &p.categorie_effectif,
        &[("moins_de_50", 0), ("50_et_plus", 1)],
    )? {
        0 => CategorieEffectif::MoinsDe50,
        _ => CategorieEffectif::CinquanteEtPlus,
    };
    let categorie_hs = match choix(
        &p.categorie_effectif_hs,
        &[("moins_de_20", 0), ("20_et_plus", 1)],
    )? {
        0 => CategorieEffectifHs::MoinsDe20,
        _ => CategorieEffectifHs::VingtEtPlus,
    };
    let regularisation = match choix(
        &p.regularisation_rgdu,
        &[("progressive", 0), ("annuelle", 1)],
    )? {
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
                    Some(h) => Some(Nombre(
                        rationnel(h).ok_or_else(|| indisponible(INCOHERENT))?,
                    )),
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
    let contrats_psc = match tx
        .lire_document(NatureDocument::ContratsPsc, lu.id.octets())
        .await
        .map_err(depuis)?
    {
        Some(doc) => Some(json::<paie_moteur::ContratsPsc>(&doc)?),
        None => None,
    };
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
            assujetti_forfait_social: p.assujetti_forfait_social,
        }),
        contrats_psc,
    })
}

fn salarie(d: &Dossier, lu: SalarieLu, f: &Fiche) -> ResultatDepot<Salarie> {
    let saisie = f
        .saisie(lu.matricule.clone(), lu.etablissement.to_string())
        .map_err(illisible)?;
    let entrees = saisie.entrees(d).ok_or_else(|| {
        indisponible("entrées du salarié incomplètes (établissement sans paramètres)")
    })?;
    Ok(Salarie {
        code: lu.id.to_string(),
        nom: format!(
            "{} {}",
            lu.nom.exposer().to_uppercase(),
            lu.prenoms.exposer()
        ),
        matricule: lu.matricule,
        emploi: f.emploi.clone(),
        classification: Some(saisie.classification()),
        etablissement: saisie.etablissement.clone(),
        entrees,
        connu_a: saisie.connu_a,
        conge: None,
        variables_confirmees: f.variables_confirmees,
        cas_reference: None,
        saisie: Some(saisie),
    })
}

/// Salariés du dossier, dans l'ordre des matricules.
async fn lire_salaries(tx: &mut TransactionDossier, d: &Dossier) -> ResultatDepot<Vec<Salarie>> {
    let mut fiches: BTreeMap<[u8; 16], DocumentLu> = tx
        .lire_documents(NatureDocument::PaieSalarie)
        .await
        .map_err(depuis)?
        .into_iter()
        .collect();
    let mut v = Vec::new();
    for lu in tx.salaries().await.map_err(depuis)? {
        let doc = fiches
            .remove(&lu.id.octets())
            .ok_or_else(|| indisponible("fiche de paie d'un salarié absente"))?;
        let f: Fiche = json(&doc)?;
        v.push(salarie(d, lu, &f)?);
    }
    Ok(v)
}

/// Identifiant (octets) du dossier lu.
fn objet_dossier(d: &Dossier) -> ResultatDepot<[u8; 16]> {
    uuid_octets(&d.code).ok_or_else(|| indisponible(INCOHERENT))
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

/// Termine une lecture dont le résultat peut être une erreur : la transaction est annulée.
async fn fin_lecture_r<T>(tx: TransactionDossier, r: ResultatDepot<T>) -> ResultatDepot<T> {
    tx.annuler().await.map_err(depuis)?;
    r
}

/// Le salarié `code` du dossier de la transaction ; introuvable sinon.
async fn salarie_existant(tx: &mut TransactionDossier, code: &str) -> ResultatDepot<SalarieId> {
    let id = salarie_id(code)?;
    if tx.lire_salarie(id).await.map_err(depuis)?.is_some() {
        Ok(id)
    } else {
        Err(introuvable(format!("salarié {code}")))
    }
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

fn matricule_libre(
    salaries: &[SalarieLu],
    matricule: &str,
    sauf: Option<SalarieId>,
) -> ResultatDepot<()> {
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
    async fn cabinet(&self, t: &Tenant) -> ResultatDepot<Cabinet> {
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

    async fn dossiers(&self, t: &Tenant) -> ResultatDepot<Vec<Dossier>> {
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
        v.sort_by(|a, b| {
            a.raison_sociale
                .cmp(&b.raison_sociale)
                .then(a.code.cmp(&b.code))
        });
        Ok(v)
    }

    async fn dossier(&self, t: &Tenant, dossier: &str) -> ResultatDepot<Dossier> {
        let (tx, d) = self.ouvrir_lire(t, dossier).await?;
        fin_lecture(tx, d).await
    }

    async fn salaries(&self, t: &Tenant, dossier: &str) -> ResultatDepot<Vec<Salarie>> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let v = lire_salaries(&mut tx, &d).await?;
        fin_lecture(tx, v).await
    }

    async fn salarie(&self, t: &Tenant, dossier: &str, code: &str) -> ResultatDepot<Salarie> {
        let id = salarie_id(code)?.to_string();
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let s = lire_salaries(&mut tx, &d)
            .await?
            .into_iter()
            .find(|s| s.code == id)
            .ok_or_else(|| introuvable(format!("salarié {code}")))?;
        fin_lecture(tx, s).await
    }

    async fn confirmer_variables(
        &self,
        t: &Tenant,
        dossier: &str,
        code: &str,
    ) -> ResultatDepot<()> {
        let (mut tx, _d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            let id = salarie_id(code)?;
            let (version, mut fiche) = lire_fiche(&mut tx, id).await?;
            fiche.variables_confirmees = true;
            ecrire_fiche(&mut tx, id, version, &fiche).await
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn changer_cycle(&self, t: &Tenant, dossier: &str, cycle: Cycle) -> ResultatDepot<()> {
        let (mut tx, _d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            if tx.changer_cycle(texte_cycle(cycle)).await.map_err(depuis)? {
                Ok(())
            } else {
                Err(indisponible("paramètres de paie du dossier absents"))
            }
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn creer_dossier(&self, t: &Tenant, saisie: &SaisieDossier) -> ResultatDepot<String> {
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

    async fn modifier_dossier(
        &self,
        t: &Tenant,
        dossier: &str,
        saisie: &SaisieDossier,
    ) -> ResultatDepot<()> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            if saisie.siren != d.siren {
                return Err(refuse("le SIREN d'un dossier ne se modifie pas"));
            }
            tx.modifier_raison_sociale(&saisie.raison_sociale)
                .await
                .map_err(depuis)?;
            tx.ecrire_parametres_dossier(&parametres_dossier(saisie, Cycle::Saisie))
                .await
                .map_err(depuis)?;
            if saisie.periode != d.periode {
                for (objet, doc) in tx
                    .lire_documents(NatureDocument::PaieSalarie)
                    .await
                    .map_err(depuis)?
                {
                    let mut fiche: Fiche = json(&doc)?;
                    fiche.variables_confirmees = false;
                    ecrire_fiche(
                        &mut tx,
                        SalarieId::depuis_octets(objet),
                        doc.version,
                        &fiche,
                    )
                    .await?;
                }
            }
            Ok(())
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn creer_etablissement(
        &self,
        t: &Tenant,
        dossier: &str,
        saisie: &SaisieEtablissement,
    ) -> ResultatDepot<String> {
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
            rouvrir(&mut tx).await?;
            Ok(id.to_string())
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn modifier_etablissement(
        &self,
        t: &Tenant,
        dossier: &str,
        code: &str,
        saisie: &SaisieEtablissement,
    ) -> ResultatDepot<()> {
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
                .map_err(depuis)?;
            rouvrir(&mut tx).await
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn creer_salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        identite: &IdentiteSaisie,
        saisie: &SaisieSalarie,
    ) -> ResultatDepot<String> {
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
            ecrire_fiche(&mut tx, id, 0, &Fiche::depuis(saisie, false)).await?;
            rouvrir(&mut tx).await?;
            Ok(id.to_string())
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn enregistrer_contrats_psc(
        &self,
        t: &Tenant,
        dossier: &str,
        contrats: &paie_moteur::ContratsPsc,
    ) -> ResultatDepot<()> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            let objet = objet_dossier(&d)?;
            let version = tx
                .lire_document(NatureDocument::ContratsPsc, objet)
                .await
                .map_err(depuis)?
                .map_or(0, |doc| doc.version);
            let contenu = en_json(contrats)?;
            tx.ecrire_document(NatureDocument::ContratsPsc, objet, version, &contenu)
                .await
                .map_err(depuis)?;
            // Les fiches voient ces contrats : instant de connaissance mis à jour, à confirmer.
            for (o, doc) in tx
                .lire_documents(NatureDocument::PaieSalarie)
                .await
                .map_err(depuis)?
            {
                let mut fiche: Fiche = json(&doc)?;
                fiche.connu_a.clone_from(&contrats.saisi_le);
                fiche.variables_confirmees = false;
                ecrire_fiche(&mut tx, SalarieId::depuis_octets(o), doc.version, &fiche).await?;
            }
            rouvrir(&mut tx).await
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn modifier_salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        code: &str,
        saisie: &SaisieSalarie,
    ) -> ResultatDepot<()> {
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
            let (version, _) = lire_fiche(&mut tx, id).await?;
            ecrire_fiche(&mut tx, id, version, &Fiche::depuis(saisie, false)).await?;
            rouvrir(&mut tx).await
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn parametres_dsn(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> ResultatDepot<Option<ParametresDsn>> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            let x = lire_declaratifs(&mut tx, &d).await?;
            let mut identites = BTreeMap::new();
            for s in tx.salaries().await.map_err(depuis)? {
                identites.insert(
                    s.id.to_string(),
                    IdentiteSaisie {
                        nom: s.nom.exposer().to_owned(),
                        prenoms: s.prenoms.exposer().to_owned(),
                        nir: s.nir.exposer().to_owned(),
                    },
                );
            }
            Ok(assembler_dsn(&d, &x, &identites))
        }
        .await;
        fin_lecture_r(tx, r).await
    }

    async fn donnees_declaratives(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> ResultatDepot<DonneesDeclaratives> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let r = lire_declaratifs(&mut tx, &d).await;
        fin_lecture_r(tx, r).await
    }

    async fn enregistrer_donnees_declaratives(
        &self,
        t: &Tenant,
        dossier: &str,
        donnees: DonneesDeclaratives,
    ) -> ResultatDepot<()> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            if donnees
                .etablissements
                .keys()
                .any(|e| d.etablissement(e).is_none())
            {
                return Err(introuvable("établissement"));
            }
            let existants: Vec<String> = tx
                .salaries()
                .await
                .map_err(depuis)?
                .iter()
                .map(|s| s.id.to_string())
                .collect();
            if donnees.salaries.keys().any(|s| !existants.contains(s)) {
                return Err(introuvable("salarié"));
            }
            let version_lue =
                i64::try_from(donnees.version).map_err(|_| ErreurDepot::Concurrence {
                    quoi: "version des données déclaratives".to_owned(),
                })?;
            let contenu = en_json(&donnees)?;
            tx.ecrire_document(
                NatureDocument::ParametresDsn,
                objet_dossier(&d)?,
                version_lue,
                &contenu,
            )
            .await
            .map_err(depuis)?;
            Ok(())
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn enregistrer_parametrage_conges(
        &self,
        t: &Tenant,
        dossier: &str,
        parametrage: &ParametrageConges,
    ) -> ResultatDepot<()> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            let objet = objet_dossier(&d)?;
            // Même verrou que toute écriture d'un compte de congés : la décision « un compte
            // existe-t-il ? » ne peut pas croiser la création concurrente d'un premier compte.
            tx.verrouiller_nature(NatureDocument::CompteConges)
                .await
                .map_err(depuis)?;
            let lu = tx
                .lire_document(NatureDocument::ParametrageConges, objet)
                .await
                .map_err(depuis)?;
            let version = match &lu {
                Some(doc) => {
                    let avant = json::<ParametrageStocke>(doc)?.vers().map_err(illisible)?;
                    let comptes = !tx
                        .lire_documents(NatureDocument::CompteConges)
                        .await
                        .map_err(depuis)?
                        .is_empty();
                    if comptes && change_la_tenue(&avant, parametrage) {
                        return Err(refuse(TENUE));
                    }
                    doc.version
                }
                None => 0,
            };
            let contenu = en_json(&ParametrageStocke::depuis(parametrage))?;
            tx.ecrire_document(NatureDocument::ParametrageConges, objet, version, &contenu)
                .await
                .map_err(depuis)?;
            rouvrir(&mut tx).await
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn parametrage_conges(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> ResultatDepot<Option<ParametrageConges>> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            let objet = objet_dossier(&d)?;
            match tx
                .lire_document(NatureDocument::ParametrageConges, objet)
                .await
                .map_err(depuis)?
            {
                Some(doc) => json::<ParametrageStocke>(&doc)?
                    .vers()
                    .map(Some)
                    .map_err(illisible),
                None => Ok(None),
            }
        }
        .await;
        fin_lecture_r(tx, r).await
    }

    async fn compte_conges(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
    ) -> ResultatDepot<Option<CompteConges>> {
        let (mut tx, _d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            let id = salarie_existant(&mut tx, salarie).await?;
            match tx
                .lire_document(NatureDocument::CompteConges, id.octets())
                .await
                .map_err(depuis)?
            {
                Some(doc) => {
                    let version =
                        u64::try_from(doc.version).map_err(|_| indisponible(INCOHERENT))?;
                    json::<CompteStocke>(&doc)?
                        .vers(version)
                        .map(Some)
                        .map_err(illisible)
                }
                None => Ok(None),
            }
        }
        .await;
        fin_lecture_r(tx, r).await
    }

    async fn enregistrer_compte_conges(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
        compte: CompteConges,
    ) -> ResultatDepot<()> {
        let (mut tx, _d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            tx.verrouiller_nature(NatureDocument::CompteConges)
                .await
                .map_err(depuis)?;
            let id = salarie_existant(&mut tx, salarie).await?;
            let version_lue =
                i64::try_from(compte.version).map_err(|_| ErreurDepot::Concurrence {
                    quoi: "version du compte de congés".to_owned(),
                })?;
            let contenu = en_json(&CompteStocke::depuis(&compte))?;
            tx.ecrire_document(
                NatureDocument::CompteConges,
                id.octets(),
                version_lue,
                &contenu,
            )
            .await
            .map_err(depuis)?;
            Ok(())
        }
        .await;
        fin_ecriture(tx, r).await
    }

    async fn clotures(&self, t: &Tenant, dossier: &str) -> ResultatDepot<Vec<Cloture>> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let r = async { Ok(lire_clotures(&mut tx, &d).await?.1) }.await;
        fin_lecture_r(tx, r).await
    }

    /// Clôture **atomique** : dans une seule transaction, la liste des clôtures (document
    /// `clotures`, à version attendue) et chaque compte de congés (à version attendue). La période
    /// doit être celle du dossier et ne pas être déjà close ; deux clôtures concurrentes ne passent
    /// pas toutes les deux (verrou consultatif et version : la seconde voit la version dépassée).
    async fn cloturer(
        &self,
        t: &Tenant,
        dossier: &str,
        cloture: Cloture,
        comptes: Vec<(String, CompteConges)>,
    ) -> ResultatDepot<()> {
        let (mut tx, d) = self.ouvrir_lire(t, dossier).await?;
        let r = async {
            tx.verrouiller_nature(NatureDocument::CompteConges)
                .await
                .map_err(depuis)?;
            if d.periode != cloture.periode {
                return Err(ErreurDepot::Concurrence {
                    quoi: format!(
                        "la période close ({}) n'est pas la période en cours du dossier ({})",
                        cloture.periode, d.periode
                    ),
                });
            }
            let (version, mut liste) = lire_clotures(&mut tx, &d).await?;
            if liste.iter().any(|c| c.periode == cloture.periode) {
                return Err(ErreurDepot::Concurrence {
                    quoi: format!("la période {} est déjà close", cloture.periode),
                });
            }
            for (salarie, compte) in &comptes {
                let id = salarie_existant(&mut tx, salarie).await?;
                let version_lue =
                    i64::try_from(compte.version).map_err(|_| ErreurDepot::Concurrence {
                        quoi: "version du compte de congés".to_owned(),
                    })?;
                let contenu = en_json(&CompteStocke::depuis(compte))?;
                tx.ecrire_document(
                    NatureDocument::CompteConges,
                    id.octets(),
                    version_lue,
                    &contenu,
                )
                .await
                .map_err(depuis)?;
            }
            liste.push(cloture);
            let contenu = en_json(&ClotureStockees::depuis(&liste))?;
            tx.ecrire_document(
                NatureDocument::Clotures,
                objet_dossier(&d)?,
                version,
                &contenu,
            )
            .await
            .map_err(depuis)?;
            Ok(())
        }
        .await;
        fin_ecriture(tx, r).await
    }
}

/// Données déclaratives saisies du dossier et leur version (0 et vides : aucun document).
async fn lire_declaratifs(
    tx: &mut TransactionDossier,
    d: &Dossier,
) -> ResultatDepot<DonneesDeclaratives> {
    match tx
        .lire_document(NatureDocument::ParametresDsn, objet_dossier(d)?)
        .await
        .map_err(depuis)?
    {
        Some(doc) => {
            let version = u64::try_from(doc.version).map_err(|_| indisponible(INCOHERENT))?;
            let x: DonneesDeclaratives = json(&doc)?;
            Ok(DonneesDeclaratives { version, ..x })
        }
        None => Ok(DonneesDeclaratives::default()),
    }
}

/// Clôtures du dossier et version du document (0 : aucune clôture).
async fn lire_clotures(
    tx: &mut TransactionDossier,
    d: &Dossier,
) -> ResultatDepot<(i64, Vec<Cloture>)> {
    match tx
        .lire_document(NatureDocument::Clotures, objet_dossier(d)?)
        .await
        .map_err(depuis)?
    {
        Some(doc) => Ok((
            doc.version,
            json::<ClotureStockees>(&doc)?.vers().map_err(illisible)?,
        )),
        None => Ok((0, Vec::new())),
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
