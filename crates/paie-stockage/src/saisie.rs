//! Saisie depuis l'application : création d'un dossier par un membre de cabinet, liste des
//! dossiers mandatés, paramètres du dossier et des établissements (données de l'entreprise,
//! en clair). Les données personnelles et de paie sont des documents chiffrés (`document.rs`).
//!
//! Toute lecture et toute écriture passent par une transaction qui porte un contexte : celui
//! de l'utilisateur seul (cabinet, liste des mandats, création), ou celui d'un dossier
//! ([`TransactionDossier`]). La RLS revérifie chaque accès en base.

use paie_types::{CabinetId, DossierId, EtablissementId};
use snafu::{ResultExt, ensure};
use sqlx::types::Json;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::erreur::{
    BaseSnafu, ContexteRefuseSnafu, IdentifiantInvalideSnafu, Resultat, SirenDejaEnregistreSnafu,
};
use crate::stockage::{
    EtablissementLu, SalarieId, SalarieLu, Stockage, TransactionDossier, UtilisateurId,
    uuid_dossier, uuid_etablissement,
};

/// Paramètres d'un dossier employeur (table `dossier_parametres`). Les valeurs codées
/// (`categorie_effectif`, `cycle`…) sont contrôlées par la base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParametresDossier {
    /// Lignes d'adresse du siège (1 à 4).
    pub adresse: Vec<String>,
    /// Convention collective (IDCC sur 4 chiffres), s'il y en a une.
    pub idcc: Option<String>,
    /// Intitulé de la convention.
    pub convention: String,
    /// `moins_de_50` ou `50_et_plus`.
    pub categorie_effectif: String,
    /// `moins_de_20` ou `20_et_plus`.
    pub categorie_effectif_hs: String,
    /// `progressive` ou `annuelle`.
    pub regularisation_rgdu: String,
    /// Employeur redevable du forfait social sur la prévoyance (onze salariés et plus).
    pub assujetti_forfait_social: bool,
    /// Mois de paie en cours, `AAAA-MM`.
    pub periode: String,
    /// `saisie` ou `calcule`.
    pub cycle: String,
}

/// Paramètres d'un établissement (table `etablissement_parametres`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParametresEtablissement {
    /// Désignation.
    pub nom: String,
    /// Code NAF (`6202A`).
    pub naf: String,
    /// Commune, telle qu'affichée.
    pub commune_libelle: String,
    /// Code INSEE de la commune.
    pub commune_insee: String,
    /// Territoire (clé du référentiel).
    pub territoire: String,
    /// Assujetti au versement mobilité.
    pub assujetti_versement_mobilite: bool,
    /// Horaire collectif mensuel, nombre décimal, s'il existe.
    pub horaire_collectif_mensuel: Option<String>,
    /// Taux AT/MP notifié (fraction décimale), s'il est connu.
    pub at_mp_taux: Option<String>,
    /// Référence de la notification du taux AT/MP (présente avec le taux, et seulement avec).
    pub at_mp_source: Option<String>,
}

/// Code SQLSTATE et contrainte d'une erreur de base, s'il y en a.
fn etat_sql(e: &sqlx::Error) -> Option<(String, Option<String>)> {
    match e {
        sqlx::Error::Database(d) => Some((
            d.code().map(|c| c.into_owned()).unwrap_or_default(),
            d.constraint().map(str::to_owned),
        )),
        _ => None,
    }
}

fn uuid_cabinet(c: CabinetId) -> Uuid {
    Uuid::from_bytes(c.octets())
}

