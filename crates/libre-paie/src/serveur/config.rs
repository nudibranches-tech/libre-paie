//! Choix du dépôt de données, lu dans l'environnement. Échec fermé : une configuration incomplète
//! ou contradictoire arrête le démarrage, jamais un repli silencieux sur la démonstration.
//!
//! | Variable | Rôle |
//! |---|---|
//! | `LIBRE_PAIE_DEPOT` | `memoire` (démonstration, défaut si rien d'autre n'est posé) ou `postgresql` |
//! | `LIBRE_PAIE_DATABASE_URL` | URL de connexion du rôle `lp_execution` (secret injecté par la plateforme) |
//! | `LIBRE_PAIE_DATABASE_URL_FILE` | ou : fichier qui contient cette URL (exclusif de la précédente) |
//! | `LIBRE_PAIE_KEK_FILE` | fichier de la KEK (64 chiffres hexadécimaux, mode 0400 ou 0600) |
//! | `LIBRE_PAIE_CLE_CONTEXTE_FILE` | fichier de la clé de contexte (ADR-0024), même format, distincte de la KEK |
//! | `LIBRE_PAIE_SCHEMA` | schéma des tables, `paie` par défaut |
//! | `LIBRE_PAIE_DB_CONNEXIONS` | taille du pool, 8 par défaut (1 à 64) |
//! | `LIBRE_PAIE_DB_TLS` | seule valeur admise : `desactive_boucle_locale` (voir plus bas) |
//!
//! **TLS exigé et serveur authentifié** vers PostgreSQL. L'URL est analysée **une seule fois**,
//! par sqlx, en `PgConnectOptions` : c'est cet objet que le contrôle vérifie, et c'est lui qui sert
//! à se connecter (jamais une seconde lecture de la chaîne). Il faut :
//! - un mode TLS effectif `verify-full` ou `verify-ca` (certificat du serveur vérifié par les
//!   racines du système, ou par l'autorité donnée par `sslrootcert`) ; `verify-full` est le mode
//!   recommandé. `require` est **refusé** : il chiffre sans authentifier le serveur, donc ne
//!   protège pas d'un intermédiaire actif. `disable`, `allow`, `prefer` (rétrogradation possible)
//!   le sont aussi ;
//! - aucune `hostaddr` (adresse qui remplacerait l'hôte contrôlé) ni socket Unix.
//!
//! Seule exception, explicite et nommée : `LIBRE_PAIE_DB_TLS=desactive_boucle_locale`, qui admet
//! tout mode TLS si l'hôte **effectif** est la boucle locale (`127.0.0.1`, `::1`, `localhost`), sans
//! `hostaddr` ni socket ; elle sert au conteneur jetable de `just demo-pg`.
//!
//! L'URL n'est jamais écrite : ni dans un message d'erreur, ni dans un journal, ni par `Debug`.

use std::fmt;
use std::path::{Path, PathBuf};

use paie_stockage::NomSchema;
use sqlx::ConnectOptions as _;
use sqlx::postgres::{PgConnectOptions, PgSslMode};

/// Variables qui configurent le stockage PostgreSQL.
pub(crate) const VARIABLES: [&str; 8] = [
    "LIBRE_PAIE_DEPOT",
    "LIBRE_PAIE_DATABASE_URL",
    "LIBRE_PAIE_DATABASE_URL_FILE",
    "LIBRE_PAIE_KEK_FILE",
    "LIBRE_PAIE_CLE_CONTEXTE_FILE",
    "LIBRE_PAIE_SCHEMA",
    "LIBRE_PAIE_DB_CONNEXIONS",
    "LIBRE_PAIE_DB_TLS",
];

/// Valeur de `LIBRE_PAIE_DB_TLS` qui admet une connexion sans TLS, vers la boucle locale seulement.
pub(crate) const TLS_DESACTIVE_BOUCLE_LOCALE: &str = "desactive_boucle_locale";

