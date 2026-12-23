//! Ligne de commande : analyse des arguments et sous-commandes.

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use paie_referentiel::time::Date;
use paie_referentiel::time::format_description::well_known::Iso8601;
use paie_referentiel::{Cle, ErreurChargement, Referentiel, SansSurcharges, Statut, instant_exact};

/// Chemin du référentiel quand la commande n'en reçoit pas.
const REFERENTIEL_PAR_DEFAUT: &str = "referentiel";

/// Adresse d'écoute du serveur quand la commande n'en reçoit pas (boucle locale).
const ADRESSE_PAR_DEFAUT: &str = "127.0.0.1:8080";

const USAGE: &str = "usage :\n  libre-paie serveur [--adresse hôte:port] [--referentiel chemin] [--hote hôte:port]... [--annuaire fichier.toml]\n  libre-paie stockage migrer\n  libre-paie stockage verifier-role\n  libre-paie stockage amorcer-demo --je-confirme-base-jetable [--referentiel chemin]\n  libre-paie referentiel verifier [chemin] [--statuts]\n  libre-paie referentiel resoudre <identifiant> --effet AAAA-MM-JJ --connu <instant RFC 3339> [--cle dimension=valeur]... [--racine chemin]\n";

/// Exécute la commande `args` (sans le nom du programme) ; écrit sur `sortie` et `erreur`.
pub(crate) fn execute(args: &[String], sortie: &mut dyn Write, erreur: &mut dyn Write) -> ExitCode {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let resultat = match args.as_slice() {
        [] => {
            writeln!(sortie, "libre-paie {}", env!("CARGO_PKG_VERSION")).map(|()| ExitCode::SUCCESS)
        }
        ["serveur", reste @ ..] => serveur(reste, &|v| std::env::var(v).ok(), erreur),
        ["referentiel", "verifier", reste @ ..] => verifier(reste, sortie, erreur),
        ["stockage", "migrer"] => stockage_migrer(&|v| std::env::var(v).ok(), sortie, erreur),
        ["stockage", "amorcer-demo", reste @ ..] => stockage_amorcer(reste, sortie, erreur),
        ["stockage", "verifier-role"] => {
            stockage_verifier_role(&|v| std::env::var(v).ok(), sortie, erreur)
        }
        ["referentiel", "resoudre", reste @ ..] => resoudre(reste, sortie, erreur),
        _ => writeln!(erreur, "commande inconnue.\n{USAGE}").map(|()| ExitCode::from(2)),
    };
    resultat.unwrap_or(ExitCode::FAILURE)
}

