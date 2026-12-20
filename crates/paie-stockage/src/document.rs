//! Documents chiffrés d'un dossier : données personnelles et de paie (fiche de paie d'un salarié,
//! données déclaratives de la DSN, paramétrage et comptes de congés), ADR-0018.
//!
//! - Chaque document est chiffré par la DEK du dossier (AES-256-GCM, comme les champs nominatifs,
//!   ADR-0015). Données associées : dossier, nature, objet et **version** (`aad_document`) : un
//!   chiffré déplacé vers un autre dossier, une autre nature, un autre objet, ou une ancienne
//!   version remise à la place d'une nouvelle, est refusé au déchiffrement.
//! - La table `document_chiffre` est en **ajout seul** : une écriture ajoute la version suivante,
//!   jamais de modification (aucune colonne chiffrée n'est modifiable, ADR-0015). La version lue
//!   est la plus haute.
//! - Écriture **à version attendue** : elle n'aboutit que si la dernière version est toujours celle
//!   que l'appelant a lue ([`crate::ErreurStockage::VersionConcurrente`] sinon). Les écritures d'un
//!   même document sont sérialisées par un verrou consultatif de transaction.
//! - Détruire la DEK (effacement) rend tous les documents du dossier illisibles.
//!
//! Le contenu est opaque pour cette crate (des octets, en pratique du JSON du serveur) ; il ne
//! vit en clair qu'en mémoire, dans des tampons effacés à la libération.

use std::fmt;

use snafu::{OptionExt, ResultExt, ensure};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::chiffrement::aad_document;
use crate::erreur::{BaseSnafu, HorsBornesSnafu, Resultat, VersionConcurrenteSnafu};
use crate::stockage::{TransactionDossier, uuid_dossier};

/// Nature d'un document chiffré.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NatureDocument {
    /// Fiche de paie d'un salarié (emploi, classification, contrat, variables, cumuls) ; objet :
    /// le salarié.
    PaieSalarie,
    /// Données déclaratives de la DSN (NIR, contrats au sens DSN…) ; objet : le dossier.
    ParametresDsn,
    /// Paramétrage des congés ; objet : le dossier.
    ParametrageConges,
    /// Compte de congés d'un salarié (journal, demandes, absences) ; objet : le salarié.
    CompteConges,
    /// Contrats de prévoyance et de frais de santé du dossier ; objet : le dossier.
    ContratsPsc,
    /// Clôtures des périodes de paie du dossier (liste complète à chaque version) ; objet : le
    /// dossier.
    Clotures,
}

impl NatureDocument {
    /// Nom stocké (contrôlé par la base).
    #[must_use]
    pub fn nom(self) -> &'static str {
        match self {
            Self::PaieSalarie => "paie_salarie",
            Self::ParametresDsn => "parametres_dsn",
            Self::ParametrageConges => "parametrage_conges",
            Self::CompteConges => "compte_conges",
            Self::ContratsPsc => "contrats_psc",
            Self::Clotures => "clotures",
        }
    }
}

/// Un document lu et déchiffré. `Debug` n'affiche que la version.
#[derive(Clone, PartialEq, Eq)]
pub struct DocumentLu {
    /// Version (1 pour la première écriture).
    pub version: i64,
    /// Contenu déchiffré (effacé à la libération).
    pub contenu: Zeroizing<Vec<u8>>,
}

impl fmt::Debug for DocumentLu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentLu")
            .field("version", &self.version)
            .finish_non_exhaustive()
    }
}

impl TransactionDossier {
    async fn dechiffrer_document(
        &mut self,
        nature: NatureDocument,
        objet: [u8; 16],
        version: i64,
        chiffre: &[u8],
    ) -> Resultat<DocumentLu> {
        let aad = aad_document(self.dossier, nature.nom(), objet, version)?;
        let contenu = self.dek().await?.dechiffrer(&aad, chiffre)?;
        Ok(DocumentLu { version, contenu })
    }

    /// Verrou consultatif de transaction sur **tous** les documents d'une nature du dossier :
    /// sérialise une écriture qui décide d'après l'existence de documents de cette nature (par
    /// exemple « aucun compte de congés n'existe encore ») avec les écritures de cette nature qui
    /// prennent le même verrou. Libéré à la fin de la transaction.
    ///
    /// # Errors
    /// Base.
    pub async fn verrouiller_nature(&mut self, nature: NatureDocument) -> Resultat<()> {
        sqlx::query(
            "SELECT pg_advisory_xact_lock(hashtextextended(
                 'lp.nature:' || $1::text || ':' || $2, 0))",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(nature.nom())
        .execute(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(())
    }

