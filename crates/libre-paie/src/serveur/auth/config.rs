//! Configuration OIDC, lue dans l'environnement du processus.
//!
//! Fournisseur générique : un émetteur (`OIDC_ISSUER_URL`), un client (`OIDC_CLIENT_ID`, et
//! `OIDC_CLIENT_SECRET` pour un client confidentiel), des portées (`OIDC_SCOPES`), l'URL publique
//! de l'application (`LIBRE_PAIE_URL_PUBLIQUE`, base de la redirection) et la politique MFA
//! (`LIBRE_PAIE_MFA_ACR`, `LIBRE_PAIE_MFA_AMR`). Le secret du client n'est jamais écrit dans le
//! dépôt : la plateforme d'hébergement le fournit au processus.
//!
//! Échec fermé : une configuration partielle est une erreur, jamais un mode dégradé.

use std::collections::BTreeSet;
use std::fmt;

use snafu::Snafu;
use url::Url;

/// Variable : URL de l'émetteur.
pub(crate) const VAR_EMETTEUR: &str = "OIDC_ISSUER_URL";
/// Variable : identifiant du client.
pub(crate) const VAR_CLIENT_ID: &str = "OIDC_CLIENT_ID";
/// Variable : secret du client (client confidentiel seulement).
pub(crate) const VAR_CLIENT_SECRET: &str = "OIDC_CLIENT_SECRET";
/// Variable : portées demandées, séparées par des espaces (doit contenir `openid`).
pub(crate) const VAR_PORTEES: &str = "OIDC_SCOPES";
/// Variable : URL publique de l'application (`https://hôte[:port]`), base de la redirection.
pub(crate) const VAR_URL_PUBLIQUE: &str = "LIBRE_PAIE_URL_PUBLIQUE";
/// Variable : valeurs `acr` qui prouvent une authentification multifacteur (liste, virgules).
pub(crate) const VAR_MFA_ACR: &str = "LIBRE_PAIE_MFA_ACR";
/// Variable : valeurs `amr` qui prouvent une authentification multifacteur (liste, virgules).
pub(crate) const VAR_MFA_AMR: &str = "LIBRE_PAIE_MFA_AMR";

/// Chemin de retour du fournisseur (URL de redirection à enregistrer pour le client).
pub(crate) const CHEMIN_RETOUR: &str = "/auth/retour";

/// Erreur de configuration.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub(crate) enum ErreurConfig {
    /// Une variable obligatoire manque alors que l'OIDC est partiellement configuré.
    #[snafu(display("configuration OIDC partielle : {variable} manque"))]
    Manquante {
        /// Nom de la variable.
        variable: &'static str,
    },
    /// Une variable est invalide.
    #[snafu(display("{variable} invalide : {raison}"))]
    Invalide {
        /// Nom de la variable.
        variable: &'static str,
        /// Raison (sans la valeur, qui peut être secrète).
        raison: &'static str,
    },
}

/// Secret du client : jamais affiché (`Debug` masqué).
#[derive(Clone)]
pub(crate) struct SecretClient(String);

impl SecretClient {
    /// Valeur, pour la requête au point de jeton seulement.
    pub(crate) fn exposer(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretClient(***)")
    }
}

/// Ce qui prouve une authentification multifacteur dans l'ID token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PolitiqueMfa {
    /// Valeurs `acr` admises.
    pub(crate) acr: BTreeSet<String>,
    /// Valeurs `amr` admises (une seule suffit).
    pub(crate) amr: BTreeSet<String>,
}

impl PolitiqueMfa {
    /// L'authentification décrite par `acr` et `amr` est-elle multifacteur ?
    pub(crate) fn satisfaite(&self, acr: Option<&str>, amr: &[String]) -> bool {
        acr.is_some_and(|a| self.acr.contains(a)) || amr.iter().any(|m| self.amr.contains(m))
    }
}

