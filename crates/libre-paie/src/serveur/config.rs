//! Choix du dépôt de données, lu dans l'environnement. Échec fermé : une configuration incomplète
//! ou contradictoire arrête le démarrage, jamais un repli silencieux sur la démonstration.
//!
//! | Variable | Rôle |
//! |---|---|
//! | `LIBRE_PAIE_DEPOT` | `memoire` (démonstration, défaut si rien d'autre n'est posé) ou `postgresql` |
//! | `LIBRE_PAIE_DATABASE_URL` | URL de connexion du rôle `lp_execution` (secret injecté par la plateforme) |
//! | `LIBRE_PAIE_DATABASE_URL_FILE` | ou : fichier qui contient cette URL (exclusif de la précédente) |
//! | `LIBRE_PAIE_KEK_FILE` | fichier de la KEK (64 chiffres hexadécimaux, mode 0400 ou 0600) |
//! | `LIBRE_PAIE_SCHEMA` | schéma des tables, `paie` par défaut |
//! | `LIBRE_PAIE_DB_CONNEXIONS` | taille du pool, 8 par défaut (1 à 64) |
//! | `LIBRE_PAIE_DB_TLS` | seule valeur admise : `desactive_boucle_locale` (voir plus bas) |
//!
//! **TLS exigé** vers PostgreSQL : l'URL doit porter `sslmode=verify-full`, `verify-ca` ou
//! `require` (rustls, racines du système). Sans `sslmode`, ou avec `disable`, `allow` ou `prefer`
//! (rétrogradation en clair possible), le démarrage est refusé. Seule exception, explicite et
//! nommée : `LIBRE_PAIE_DB_TLS=desactive_boucle_locale`, admise seulement si l'hôte de l'URL est la
//! boucle locale (`127.0.0.1`, `::1`, `localhost`) ; elle sert au conteneur jetable de
//! `just demo-pg`.
//!
//! L'URL n'est jamais écrite : ni dans un message d'erreur, ni dans un journal, ni par `Debug`.

use std::fmt;
use std::path::{Path, PathBuf};

use paie_stockage::NomSchema;

/// Variables qui configurent le stockage PostgreSQL.
pub(crate) const VARIABLES: [&str; 7] = [
    "LIBRE_PAIE_DEPOT",
    "LIBRE_PAIE_DATABASE_URL",
    "LIBRE_PAIE_DATABASE_URL_FILE",
    "LIBRE_PAIE_KEK_FILE",
    "LIBRE_PAIE_SCHEMA",
    "LIBRE_PAIE_DB_CONNEXIONS",
    "LIBRE_PAIE_DB_TLS",
];

/// Valeur de `LIBRE_PAIE_DB_TLS` qui admet une connexion sans TLS, vers la boucle locale seulement.
pub(crate) const TLS_DESACTIVE_BOUCLE_LOCALE: &str = "desactive_boucle_locale";

/// Vérifie que l'URL exige TLS, ou qu'elle relève de l'exception nommée de la boucle locale.
/// Les messages ne citent jamais l'URL.
pub(crate) fn verifier_tls(url: &str, exception: Option<&str>) -> Result<(), String> {
    let u = url::Url::parse(url).map_err(|_| "URL de base de données illisible".to_owned())?;
    let modes: Vec<String> = u
        .query_pairs()
        .filter(|(k, _)| k == "sslmode")
        .map(|(_, v)| v.into_owned())
        .collect();
    let exige = matches!(
        modes.as_slice(),
        [m] if m == "verify-full" || m == "verify-ca" || m == "require"
    );
    match exception {
        None if exige => Ok(()),
        None => Err("TLS exigé vers PostgreSQL : ajoutez sslmode=verify-full (ou verify-ca, require) à l'URL".to_owned()),
        Some(v) if v != TLS_DESACTIVE_BOUCLE_LOCALE => {
            Err(format!("LIBRE_PAIE_DB_TLS : seule la valeur {TLS_DESACTIVE_BOUCLE_LOCALE} est admise"))
        }
        Some(_) => {
            // Hôte d'un schéma non spécial (`postgres://`) : chaîne opaque, lue ici comme adresse.
            let hote = u
                .host_str()
                .unwrap_or_default()
                .trim_start_matches('[')
                .trim_end_matches(']');
            let locale = hote == "localhost"
                || hote
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback());
            if locale {
                Ok(())
            } else {
                Err(format!(
                    "LIBRE_PAIE_DB_TLS={TLS_DESACTIVE_BOUCLE_LOCALE} n'est admis que vers la boucle locale"
                ))
            }
        }
    }
}

/// URL de connexion : un secret (mot de passe), jamais affiché.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct UrlSecrete(String);

impl UrlSecrete {
    /// La valeur, pour l'ouverture de la connexion seulement.
    pub(crate) fn exposer(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for UrlSecrete {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UrlSecrete(<masquée>)")
    }
}

/// Configuration du stockage PostgreSQL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConfigPostgres {
    /// URL du rôle `lp_execution`.
    pub(crate) url: UrlSecrete,
    /// Fichier de la KEK.
    pub(crate) kek: PathBuf,
    /// Schéma des tables.
    pub(crate) schema: NomSchema,
    /// Taille du pool.
    pub(crate) connexions: u32,
}

