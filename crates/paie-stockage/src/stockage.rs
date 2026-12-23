//! Transactions de dossier : le seul chemin vers les données métier.

use std::fmt;
use std::sync::Arc;

use paie_referentiel::{Annulation, Cle, Entree, Referentiel, Valeur, Validation};
use paie_types::{DossierId, EtablissementId};
use snafu::{OptionExt, ResultExt, ensure};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgPool, Postgres, Transaction};
use time::OffsetDateTime;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::chiffrement::{Dek, Kek, aad_champ, aad_registre, octets_aleatoires};
use crate::contexte::{CleContexte, DUREE_JETON_SECONDES};
use crate::erreur::{
    BaseSnafu, CleAbsenteSnafu, CleDetruiteSnafu, ContexteNonVerifieSnafu, ContexteRefuseSnafu,
    HorsBornesSnafu, IdentifiantInvalideSnafu, KekInattendueSnafu, Resultat,
    SurchargeIncoherenteSnafu, SurchargeRefuseeSnafu, Utf8Snafu,
};
use crate::registre::{
    ChaineVerifiee, EMPREINTE_INITIALE, EntreeStockee, empreinte, verifier_chaine,
};
use crate::schema::NomSchema;
use crate::sensible::DonneeSensible;
use crate::surcharges::{
    NouvelleAnnulation, NouvelleSurcharge, NouvelleValidation, PorteeSurcharge, Source,
    SurchargesDossier, TrancheEcrite, ValeurSurcharge, avis_depuis_texte, contenu, controler,
    ids_des_fichiers, texte_avis,
};

macro_rules! identifiant_local {
    ($(#[$meta:meta])* $nom:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $nom(pub(crate) Uuid);

        impl $nom {
            /// Construit l'identifiant à partir de ses 16 octets.
            #[must_use]
            pub const fn depuis_octets(octets: [u8; 16]) -> Self {
                Self(Uuid::from_bytes(octets))
            }

            /// Les 16 octets de l'identifiant.
            #[must_use]
            pub const fn octets(&self) -> [u8; 16] {
                *self.0.as_bytes()
            }
        }

        impl $nom {
            /// Relit l'identifiant écrit par `Display` (UUID en minuscules, avec tirets) ;
            /// toute autre forme est refusée.
            #[must_use]
            pub fn depuis_texte(texte: &str) -> Option<Self> {
                let u = Uuid::try_parse(texte).ok()?;
                (u.hyphenated().to_string() == texte).then_some(Self(u))
            }
        }

        impl fmt::Display for $nom {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0.hyphenated())
            }
        }
    };
}

identifiant_local!(
    /// Identifiant d'un utilisateur (local à la crate : absent du contrat `paie-types`).
    UtilisateurId
);
identifiant_local!(
    /// Identifiant d'un salarié (local à la crate : absent du contrat `paie-types`).
    SalarieId
);

pub(crate) fn uuid_dossier(d: DossierId) -> Uuid {
    Uuid::from_bytes(d.octets())
}

pub(crate) fn uuid_etablissement(e: EtablissementId) -> Uuid {
    Uuid::from_bytes(e.octets())
}

/// Contexte d'accès : qui agit, sur quel dossier. L'autorisation est vérifiée par
/// PostgreSQL (rôle employeur actif, ou cabinet titulaire d'un mandat actif).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContexteDossier {
    /// Utilisateur authentifié.
    pub utilisateur: UtilisateurId,
    /// Dossier employeur visé.
    pub dossier: DossierId,
}

/// Point d'accès au stockage : un pool connecté en `lp_execution`, la KEK et la clé de
/// contexte.
#[derive(Debug, Clone)]
pub struct Stockage {
    pub(crate) pool: PgPool,
    pub(crate) kek: Arc<Kek>,
    pub(crate) cle_contexte: Arc<CleContexte>,
}

/// Code SQLSTATE d'un jeton de contexte refusé par `contexte_verifie()` (ADR-0024).
const ETAT_CONTEXTE_NON_VERIFIE: &str = "LPC01";

/// Traduit une erreur de base : un jeton refusé par la base devient
/// [`crate::ErreurStockage::ContexteNonVerifie`], le reste une erreur de base.
pub(crate) fn erreur_contexte(e: sqlx::Error) -> crate::ErreurStockage {
    if let sqlx::Error::Database(d) = &e
        && d.code().as_deref() == Some(ETAT_CONTEXTE_NON_VERIFIE)
    {
        return crate::ErreurStockage::ContexteNonVerifie {
            motif: d.message().to_owned(),
        };
    }
    crate::ErreurStockage::Base { source: e }
}

/// Fixe le chemin de recherche des connexions sur `schema` (`"<schéma>", pg_catalog, pg_temp`).
/// C'est une option de démarrage : `RESET ALL` y revient, et les requêtes de la crate n'ont
/// pas à qualifier les tables.
pub(crate) fn options_schema(options: PgConnectOptions, schema: &NomSchema) -> PgConnectOptions {
    options.options([("search_path", schema.search_path())])
}