    /// Dernière version du document (`nature`, `objet`), déchiffrée ; `None` s'il n'existe pas.
    ///
    /// # Errors
    /// Clé absente ou détruite, chiffré altéré ou déplacé, base.
    pub async fn lire_document(
        &mut self,
        nature: NatureDocument,
        objet: [u8; 16],
    ) -> Resultat<Option<DocumentLu>> {
        let ligne: Option<(i32, Vec<u8>)> = sqlx::query_as(
            "SELECT version, contenu_chiffre FROM document_chiffre
             WHERE dossier_id = $1 AND nature = $2 AND objet = $3
             ORDER BY version DESC LIMIT 1",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(nature.nom())
        .bind(Uuid::from_bytes(objet))
        .fetch_optional(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        match ligne {
            None => Ok(None),
            Some((version, chiffre)) => self
                .dechiffrer_document(nature, objet, i64::from(version), &chiffre)
                .await
                .map(Some),
        }
    }

    /// Dernière version de chaque document de nature `nature` du dossier, par objet.
    ///
    /// # Errors
    /// Clé absente ou détruite, chiffré altéré ou déplacé, base.
    pub async fn lire_documents(
        &mut self,
        nature: NatureDocument,
    ) -> Resultat<Vec<([u8; 16], DocumentLu)>> {
        let lignes: Vec<(Uuid, i32, Vec<u8>)> = sqlx::query_as(
            "SELECT DISTINCT ON (objet) objet, version, contenu_chiffre FROM document_chiffre
             WHERE dossier_id = $1 AND nature = $2
             ORDER BY objet, version DESC",
        )
        .bind(uuid_dossier(self.dossier))
        .bind(nature.nom())
        .fetch_all(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        let mut v = Vec::with_capacity(lignes.len());
        for (objet, version, chiffre) in lignes {
            let objet = *objet.as_bytes();
            let doc = self
                .dechiffrer_document(nature, objet, i64::from(version), &chiffre)
                .await?;
            v.push((objet, doc));
        }
        Ok(v)
    }

    /// Écrit la version suivante du document (`nature`, `objet`), si la dernière version est
    /// toujours `version_lue` (0 : aucun document). Renvoie la version écrite.
    ///
    /// # Errors
    /// [`crate::ErreurStockage::VersionConcurrente`] si le document a changé ; clé absente ou
    /// détruite ; objet inconnu du dossier (refus de la base) ; base.
    pub async fn ecrire_document(
        &mut self,
        nature: NatureDocument,
        objet: [u8; 16],
        version_lue: i64,
        contenu: &[u8],
    ) -> Resultat<i64> {
        let dossier = uuid_dossier(self.dossier);
        let objet_uuid = Uuid::from_bytes(objet);
        sqlx::query(
            "SELECT pg_advisory_xact_lock(hashtextextended(
                 'lp.document:' || $1::text || ':' || $2 || ':' || $3::text, 0))",
        )
        .bind(dossier)
        .bind(nature.nom())
        .bind(objet_uuid)
        .execute(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        let actuelle: Option<i32> = sqlx::query_scalar(
            "SELECT max(version) FROM document_chiffre
             WHERE dossier_id = $1 AND nature = $2 AND objet = $3",
        )
        .bind(dossier)
        .bind(nature.nom())
        .bind(objet_uuid)
        .fetch_one(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        ensure!(
            i64::from(actuelle.unwrap_or(0)) == version_lue,
            VersionConcurrenteSnafu
        );
        let version = version_lue.checked_add(1).context(HorsBornesSnafu {
            quoi: "version de document",
        })?;
        let version_sql = i32::try_from(version).ok().context(HorsBornesSnafu {
            quoi: "version de document",
        })?;
        let aad = aad_document(self.dossier, nature.nom(), objet, version)?;
        let chiffre = self.dek().await?.chiffrer(&aad, contenu)?;
        sqlx::query(
            "INSERT INTO document_chiffre (dossier_id, nature, objet, version, contenu_chiffre)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(dossier)
        .bind(nature.nom())
        .bind(objet_uuid)
        .bind(version_sql)
        .bind(chiffre)
        .execute(&mut *self.tx)
        .await
        .context(BaseSnafu)?;
        Ok(version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_sans_contenu() {
        let d = DocumentLu {
            version: 3,
            contenu: Zeroizing::new(b"salaire 4321".to_vec()),
        };
        let texte = format!("{d:?}");
        assert!(texte.contains('3') && !texte.contains("4321"), "{texte}");
    }

    #[test]
    fn noms_des_natures() {
        let noms: Vec<&str> = [
            NatureDocument::PaieSalarie,
            NatureDocument::ParametresDsn,
            NatureDocument::ParametrageConges,
            NatureDocument::CompteConges,
            NatureDocument::ContratsPsc,
            NatureDocument::Clotures,
        ]
        .iter()
        .map(|n| n.nom())
        .collect();
        assert_eq!(
            noms,
            [
                "paie_salarie",
                "parametres_dsn",
                "parametrage_conges",
                "compte_conges",
                "contrats_psc",
                "clotures"
            ]
        );
    }
}
