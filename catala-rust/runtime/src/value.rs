//! Représentation dynamique des valeurs, égalité et comparaison structurelles,
//! et affichage.
//!
//! Le code engendré implémente [`CatalaValue`] pour chaque structure et
//! énumération en donnant seulement [`CatalaValue::embed`]. L'égalité et la
//! comparaison suivent `Value.equal` et `Value.compare` du runtime OCaml.

use std::cell::Cell;
use std::cmp::Ordering;
use std::fmt::Write as _;
use std::rc::Rc;

use num_bigint::BigInt;
use num_integer::Integer as _;
use num_traits::{Signed, ToPrimitive, Zero};

use crate::dates::{Date, Duration};
use crate::error::{Error, ErrorKind, Result};
use crate::numbers::{Decimal, Integer, Money};
use crate::position::SourcePosition;

/// Tableau Catala (liste immuable partagée).
pub type Array<T> = Rc<Vec<T>>;

/// Construit un tableau.
pub fn array<T>(v: Vec<T>) -> Array<T> {
    Rc::new(v)
}

/// Valeur Catala sous forme dynamique.
#[derive(Debug, Clone)]
pub enum Value {
    /// Unité.
    Unit,
    /// Booléen.
    Bool(bool),
    /// Entier.
    Integer(Integer),
    /// Montant.
    Money(Money),
    /// Décimal.
    Decimal(Decimal),
    /// Date.
    Date(Date),
    /// Durée.
    Duration(Duration),
    /// Position dans le source.
    Position(SourcePosition),
    /// Tableau.
    Array(Vec<Value>),
    /// N-uplet.
    Tuple(Vec<Value>),
    /// Structure : nom et champs dans l'ordre de déclaration.
    Struct {
        /// Nom de la structure.
        name: &'static str,
        /// Champs.
        fields: Vec<(&'static str, Value)>,
    },
    /// Énumération.
    Enum {
        /// Nom de l'énumération.
        name: &'static str,
        /// Rang du constructeur.
        index: usize,
        /// Nom du constructeur.
        constructor: &'static str,
        /// Contenu, absent pour un constructeur sans contenu.
        payload: Option<Box<Value>>,
    },
    /// Fonction (incomparable).
    Function,
}

/// Valeur manipulable par le code Catala engendré.
pub trait CatalaValue: Clone {
    /// Représentation dynamique de la valeur.
    fn embed(&self) -> Value;

    /// Égalité structurelle.
    fn catala_eq(&self, other: &Self, pos: SourcePosition) -> Result<bool> {
        equal(pos, &self.embed(), &other.embed())
    }