/// Remise à zéro de la session à chaque emprunt de connexion : tout ce qu'une session peut
/// garder d'un emprunt à l'autre est jeté.
/// - `ROLLBACK` : une transaction ouverte en SQL brut (`BEGIN` sans validation) et rendue au
///   pool est annulée, avec ses écritures et ses verrous. Sans lui, l'emprunteur suivant
///   travaillerait dans cette transaction et validerait l'écriture d'un autre contexte avec la
///   sienne. Hors transaction, il n'a aucun effet.
/// - `CLOSE ALL` : un curseur `WITH HOLD` garde, après la validation, les lignes lues dans le
///   contexte qui l'a ouvert ; le relire sous un autre contexte les rendrait.
/// - `UNLISTEN *` et `pg_advisory_unlock_all()` : abonnements et verrous consultatifs de
///   session.
/// - `RESET ALL` : paramètres de session, dont un `lp.*` posé sans `LOCAL`. Il ne touche ni au
///   rôle courant ni à l'utilisateur de session.
/// - `SET SESSION AUTHORIZATION DEFAULT` et `RESET ROLE` : utilisateur de session et rôle
///   courant reviennent au rôle connecté, même après un `SET ROLE` vers un rôle dont il serait
///   membre.
/// - `DISCARD TEMP` et `DISCARD SEQUENCES` : objets temporaires (le rôle conforme n'a pas
///   `TEMPORARY`, mais une base peut le lui accorder) et valeurs de séquence en cache.
///
/// C'est `DISCARD ALL` précédé de `ROLLBACK` et suivi de `RESET ROLE`, sans `DEALLOCATE ALL`
/// ni `DISCARD PLANS` : les requêtes préparées du pool sont gardées. Elles ne portent aucune
/// donnée, et la RLS comme le contexte sont évalués à chaque exécution.
const REMISE_A_ZERO: &str = "ROLLBACK; CLOSE ALL; UNLISTEN *; \
     SELECT pg_catalog.pg_advisory_unlock_all(); RESET ALL; SET SESSION AUTHORIZATION DEFAULT; \
     RESET ROLE; DISCARD TEMP; DISCARD SEQUENCES";

/// Vérifie qu'une connexion rendue au pool ne porte plus aucun contexte de tenant : ni le jeton
/// `lp.contexte`, ni les anciens paramètres, que la base ne lit plus.
const CONTEXTE_RESIDUEL: &str = "SELECT coalesce(current_setting('lp.contexte', true), '') = '' \
     AND coalesce(current_setting('lp.utilisateur_id', true), '') = '' \
     AND coalesce(current_setting('lp.dossier_id', true), '') = ''";

impl Stockage {
    /// Options du pool de [`Self::connecter`] :
    /// - à l'ouverture d'une connexion, elle est refusée si elle porte déjà un
    ///   `lp.contexte`, `lp.utilisateur_id` ou `lp.dossier_id` (par exemple `options=-c lp.…` dans l'URL,
    ///   que `RESET` ne retire pas) ;
    /// - à chaque emprunt, la session est remise à zéro (transaction ouverte, curseurs,
    ///   abonnements, verrous consultatifs, paramètres, rôle courant, objets temporaires : voir
    ///   `REMISE_A_ZERO`), puis la
    ///   connexion est jetée s'il lui reste un `lp.*`.
    #[must_use]
    pub fn options_pool(connexions_max: u32) -> PgPoolOptions {
        PgPoolOptions::new()
            .max_connections(connexions_max)
            .after_connect(|conn, _| {
                Box::pin(async move {
                    let propre: bool = sqlx::query_scalar(CONTEXTE_RESIDUEL)
                        .fetch_one(&mut *conn)
                        .await?;
                    if propre {
                        Ok(())
                    } else {
                        Err(sqlx::Error::Protocol(
                            "connexion refusée : contexte de tenant présent dès l'ouverture"
                                .to_owned(),
                        ))
                    }
                })
            })
            .before_acquire(|conn, _| {
                Box::pin(async move {
                    sqlx::raw_sql(REMISE_A_ZERO).execute(&mut *conn).await?;
                    let propre: bool = sqlx::query_scalar(CONTEXTE_RESIDUEL)
                        .fetch_one(&mut *conn)
                        .await?;
                    Ok(propre)
                })
            })
    }

