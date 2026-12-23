use snafu::Snafu;

/// Erreurs de la couche de stockage.
///
/// Aucune variante ne transporte de donnée nominative en clair (NIR, IBAN, nom).
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum ErreurStockage {
    /// Erreur renvoyée par PostgreSQL ou par le pilote.
    #[snafu(display("base de données : {source}"))]
    Base {
        /// Erreur d'origine.
        source: sqlx::Error,
    },

    /// Migration en échec.
    #[snafu(display("migration {version} en échec : {source}"))]
    Migration {
        /// Version de la migration.
        version: i64,
        /// Erreur d'origine.
        source: sqlx::Error,
    },

    /// Une migration déjà appliquée a changé depuis : refus.
    #[snafu(display("la migration {version} appliquée diffère de celle du binaire"))]
    MigrationModifiee {
        /// Version de la migration.
        version: i64,
    },

    /// Le schéma cible ou celui du journal existe déjà, mais n'appartient pas au rôle des
    /// migrations : un autre rôle a pu y préparer des objets. Refus, sans rien appliquer.
    #[snafu(display("schéma {schema} détenu par {proprietaire}, et non par {attendu} : refus"))]
    SchemaUsurpe {
        /// Schéma en cause.
        schema: String,
        /// Propriétaire constaté.
        proprietaire: String,
        /// Propriétaire attendu.
        attendu: &'static str,
    },

    /// La base contient une migration inconnue de ce binaire.
    #[snafu(display("migration {version} inconnue de ce binaire"))]
    MigrationInconnue {
        /// Version de la migration.
        version: i64,
    },

    /// Le fichier d'une clé (KEK, clé de contexte) est illisible.
    #[snafu(display("fichier de {quoi} illisible : {source}"))]
    KekIllisible {
        /// Clé en cause.
        quoi: &'static str,
        /// Erreur d'origine.
        source: std::io::Error,
    },

    /// Le fichier d'une clé est lisible par le groupe ou par tous.
    #[snafu(display("fichier de {quoi} trop ouvert (mode {mode:o}) : 0400 ou 0600 attendus"))]
    KekPermissions {
        /// Clé en cause.
        quoi: &'static str,
        /// Mode du fichier.
        mode: u32,
    },

    /// Le chemin d'une clé ne désigne pas un fichier ordinaire.
    #[snafu(display("la {quoi} doit être un fichier ordinaire"))]
    KekNonFichier {
        /// Clé en cause.
        quoi: &'static str,
    },

    /// Le contenu d'une clé n'est pas 64 chiffres hexadécimaux.
    #[snafu(display("{quoi} mal formée : 64 chiffres hexadécimaux attendus"))]
    KekFormat {
        /// Clé en cause.
        quoi: &'static str,
    },

    /// La DEK du dossier a été enveloppée par une autre KEK.
    #[snafu(display("la clé du dossier est enveloppée par une autre KEK"))]
    KekInattendue,

    /// La source d'aléa du système a échoué.
    #[snafu(display("source d'aléa indisponible"))]
    Alea,

    /// Chiffrement impossible.
    #[snafu(display("chiffrement impossible"))]
    Chiffrement,

    /// Déchiffrement refusé : chiffré altéré, déplacé ou mauvaise clé.
    #[snafu(display("déchiffrement refusé (chiffré altéré, déplacé ou mauvaise clé)"))]
    Dechiffrement,

    /// Le texte déchiffré n'est pas de l'UTF-8.
    #[snafu(display("donnée déchiffrée non UTF-8"))]
    Utf8,

    /// Le dossier n'a pas de clé.
    #[snafu(display("le dossier n'a pas de clé de chiffrement"))]
    CleAbsente,

    /// La clé du dossier a été détruite (effacement) : plus rien n'est déchiffrable.
    #[snafu(display("la clé du dossier a été détruite"))]
    CleDetruite,

    /// Le contexte demandé n'autorise pas l'accès au dossier.
    #[snafu(display("accès au dossier refusé pour ce contexte"))]
    ContexteRefuse,

    /// La base refuse le jeton de contexte (ADR-0024) : clé de contexte absente de la base ou
    /// différente de celle de l'application, jeton expiré (horloges décalées) ou altéré.
    #[snafu(display("contexte de dossier refusé par la base : {motif}"))]
    ContexteNonVerifie {
        /// Message de la base, sans donnée.
        motif: String,
    },

    /// Le cabinet a déjà créé un dossier de ce SIREN (l'unicité vaut par cabinet : rien n'est
    /// révélé des dossiers des autres cabinets).
    #[snafu(display("un dossier de ce SIREN est déjà enregistré dans ce cabinet"))]
    SirenDejaEnregistre,

    /// Le document a changé depuis sa lecture (version attendue dépassée) : rien n'est écrit.
    #[snafu(display("document modifié entre-temps : rien n'est écrit"))]
    VersionConcurrente,

    /// Identifiant réglementaire mal formé.
    #[snafu(display("{quoi} mal formé"))]
    IdentifiantInvalide {
        /// SIREN, SIRET, nature…
        quoi: &'static str,
    },

    /// La chaîne du registre est rompue à cette entrée.
    #[snafu(display("registre altéré à l'entrée {sequence}"))]
    RuptureChaine {
        /// Première entrée fautive.
        sequence: i64,
    },

    /// Valeur hors des bornes de l'encodage.
    #[snafu(display("valeur hors bornes : {quoi}"))]
    HorsBornes {
        /// Ce qui déborde.
        quoi: &'static str,
    },

    /// Surcharge refusée avant écriture : non conforme à la déclaration du paramètre.
    #[snafu(display("surcharge refusée : {motif}"))]
    SurchargeRefusee {
        /// Motif, sans donnée personnelle.
        motif: &'static str,
    },

    /// Ligne de surcharge incohérente en base.
    #[snafu(display("surcharge `{id}` incohérente"))]
    SurchargeIncoherente {
        /// Identifiant de la valeur.
        id: String,
    },

    /// Le rôle connecté ne respecte pas les garanties d'isolation.
    #[snafu(display("rôle non conforme : {}", constats.join(" ; ")))]
    RoleNonConforme {
        /// Constats, un par manquement.
        constats: Vec<String>,
    },
}