    /// Comparaison structurelle.
    fn catala_cmp(&self, other: &Self, pos: SourcePosition) -> Result<Ordering> {
        compare(pos, &self.embed(), &other.embed())
    }
}

fn uncomparable(pos: SourcePosition) -> Error {
    Error::new(ErrorKind::UncomparableValues, vec![pos], None)
}

/// Égalité structurelle de deux valeurs dynamiques.
pub fn equal(pos: SourcePosition, a: &Value, b: &Value) -> Result<bool> {
    use Value as V;
    Ok(match (a, b) {
        (V::Unit, V::Unit) => true,
        (V::Bool(x), V::Bool(y)) => x == y,
        (V::Integer(x), V::Integer(y)) => x == y,
        (V::Money(x), V::Money(y)) => x == y,
        (V::Decimal(x), V::Decimal(y)) => x == y,
        (V::Date(x), V::Date(y)) => x == y,
        (V::Duration(x), V::Duration(y)) => x.equal(y, pos)?,
        (V::Position(x), V::Position(y)) => x == y,
        (V::Array(x), V::Array(y)) | (V::Tuple(x), V::Tuple(y)) => {
            if x.len() != y.len() {
                return Ok(false);
            }
            for (u, v) in x.iter().zip(y.iter()) {
                if !equal(pos, u, v)? {
                    return Ok(false);
                }
            }
            true
        }
        (
            V::Struct {
                name: n1,
                fields: f1,
            },
            V::Struct {
                name: n2,
                fields: f2,
            },
        ) => {
            if n1 != n2 || f1.len() != f2.len() {
                return Ok(false);
            }
            for ((k1, v1), (k2, v2)) in f1.iter().zip(f2.iter()) {
                if k1 != k2 || !equal(pos, v1, v2)? {
                    return Ok(false);
                }
            }
            true
        }
        (
            V::Enum {
                name: n1,
                index: i1,
                payload: p1,
                ..
            },
            V::Enum {
                name: n2,
                index: i2,
                payload: p2,
                ..
            },
        ) => {
            if n1 != n2 || i1 != i2 {
                return Ok(false);
            }
            match (p1, p2) {
                (None, None) => true,
                (Some(x), Some(y)) => equal(pos, x, y)?,
                _ => false,
            }
        }
        (V::Function, V::Function) => return Err(uncomparable(pos)),
        _ => false,
    })
}

fn rank(v: &Value) -> u8 {
    match v {
        Value::Unit => 0,
        Value::Bool(_) => 1,
        Value::Integer(_) => 2,
        Value::Money(_) => 3,
        Value::Decimal(_) => 4,
        Value::Position(_) => 5,
        Value::Date(_) => 6,
        Value::Duration(_) => 7,
        Value::Array(_) => 8,
        Value::Tuple(_) => 9,
        Value::Struct { .. } => 10,
        Value::Enum { .. } => 11,
        Value::Function => 12,
    }
}

fn compare_lists(pos: SourcePosition, a: &[Value], b: &[Value]) -> Result<Ordering> {
    for (u, v) in a.iter().zip(b.iter()) {
        match compare(pos, u, v)? {
            Ordering::Equal => {}
            o => return Ok(o),
        }
    }
    Ok(a.len().cmp(&b.len()))
}

/// Comparaison structurelle de deux valeurs dynamiques.
pub fn compare(pos: SourcePosition, a: &Value, b: &Value) -> Result<Ordering> {
    use Value as V;
    Ok(match (a, b) {
        (V::Function, _) | (_, V::Function) => return Err(uncomparable(pos)),
        (V::Unit, V::Unit) => Ordering::Equal,
        (V::Bool(x), V::Bool(y)) => x.cmp(y),
        (V::Integer(x), V::Integer(y)) => x.cmp(y),
        (V::Money(x), V::Money(y)) => x.cmp(y),
        (V::Decimal(x), V::Decimal(y)) => x.cmp(y),
        (V::Date(x), V::Date(y)) => x.cmp(y),
        (V::Duration(x), V::Duration(y)) => x.compare(y, pos)?,
        (V::Position(x), V::Position(y)) => x.cmp(y),
        (V::Array(x), V::Array(y)) | (V::Tuple(x), V::Tuple(y)) => compare_lists(pos, x, y)?,
        (
            V::Struct {
                name: n1,
                fields: f1,
            },
            V::Struct {
                name: n2,
                fields: f2,
            },
        ) => match n1.cmp(n2) {
            Ordering::Equal => {
                let a: Vec<Value> = f1.iter().map(|(_, v)| v.clone()).collect();
                let b: Vec<Value> = f2.iter().map(|(_, v)| v.clone()).collect();
                compare_lists(pos, &a, &b)?
            }
            o => o,
        },
        (
            V::Enum {
                name: n1,
                index: i1,
                payload: p1,
                ..
            },
            V::Enum {
                name: n2,
                index: i2,
                payload: p2,
                ..
            },
        ) => match n1.cmp(n2) {
            Ordering::Equal => match i1.cmp(i2) {
                Ordering::Equal => match (p1, p2) {
                    (None, None) => Ordering::Equal,
                    (None, Some(_)) => Ordering::Less,
                    (Some(_), None) => Ordering::Greater,
                    (Some(x), Some(y)) => compare(pos, x, y)?,
                },
                o => o,
            },
            o => o,
        },
        _ => rank(a).cmp(&rank(b)),
    })
}

/// Langue d'affichage des valeurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    /// Anglais.
    En,
    /// Français.
    Fr,
    /// Polonais.
    Pl,
}

thread_local! {
    static LANG: Cell<Lang> = const { Cell::new(Lang::En) };
    static PRECISION: Cell<usize> = const { Cell::new(6) };
}

/// Choisit la langue d'affichage du fil d'exécution courant.
pub fn set_lang(l: Lang) {
    LANG.with(|c| c.set(l));
}

/// Choisit le nombre maximal de décimales affichées.
pub fn set_precision(n: usize) {
    PRECISION.with(|c| c.set(n));
}

fn lang() -> Lang {
    LANG.with(|c| c.get())
}

fn fmt_integer(out: &mut String, n: &BigInt) {
    let sep = match lang() {
        Lang::Fr => " ",
        Lang::En | Lang::Pl => ",",
    };
    if n.is_negative() {
        out.push('-');
    }
    let s = n.abs().to_string();
    let len = s.len();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push_str(sep);
        }
        out.push(c);
    }
}

