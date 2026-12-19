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

const USAGE: &str = "usage :\n  libre-paie serveur [--adresse hôte:port] [--referentiel chemin] [--hote hôte:port]... [--annuaire fichier.toml]\n  libre-paie referentiel verifier [chemin] [--statuts]\n  libre-paie referentiel resoudre <identifiant> --effet AAAA-MM-JJ --connu <instant RFC 3339> [--cle dimension=valeur]... [--racine chemin]\n";

/// Exécute la commande `args` (sans le nom du programme) ; écrit sur `sortie` et `erreur`.
pub(crate) fn execute(args: &[String], sortie: &mut dyn Write, erreur: &mut dyn Write) -> ExitCode {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let resultat = match args.as_slice() {
        [] => {
            writeln!(sortie, "libre-paie {}", env!("CARGO_PKG_VERSION")).map(|()| ExitCode::SUCCESS)
        }
        ["serveur", reste @ ..] => serveur(reste, &|v| std::env::var(v).ok(), erreur),
        ["referentiel", "verifier", reste @ ..] => verifier(reste, sortie, erreur),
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