/// Dépôt choisi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ConfigDepot {
    /// Démonstration en mémoire (données fictives du binaire).
    Memoire,
    /// Stockage PostgreSQL.
    Postgresql(ConfigPostgres),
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
            if !(url.starts_with("postgres://") || url.starts_with("postgresql://")) {
                return Err(
                    "URL de base de données : schéma postgres:// ou postgresql:// attendu"
                        .to_owned(),
                );
            }
            verifier_tls(&url, posee("LIBRE_PAIE_DB_TLS").as_deref())?;
            let kek = posee("LIBRE_PAIE_KEK_FILE")
                .ok_or("LIBRE_PAIE_DEPOT=postgresql exige LIBRE_PAIE_KEK_FILE")?;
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
            Ok(ConfigDepot::Postgresql(ConfigPostgres {
                url: UrlSecrete(url),
                kek: PathBuf::from(kek),
                schema,
                connexions,
            }))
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
        assert_eq!(config(&[]).unwrap(), ConfigDepot::Memoire);
        assert_eq!(
            config(&[("LIBRE_PAIE_DEPOT", "memoire")]).unwrap(),
            ConfigDepot::Memoire
        );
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
        ])
        .unwrap();
        let ConfigDepot::Postgresql(p) = ok else {
            panic!("postgresql attendu")
        };
        assert_eq!(p.url.exposer(), URL);
        assert_eq!(p.schema, NomSchema::paie());
        assert_eq!(p.connexions, 8);
        let fichier = config(&[
            ("LIBRE_PAIE_DEPOT", "postgresql"),
            ("LIBRE_PAIE_DATABASE_URL_FILE", "/secrets/url"),
            ("LIBRE_PAIE_KEK_FILE", "/k"),
        ])
        .unwrap();
        let ConfigDepot::Postgresql(f) = fichier else {
            panic!("postgresql attendu")
        };
        assert_eq!(f.url.exposer(), URL, "saut de ligne final retiré");
        for incomplet in [
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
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
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL", "mysql://x"),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL", URL),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
                ("LIBRE_PAIE_SCHEMA", "Paie; DROP"),
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL", URL),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
                ("LIBRE_PAIE_DB_CONNEXIONS", "0"),
            ],
            vec![
                ("LIBRE_PAIE_DEPOT", "postgresql"),
                ("LIBRE_PAIE_DATABASE_URL_FILE", "/absent"),
                ("LIBRE_PAIE_KEK_FILE", "/k"),
            ],
        ] {
            let e = config(&incomplet).unwrap_err();
            assert!(!e.contains("secret-de-test"), "l'URL ne fuit pas : {e}");
        }
    }

    /// TLS exigé ; l'exception nommée n'ouvre que la boucle locale (contrôle positif inclus).
    #[test]
    fn tls_exige_sauf_boucle_locale_nommee() {
        let base = |url: &str, tls: Option<&str>| {
            let mut v = vec![
                ("LIBRE_PAIE_DEPOT", "postgresql".to_owned()),
                ("LIBRE_PAIE_DATABASE_URL", url.to_owned()),
                ("LIBRE_PAIE_KEK_FILE", "/k".to_owned()),
            ];
            if let Some(t) = tls {
                v.push(("LIBRE_PAIE_DB_TLS", t.to_owned()));
            }
            let v: Vec<(&str, &str)> = v.iter().map(|(k, x)| (*k, x.as_str())).collect();
            config(&v)
        };
        let hors = "postgres://u:secret-de-test@base.exemple.invalid/b";
        let local = "postgres://u:secret-de-test@127.0.0.1:5432/b";
        for mode in ["verify-full", "verify-ca", "require"] {
            assert!(
                base(&format!("{hors}?sslmode={mode}"), None).is_ok(),
                "{mode}"
            );
        }
        for url in [
            hors.to_owned(),
            format!("{hors}?sslmode=disable"),
            format!("{hors}?sslmode=prefer"),
            format!("{hors}?sslmode=allow"),
            format!("{hors}?sslmode=require&sslmode=disable"),
            local.to_owned(),
        ] {
            let e = base(&url, None).unwrap_err();
            assert!(e.contains("TLS exigé"), "{url} : {e}");
            assert!(!e.contains("secret-de-test"));
        }
        // Exception nommée : boucle locale seulement, et sous ce nom seulement.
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
        assert!(base(hors, Some("desactive_boucle_locale")).is_err());
        assert!(
            base(
                "postgres://u:p@127.0.0.2.exemple.invalid/b",
                Some("desactive_boucle_locale")
            )
            .is_err()
        );
        assert!(base(local, Some("oui")).is_err());
    }

    #[test]
    fn url_jamais_affichee() {
        let c = config(&[
            ("LIBRE_PAIE_DEPOT", "postgresql"),
            ("LIBRE_PAIE_DATABASE_URL", URL),
            ("LIBRE_PAIE_KEK_FILE", "/k"),
        ])
        .unwrap();
        assert!(!format!("{c:?}").contains("secret-de-test"));
    }
}
