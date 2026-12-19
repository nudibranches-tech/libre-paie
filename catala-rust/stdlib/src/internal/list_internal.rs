//! Implémentation Rust du module externe `List_internal` de la bibliothèque
//! standard (référence : `runtime/ocaml/list_internal.ml` de Catala 1.3.2).

use catala_runtime::{integer_to_i64, Array, Error, ErrorKind, Integer, Result, SourcePosition};
use num_traits::{One, Zero};

// Les fonctions externes de la bibliothèque standard ne reçoivent pas de
// position source (leur signature est fixée par Catala) : leurs erreurs
// portent `SourcePosition::UNKNOWN`.

fn overflow(note: &str) -> Error {
    Error::new(
        ErrorKind::Overflow,
        vec![SourcePosition::UNKNOWN],
        Some(note.to_owned()),
    )
}

/// Entiers consécutifs de `start` inclus à `stop` exclu.
///
/// C'est le comportement de Catala 1.3.2 (`runtime/ocaml/list_internal.ml`
/// installé), même si la documentation de `List.sequence` annonce une borne
/// supérieure incluse ; les versions suivantes de Catala l'incluent.
pub fn sequence(start: Integer, stop: Integer) -> Result<Array<Integer>> {
    let mut v = Vec::new();
    if stop > start {
        let len = integer_to_i64(&(&stop - &start), SourcePosition::UNKNOWN)?;
        let len = usize::try_from(len).map_err(|_| overflow("list too long"))?;
        v.try_reserve_exact(len)
            .map_err(|_| overflow("list too long"))?;
    }
    let mut i = start;
    while i < stop {
        v.push(i.clone());
        i += Integer::one();
    }
    Ok(Array::new(v))
}

/// Rang (à partir de 1) converti en indice ; `None` s'il est inférieur à 1.
/// Un rang qui ne tient pas dans un entier machine est une erreur, comme
/// `Z.to_int` dans le runtime OCaml.
fn index(n: &Integer) -> Result<Option<usize>> {
    if n <= &Integer::zero() {
        return Ok(None);
    }
    let i = integer_to_i64(n, SourcePosition::UNKNOWN)?;
    Ok(usize::try_from(i - 1).ok())
}

/// Élément de rang `n` (à partir de 1), ou `None`.
pub fn nth_element<T: Clone>(arr: Array<T>, n: Integer) -> Result<Option<T>> {
    Ok(index(&n)?.and_then(|i| arr.get(i).cloned()))
}

/// Retire l'élément de rang `n` (à partir de 1) ; liste inchangée si le rang
/// est invalide.
pub fn remove_nth_element<T: Clone>(arr: Array<T>, n: Integer) -> Result<Array<T>> {
    match index(&n)? {
        Some(i) if i < arr.len() => {
            let v: Vec<T> = arr
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .map(|(_, x)| x.clone())
                .collect();
            Ok(Array::new(v))
        }
        _ => Ok(arr),
    }
}

/// Liste renversée.
pub fn reverse<T: Clone>(arr: Array<T>) -> Result<Array<T>> {
    Ok(Array::new(arr.iter().rev().cloned().collect()))
}