/// Configuration OIDC complète et validée.
#[derive(Debug, Clone)]
pub(crate) struct ConfigOidc {
    /// Émetteur attendu, comparé **exactement** à `iss` et au document de découverte.
    pub(crate) emetteur: String,
    /// Identifiant du client (audience attendue).
    pub(crate) client_id: String,
    /// Secret du client confidentiel ; absent pour un client public.
    pub(crate) client_secret: Option<SecretClient>,
    /// Portées demandées.
    pub(crate) portees: String,
    /// URL publique de l'application (origine, sans chemin).
    pub(crate) url_publique: Url,
    /// Politique MFA.
    pub(crate) mfa: PolitiqueMfa,
}

impl ConfigOidc {
    /// URL de redirection enregistrée chez le fournisseur.
    pub(crate) fn url_retour(&self) -> String {
        format!("{}{CHEMIN_RETOUR}", self.origine())
    }

    /// Origine publique (`https://hôte[:port]`).
    pub(crate) fn origine(&self) -> String {
        self.url_publique.origin().ascii_serialization()
    }

    /// Valeur admise de l'en-tête `Host` pour l'URL publique.
    pub(crate) fn hote(&self) -> Option<String> {
        let h = self.url_publique.host_str()?;
        Some(match self.url_publique.port() {
            Some(p) => format!("{h}:{p}"),
            None => h.to_owned(),
        })
    }
}

fn liste(valeur: Option<String>) -> BTreeSet<String> {
    valeur
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
        .collect()
}

fn url_https(variable: &'static str, valeur: &str) -> Result<Url, ErreurConfig> {
    let u = Url::parse(valeur).map_err(|_| ErreurConfig::Invalide {
        variable,
        raison: "URL illisible",
    })?;
    if u.scheme() != "https" {
        return Err(ErreurConfig::Invalide {
            variable,
            raison: "https exigé",
        });
    }
    if u.host_str().is_none() || !u.username().is_empty() || u.password().is_some() {
        return Err(ErreurConfig::Invalide {
            variable,
            raison: "hôte exigé, sans identifiants",
        });
    }
    if u.query().is_some() || u.fragment().is_some() {
        return Err(ErreurConfig::Invalide {
            variable,
            raison: "ni requête ni fragment",
        });
    }
    Ok(u)
}

