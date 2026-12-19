//! Exécution des champs d'application de test (`#[test]`) d'un module engendré.
//!
//! Le format de sortie reprend celui des autres backends de Catala, que
//! `clerk test` sait compter : une ligne `[RESULT] Scope X executed
//! successfully.` par test réussi.

use crate::error::Result;
use crate::value::{format_value, set_lang, Lang, Value};

/// Champ d'application de test.
pub struct TestScope {
    /// Nom Catala du champ d'application.
    pub name: &'static str,
    /// Exécution du test ; renvoie la valeur de sortie du champ d'application.
    pub run: fn() -> Result<Value>,
}

/// Exécute les tests demandés et renvoie le code de sortie du processus.
///
/// Arguments reconnus : des noms de champs d'application (tous si aucun),
/// `--test` pour ne pas afficher les résultats.
pub fn run_tests(lang: Lang, tests: &[TestScope], args: &[String]) -> i32 {
    set_lang(lang);
    let quiet = args.iter().any(|a| a == "--test");
    let wanted: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let mut code = 0;
    for t in tests {
        if !wanted.is_empty() && !wanted.iter().any(|w| w.as_str() == t.name) {
            continue;
        }
        match (t.run)() {
            Ok(v) => {
                eprintln!(
                    "\x1b[32m[RESULT]\x1b[m Scope {} executed successfully.",
                    t.name
                );
                if !quiet {
                    println!("{}", format_value(&v));
                }
            }
            Err(e) => {
                eprintln!("\x1b[1;31m[ERROR]\x1b[m Scope {}: {e}", t.name);
                code = 1;
            }
        }
    }
    code
}