impl Stockage {
    /// Transaction qui ne pose que `lp.utilisateur_id`.
    async fn transaction_utilisateur(
        &self,
        utilisateur: UtilisateurId,
    ) -> Resultat<Transaction<'static, Postgres>> {
        let mut tx = self.pool.begin().await.context(BaseSnafu)?;
        sqlx::query("SELECT set_config('lp.utilisateur_id', $1, true)")
            .bind(utilisateur.to_string())
            .execute(&mut *tx)
            .await
            .context(BaseSnafu)?;
        Ok(tx)
    }

    /// Dénomination du cabinet, si `utilisateur` en est membre actif (politique
    /// `cabinet_membre`) ; `None` sinon.
    ///
    /// # Errors
    /// Base.
    pub async fn cabinet(
        &self,
        utilisateur: UtilisateurId,
        cabinet: CabinetId,
    ) -> Resultat<Option<String>> {
        let mut tx = self.transaction_utilisateur(utilisateur).await?;
        let nom: Option<String> =
            sqlx::query_scalar("SELECT denomination FROM cabinet WHERE id = $1")
                .bind(uuid_cabinet(cabinet))
                .fetch_optional(&mut *tx)
                .await
                .context(BaseSnafu)?;
        tx.rollback().await.context(BaseSnafu)?;
        Ok(nom)
    }

    /// Dossiers sur lesquels `cabinet` détient un mandat actif (non révoqué, commencé, non
    /// échu), si `utilisateur` est membre actif et non désactivé de ce cabinet ; rien sinon.
    /// Ordre : identifiant du dossier.
    ///
    /// # Errors
    /// Base.
    pub async fn dossiers_du_cabinet(
        &self,
        utilisateur: UtilisateurId,
        cabinet: CabinetId,
    ) -> Resultat<Vec<DossierId>> {
        let mut tx = self.transaction_utilisateur(utilisateur).await?;
        let ids: Vec<Uuid> = sqlx::query_scalar(
            "SELECT DISTINCT m.dossier_id FROM mandat m
             WHERE m.cabinet_id = $1 AND m.revoque_le IS NULL
               AND m.debut <= now() AND (m.fin IS NULL OR now() < m.fin)
               AND EXISTS (SELECT 1 FROM utilisateur t
                           WHERE t.id = utilisateur_courant() AND t.desactive_le IS NULL)
               AND EXISTS (SELECT 1 FROM appartenance a
                           WHERE a.utilisateur_id = utilisateur_courant()
                             AND a.cabinet_id = $1 AND a.revoque_le IS NULL)
             ORDER BY m.dossier_id",
        )
        .bind(uuid_cabinet(cabinet))
        .fetch_all(&mut *tx)
        .await
        .context(BaseSnafu)?;
        tx.rollback().await.context(BaseSnafu)?;
        Ok(ids
            .into_iter()
            .map(|u| DossierId::depuis_octets(*u.as_bytes()))
            .collect())
    }

    /// Crée un dossier et le mandat de `cabinet` sur lui (fonction `creer_dossier`), dans une
    /// seule transaction, puis pose le contexte du nouveau dossier et le revérifie. Renvoie
    /// cette transaction ouverte, **sans DEK** : l'appelant crée la clé
    /// ([`TransactionDossier::creer_cle`]), écrit, puis valide. Sans validation, rien n'est créé.
    ///
    /// # Errors
    /// SIREN mal formé ; [`crate::ErreurStockage::ContexteRefuse`] si l'utilisateur n'est pas
    /// membre actif du cabinet (responsable ou gestionnaire) ;
    /// [`crate::ErreurStockage::SirenDejaEnregistre`] ; base.
    pub async fn creer_dossier(
        &self,
        utilisateur: UtilisateurId,
        cabinet: CabinetId,
        siren: &str,
        raison_sociale: &str,
    ) -> Resultat<TransactionDossier> {
        ensure!(
            siren.len() == 9 && siren.bytes().all(|o| o.is_ascii_digit()),
            IdentifiantInvalideSnafu { quoi: "SIREN" }
        );
        let mut tx = self.transaction_utilisateur(utilisateur).await?;
        let cree: Result<Uuid, sqlx::Error> =
            sqlx::query_scalar("SELECT creer_dossier($1, $2, $3)")
                .bind(uuid_cabinet(cabinet))
                .bind(siren)
                .bind(raison_sociale)
                .fetch_one(&mut *tx)
                .await;
        let id = match cree {
            Ok(id) => id,
            Err(e) => {
                let etat = etat_sql(&e);
                tx.rollback().await.context(BaseSnafu)?;
                return match etat {
                    Some((code, _)) if code == "42501" => ContexteRefuseSnafu.fail(),
                    Some((code, Some(c))) if code == "23505" && c == "dossier_cabinet_siren" => {
                        SirenDejaEnregistreSnafu.fail()
                    }
                    _ => Err(e).context(BaseSnafu),
                };
            }
        };
        sqlx::query("SELECT set_config('lp.dossier_id', $1, true)")
            .bind(id.hyphenated().to_string())
            .execute(&mut *tx)
            .await
            .context(BaseSnafu)?;
        let autorise: Option<Uuid> = sqlx::query_scalar("SELECT dossier_courant()")
            .fetch_one(&mut *tx)
            .await
            .context(BaseSnafu)?;
        if autorise != Some(id) {
            tx.rollback().await.context(BaseSnafu)?;
            return ContexteRefuseSnafu.fail();
        }
        Ok(TransactionDossier {
            tx,
            dossier: DossierId::depuis_octets(*id.as_bytes()),
            kek: std::sync::Arc::clone(&self.kek),
            dek: None,
        })
    }
}

type LigneEtablissement = (
    String,
    String,
    String,
    String,
    String,
    bool,
    Option<String>,
    Option<String>,
    Option<String>,
);

