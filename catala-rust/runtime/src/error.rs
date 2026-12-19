//! Erreurs d'exécution Catala, avec leurs positions dans le source.

use snafu::Snafu;

use crate::position::SourcePosition;

/// Nature d'une erreur d'exécution Catala.
///
/// Les variantes reprennent une à une le type `error` du runtime OCaml de
/// référence (`runtimes/ocaml/catala_runtime.mli`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    /// Une assertion du programme n'est pas vérifiée.
    AssertionFailed,
    /// Aucune règle applicable ne définit la variable dans cette situation.
    NoValue,
    /// Plusieurs règles applicables définissent la même variable.
    Conflict,
    /// Division par zéro.
    DivisionByZero,
    /// Accès à un élément d'une liste vide.
    ListEmpty,
    /// Parcours simultané de listes de longueurs différentes.
    NotSameLength,
    /// Comparaison de valeurs incomparables (fonctions).
    UncomparableValues,
    /// Erreur de calcul sur les dates ou les durées.
    DateError(String),
    /// Le mot-clé « impossible » a été atteint.
    Impossible,
    /// Dépassement de capacité d'un entier machine (durée, date, rang dans
    /// une liste, exposant). Le runtime OCaml de référence lève alors une
    /// exception non rattrapée (`Z.Overflow`) ou calcule modulo 2⁶³ ; le
    /// runtime Rust renvoie cette erreur, avec sa position.
    Overflow,
}

impl ErrorKind {
    /// Nom de l'erreur, identique à `error_to_string` du runtime OCaml.
    pub fn name(&self) -> String {
        match self {
            ErrorKind::AssertionFailed => "AssertionFailed".to_owned(),
            ErrorKind::NoValue => "NoValue".to_owned(),
            ErrorKind::Conflict => "Conflict".to_owned(),
            ErrorKind::DivisionByZero => "DivisionByZero".to_owned(),
            ErrorKind::ListEmpty => "ListEmpty".to_owned(),
            ErrorKind::NotSameLength => "NotSameLength".to_owned(),
            ErrorKind::UncomparableValues => "UncomparableValues".to_owned(),
            ErrorKind::DateError(s) => format!("DateError({s:?})"),
            ErrorKind::Impossible => "Impossible".to_owned(),
            ErrorKind::Overflow => "Overflow".to_owned(),
        }
    }

    /// Message explicatif, identique à `error_message` du runtime OCaml.
    pub fn message(&self) -> String {
        match self {
            ErrorKind::AssertionFailed => "an assertion doesn't hold".to_owned(),
            ErrorKind::NoValue => {
                "no applicable rule to define this variable in this situation".to_owned()
            }
            ErrorKind::Conflict => {
                "conflict between multiple valid consequences for assigning the same variable"
                    .to_owned()
            }
            ErrorKind::DivisionByZero => {
                "a value is being used as denominator in a division and it computed to zero"
                    .to_owned()
            }
            ErrorKind::ListEmpty => "the list was empty".to_owned(),
            ErrorKind::NotSameLength => "traversing multiple lists of different lengths".to_owned(),
            ErrorKind::UncomparableValues => {
                "attempting to compare values with uncomparable types".to_owned()
            }
            ErrorKind::DateError(s) => s.clone(),
            ErrorKind::Impossible => "\"impossible\" computation reached".to_owned(),
            ErrorKind::Overflow => "integer overflow".to_owned(),
        }
    }
}

fn format_positions(positions: &[SourcePosition]) -> String {
    positions
        .iter()
        .map(|p| p.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn format_note(note: &Option<String>) -> String {
    match note {
        Some(n) => format!(". {n}"),
        None => String::new(),
    }
}

/// Erreur d'exécution Catala.
///
/// Elle porte les positions dans le source Catala de la règle fautive : le
/// code engendré ne panique jamais sur une erreur Catala, il la renvoie.
#[derive(Debug, Clone, PartialEq, Eq, Snafu)]
pub enum Error {
    /// Erreur levée pendant l'évaluation d'un programme Catala.
    #[snafu(display(
        "At {}: {}{}",
        format_positions(positions),
        kind.message(),
        format_note(note)
    ))]
    Runtime {
        /// Nature de l'erreur.
        kind: ErrorKind,
        /// Positions des règles en cause dans le source Catala.
        positions: Vec<SourcePosition>,
        /// Message complémentaire fourni par le programme.
        note: Option<String>,
    },
}

impl Error {
    /// Construit une erreur.
    pub fn new(kind: ErrorKind, positions: Vec<SourcePosition>, note: Option<String>) -> Self {
        Error::Runtime {
            kind,
            positions,
            note,
        }
    }

    /// Nature de l'erreur.
    pub fn kind(&self) -> &ErrorKind {
        match self {
            Error::Runtime { kind, .. } => kind,
        }
    }

    /// Positions des règles en cause.
    pub fn positions(&self) -> &[SourcePosition] {
        match self {
            Error::Runtime { positions, .. } => positions,
        }
    }
}

/// Résultat d'un calcul Catala.
pub type Result<T> = std::result::Result<T, Error>;

/// Raccourci pour construire une erreur à une position.
pub fn error<T>(kind: ErrorKind, pos: SourcePosition) -> Result<T> {
    Err(Error::new(kind, vec![pos], None))
}