/// Analyse l'URL (une seule fois, par sqlx) et vérifie les options **effectives** : TLS avec
/// authentification du serveur, ou l'exception nommée de la boucle locale ; ni `hostaddr` ni
/// socket. Renvoie les options qui serviront à se connecter. Les messages ne citent jamais l'URL.
pub(crate) fn options_verifiees(
    url: &str,
    exception: Option<&str>,
) -> Result<PgConnectOptions, String> {
    if !(url.starts_with("postgres://") || url.starts_with("postgresql://")) {
        return Err(
            "URL de base de données : schéma postgres:// ou postgresql:// attendu".to_owned(),
        );
    }
    let options: PgConnectOptions = url
        .parse()
        .map_err(|_| "URL de base de données illisible".to_owned())?;
    // `hostaddr` n'a pas d'accesseur : l'URL que sqlx reconstruit de ses propres options la porte.
    let hostaddr = options
        .to_url_lossy()
        .query_pairs()
        .any(|(k, _)| k == "hostaddr");
    if hostaddr {
        return Err("URL de base de données : hostaddr refusé (l'hôte contrôlé doit être celui de la connexion)".to_owned());
    }
    if options.get_socket().is_some() {
        return Err("URL de base de données : socket Unix refusé (TLS exigé)".to_owned());
    }
    let authentifie = matches!(
        options.get_ssl_mode(),
        PgSslMode::VerifyFull | PgSslMode::VerifyCa
    );
    match exception {
        None if authentifie => Ok(options),
        None => Err("TLS exigé vers PostgreSQL, serveur authentifié : sslmode=verify-full (ou verify-ca) ; require, prefer, allow et disable sont refusés".to_owned()),
        Some(v) if v != TLS_DESACTIVE_BOUCLE_LOCALE => Err(format!(
            "LIBRE_PAIE_DB_TLS : seule la valeur {TLS_DESACTIVE_BOUCLE_LOCALE} est admise"
        )),
        Some(_) => {
            let hote = options
                .get_host()
                .trim_start_matches('[')
                .trim_end_matches(']');
            let locale = hote == "localhost"
                || hote
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback());
            if locale {
                Ok(options)
            } else {
                Err(format!(
                    "LIBRE_PAIE_DB_TLS={TLS_DESACTIVE_BOUCLE_LOCALE} n'est admis que vers la boucle locale"
                ))
            }
        }
    }
}

/// Options de connexion vérifiées : elles portent le mot de passe, jamais affiché.
#[derive(Clone)]
pub(crate) struct OptionsSecretes(PgConnectOptions);

impl OptionsSecretes {
    /// Les options, pour l'ouverture de la connexion seulement.
    pub(crate) fn exposer(&self) -> &PgConnectOptions {
        &self.0
    }
}

impl fmt::Debug for OptionsSecretes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OptionsSecretes(<masquées>)")
    }
}

/// Configuration du stockage PostgreSQL.
#[derive(Debug, Clone)]
pub(crate) struct ConfigPostgres {
    /// Options de connexion du rôle `lp_execution`, vérifiées (TLS, hôte).
    pub(crate) options: OptionsSecretes,
    /// Fichier de la KEK.
    pub(crate) kek: PathBuf,
    /// Fichier de la clé de contexte (ADR-0024).
    pub(crate) cle_contexte: PathBuf,
    /// Schéma des tables.
    pub(crate) schema: NomSchema,
    /// Taille du pool.
    pub(crate) connexions: u32,
}

/// Dépôt choisi.
#[derive(Debug, Clone)]
pub(crate) enum ConfigDepot {
    /// Démonstration en mémoire (données fictives du binaire).
    Memoire,
    /// Stockage PostgreSQL.
    Postgresql(Box<ConfigPostgres>),
}

const CONNEXIONS_PAR_DEFAUT: u32 = 8;