/// `serveur [--adresse hôte:port] [--referentiel chemin] [--hote hôte:port]... [--annuaire f]` :
/// sert l'interface jusqu'à Ctrl-C. L'OIDC se configure par l'environnement (`lire`). Code 2 si
/// l'usage est invalide, 1 si le démarrage échoue (OIDC partiel ou non validé, exposition refusée).
fn serveur(
    args: &[&str],
    lire: &dyn Fn(&str) -> Option<String>,
    erreur: &mut dyn Write,
) -> std::io::Result<ExitCode> {
    let (mut adresse, mut racine) = (ADRESSE_PAR_DEFAUT, REFERENTIEL_PAR_DEFAUT);
    let mut hotes = Vec::new();
    let mut annuaire = lire("LIBRE_PAIE_ANNUAIRE_FILE").map(std::path::PathBuf::from);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (*a, it.next()) {
            ("--adresse", Some(v)) => adresse = v,
            ("--referentiel", Some(v)) => racine = v,
            ("--hote", Some(v)) => hotes.push((*v).to_owned()),
            ("--annuaire", Some(v)) => annuaire = Some(std::path::PathBuf::from(v)),
            (autre, _) => {
                writeln!(erreur, "argument inattendu : {autre}\n{USAGE}")?;
                return Ok(ExitCode::from(2));
            }
        }
    }
    let Ok(adresse) = adresse.parse::<std::net::SocketAddr>() else {
        writeln!(erreur, "--adresse : hôte:port attendu, reçu {adresse:?}")?;
        return Ok(ExitCode::from(2));
    };
    let oidc = match crate::serveur::auth::config::lire_config(lire) {
        Ok(c) => c,
        Err(e) => {
            writeln!(erreur, "ERREUR {e}")?;
            return Ok(ExitCode::FAILURE);
        }
    };
    if let Err(e) = crate::serveur::garde::verifier_exposition(adresse, oidc.is_some()) {
        writeln!(erreur, "ERREUR {e}")?;
        return Ok(ExitCode::FAILURE);
    }
    let depot = match crate::serveur::config::lire_config(lire, &|p| std::fs::read_to_string(p)) {
        Ok(d) => d,
        Err(e) => {
            writeln!(erreur, "ERREUR {e}")?;
            return Ok(ExitCode::FAILURE);
        }
    };
    let mode = if oidc.is_some() {
        "authentification OIDC"
    } else {
        "démonstration locale sans connexion"
    };
    writeln!(
        erreur,
        "libre-paie : interface sur http://{adresse}/ ({mode})"
    )?;
    let lancement = crate::serveur::Lancement {
        adresse,
        referentiel: Path::new(racine).to_path_buf(),
        hotes,
        oidc,
        annuaire,
        depot,
    };
    match crate::serveur::lancer(lancement) {
        Ok(()) => Ok(ExitCode::SUCCESS),
        Err(e) => {
            writeln!(erreur, "ERREUR {e}")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

/// `referentiel verifier [chemin] [--statuts]` : code 0 si conforme, 1 sinon, 2 si usage invalide.
fn verifier(
    args: &[&str],
    sortie: &mut dyn Write,
    erreur: &mut dyn Write,
) -> std::io::Result<ExitCode> {
    let mut statuts = false;
    let mut chemin = None;
    for a in args {
        if *a == "--statuts" {
            statuts = true;
        } else if a.starts_with("--") || chemin.replace(*a).is_some() {
            writeln!(erreur, "argument inattendu : {a}\n{USAGE}")?;
            return Ok(ExitCode::from(2));
        }
    }
    let racine = Path::new(chemin.unwrap_or(REFERENTIEL_PAR_DEFAUT));
    match Referentiel::charge(racine) {
        Ok(r) => {
            let valeurs = r.statuts();
            if statuts {
                for (id, s) in &valeurs {
                    writeln!(sortie, "{id}\t{}", s.nom())?;
                }
            }
            let validees = valeurs.values().filter(|s| **s == Statut::Validee).count();
            writeln!(
                sortie,
                "Référentiel conforme : {} valeur(s), {validees} validée(s).",
                valeurs.len()
            )?;
            Ok(ExitCode::SUCCESS)
        }
        Err(ErreurChargement::Invalide { erreurs }) => {
            for m in &erreurs {
                writeln!(erreur, "ERREUR {m}")?;
            }
            writeln!(erreur, "{} erreur(s).", erreurs.len())?;
            Ok(ExitCode::FAILURE)
        }
        Err(e) => {
            writeln!(erreur, "ERREUR {e}")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

/// `referentiel resoudre` : lit un paramètre à une date d'effet et à un **instant exact** de
/// connaissance. Une date seule pour `--connu` est refusée (code 2).
fn resoudre(
    args: &[&str],
    sortie: &mut dyn Write,
    erreur: &mut dyn Write,
) -> std::io::Result<ExitCode> {
    let (mut identifiant, mut effet, mut connu, mut racine) = (None, None, None, None);
    let mut couples: Vec<(String, String)> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match *a {
            "--effet" => effet = suivant(&mut it),
            "--connu" => connu = suivant(&mut it),
            "--racine" => racine = suivant(&mut it),
            "--cle" => match suivant(&mut it).and_then(|c| c.split_once('=')) {
                Some((d, v)) => couples.push((d.to_owned(), v.to_owned())),
                None => return usage(erreur, "--cle attend dimension=valeur"),
            },
            autre if !autre.starts_with("--") && identifiant.is_none() => identifiant = Some(autre),
            autre => return usage(erreur, &format!("argument inattendu : {autre}")),
        }
    }
    let (Some(identifiant), Some(effet), Some(connu)) = (identifiant, effet, connu) else {
        return usage(erreur, "identifiant, --effet et --connu sont obligatoires");
    };
    let Ok(effet) = Date::parse(effet, &Iso8601::DEFAULT) else {
        return usage(
            erreur,
            &format!("--effet : date AAAA-MM-JJ attendue, reçu {effet:?}"),
        );
    };
    let connu = match instant_exact(connu) {
        Ok(c) => c,
        Err(e) => return usage(erreur, &format!("--connu : {e}")),
    };
    let r = match Referentiel::charge(Path::new(racine.unwrap_or(REFERENTIEL_PAR_DEFAUT))) {
        Ok(r) => r,
        Err(e) => {
            writeln!(erreur, "ERREUR {e}")?;
            return Ok(ExitCode::FAILURE);
        }
    };
    match r.resoudre(
        identifiant,
        &Cle::nouvelle(couples),
        effet,
        connu,
        &SansSurcharges,
    ) {
        Ok(v) => {
            writeln!(
                sortie,
                "{}\t{}\t{}\t{}\t{}",
                v.valeur.id,
                v.portee.nom(),
                v.statut().nom(),
                v.contenu().canonique(),
                v.valeur.source.reference
            )?;
            Ok(ExitCode::SUCCESS)
        }
        Err(e) => {
            writeln!(erreur, "ERREUR {e}")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

fn suivant<'a>(it: &mut std::slice::Iter<'_, &'a str>) -> Option<&'a str> {
    it.next().copied()
}

fn usage(erreur: &mut dyn Write, message: &str) -> std::io::Result<ExitCode> {
    writeln!(erreur, "{message}\n{USAGE}")?;
    Ok(ExitCode::from(2))
}

fn lire_url(
    lire: &dyn Fn(&str) -> Option<String>,
    variable: &str,
) -> Result<sqlx::postgres::PgConnectOptions, String> {
    let fichier = format!("{variable}_FILE");
    let url = match (
        lire(variable).filter(|v| !v.is_empty()),
        lire(&fichier).filter(|v| !v.is_empty()),
    ) {
        (Some(u), None) => u,
        (None, Some(f)) => std::fs::read_to_string(&f)
            .map_err(|e| format!("{fichier} illisible : {e}"))?
            .trim()
            .to_owned(),
        _ => {
            return Err(format!(
                "exactement une des variables {variable} et {fichier} est exigée"
            ));
        }
    };
    crate::serveur::config::options_verifiees(
        &url,
        lire("LIBRE_PAIE_DB_TLS")
            .filter(|v| !v.is_empty())
            .as_deref(),
    )
    .map_err(|e| format!("{variable} : {e}"))
}

fn schema(lire: &dyn Fn(&str) -> Option<String>) -> Result<paie_stockage::NomSchema, String> {
    match lire("LIBRE_PAIE_SCHEMA").filter(|v| !v.is_empty()) {
        Some(s) => {
            paie_stockage::NomSchema::new(&s).map_err(|e| format!("LIBRE_PAIE_SCHEMA : {e}"))
        }
        None => Ok(paie_stockage::NomSchema::paie()),
    }
}

fn executer<T>(f: impl std::future::Future<Output = Result<T, String>>) -> Result<T, String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("runtime : {e}"))?
        .block_on(f)
}

/// `stockage migrer` : applique les migrations de `paie-stockage`, connecté en `lp_migrations`
/// (`LIBRE_PAIE_MIGRATIONS_DATABASE_URL` ou `…_FILE`), puis installe la clé de contexte lue dans
/// `LIBRE_PAIE_CLE_CONTEXTE_FILE` (ADR-0024 ; la même que celle du serveur). La clé est lue avant
/// toute connexion. Code 0 si la base est à jour, 1 sinon.
fn stockage_migrer(
    lire: &dyn Fn(&str) -> Option<String>,
    sortie: &mut dyn Write,
    erreur: &mut dyn Write,
) -> std::io::Result<ExitCode> {
    use sqlx::Connection as _;
    let resultat = (|| {
        let options = lire_url(lire, "LIBRE_PAIE_MIGRATIONS_DATABASE_URL")?;
        let schema = schema(lire)?;
        let chemin_cle = lire("LIBRE_PAIE_CLE_CONTEXTE_FILE")
            .filter(|c| !c.is_empty())
            .ok_or(
                "stockage migrer exige LIBRE_PAIE_CLE_CONTEXTE_FILE (clé de contexte, ADR-0024)",
            )?;
        let cle = paie_stockage::CleContexte::depuis_fichier(Path::new(&chemin_cle))
            .map_err(|e| format!("clé de contexte : {e}"))?;
        executer(async move {
            let mut c = sqlx::PgConnection::connect_with(&options)
                .await
                .map_err(|e| format!("connexion : {e}"))?;
            let v = paie_stockage::appliquer_migrations(&mut c, &schema)
                .await
                .map_err(|e| e.to_string())?;
            paie_stockage::installer_cle_contexte(&mut c, &schema, &cle)
                .await
                .map_err(|e| format!("clé de contexte : {e}"))?;
            c.close().await.map_err(|e| format!("connexion : {e}"))?;
            Ok((schema, v))
        })
    })();
    match resultat {
        Ok((schema, v)) if v.is_empty() => {
            writeln!(
                sortie,
                "Schéma {schema} à jour : aucune migration à appliquer."
            )?;
            Ok(ExitCode::SUCCESS)
        }
        Ok((schema, v)) => {
            let liste: Vec<String> = v.iter().map(ToString::to_string).collect();
            writeln!(
                sortie,
                "Schéma {schema} : migrations appliquées : {}.",
                liste.join(", ")
            )?;
            Ok(ExitCode::SUCCESS)
        }
        Err(e) => {
            writeln!(erreur, "ERREUR {e}")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

/// `stockage verifier-role` : vérifie le rôle d'exécution (liste blanche fermée, ADR-0016),
/// connecté avec la configuration du serveur (`LIBRE_PAIE_DATABASE_URL` ou `…_FILE`).
fn stockage_verifier_role(
    lire: &dyn Fn(&str) -> Option<String>,
    sortie: &mut dyn Write,
    erreur: &mut dyn Write,
) -> std::io::Result<ExitCode> {
    use sqlx::Connection as _;
    let resultat = (|| {
        let options = lire_url(lire, "LIBRE_PAIE_DATABASE_URL")?;
        let schema = schema(lire)?;
        executer(async move {
            let mut c = sqlx::PgConnection::connect_with(
                &options.options([("search_path", schema.search_path())]),
            )
            .await
            .map_err(|e| format!("connexion : {e}"))?;
            paie_stockage::verifier_role_execution(&mut c, &schema)
                .await
                .map_err(|e| e.to_string())?;
            c.close().await.map_err(|e| format!("connexion : {e}"))?;
            Ok(schema)
        })
    })();
    match resultat {
        Ok(schema) => {
            writeln!(
                sortie,
                "Rôle d'exécution conforme à sa liste blanche (schéma {schema})."
            )?;
            Ok(ExitCode::SUCCESS)
        }
        Err(e) => {
            writeln!(erreur, "ERREUR {e}")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

/// Drapeau obligatoire de `stockage amorcer-demo` : l'opérateur confirme que la base est jetable.
const DRAPEAU_BASE_JETABLE: &str = "--je-confirme-base-jetable";

/// Gardes de `stockage amorcer-demo`, vérifiées **avant** toute connexion et toute lecture de la
/// KEK : drapeau explicite, exception TLS nommée de la boucle locale (qui impose un hôte local,
/// contrôlé par la configuration sur les options effectives). Renvoie la racine du référentiel
/// et la configuration du dépôt.
fn gardes_amorcage<'a>(
    args: &[&'a str],
    lire: &dyn Fn(&str) -> Option<String>,
    lire_fichier: &dyn Fn(&Path) -> std::io::Result<String>,
) -> Result<(&'a str, crate::serveur::config::ConfigDepot), String> {
    let mut racine = REFERENTIEL_PAR_DEFAUT;
    let mut confirme = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match *a {
            DRAPEAU_BASE_JETABLE => confirme = true,
            "--referentiel" => {
                racine = it
                    .next()
                    .copied()
                    .ok_or("amorcer-demo : --referentiel attend un chemin")?;
            }
            autre => return Err(format!("amorcer-demo : argument inattendu {autre}")),
        }
    }
    if !confirme {
        return Err(format!(
            "amorcer-demo écrit des dossiers fictifs : réservé à une base jetable de démonstration ; ajoutez {DRAPEAU_BASE_JETABLE} pour le confirmer"
        ));
    }
    if lire("LIBRE_PAIE_DB_TLS").as_deref()
        != Some(crate::serveur::config::TLS_DESACTIVE_BOUCLE_LOCALE)
    {
        return Err(format!(
            "amorcer-demo n'écrit que dans la base jetable de la boucle locale : LIBRE_PAIE_DB_TLS={} exigé (hôte de la boucle locale seulement)",
            crate::serveur::config::TLS_DESACTIVE_BOUCLE_LOCALE
        ));
    }
    let depot = crate::serveur::config::lire_config(lire, lire_fichier)?;
    Ok((racine, depot))
}

/// `stockage amorcer-demo --je-confirme-base-jetable [--referentiel chemin]` : recrée la
/// démonstration dans la base jetable de la boucle locale (`just demo-pg`). Refus, avant toute
/// connexion, sans le drapeau ou hors de la boucle locale ; refus si le cabinet de démonstration a
/// déjà des dossiers. Code 0 si fait, 1 sinon.
fn stockage_amorcer(
    args: &[&str],
    sortie: &mut dyn Write,
    erreur: &mut dyn Write,
) -> std::io::Result<ExitCode> {
    let (racine, depot) = match gardes_amorcage(args, &|v| std::env::var(v).ok(), &|p| {
        std::fs::read_to_string(p)
    }) {
        Ok(v) => v,
        Err(e) => {
            writeln!(erreur, "ERREUR {e}")?;
            return Ok(ExitCode::FAILURE);
        }
    };
    match crate::serveur::amorcer_demonstration(depot, Path::new(racine)) {
        Ok(n) => {
            writeln!(sortie, "Démonstration amorcée : {n} dossier(s) fictif(s).")?;
            Ok(ExitCode::SUCCESS)
        }
        Err(e) => {
            writeln!(erreur, "ERREUR {e}")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const LOCALE: &str = "postgres://u:p@127.0.0.1:5432/b?sslmode=disable";
    const DISTANTE: &str = "postgres://u:p@base.exemple.invalid/b?sslmode=verify-full";

    fn gardes(args: &[&str], url: &str, tls: Option<&str>) -> Result<String, String> {
        let mut vars = vec![
            ("LIBRE_PAIE_DEPOT", "postgresql".to_owned()),
            ("LIBRE_PAIE_DATABASE_URL", url.to_owned()),
            ("LIBRE_PAIE_KEK_FILE", "/kek-jamais-lue".to_owned()),
            (
                "LIBRE_PAIE_CLE_CONTEXTE_FILE",
                "/cle-contexte-jamais-lue".to_owned(),
            ),
        ];
        if let Some(t) = tls {
            vars.push(("LIBRE_PAIE_DB_TLS", t.to_owned()));
        }
        gardes_amorcage(
            args,
            &|k| vars.iter().find(|(x, _)| *x == k).map(|(_, v)| v.clone()),
            &|_| panic!("aucun fichier lu par les gardes"),
        )
        .map(|(r, _)| r.to_owned())
    }

    /// A1 : chaque garde refuse seule, avant toute connexion (aucune KEK lue : le fichier
    /// n'existe pas) ; contrôle positif avec drapeau et boucle locale.
    #[test]
    fn amorcage_reserve_a_la_base_jetable_locale() {
        let tls = Some("desactive_boucle_locale");
        let ok = gardes(&[DRAPEAU_BASE_JETABLE], LOCALE, tls).unwrap();
        assert_eq!(ok, REFERENTIEL_PAR_DEFAUT);
        assert_eq!(
            gardes(&[DRAPEAU_BASE_JETABLE, "--referentiel", "r"], LOCALE, tls).unwrap(),
            "r"
        );
        // Sans le drapeau.
        let e = gardes(&[], LOCALE, tls).unwrap_err();
        assert!(e.contains(DRAPEAU_BASE_JETABLE), "{e}");
        // URL distante en verify-full : refusée (exception TLS absente).
        let e = gardes(&[DRAPEAU_BASE_JETABLE], DISTANTE, None).unwrap_err();
        assert!(e.contains("boucle locale"), "{e}");
        // URL distante avec l'exception : refusée par la configuration (hôte effectif).
        let e = gardes(&[DRAPEAU_BASE_JETABLE], DISTANTE, tls).unwrap_err();
        assert!(e.contains("boucle locale"), "{e}");
        let e = gardes(
            &[DRAPEAU_BASE_JETABLE],
            "postgres://u:p@localhost/b?host=base.exemple.invalid",
            tls,
        )
        .unwrap_err();
        assert!(e.contains("boucle locale"), "{e}");
        assert!(gardes(&[DRAPEAU_BASE_JETABLE, "--autre"], LOCALE, tls).is_err());
    }
}