    /// Ouvre le pool `lp_execution`. Le contexte de tenant n'est posé que par transaction
    /// (`set_config(..., true)`), sous la forme d'un jeton signé par `cle_contexte` et vérifié par
    /// la base (ADR-0024) ; en défense en profondeur, chaque emprunt de connexion remet la session
    /// à zéro (voir [`Self::options_pool`]), puis vérifie qu'aucun `lp.*` ne subsiste, et jette
    /// la connexion sinon.
    ///
    /// Avant de rendre la main, un jeton d'essai est soumis à la base : si elle n'a pas la même
    /// clé de contexte (clé absente, ou autre clé installée), l'ouverture échoue.
    /// Vérifiez le rôle au démarrage avec [`crate::verifier_role_execution`].
    ///
    /// # Errors
    /// Connexion impossible ; [`crate::ErreurStockage::ContexteNonVerifie`] si la base refuse
    /// le jeton d'essai.
    pub async fn connecter(
        options: PgConnectOptions,
        schema: &NomSchema,
        kek: Kek,
        cle_contexte: CleContexte,
        connexions_max: u32,
    ) -> Resultat<Self> {
        let pool = Self::options_pool(connexions_max)
            .connect_with(options_schema(options, schema))
            .await
            .context(BaseSnafu)?;
        let stockage = Self {
            pool,
            kek: Arc::new(kek),
            cle_contexte: Arc::new(cle_contexte),
        };
        stockage.verifier_cle_contexte().await?;
        Ok(stockage)
    }

    /// Soumet à la base un jeton d'essai (utilisateur nul, sans dossier) : il n'ouvre l'accès à
    /// rien, mais `contexte_verifie()` refuse sa signature si la base n'a pas la même clé.
    async fn verifier_cle_contexte(&self) -> Resultat<()> {
        let mut tx = self.pool.begin().await.context(BaseSnafu)?;
        let essai = UtilisateurId(Uuid::nil());
        self.poser_contexte(&mut tx, essai, None).await?;
        let lu: Option<Uuid> = sqlx::query_scalar("SELECT (contexte_verifie()).utilisateur")
            .fetch_one(&mut *tx)
            .await
            .map_err(erreur_contexte)?;
        tx.rollback().await.context(BaseSnafu)?;
        ensure!(
            lu == Some(Uuid::nil()),
            ContexteNonVerifieSnafu {
                motif: "jeton d'essai non reconnu"
            }
        );
        Ok(())
    }

    /// Pose dans `tx` le jeton signé du contexte (`utilisateur`, `dossier`), lié au processus
    /// serveur de la session et valable [`DUREE_JETON_SECONDES`] secondes.
    pub(crate) async fn poser_contexte(
        &self,
        tx: &mut Transaction<'static, Postgres>,
        utilisateur: UtilisateurId,
        dossier: Option<DossierId>,
    ) -> Resultat<()> {
        let pid: i32 = sqlx::query_scalar("SELECT pg_catalog.pg_backend_pid()")
            .fetch_one(&mut **tx)
            .await
            .context(BaseSnafu)?;
        let expiration = OffsetDateTime::now_utc()
            .unix_timestamp()
            .checked_add(DUREE_JETON_SECONDES)
            .context(HorsBornesSnafu {
                quoi: "expiration du jeton de contexte",
            })?;
        let jeton = self
            .cle_contexte
            .jeton(utilisateur, dossier, pid, expiration);
        sqlx::query("SELECT pg_catalog.set_config('lp.contexte', $1, true)")
            .bind(jeton)
            .execute(&mut **tx)
            .await
            .context(BaseSnafu)?;
        Ok(())
    }

    /// Ouvre une transaction dans le contexte d'un dossier.
    ///
    /// # Errors
    /// [`crate::ErreurStockage::ContexteRefuse`] si l'utilisateur n'a pas accès au
    /// dossier ; [`crate::ErreurStockage::ContexteNonVerifie`] si la base refuse le jeton ;
    /// erreur de base sinon.
    pub async fn ouvrir(&self, contexte: ContexteDossier) -> Resultat<TransactionDossier> {
        let mut tx = self.pool.begin().await.context(BaseSnafu)?;
        self.poser_contexte(&mut tx, contexte.utilisateur, Some(contexte.dossier))
            .await?;
        let autorise: Option<Uuid> = sqlx::query_scalar("SELECT dossier_courant()")
            .fetch_one(&mut *tx)
            .await
            .map_err(erreur_contexte)?;
        if autorise != Some(uuid_dossier(contexte.dossier)) {
            tx.rollback().await.context(BaseSnafu)?;
            return ContexteRefuseSnafu.fail();
        }
        Ok(TransactionDossier {
            tx,
            dossier: contexte.dossier,
            kek: Arc::clone(&self.kek),
            dek: None,
        })
    }
}

/// Dossier employeur, tel que lu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DossierLu {
    /// Identifiant.
    pub id: DossierId,
    /// SIREN.
    pub siren: String,
    /// Raison sociale.
    pub raison_sociale: String,
}

/// Établissement, tel que lu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EtablissementLu {
    /// Identifiant.
    pub id: EtablissementId,
    /// SIRET.
    pub siret: String,
}

/// Salarié à créer. Les champs sensibles sont chiffrés avant d'atteindre la base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NouveauSalarie {
    /// Établissement d'affectation.
    pub etablissement: EtablissementId,
    /// Matricule interne (pseudonyme, stocké en clair).
    pub matricule: String,
    /// Nom de famille.
    pub nom: DonneeSensible,
    /// Prénoms.
    pub prenoms: DonneeSensible,
    /// NIR.
    pub nir: DonneeSensible,
    /// IBAN, s'il est connu.
    pub iban: Option<DonneeSensible>,
}