/// Lit la configuration avec `lire` (l'environnement du processus en production).
///
/// - Aucune des variables d'identité (`OIDC_ISSUER_URL`, `OIDC_CLIENT_ID`,
///   `LIBRE_PAIE_URL_PUBLIQUE`) : `Ok(None)`, l'OIDC n'est pas configuré.
/// - Une seule d'entre elles, ou une valeur invalide : erreur.
pub(crate) fn lire_config(
    lire: &dyn Fn(&str) -> Option<String>,
) -> Result<Option<ConfigOidc>, ErreurConfig> {
    let lu = |v: &str| lire(v).filter(|x| !x.trim().is_empty());
    let (emetteur, client_id, publique) =
        (lu(VAR_EMETTEUR), lu(VAR_CLIENT_ID), lu(VAR_URL_PUBLIQUE));
    if emetteur.is_none() && client_id.is_none() && publique.is_none() {
        return Ok(None);
    }
    let emetteur = emetteur.ok_or(ErreurConfig::Manquante {
        variable: VAR_EMETTEUR,
    })?;
    let client_id = client_id.ok_or(ErreurConfig::Manquante {
        variable: VAR_CLIENT_ID,
    })?;
    let publique = publique.ok_or(ErreurConfig::Manquante {
        variable: VAR_URL_PUBLIQUE,
    })?;
    let portees = lu(VAR_PORTEES).ok_or(ErreurConfig::Manquante {
        variable: VAR_PORTEES,
    })?;
    url_https(VAR_EMETTEUR, &emetteur)?;
    let url_publique = url_https(VAR_URL_PUBLIQUE, &publique)?;
    if url_publique.path() != "/" {
        return Err(ErreurConfig::Invalide {
            variable: VAR_URL_PUBLIQUE,
            raison: "origine seule attendue, sans chemin",
        });
    }
    if !portees.split(' ').any(|p| p == "openid") {
        return Err(ErreurConfig::Invalide {
            variable: VAR_PORTEES,
            raison: "la portée openid est obligatoire",
        });
    }
    if client_id.len() > super::bornes::IDENTIFIANT_MAX || client_id.chars().any(char::is_control) {
        return Err(ErreurConfig::Invalide {
            variable: VAR_CLIENT_ID,
            raison: "identifiant de client mal formé",
        });
    }
    let mfa = PolitiqueMfa {
        acr: liste(lire(VAR_MFA_ACR)),
        amr: liste(lire(VAR_MFA_AMR)),
    };
    if mfa.acr.is_empty() && mfa.amr.is_empty() {
        return Err(ErreurConfig::Manquante {
            variable: VAR_MFA_ACR,
        });
    }
    Ok(Some(ConfigOidc {
        emetteur,
        client_id,
        client_secret: lu(VAR_CLIENT_SECRET).map(SecretClient),
        portees,
        url_publique,
        mfa,
    }))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use std::collections::BTreeMap;

    use super::*;

    fn env(paires: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let m: BTreeMap<String, String> = paires
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |k| m.get(k).cloned()
    }

    const COMPLET: &[(&str, &str)] = &[
        (VAR_EMETTEUR, "https://idp.example/emetteur"),
        (VAR_CLIENT_ID, "client-libre-paie"),
        (VAR_PORTEES, "openid email profile"),
        (VAR_CLIENT_SECRET, "valeur-de-test"),
        (VAR_URL_PUBLIQUE, "https://paie.example"),
        (VAR_MFA_ACR, "mfa, 2"),
    ];

    #[test]
    fn absente_partielle_complete() {
        assert!(lire_config(&env(&[])).unwrap().is_none());
        let c = lire_config(&env(COMPLET)).unwrap().unwrap();
        assert_eq!(c.url_retour(), "https://paie.example/auth/retour");
        assert_eq!(c.hote().unwrap(), "paie.example");
        assert!(c.mfa.satisfaite(Some("mfa"), &[]));
        assert!(!c.mfa.satisfaite(Some("1"), &["pwd".to_owned()]));
        assert!(
            !format!("{c:?}").contains("valeur-de-test"),
            "secret masqué"
        );
        for retire in [
            VAR_EMETTEUR,
            VAR_CLIENT_ID,
            VAR_URL_PUBLIQUE,
            VAR_PORTEES,
            VAR_MFA_ACR,
        ] {
            let partiel: Vec<_> = COMPLET
                .iter()
                .copied()
                .filter(|(k, _)| *k != retire)
                .collect();
            assert!(lire_config(&env(&partiel)).is_err(), "sans {retire}");
        }
    }

    #[test]
    fn valeurs_invalides_refusees() {
        for (var, val) in [
            (VAR_EMETTEUR, "http://idp.example/emetteur"),
            (VAR_EMETTEUR, "pas une url"),
            (VAR_URL_PUBLIQUE, "http://paie.example"),
            (VAR_URL_PUBLIQUE, "https://paie.example/sous-chemin"),
            (VAR_URL_PUBLIQUE, "https://u:p@paie.example"),
            (VAR_URL_PUBLIQUE, "https://u@paie.example"),
            (VAR_CLIENT_ID, "client\u{7}"),
            (VAR_PORTEES, "email profile"),
            (VAR_MFA_ACR, " , "),
        ] {
            let mut v: Vec<_> = COMPLET.iter().copied().filter(|(k, _)| *k != var).collect();
            v.push((var, val));
            assert!(lire_config(&env(&v)).is_err(), "{var}={val}");
        }
    }

    #[test]
    fn longueur_du_client_bornee() {
        let max = crate::serveur::auth::bornes::IDENTIFIANT_MAX;
        for (n, ok) in [(max, true), (max + 1, false)] {
            let id = "c".repeat(n);
            let mut v: Vec<_> = COMPLET
                .iter()
                .copied()
                .filter(|(k, _)| *k != VAR_CLIENT_ID)
                .collect();
            v.push((VAR_CLIENT_ID, &id));
            assert_eq!(lire_config(&env(&v)).is_ok(), ok, "{n}");
        }
    }
}
