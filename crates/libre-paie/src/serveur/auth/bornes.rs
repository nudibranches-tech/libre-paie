//! Bornes techniques de l'authentification : durées de vie, tailles, longueurs. Aucune n'est un
//! paramètre réglementaire ; elles sont regroupées ici pour être relues ensemble.

/// Durée de vie d'un flux de connexion, en secondes.
pub(crate) const DUREE_FLUX: u64 = 600;
/// Durée de vie absolue d'une session, en secondes.
pub(crate) const DUREE_SESSION: u64 = 8 * 3600;
/// Inactivité maximale d'une session, en secondes.
pub(crate) const INACTIVITE_MAX: u64 = 1800;
/// Nombre de flux consommés mémorisés contre le rejeu (au-delà, le plus ancien est évincé).
pub(crate) const FLUX_CONSOMMES_MAX: usize = 10_000;
/// Longueur maximale du cookie de flux, en octets.
pub(crate) const COOKIE_FLUX_MAX: usize = 2048;
/// Nombre maximal de sessions ouvertes.
pub(crate) const SESSIONS_MAX: usize = 100_000;
/// Âge maximal de l'ID token (`iat`) à sa réception, en secondes : il vient d'être émis.
pub(crate) const AGE_MAX: u64 = 600;
/// Durée de vie du JWKS en cache, en secondes.
pub(crate) const DUREE_JWKS: u64 = 3600;
/// Longueur maximale d'un identifiant OIDC (`sub`, `client_id`), en octets (OpenID Connect
/// Core 1.0, § 2 : `sub` de 255 caractères ASCII au plus).
pub(crate) const IDENTIFIANT_MAX: usize = 255;
/// Longueur maximale d'un nom affiché, en octets.
pub(crate) const NOM_MAX: usize = 200;
/// Longueur maximale du chemin de retour après connexion.
pub(crate) const RETOUR_MAX: usize = 512;
/// Longueur maximale d'une valeur venue du client ou du fournisseur dans le journal d'audit.
pub(crate) const CHAMP_JOURNAL_MAX: usize = 128;
/// Nombre maximal de valeurs `amr` écrites au journal.
pub(crate) const AMR_JOURNAL_MAX: usize = 8;
/// Fenêtre du limiteur des refus de connexion anonymes, en secondes.
pub(crate) const FENETRE_BRUIT: u64 = 60;
/// Nombre maximal de refus de connexion anonymes journalisés par fenêtre.
pub(crate) const REFUS_ANONYMES_MAX: u32 = 20;
/// Taille maximale du corps d'une requête non sûre, en octets.
pub(crate) const CORPS_MAX: usize = 64 * 1024;