/// Salarié, tel que lu et déchiffré.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalarieLu {
    /// Identifiant.
    pub id: SalarieId,
    /// Établissement d'affectation.
    pub etablissement: EtablissementId,
    /// Matricule.
    pub matricule: String,
    /// Nom de famille.
    pub nom: DonneeSensible,
    /// Prénoms.
    pub prenoms: DonneeSensible,
    /// NIR.
    pub nir: DonneeSensible,
    /// IBAN.
    pub iban: Option<DonneeSensible>,
}

/// Entrée ajoutée au registre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntreeInscrite {
    /// Rang dans la chaîne du dossier.
    pub sequence: i64,
    /// Empreinte de l'entrée.
    pub hash: [u8; 32],
}

/// Transaction ouverte dans le contexte d'un dossier. Sans [`Self::valider`], tout est
/// annulé à la libération.
pub struct TransactionDossier {
    pub(crate) tx: Transaction<'static, Postgres>,
    pub(crate) dossier: DossierId,
    pub(crate) kek: Arc<Kek>,
    pub(crate) dek: Option<Dek>,
}

impl fmt::Debug for TransactionDossier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TransactionDossier")
            .field("dossier", &self.dossier)
            .finish_non_exhaustive()
    }
}

const TABLE_SALARIE: &str = "salarie";

impl TransactionDossier {
    /// Dossier de la transaction.
    #[must_use]
    pub fn dossier(&self) -> DossierId {
        self.dossier
    }

    /// Valide la transaction.
    ///
    /// # Errors
    /// Erreur de base.
    pub async fn valider(self) -> Resultat<()> {
        self.tx.commit().await.context(BaseSnafu)
    }

    /// Annule la transaction.
    ///
    /// # Errors
    /// Erreur de base.
    pub async fn annuler(self) -> Resultat<()> {
        self.tx.rollback().await.context(BaseSnafu)
    }

    /// Le dossier, tel que la RLS le laisse voir.
    ///
    /// # Errors
    /// Erreur de base.
    pub async fn lire_dossier(&mut self) -> Resultat<Option<DossierLu>> {
        let ligne: Option<(String, String)> =
            sqlx::query_as("SELECT siren, raison_sociale FROM dossier WHERE id = $1")
                .bind(uuid_dossier(self.dossier))
                .fetch_optional(&mut *self.tx)
                .await
                .context(BaseSnafu)?;
        Ok(ligne.map(|(siren, raison_sociale)| DossierLu {
            id: self.dossier,
            siren,
            raison_sociale,
        }))
    }

    /// Crée la DEK du dossier, enveloppée par la KEK, par la fonction
    /// `paie.creer_cle_dossier` : `lp_execution` n'a aucun droit d'écriture sur la table des
    /// clés. Une seule clé par dossier, jamais recréée ni remplacée. La destruction (effacement
    /// RGPD) passe par [`crate::Administration`].
    ///
    /// # Errors
    /// Clé déjà présente (`LPK01`), aléa indisponible, base.
    pub async fn creer_cle(&mut self) -> Resultat<()> {
        let dek = Dek::generer()?;
        let enveloppe = self.kek.envelopper(self.dossier, &dek)?;
        sqlx::query("SELECT creer_cle_dossier($1, $2)")
            .bind(enveloppe)
            .bind(self.kek.empreinte())
            .execute(&mut *self.tx)
            .await
            .context(BaseSnafu)?;
        self.dek = Some(dek);
        Ok(())
    }

    pub(crate) async fn dek(&mut self) -> Resultat<&Dek> {
        if self.dek.is_none() {
            let ligne: Option<(Option<Vec<u8>>, String)> = sqlx::query_as(
                "SELECT dek_enveloppee, kek_empreinte FROM cle_dossier WHERE dossier_id = $1",
            )
            .bind(uuid_dossier(self.dossier))
            .fetch_optional(&mut *self.tx)
            .await
            .context(BaseSnafu)?;
            let (enveloppe, empreinte_kek) = ligne.context(CleAbsenteSnafu)?;
            let enveloppe = enveloppe.context(CleDetruiteSnafu)?;
            ensure!(empreinte_kek == self.kek.empreinte(), KekInattendueSnafu);
            self.dek = Some(self.kek.desenvelopper(self.dossier, &enveloppe)?);
        }
        self.dek.as_ref().context(CleAbsenteSnafu)
    }

    async fn chiffrer_champ(
        &mut self,
        colonne: &str,
        ligne: [u8; 16],
        clair: &str,
    ) -> Resultat<Vec<u8>> {
        let aad = aad_champ(self.dossier, TABLE_SALARIE, colonne, ligne)?;
        self.dek().await?.chiffrer(&aad, clair.as_bytes())
    }