/// Lit la configuration du dépôt. `lire` lit une variable d'environnement, `lire_fichier` un
/// fichier (l'URL peut être montée en fichier).
pub(crate) fn lire_config(
    lire: &dyn Fn(&str) -> Option<String>,
    lire_fichier: &dyn Fn(&Path) -> std::io::Result<String>,
) -> Result<ConfigDepot, String> {
    let posee = |v: &str| lire(v).filter(|x| !x.is_empty());
    let autres: Vec<&str> = VARIABLES
        .iter()
        .skip(1)
        .copied()
        .filter(|v| posee(v).is_some())
        .collect();
    match posee("LIBRE_PAIE_DEPOT").as_deref() {
        None | Some("memoire") if autres.is_empty() => Ok(ConfigDepot::Memoire),
        None => Err(format!(
            "configuration du stockage incomplète : {} posée(s) sans LIBRE_PAIE_DEPOT=postgresql",
            autres.join(", ")
        )),
        Some("memoire") => Err(format!(
            "configuration contradictoire : LIBRE_PAIE_DEPOT=memoire avec {}",
            autres.join(", ")
        )),
        Some("postgresql") => {
            let url = match (
                posee("LIBRE_PAIE_DATABASE_URL"),
                posee("LIBRE_PAIE_DATABASE_URL_FILE"),
            ) {
                (Some(u), None) => u,
                (None, Some(f)) => lire_fichier(Path::new(&f))
                    .map_err(|e| format!("LIBRE_PAIE_DATABASE_URL_FILE illisible : {e}"))?
                    .trim()
                    .to_owned(),
                (Some(_), Some(_)) => {
                    return Err(
                        "LIBRE_PAIE_DATABASE_URL et LIBRE_PAIE_DATABASE_URL_FILE sont exclusives"
                            .to_owned(),
                    );
                }
                (None, None) => {
                    return Err("LIBRE_PAIE_DEPOT=postgresql exige LIBRE_PAIE_DATABASE_URL ou LIBRE_PAIE_DATABASE_URL_FILE".to_owned());
                }
            };
            let options = options_verifiees(&url, posee("LIBRE_PAIE_DB_TLS").as_deref())?;
            let kek = posee("LIBRE_PAIE_KEK_FILE")
                .ok_or("LIBRE_PAIE_DEPOT=postgresql exige LIBRE_PAIE_KEK_FILE")?;
            let cle_contexte = posee("LIBRE_PAIE_CLE_CONTEXTE_FILE")
                .ok_or("LIBRE_PAIE_DEPOT=postgresql exige LIBRE_PAIE_CLE_CONTEXTE_FILE")?;
            let schema = match posee("LIBRE_PAIE_SCHEMA") {
                Some(s) => NomSchema::new(&s).map_err(|e| format!("LIBRE_PAIE_SCHEMA : {e}"))?,
                None => NomSchema::paie(),
            };
            let connexions = match posee("LIBRE_PAIE_DB_CONNEXIONS") {
                Some(n) => n
                    .parse::<u32>()
                    .ok()
                    .filter(|n| (1..=64).contains(n))
                    .ok_or("LIBRE_PAIE_DB_CONNEXIONS : entier de 1 à 64 attendu")?,
                None => CONNEXIONS_PAR_DEFAUT,
            };
            Ok(ConfigDepot::Postgresql(Box::new(ConfigPostgres {
                options: OptionsSecretes(options),
                kek: PathBuf::from(kek),
                cle_contexte: PathBuf::from(cle_contexte),
                schema,
                connexions,
            })))
        }
        Some(_) => Err("LIBRE_PAIE_DEPOT : memoire ou postgresql attendu".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const URL: &str = "postgres://lp_execution:secret-de-test@base.exemple.invalid:5432/libre_paie?sslmode=verify-full";

    fn config(vars: &[(&str, &str)]) -> Result<ConfigDepot, String> {
        let vars: Vec<(String, String)> = vars
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        lire_config(
            &|k| vars.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone()),
            &|p| {
                if p == Path::new("/secrets/url") {
                    Ok(format!("{URL}\n"))
                } else {
                    Err(std::io::Error::other("absent"))
                }
            },
        )
    }

    #[test]
    fn memoire_par_defaut_seulement_sans_rien() {
        assert!(matches!(config(&[]).unwrap(), ConfigDepot::Memoire));
        assert!(matches!(
            config(&[("LIBRE_PAIE_DEPOT", "memoire")]).unwrap(),
            ConfigDepot::Memoire
        ));
        // Une variable du stockage sans le choix explicite : refus, pas de repli en mémoire.
        assert!(config(&[("LIBRE_PAIE_DATABASE_URL", URL)]).is_err());
        assert!(config(&[("LIBRE_PAIE_KEK_FILE", "/k")]).is_err());
        assert!(
            config(&[
                ("LIBRE_PAIE_DEPOT", "memoire"),
                ("LIBRE_PAIE_KEK_FILE", "/k")
            ])
            .is_err()
        );
        assert!(config(&[("LIBRE_PAIE_DEPOT", "sqlite")]).is_err());
    }

    #[test]
    fn postgresql_complet_ou_refuse() {
        let ok = config(&[
            ("LIBRE_PAIE_DEPOT", "postgresql"),
            ("LIBRE_PAIE_DATABASE_URL", URL),
            ("LIBRE_PAIE_KEK_FILE", "/k"),
            ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "/c"),
        ])
        .unwrap();
        let ConfigDepot::Postgresql(p) = ok else {
            panic!("postgresql attendu")
        };
        assert_eq!(p.options.exposer().get_host(), "base.exemple.invalid");
        assert_eq!(p.schema, NomSchema::paie());
        assert_eq!(p.connexions, 8);
        assert_eq!(p.cle_contexte, PathBuf::from("/c"));
        let fichier = config(&[
            ("LIBRE_PAIE_DEPOT", "postgresql"),
            ("LIBRE_PAIE_DATABASE_URL_FILE", "/secrets/url"),
            ("LIBRE_PAIE_KEK_FILE", "/k"),
            ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "/c"),
        ])
        .unwrap();
        let ConfigDepot::Postgresql(f) = fichier else {
            panic!("postgresql attendu")
        };
        assert_eq!(
            f.options.exposer().get_database(),
            Some("libre_paie"),
            "saut de ligne final retiré"
        );
        for incomplet in [
            // KEK sans clé de contexte (ADR-0024) : refus.
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL", URL),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
                ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "/c"),
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL", URL),
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL", URL),
                ("LIBRE_PAIE_DATABASE_URL_FILE", "/secrets/url"),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
                ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "/c"),
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL", "mysql://x"),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
                ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "/c"),
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL", URL),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
                ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "/c"),
                ("LIBRE_PAIE_SCHEMA", "Paie; DROP"),
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL", URL),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
                ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "/c"),
                ("LIBRE_PAIE_DB_CONNEXIONS", "0"),
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL_FILE", "/absent"),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
                ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "/c"),
            ],
        ] {
            let e = config(&incomplet).unwrap_err();
            assert!(!e.contains("secret-de-test"), "l'URL ne fuit pas : {e}");
        }
        let sans_cle = config(&[
            ("LIBRE_PAIE_DEPOT", "postgresql"),
            ("LIBRE_PAIE_DATABASE_URL", URL),
            ("LIBRE_PAIE_KEK_FILE", "/k"),
        ])
        .unwrap_err();
        assert!(
            sans_cle.contains("LIBRE_PAIE_CLE_CONTEXTE_FILE"),
            "{sans_cle}"
        );
    }

    /// TLS exigé avec authentification du serveur, vérifié sur les options **effectives** de sqlx
    /// (T1) ; l'exception nommée n'ouvre que la boucle locale effective. Contrôles positifs inclus.
    #[test]
    fn tls_exige_sauf_boucle_locale_nommee() {
        let base = |url: &str, tls: Option<&str>| {
            let mut v = vec![
                ("LIBRE_PAIE_DEPOT", "postgresql".to_owned()),
                ("LIBRE_PAIE_DATABASE_URL", url.to_owned()),
                ("LIBRE_PAIE_KEK_FILE", "/k".to_owned()),
                ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "/c".to_owned()),
            ];
            if let Some(t) = tls {
                v.push(("LIBRE_PAIE_DB_TLS", t.to_owned()));
            }
            let v: Vec<(&str, &str)> = v.iter().map(|(k, x)| (*k, x.as_str())).collect();
            config(&v)
        };
        let hors = "postgres://u:secret-de-test@base.exemple.invalid/b";
        let local = "postgres://u:secret-de-test@127.0.0.1:5432/b";
        // Contrôles positifs : serveur authentifié.
        for mode in ["verify-full", "verify-ca"] {
            assert!(
                base(&format!("{hors}?sslmode={mode}"), None).is_ok(),
                "{mode}"
            );
            assert!(
                base(&format!("{hors}?ssl-mode={mode}"), None).is_ok(),
                "{mode}"
            );
        }
        let refuses = [
            hors.to_owned(),
            format!("{hors}?sslmode=disable"),
            format!("{hors}?sslmode=prefer"),
            format!("{hors}?sslmode=allow"),
            // `require` chiffre sans authentifier le serveur : refusé.
            format!("{hors}?sslmode=require"),
            format!("{hors}?sslmode=verify-full&sslmode=disable"),
            // Contournements de la revue : seconde orthographe du paramètre, lue par sqlx.
            format!("{hors}?sslmode=require&ssl-mode=disable"),
            format!("{hors}?sslmode=verify-full&ssl-mode=disable"),
            format!("{hors}?ssl-mode=verify-full&sslmode=prefer"),
            local.to_owned(),
        ];
        for url in &refuses {
            let e = base(url, None).unwrap_err();
            assert!(e.contains("TLS exigé"), "{url} : {e}");
            assert!(!e.contains("secret-de-test"));
        }
        // `hostaddr` et socket : refusés, même avec TLS vérifié, même avec l'exception.
        for (url, tls) in [
            (
                format!("{hors}?sslmode=verify-full&hostaddr=10.0.0.1"),
                None,
            ),
            (
                format!("{local}?sslmode=disable&hostaddr=192.0.2.10"),
                Some("desactive_boucle_locale"),
            ),
            (
                "postgres://u:p@localhost/b?host=/var/run/postgresql&sslmode=verify-full"
                    .to_owned(),
                None,
            ),
            (
                "postgres://u:p@localhost/b?host=/var/run/postgresql".to_owned(),
                Some("desactive_boucle_locale"),
            ),
        ] {
            let e = base(&url, tls).unwrap_err();
            assert!(
                e.contains("hostaddr") || e.contains("socket"),
                "{url} : {e}"
            );
        }
        // Exception nommée : boucle locale **effective** seulement, et sous ce nom seulement.
        assert!(
            base(
                &format!("{local}?sslmode=disable"),
                Some("desactive_boucle_locale")
            )
            .is_ok()
        );
        assert!(base("postgres://u:p@[::1]/b", Some("desactive_boucle_locale")).is_ok());
        assert!(
            base(
                "postgres://u:p@localhost/b",
                Some("desactive_boucle_locale")
            )
            .is_ok()
        );
        for url in [
            hors.to_owned(),
            "postgres://u:p@127.0.0.2.exemple.invalid/b".to_owned(),
            // Contournement de la revue : hôte remplacé par le paramètre `host`.
            "postgres://u:p@localhost/b?host=base.exemple.invalid".to_owned(),
            format!("{local}?host=base.exemple.invalid&sslmode=disable"),
        ] {
            let e = base(&url, Some("desactive_boucle_locale")).unwrap_err();
            assert!(e.contains("boucle locale"), "{url} : {e}");
        }
        assert!(base(local, Some("oui")).is_err());
    }

    #[test]
    fn url_jamais_affichee() {
        let c = config(&[
            ("LIBRE_PAIE_DEPOT", "postgresql"),
            ("LIBRE_PAIE_DATABASE_URL", URL),
            ("LIBRE_PAIE_KEK_FILE", "/k"),
            ("LIBRE_PAIE_CLE_CONTEXTE_FILE", "/c"),
        ])
        .unwrap();
        assert!(!format!("{c:?}").contains("secret-de-test"));
    }
}