fn parametres_etablissement(l: LigneEtablissement) -> ParametresEtablissement {
    let (
        nom,
        naf,
        commune_libelle,
        commune_insee,
        territoire,
        assujetti_versement_mobilite,
        horaire_collectif_mensuel,
        at_mp_taux,
        at_mp_source,
    ) = l;
    ParametresEtablissement {
        nom,
        naf,
        commune_libelle,
        commune_insee,
        territoire,
        assujetti_versement_mobilite,
        horaire_collectif_mensuel,
        at_mp_taux,
        at_mp_source,
    }
}

impl TransactionDossier {
    /// Change la raison sociale du dossier (le SIREN n'est pas modifiable).
    ///
    /// # Errors
    /// Base (raison sociale vide ou trop longue).
    pub async fn modifier_raison_sociale(&mut self, raison_sociale: &str) -> Resultat<()> {
        sqlx::query("UPDATE dossier SET raison_sociale = $2 WHERE id = $1")
            .bind(uuid_dossier(self.dossier))
            .bind(raison_sociale)
            .execute(&mut *self.tx)
            .await
            .context(BaseSnafu)?;
        Ok(())
    }

    /// Écrit les paramètres du dossier (insertion, ou mise à jour s'ils existent).
    ///
    /// # Errors
    /// Valeur refusée par la base, base.
    pub async fn ecrire_parametres_dossier(&mut self, p: &ParametresDossier) -> Resultat<()> {
        sqlx::query(
            "INSERT INTO dossier_parametres (dossier_id, adresse, idcc, convention,
                 categorie_effectif, categorie_effectif_hs, regularisation_rgdu, periode, cycle,
                 assujetti_forfait_social)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
             ON CONFLICT (dossier_id) DO UPDATE SET adresse = EXCLUDED.adresse,
                 idcc = EXCLUDED.idcc, convention = EXCLUDED.convention,
                 categorie_effectif = EXCLUDED.categorie_effectif,
                 categorie_effectif_hs = EXCLUDED.categorie_effectif_hs,
                 regularisation_rgdu = EXCLUDED.regularisation_rgdu,
                 periode = EXCLUDED.periode, cycle = EXCLUDED.cycle,
                 assujetti_forfait_social = EXCLUDED.assujetti_forfait_social",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(Json(&p.adresse))
        .bind(&p.idcc)
        .bind(&p.convention)
        .bind(&p.categorie_effectif)
        .bind(&p.categorie_effectif_hs)
        .bind(&p.regularisation_rgdu)
        .bind(&p.periode)
        .bind(&p.cycle)
        .bind(p.assujetti_forfait_social)
        .execute(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(())
    }

    /// Paramètres du dossier, s'ils ont été écrits.
    ///
    /// # Errors
    /// Base.
    pub async fn lire_parametres_dossier(&mut self) -> Resultat<Option<ParametresDossier>> {
        type Ligne = (
            Json<Vec<String>>,
            Option<String>,
            String,
            String,
            String,
            String,
            String,
            String,
            bool,
        );
        let ligne: Option<Ligne> = sqlx::query_as(
            "SELECT adresse, idcc, convention, categorie_effectif, categorie_effectif_hs,
                    regularisation_rgdu, periode, cycle, assujetti_forfait_social
             FROM dossier_parametres WHERE dossier_id = $1",
        )
        .bind(uuid_dossier(self.dossier))
        .fetch_optional(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(ligne.map(
            |(
                adresse,
                idcc,
                convention,
                categorie_effectif,
                categorie_effectif_hs,
                regularisation_rgdu,
                periode,
                cycle,
                assujetti_forfait_social,
            )| ParametresDossier {
                adresse: adresse.0,
                idcc,
                convention,
                categorie_effectif,
                categorie_effectif_hs,
                regularisation_rgdu,
                periode,
                cycle,
                assujetti_forfait_social,
            },
        ))
    }

    /// Change l'état de la saisie du mois. `false` si le dossier n'a pas de paramètres.
    ///
    /// # Errors
    /// Valeur refusée par la base, base.
    pub async fn changer_cycle(&mut self, cycle: &str) -> Resultat<bool> {
        let r = sqlx::query("UPDATE dossier_parametres SET cycle = $2 WHERE dossier_id = $1")
            .bind(uuid_dossier(self.dossier))
            .bind(cycle)
            .execute(&mut *self.tx)
            .await
            .context(BaseSnafu)?;
        Ok(r.rows_affected() > 0)
    }

    /// Écrit les paramètres d'un établissement du dossier (insertion ou mise à jour).
    ///
    /// # Errors
    /// Établissement inconnu du dossier, valeur refusée, base.
    pub async fn ecrire_parametres_etablissement(
        &mut self,
        e: EtablissementId,
        p: &ParametresEtablissement,
    ) -> Resultat<()> {
        sqlx::query(
            "INSERT INTO etablissement_parametres (dossier_id, etablissement_id, nom, naf,
                 commune_libelle, commune_insee, territoire, assujetti_versement_mobilite,
                 horaire_collectif_mensuel, at_mp_taux, at_mp_source)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
             ON CONFLICT (dossier_id, etablissement_id) DO UPDATE SET nom = EXCLUDED.nom,
                 naf = EXCLUDED.naf, commune_libelle = EXCLUDED.commune_libelle,
                 commune_insee = EXCLUDED.commune_insee, territoire = EXCLUDED.territoire,
                 assujetti_versement_mobilite = EXCLUDED.assujetti_versement_mobilite,
                 horaire_collectif_mensuel = EXCLUDED.horaire_collectif_mensuel,
                 at_mp_taux = EXCLUDED.at_mp_taux, at_mp_source = EXCLUDED.at_mp_source",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(uuid_etablissement(e))
        .bind(&p.nom)
        .bind(&p.naf)
        .bind(&p.commune_libelle)
        .bind(&p.commune_insee)
        .bind(&p.territoire)
        .bind(p.assujetti_versement_mobilite)
        .bind(&p.horaire_collectif_mensuel)
        .bind(&p.at_mp_taux)
        .bind(&p.at_mp_source)
        .execute(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(())
    }

    /// Établissements du dossier (ordre SIRET), chacun avec ses paramètres s'ils existent.
    ///
    /// # Errors
    /// Base.
    pub async fn etablissements_detailles(
        &mut self,
    ) -> Resultat<Vec<(EtablissementLu, Option<ParametresEtablissement>)>> {
        type Ligne = (
            Uuid,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<bool>,
            Option<String>,
            Option<String>,
            Option<String>,
        );
        let lignes: Vec<Ligne> = sqlx::query_as(
            "SELECT e.id, e.siret, p.nom, p.naf, p.commune_libelle, p.commune_insee,
                    p.territoire, p.assujetti_versement_mobilite, p.horaire_collectif_mensuel,
                    p.at_mp_taux, p.at_mp_source
             FROM etablissement e
             LEFT JOIN etablissement_parametres p
               ON p.dossier_id = e.dossier_id AND p.etablissement_id = e.id
             WHERE e.dossier_id = $1 ORDER BY e.siret",
        )
        .bind(uuid_dossier(self.dossier))
        .fetch_all(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(lignes
            .into_iter()
            .map(
                |(id, siret, nom, naf, cl, ci, terr, vm, hc, taux, source)| {
                    let lu = EtablissementLu {
                        id: EtablissementId::depuis_octets(*id.as_bytes()),
                        siret,
                    };
                    let p = match (nom, naf, cl, ci, terr, vm) {
                        (Some(nom), Some(naf), Some(cl), Some(ci), Some(terr), Some(vm)) => {
                            Some(parametres_etablissement((
                                nom, naf, cl, ci, terr, vm, hc, taux, source,
                            )))
                        }
                        _ => None,
                    };
                    (lu, p)
                },
            )
            .collect())
    }

    /// Salariés du dossier, déchiffrés, par matricule.
    ///
    /// # Errors
    /// Clé absente ou détruite, chiffré altéré, base.
    pub async fn salaries(&mut self) -> Resultat<Vec<SalarieLu>> {
        let ids: Vec<Uuid> =
            sqlx::query_scalar("SELECT id FROM salarie WHERE dossier_id = $1 ORDER BY matricule")
                .bind(uuid_dossier(self.dossier))
                .fetch_all(&mut *self.tx)
                .await
                .context(BaseSnafu)?;
        let mut sortie = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(s) = self.lire_salarie(SalarieId(id)).await? {
                sortie.push(s);
            }
        }
        Ok(sortie)
    }

    /// Change l'établissement d'affectation et le matricule d'un salarié. `false` si le
    /// salarié n'est pas dans le dossier.
    ///
    /// # Errors
    /// Établissement d'un autre dossier, matricule en double ou mal formé, base.
    pub async fn modifier_affectation(
        &mut self,
        s: SalarieId,
        etablissement: EtablissementId,
        matricule: &str,
    ) -> Resultat<bool> {
        let r = sqlx::query(
            "UPDATE salarie SET etablissement_id = $3, matricule = $4
             WHERE dossier_id = $1 AND id = $2",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(s.0)
        .bind(uuid_etablissement(etablissement))
        .bind(matricule)
        .execute(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(r.rows_affected() > 0)
    }
}
