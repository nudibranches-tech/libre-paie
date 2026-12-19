//! Runtime du code Rust engendré par le backend Catala → Rust.
//!
//! Sa sémantique reproduit celle du runtime OCaml de référence de Catala
//! (version 1.3.2) :
//!
//! - entiers de précision arbitraire et décimaux rationnels exacts ;
//! - montants en centimes, arrondis au plus proche, la moitié s'éloignant de
//!   zéro ;
//! - dates et durées de `dates_calc`, avec les mêmes règles d'arrondi des mois
//!   ambigus ;
//! - logique par défaut ([`handle_exceptions`]) : exception, conflit, valeur
//!   absente ;
//! - erreurs renvoyées en [`Result`], avec leur position dans le source.
//!
//! Le runtime ne panique jamais sur une erreur Catala. Les dépassements de
//! capacité des entiers machine (durées, dates, rangs dans une liste) sont
//! vérifiés et remontent en erreur [`ErrorKind::Overflow`] avec leur position.
//!
//! **Les valeurs ne sont pas `Send`** : tableaux et fonctions de première
//! classe reposent sur `Rc`. Un calcul Catala s'exécute donc entièrement dans
//! un seul fil. Pour paralléliser, on lance un calcul indépendant par fil, ou
//! par tâche bloquante, avec des entrées construites dans ce fil.
#![forbid(unsafe_code)]

mod dates;
mod error;
mod numbers;
mod ops;
mod position;
mod value;

pub mod test_harness;

pub use dates::{is_leap_year, Date, DateRounding, Duration};
pub use error::{error, Error, ErrorKind, Result};
pub use numbers::{
    decimal_of_integer, decimal_of_money, decimal_of_str, decimal_round, decimal_to_string,
    integer_of_decimal, integer_of_i64, integer_of_money, integer_of_str, integer_to_i64,
    money_of_cents_i64, money_of_cents_integer, money_of_cents_str, money_of_decimal, money_round,
    round, Decimal, Integer, Money,
};
pub use ops::*;
pub use position::SourcePosition;
pub use value::{
    array, compare, equal, format_value, set_lang, set_precision, Array, CatalaValue, Lang, Value,
};

/// Puits de trace : reçoit les valeurs de l'opérateur `debug_print`, que Catala émet avant
/// l'échec d'une assertion.
///
/// Le code engendré n'a **aucune E/S par défaut** : la fonction ordinaire d'un champ
/// d'application passe [`PuitsMuet`] ; pour voir les traces, l'appelant appelle la variante
/// `<fonction>__trace(…, &puits)` avec le puits de son choix. Il n'y a pas d'état global : le
/// puits est un argument, fixé à chaque appel.
pub trait PuitsTrace {
    /// Reçoit une valeur tracée.
    fn trace(&self, label: &str, valeur: &Value);
}

/// Puits qui ne fait rien : le défaut du code engendré.
#[derive(Debug, Clone, Copy, Default)]
pub struct PuitsMuet;

impl PuitsTrace for PuitsMuet {
    fn trace(&self, _label: &str, _valeur: &Value) {}
}

/// Puits qui écrit sur la sortie d'erreur, comme l'interpréteur Catala. À n'employer que pour le
/// débogage et le banc de test, jamais dans un calcul de paie.
#[derive(Debug, Clone, Copy, Default)]
pub struct PuitsSortieErreur;

impl PuitsTrace for PuitsSortieErreur {
    fn trace(&self, label: &str, valeur: &Value) {
        eprintln!("{label} = {}", format_value(valeur));
    }
}

/// Opérateur `debug_print` : transmet la valeur au puits, sans autre effet.
pub fn debug_print<T: CatalaValue>(puits: &dyn PuitsTrace, label: &str, v: &T) {
    puits.trace(label, &v.embed());
}