    async fn dechiffrer_champ(
        &mut self,
        colonne: &str,
        ligne: [u8; 16],
        chiffre: &[u8],
    ) -> Resultat<DonneeSensible> {
        let aad = aad_champ(self.dossier, TABLE_SALARIE, colonne, ligne)?;
        let clair = self.dek().await?.dechiffrer(&aad, chiffre)?;
        let texte = std::str::from_utf8(&clair).ok().context(Utf8Snafu)?;
        Ok(DonneeSensible::new(texte))
    }

    /// Ajoute un établissement. Le SIRET doit commencer par le SIREN du dossier.
    ///
    /// # Errors
    /// SIRET mal formé ou étranger au dossier, base.
    pub async fn ajouter_etablissement(&mut self, siret: &str) -> Resultat<EtablissementId> {
        ensure!(
            siret.len() == 14 && siret.bytes().all(|o| o.is_ascii_digit()),
            IdentifiantInvalideSnafu { quoi: "SIRET" }
        );
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO etablissement (dossier_id, siret) VALUES ($1, $2) RETURNING id",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(siret)
        .fetch_one(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(EtablissementId::depuis_octets(*id.as_bytes()))
    }

    /// Établissements du dossier.
    ///
    /// # Errors
    /// Base.
    pub async fn etablissements(&mut self) -> Resultat<Vec<EtablissementLu>> {
        let lignes: Vec<(Uuid, String)> = sqlx::query_as(
            "SELECT id, siret FROM etablissement WHERE dossier_id = $1 ORDER BY siret",
        )
        .bind(uuid_dossier(self.dossier))
        .fetch_all(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(lignes
            .into_iter()
            .map(|(id, siret)| EtablissementLu {
                id: EtablissementId::depuis_octets(*id.as_bytes()),
                siret,
            })
            .collect())
    }

    /// Ajoute un salarié ; nom, prénoms, NIR et IBAN sont chiffrés par la DEK du dossier.
    ///
    /// # Errors
    /// Clé absente ou détruite, base.
    pub async fn ajouter_salarie(&mut self, s: &NouveauSalarie) -> Resultat<SalarieId> {
        let id = uuid::Builder::from_random_bytes(octets_aleatoires()?).into_uuid();
        let ligne = *id.as_bytes();
        let nom = self.chiffrer_champ("nom", ligne, s.nom.exposer()).await?;
        let prenoms = self
            .chiffrer_champ("prenoms", ligne, s.prenoms.exposer())
            .await?;
        let nir = self.chiffrer_champ("nir", ligne, s.nir.exposer()).await?;
        let iban = match &s.iban {
            Some(i) => Some(self.chiffrer_champ("iban", ligne, i.exposer()).await?),
            None => None,
        };
        sqlx::query(
            "INSERT INTO salarie (dossier_id, id, etablissement_id, matricule,
                 nom_chiffre, prenoms_chiffre, nir_chiffre, iban_chiffre)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(id)
        .bind(uuid_etablissement(s.etablissement))
        .bind(&s.matricule)
        .bind(nom)
        .bind(prenoms)
        .bind(nir)
        .bind(iban)
        .execute(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(SalarieId(id))
    }

    /// Lit et déchiffre un salarié.
    ///
    /// # Errors
    /// Clé absente ou détruite, chiffré altéré ou déplacé, base.
    pub async fn lire_salarie(&mut self, id: SalarieId) -> Resultat<Option<SalarieLu>> {
        type Ligne = (Uuid, String, Vec<u8>, Vec<u8>, Vec<u8>, Option<Vec<u8>>);
        let ligne: Option<Ligne> = sqlx::query_as(
            "SELECT etablissement_id, matricule, nom_chiffre, prenoms_chiffre, nir_chiffre, iban_chiffre
             FROM salarie WHERE dossier_id = $1 AND id = $2",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(id.0)
        .fetch_optional(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        let Some((etab, matricule, nom, prenoms, nir, iban)) = ligne else {
            return Ok(None);
        };
        let octets = id.octets();
        let iban = match iban {
            Some(i) => Some(self.dechiffrer_champ("iban", octets, &i).await?),
            None => None,
        };
        Ok(Some(SalarieLu {
            id,
            etablissement: EtablissementId::depuis_octets(*etab.as_bytes()),
            matricule,
            nom: self.dechiffrer_champ("nom", octets, &nom).await?,
            prenoms: self.dechiffrer_champ("prenoms", octets, &prenoms).await?,
            nir: self.dechiffrer_champ("nir", octets, &nir).await?,
            iban,
        }))
    }

    /// Ajoute une valeur de surcharge (ADR-0009 r2), après contrôle contre la déclaration du
    /// paramètre dans `referentiel`. `saisi_le` est fixé par la base (seconde, UTC) et renvoyé.
    ///
    /// # Errors
    /// [`crate::ErreurStockage::SurchargeRefusee`] (paramètre inconnu, portée non autorisée,
    /// clé, type, grammaire, id en conflit), refus de la base (`LPS01`…), base.
    pub async fn ajouter_surcharge(
        &mut self,
        referentiel: &Referentiel,
        s: &NouvelleSurcharge,
    ) -> Resultat<OffsetDateTime> {
        let parametre = referentiel
            .parametre(&s.identifiant)
            .context(SurchargeRefuseeSnafu {
                motif: "paramètre inconnu du référentiel",
            })?;
        controler(parametre, &ids_des_fichiers(referentiel), s)
            .map_err(|motif| SurchargeRefuseeSnafu { motif }.build())?;
        let (portee, etab) = match s.portee {
            PorteeSurcharge::Tenant => ("tenant", None),
            PorteeSurcharge::Etablissement(e) => ("etablissement", Some(uuid_etablissement(e))),
        };
        let (valeur, tranches) = match &s.valeur {
            ValeurSurcharge::Simple(v) => (Some(v.as_str()), None),
            ValeurSurcharge::Bareme(t) => (None, Some(sqlx::types::Json(t))),
        };
        let cle: std::collections::BTreeMap<&str, &str> = s.cle.couples().collect();
        sqlx::query_scalar(
            "INSERT INTO parametre_surcharge (dossier_id, id, identifiant, portee,
                 etablissement_id, cle, effet_debut, effet_fin, publie_le, saisi_le, saisi_par,
                 valeur, tranches, source_reference, source_url, source_consulte_le)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now(), $10, $11, $12, $13, $14, $15)
             RETURNING saisi_le",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(&s.id)
        .bind(&s.identifiant)
        .bind(portee)
        .bind(etab)
        .bind(sqlx::types::Json(cle))
        .bind(s.effet_debut)
        .bind(s.effet_fin)
        .bind(s.publie_le)
        .bind(&s.saisi_par)
        .bind(valeur)
        .bind(tranches)
        .bind(&s.source.reference)
        .bind(&s.source.url)
        .bind(s.source.consulte_le)
        .fetch_one(&mut *self.tx)
        .await
        .context(BaseSnafu)
    }

    /// Ajoute une annulation (ADR-0009). `saisi_le` est fixé par la base et renvoyé.
    ///
    /// # Errors
    /// Cible absente ou elle-même annulation, base.
    pub async fn annuler_surcharge(&mut self, a: &NouvelleAnnulation) -> Resultat<OffsetDateTime> {
        sqlx::query_scalar(
            "INSERT INTO parametre_surcharge (dossier_id, id, annule, saisi_le, saisi_par,
                 source_reference, source_url, source_consulte_le)
             VALUES ($1, $2, $3, now(), $4, $5, $6, $7)
             RETURNING saisi_le",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(&a.id)
        .bind(&a.annule)
        .bind(&a.saisi_par)
        .bind(&a.source.reference)
        .bind(&a.source.url)
        .bind(a.source.consulte_le)
        .fetch_one(&mut *self.tx)
        .await
        .context(BaseSnafu)
    }

    /// Ajoute un avis de relecture. Son rang est propre au dossier.
    ///
    /// # Errors
    /// Valeur inconnue, base.
    pub async fn ajouter_validation(&mut self, v: &NouvelleValidation) -> Resultat<i32> {
        sqlx::query_scalar(
            "INSERT INTO parametre_validation (dossier_id, valeur_id, relu_par, relu_le, primaire, avis)
             VALUES ($1, $2, $3, $4, $5, $6) RETURNING rang",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(&v.valeur_id)
        .bind(&v.relu_par)
        .bind(v.relu_le)
        .bind(v.primaire)
        .bind(texte_avis(v.avis))
        .fetch_one(&mut *self.tx)
        .await
        .context(BaseSnafu)
    }

    /// Charge les surcharges des paramètres `identifiants` pour ce dossier et, s'il est donné,
    /// pour cet établissement. Le résultat se passe à `Referentiel::resoudre`, qui applique la
    /// règle de l'ADR-0009. Un paramètre non chargé fait échouer la résolution (échec fermé).
    ///
    /// # Errors
    /// Paramètre inconnu, ligne incohérente avec la déclaration, id en conflit avec les
    /// fichiers, base.
    pub async fn charger_surcharges(
        &mut self,
        referentiel: &Referentiel,
        identifiants: &[&str],
        etablissement: Option<EtablissementId>,
    ) -> Resultat<SurchargesDossier> {
        type Ligne = (
            String,
            String,
            Option<Uuid>,
            sqlx::types::Json<std::collections::BTreeMap<String, String>>,
            time::Date,
            Option<time::Date>,
            time::Date,
            OffsetDateTime,
            String,
            Option<String>,
            Option<sqlx::types::Json<Vec<TrancheEcrite>>>,
            String,
            String,
            time::Date,
        );
        let ids_fichiers = ids_des_fichiers(referentiel);
        let etab = etablissement.map(uuid_etablissement);
        let mut resultat = SurchargesDossier::default();
        for identifiant in identifiants {
            let parametre = referentiel
                .parametre(identifiant)
                .context(SurchargeRefuseeSnafu {
                    motif: "paramètre inconnu du référentiel",
                })?;
            let lignes: Vec<Ligne> = sqlx::query_as(
                "SELECT id, portee, etablissement_id, cle, effet_debut, effet_fin, publie_le,
                        saisi_le, saisi_par, valeur, tranches,
                        source_reference, source_url, source_consulte_le
                 FROM parametre_surcharge
                 WHERE dossier_id = $1 AND annule IS NULL AND identifiant = $2
                   AND (portee = 'tenant' OR etablissement_id = $3)
                 ORDER BY saisi_le, id",
            )
            .bind(uuid_dossier(self.dossier))
            .bind(*identifiant)
            .bind(etab)
            .fetch_all(&mut *self.tx)
            .await
            .context(BaseSnafu)?;
            let mut tenant = Vec::new();
            let mut etablissement = Vec::new();
            let mut portee_de = std::collections::BTreeMap::new();
            for (
                id,
                portee,
                _,
                cle,
                effet_debut,
                effet_fin,
                publie_le,
                saisi_le,
                saisi_par,
                valeur,
                tranches,
                reference,
                url,
                consulte_le,
            ) in lignes
            {
                ensure!(
                    !ids_fichiers.contains(&id),
                    SurchargeIncoherenteSnafu { id }
                );
                let ecrite = match (valeur, tranches) {
                    (Some(v), None) => ValeurSurcharge::Simple(v),
                    (None, Some(t)) => ValeurSurcharge::Bareme(t.0),
                    _ => return SurchargeIncoherenteSnafu { id }.fail(),
                };
                let Some(contenu) = contenu(parametre.type_, &ecrite) else {
                    return SurchargeIncoherenteSnafu { id }.fail();
                };
                let validations = self.validations(&id).await?;
                let valeur = Valeur {
                    id: id.clone(),
                    cle: Cle::nouvelle(cle.0),
                    effet_debut,
                    effet_fin,
                    publie_le,
                    saisi_le,
                    saisi_par,
                    contenu,
                    source: Source {
                        reference,
                        url,
                        consulte_le,
                    },
                    validations,
                };
                let cible = if portee == "tenant" {
                    &mut tenant
                } else {
                    &mut etablissement
                };
                portee_de.insert(id, portee == "tenant");
                cible.push(Entree::Valeur(valeur));
            }
            type LigneAnnulation = (
                String,
                String,
                OffsetDateTime,
                String,
                String,
                String,
                time::Date,
            );
            let annulations: Vec<LigneAnnulation> = sqlx::query_as(
                "SELECT a.id, a.annule, a.saisi_le, a.saisi_par,
                            a.source_reference, a.source_url, a.source_consulte_le
                     FROM parametre_surcharge a
                     WHERE a.dossier_id = $1 AND a.annule IS NOT NULL
                     ORDER BY a.saisi_le, a.id",
            )
            .bind(uuid_dossier(self.dossier))
            .fetch_all(&mut *self.tx)
            .await
            .context(BaseSnafu)?;
            for (id, cible, saisi_le, saisi_par, reference, url, consulte_le) in annulations {
                let Some(est_tenant) = portee_de.get(&cible).copied() else {
                    continue;
                };
                let a = Entree::Annulation(Annulation {
                    id,
                    cible,
                    saisi_le,
                    saisi_par,
                    source: Source {
                        reference,
                        url,
                        consulte_le,
                    },
                });
                if est_tenant {
                    tenant.push(a)
                } else {
                    etablissement.push(a)
                }
            }
            resultat
                .par_identifiant
                .insert((*identifiant).to_owned(), (tenant, etablissement));
        }
        Ok(resultat)
    }

    async fn validations(&mut self, valeur_id: &str) -> Resultat<Vec<Validation>> {
        let lignes: Vec<(String, time::Date, bool, String)> = sqlx::query_as(
            "SELECT relu_par, relu_le, primaire, avis FROM parametre_validation
             WHERE dossier_id = $1 AND valeur_id = $2 ORDER BY rang",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(valeur_id)
        .fetch_all(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        lignes
            .into_iter()
            .map(|(relu_par, relu_le, primaire, avis)| {
                let avis = avis_depuis_texte(&avis).context(SurchargeIncoherenteSnafu {
                    id: valeur_id.to_owned(),
                })?;
                Ok(Validation {
                    relu_par,
                    relu_le,
                    primaire,
                    avis,
                })
            })
            .collect()
    }

    /// Ajoute une entrée au registre du dossier. Le contenu est chiffré par la DEK ;
    /// l'empreinte porte sur le chiffré, si bien que la chaîne reste vérifiable après
    /// effacement. Les ajouts d'un même dossier sont sérialisés par un verrou.
    ///
    /// # Errors
    /// Nature mal formée, clé absente ou détruite, chaînage refusé, base.
    pub async fn inscrire(&mut self, nature: &str, contenu: &[u8]) -> Resultat<EntreeInscrite> {
        ensure!(
            !nature.is_empty()
                && nature.len() <= 64
                && nature
                    .bytes()
                    .next()
                    .is_some_and(|o| o.is_ascii_lowercase())
                && nature
                    .bytes()
                    .all(|o| o.is_ascii_lowercase() || o.is_ascii_digit() || o == b'_'),
            IdentifiantInvalideSnafu {
                quoi: "nature d'entrée de registre"
            }
        );
        let dossier = uuid_dossier(self.dossier);
        sqlx::query(
            "SELECT pg_advisory_xact_lock(hashtextextended('lp.registre:' || $1::text, 0))",
        )
        .bind(dossier)
        .execute(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        let dernier: Option<(i64, Vec<u8>)> = sqlx::query_as(
            "SELECT sequence, hash FROM registre WHERE dossier_id = $1
             ORDER BY sequence DESC LIMIT 1",
        )
        .bind(dossier)
        .fetch_optional(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        let (sequence, prev) = match dernier {
            None => (1, EMPREINTE_INITIALE),
            Some((s, h)) => (
                s.checked_add(1)
                    .context(HorsBornesSnafu { quoi: "séquence" })?,
                <[u8; 32]>::try_from(h.as_slice())
                    .ok()
                    .context(crate::erreur::RuptureChaineSnafu { sequence: s })?,
            ),
        };
        let maintenant: OffsetDateTime =
            sqlx::query_scalar("SELECT date_trunc('microseconds', clock_timestamp())")
                .fetch_one(&mut *self.tx)
                .await
                .context(BaseSnafu)?;
        let us = micros(maintenant)?;
        let aad = aad_registre(self.dossier, sequence, nature)?;
        let chiffre = self.dek().await?.chiffrer(&aad, contenu)?;
        let hash = empreinte(self.dossier, sequence, nature, us, &chiffre, &prev)?;
        sqlx::query(
            "INSERT INTO registre (dossier_id, sequence, nature, enregistre_le,
                 contenu_chiffre, prev_hash, hash)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(dossier)
        .bind(sequence)
        .bind(nature)
        .bind(maintenant)
        .bind(chiffre)
        .bind(prev.as_slice())
        .bind(hash.as_slice())
        .execute(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(EntreeInscrite { sequence, hash })
    }

    /// Entrées du registre telles que stockées (contenu chiffré), par séquence.
    ///
    /// # Errors
    /// Base, horodatage hors bornes.
    pub async fn entrees_registre(&mut self) -> Resultat<Vec<EntreeStockee>> {
        type Ligne = (i64, String, OffsetDateTime, Vec<u8>, Vec<u8>, Vec<u8>);
        let lignes: Vec<Ligne> = sqlx::query_as(
            "SELECT sequence, nature, enregistre_le, contenu_chiffre, prev_hash, hash
             FROM registre WHERE dossier_id = $1 ORDER BY sequence",
        )
        .bind(uuid_dossier(self.dossier))
        .fetch_all(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        lignes
            .into_iter()
            .map(|(sequence, nature, le, contenu_chiffre, prev_hash, hash)| {
                Ok(EntreeStockee {
                    sequence,
                    nature,
                    enregistre_le_us: micros(le)?,
                    contenu_chiffre,
                    prev_hash,
                    hash,
                })
            })
            .collect()
    }

    /// Vérifie toute la chaîne du dossier.
    ///
    /// # Errors
    /// [`crate::ErreurStockage::RuptureChaine`] à la première entrée fautive.
    pub async fn verifier_registre(&mut self) -> Resultat<ChaineVerifiee> {
        let entrees = self.entrees_registre().await?;
        verifier_chaine(self.dossier, &entrees)
    }

    /// Déchiffre le contenu d'une entrée.
    ///
    /// # Errors
    /// Clé absente ou détruite, chiffré altéré, base.
    pub async fn lire_entree(
        &mut self,
        sequence: i64,
    ) -> Resultat<Option<(String, Zeroizing<Vec<u8>>)>> {
        let ligne: Option<(String, Vec<u8>)> = sqlx::query_as(
            "SELECT nature, contenu_chiffre FROM registre WHERE dossier_id = $1 AND sequence = $2",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(sequence)
        .fetch_optional(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        let Some((nature, chiffre)) = ligne else {
            return Ok(None);
        };
        let aad = aad_registre(self.dossier, sequence, &nature)?;
        let clair = self.dek().await?.dechiffrer(&aad, &chiffre)?;
        Ok(Some((nature, clair)))
    }
}

fn micros(t: OffsetDateTime) -> Resultat<i64> {
    let ns = t.unix_timestamp_nanos();
    let us = ns
        .checked_div(1_000)
        .context(HorsBornesSnafu { quoi: "horodatage" })?;
    ensure!(
        us.checked_mul(1_000) == Some(ns),
        HorsBornesSnafu {
            quoi: "horodatage sous la microseconde"
        }
    );
    i64::try_from(us)
        .ok()
        .context(HorsBornesSnafu { quoi: "horodatage" })
}