fn decsep() -> &'static str {
    match lang() {
        Lang::Fr => ",",
        Lang::En | Lang::Pl => ".",
    }
}

fn fmt_money(out: &mut String, m: &Money) {
    let (units, cents) = m.0.abs().div_rem(&BigInt::from(100));
    if m.0.is_negative() {
        out.push('-');
    }
    if lang() == Lang::En {
        out.push('$');
    }
    fmt_integer(out, &units);
    out.push_str(decsep());
    let _ = write!(out, "{:02}", cents.to_u32().unwrap_or(0));
    match lang() {
        Lang::En => {}
        Lang::Fr => out.push_str(" €"),
        Lang::Pl => out.push_str(" PLN"),
    }
}

fn fmt_decimal(out: &mut String, r: &Decimal) {
    let den = r.denom().clone();
    let num = r.numer().abs();
    let (int_part, mut rem) = num.div_rem(&den);
    if r.is_negative() {
        out.push('-');
    }
    fmt_integer(out, &int_part);
    let bigsep = match lang() {
        Lang::Fr => " ",
        Lang::En | Lang::Pl => ",",
    };
    let max = PRECISION.with(|c| c.get());
    let ten = BigInt::from(10);
    let mut ndigit = 0usize;
    loop {
        let (n, r2) = (&rem * &ten).div_rem(&den);
        rem = r2;
        if ndigit % 3 == 0 {
            out.push_str(if ndigit == 0 { decsep() } else { bigsep });
        }
        let _ = write!(out, "{n}");
        if rem.is_zero() {
            break;
        }
        if ndigit + 1 >= max {
            out.push('…');
            break;
        }
        ndigit += 1;
    }
}

fn fmt_duration(out: &mut String, d: &Duration) {
    let splur = |n: i64, s: &str| {
        if n.unsigned_abs() > 1 {
            (n, format!("{s}s"))
        } else {
            (n, s.to_owned())
        }
    };
    let parts: Vec<(i64, String)> = match lang() {
        Lang::En => vec![
            splur(d.years, "year"),
            splur(d.months, "month"),
            splur(d.days, "day"),
        ],
        Lang::Fr => vec![
            splur(d.years, "an"),
            (d.months, "mois".to_owned()),
            splur(d.days, "jour"),
        ],
        Lang::Pl => vec![
            (d.years, "rok".to_owned()),
            (d.months, "miesiac".to_owned()),
            (d.days, "dzien".to_owned()),
        ],
    };
    let mut rest: &[(i64, String)] = &parts;
    while let [(0, _), tail @ ..] = rest {
        if tail.is_empty() {
            break;
        }
        rest = tail;
    }
    let kept: Vec<String> = match rest.split_first() {
        Some((first, tail)) => std::iter::once(first)
            .chain(tail.iter().filter(|(n, _)| *n != 0))
            .map(|(n, s)| format!("{n} {s}"))
            .collect(),
        None => Vec::new(),
    };
    out.push('[');
    out.push_str(&kept.join(", "));
    out.push(']');
}

fn fmt_value(out: &mut String, indent: usize, v: &Value) {
    let nl = |out: &mut String, n: usize| {
        out.push('\n');
        out.push_str(&" ".repeat(indent + n));
    };
    match v {
        Value::Unit => out.push_str("()"),
        Value::Bool(b) => out.push_str(match (lang(), b) {
            (Lang::En, true) => "true",
            (Lang::En, false) => "false",
            (Lang::Fr, true) => "vrai",
            (Lang::Fr, false) => "faux",
            (Lang::Pl, true) => "prawda",
            (Lang::Pl, false) => "falsz",
        }),
        Value::Integer(i) => fmt_integer(out, i),
        Value::Money(m) => fmt_money(out, m),
        Value::Decimal(d) => fmt_decimal(out, d),
        Value::Date(d) => {
            let _ = write!(out, "|{d}|");
        }
        Value::Duration(d) => fmt_duration(out, d),
        Value::Position(p) => {
            let _ = write!(
                out,
                "{}:{}.{}-{}-{}",
                p.filename, p.start_line, p.start_column, p.end_line, p.end_column
            );
        }
        Value::Enum {
            constructor,
            payload,
            ..
        } => match payload {
            None => out.push_str(constructor),
            Some(p) => {
                out.push_str(constructor);
                out.push_str(match lang() {
                    Lang::En => " content ",
                    Lang::Fr => " contenu ",
                    Lang::Pl => " typu ",
                });
                fmt_value(out, indent + 2, p);
            }
        },
        Value::Struct { name, fields } => {
            out.push_str(name);
            out.push_str(" {");
            for (k, v) in fields {
                nl(out, 2);
                out.push_str("-- ");
                out.push_str(k);
                out.push_str(": ");
                fmt_value(out, indent + 2, v);
            }
            if !fields.is_empty() {
                nl(out, 0);
            }
            out.push('}');
        }
        Value::Array(vs) => {
            out.push('[');
            for v in vs {
                nl(out, 2);
                fmt_value(out, indent + 2, v);
                out.push(';');
            }
            if !vs.is_empty() {
                nl(out, 0);
            }
            out.push(']');
        }
        Value::Tuple(vs) => {
            out.push('(');
            for (i, v) in vs.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                fmt_value(out, indent + 1, v);
            }
            out.push(')');
        }
        Value::Function => out.push_str("<function>"),
    }
}