/// Résultat de la couche de stockage.
pub type Resultat<T> = Result<T, ErreurStockage>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;

    #[test]
    fn messages_sans_donnee_et_types() {
        let cas: Vec<(ErreurStockage, &str)> = vec![
            (
                ErreurStockage::RuptureChaine { sequence: 7 },
                "registre altéré à l'entrée 7",
            ),
            (
                ErreurStockage::KekPermissions {
                    quoi: "KEK",
                    mode: 0o644,
                },
                "fichier de KEK trop ouvert (mode 644) : 0400 ou 0600 attendus",
            ),
            (
                ErreurStockage::SchemaUsurpe {
                    schema: "lp".into(),
                    proprietaire: "intrus".into(),
                    attendu: "lp_migrations",
                },
                "schéma lp détenu par intrus, et non par lp_migrations : refus",
            ),
            (
                ErreurStockage::RoleNonConforme {
                    constats: vec!["a".into(), "b".into()],
                },
                "rôle non conforme : a ; b",
            ),
            (
                ErreurStockage::Dechiffrement,
                "déchiffrement refusé (chiffré altéré, déplacé ou mauvaise clé)",
            ),
            (
                ErreurStockage::IdentifiantInvalide { quoi: "SIRET" },
                "SIRET mal formé",
            ),
            (
                ErreurStockage::SirenDejaEnregistre,
                "un dossier de ce SIREN est déjà enregistré dans ce cabinet",
            ),
            (
                ErreurStockage::VersionConcurrente,
                "document modifié entre-temps : rien n'est écrit",
            ),
        ];
        for (e, attendu) in cas {
            assert_eq!(e.to_string(), attendu);
        }
    }

    #[test]
    fn source_conservee() {
        let e = ErreurStockage::Base {
            source: sqlx::Error::RowNotFound,
        };
        assert!(e.source().is_some());
        assert!(e.to_string().starts_with("base de données : "));
        let e = ErreurStockage::KekIllisible {
            quoi: "KEK",
            source: std::io::Error::from(std::io::ErrorKind::NotFound),
        };
        assert!(e.source().is_some());
        assert!(ErreurStockage::KekFormat { quoi: "KEK" }.source().is_none());
    }
}