/// Affiche une valeur comme `Value.format` du runtime OCaml.
pub fn format_value(v: &Value) -> String {
    let mut out = String::new();
    fmt_value(&mut out, 0, v);
    out
}

impl CatalaValue for () {
    fn embed(&self) -> Value {
        Value::Unit
    }
    fn catala_eq(&self, _: &Self, _: SourcePosition) -> Result<bool> {
        Ok(true)
    }
    fn catala_cmp(&self, _: &Self, _: SourcePosition) -> Result<Ordering> {
        Ok(Ordering::Equal)
    }
}

macro_rules! simple_value {
    ($t:ty, $c:ident) => {
        impl CatalaValue for $t {
            fn embed(&self) -> Value {
                Value::$c(self.clone())
            }
            fn catala_eq(&self, other: &Self, _: SourcePosition) -> Result<bool> {
                Ok(self == other)
            }
            fn catala_cmp(&self, other: &Self, _: SourcePosition) -> Result<Ordering> {
                Ok(self.cmp(other))
            }
        }
    };
}

simple_value!(bool, Bool);
simple_value!(Integer, Integer);
simple_value!(Money, Money);
simple_value!(Decimal, Decimal);
simple_value!(Date, Date);
simple_value!(SourcePosition, Position);

impl CatalaValue for Duration {
    fn embed(&self) -> Value {
        Value::Duration(*self)
    }
    fn catala_eq(&self, other: &Self, pos: SourcePosition) -> Result<bool> {
        self.equal(other, pos)
    }
    fn catala_cmp(&self, other: &Self, pos: SourcePosition) -> Result<Ordering> {
        self.compare(other, pos)
    }
}

impl<T: CatalaValue> CatalaValue for Option<T> {
    fn embed(&self) -> Value {
        match self {
            None => Value::Enum {
                name: "Optional",
                index: 0,
                constructor: "Absent",
                payload: None,
            },
            Some(x) => Value::Enum {
                name: "Optional",
                index: 1,
                constructor: "Present",
                payload: Some(Box::new(x.embed())),
            },
        }
    }
}

impl<T: CatalaValue> CatalaValue for Rc<Vec<T>> {
    fn embed(&self) -> Value {
        Value::Array(self.iter().map(|x| x.embed()).collect())
    }
}

macro_rules! tuple_value {
    ($($n:tt $t:ident),+) => {
        impl<$($t: CatalaValue),+> CatalaValue for ($($t,)+) {
            fn embed(&self) -> Value {
                Value::Tuple(vec![$(self.$n.embed()),+])
            }
        }
    };
}

tuple_value!(0 A);
tuple_value!(0 A, 1 B);
tuple_value!(0 A, 1 B, 2 C);
tuple_value!(0 A, 1 B, 2 C, 3 D);
tuple_value!(0 A, 1 B, 2 C, 3 D, 4 E);
tuple_value!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F);
tuple_value!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G);
tuple_value!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H);

macro_rules! fun_value {
    ($($t:ident),*) => {
        impl<$($t,)* R> CatalaValue for Rc<dyn Fn($($t),*) -> Result<R>> {
            fn embed(&self) -> Value {
                Value::Function
            }
        }
    };
}

fun_value!();
fun_value!(A);
fun_value!(A, B);
fun_value!(A, B, C);
fun_value!(A, B, C, D);
fun_value!(A, B, C, D, E);
fun_value!(A, B, C, D, E, F);
fun_value!(A, B, C, D, E, F, G);
fun_value!(A, B, C, D, E, F, G, H);
