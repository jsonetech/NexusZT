//! Vocabulario normativo del I-D AAT [V]: exact, range, one_of, not_one_of,
//! contains, subset, wildcard, all, any. Tipo desconocido ⇒ DENY (fail-closed).
//! subsumes(p,c): SOUND (nunca acepta ampliación), conservadoramente INCOMPLETO
//! (puede rechazar atenuaciones válidas no decidibles estructuralmente) [D].
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value { Int(i64), Str(String) }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg { Scalar(Value), List(Vec<Value>) }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "constraint_type", rename_all = "snake_case")]
pub enum Constraint {
    All,
    Exact { value: Value },
    Range { min: Option<i64>, max: Option<i64> },
    OneOf { values: Vec<Value> },
    NotOneOf { values: Vec<Value> },
    Contains { needle: String },
    Subset { values: Vec<Value> },
    Wildcard { pattern: String },
    Any { of: Vec<Constraint> },
    #[serde(other)]
    Unknown, // cualquier constraint_type no reconocido cae aquí ⇒ DENY
}

pub fn allows(c: &Constraint, a: &Arg) -> bool {
    use Constraint::*;
    match (c, a) {
        (Unknown, _) => false,
        (All, _) => true,
        (Exact { value }, Arg::Scalar(v)) => value == v,
        (Range { min, max }, Arg::Scalar(Value::Int(i))) => {
            min.map_or(true, |m| *i >= m) && max.map_or(true, |m| *i <= m)
        }
        (OneOf { values }, Arg::Scalar(v)) => values.contains(v),
        (NotOneOf { values }, Arg::Scalar(v)) => !values.contains(v),
        (Contains { needle }, Arg::Scalar(Value::Str(s))) => s.contains(needle.as_str()),
        (Subset { values }, Arg::List(xs)) => xs.iter().all(|x| values.contains(x)),
        (Wildcard { pattern }, Arg::Scalar(Value::Str(s))) => glob_match(pattern, s),
        (Any { of }, _) => of.iter().any(|c| allows(c, a)),
        _ => false, // mismatch de tipo ⇒ denegación
    }
}

/// I4 del I-D: el derivado nunca autoriza más que el padre.
pub fn subsumes(p: &Constraint, c: &Constraint) -> bool {
    use Constraint::*;
    if matches!(p, Unknown) || matches!(c, Unknown) { return false; }
    if matches!(p, All) { return true; }
    match c {
        All | Unknown => false,
        Exact { value } => allows(p, &Arg::Scalar(value.clone())),
        OneOf { values } => {
            !values.is_empty() && values.iter().all(|v| allows(p, &Arg::Scalar(v.clone())))
        }
        Range { min, max } => match p {
            Range { min: pm, max: px } => ge_opt(*min, *pm) && le_opt(*max, *px),
            _ => false,
        },
        NotOneOf { values: cv } => match p {
            NotOneOf { values: pv } => pv.iter().all(|v| cv.contains(v)),
            _ => false,
        },
        Contains { needle: cn } => match p {
            Contains { needle: pn } => cn.contains(pn.as_str()),
            _ => false,
        },
        Subset { values: cv } => match p {
            Subset { values: pv } => cv.iter().all(|v| pv.contains(v)),
            _ => false,
        },
        Wildcard { pattern: cp } => match p {
            Wildcard { pattern: pp } => pp == "*" || pp == cp, // conservador [D]
            _ => false,
        },
        Any { of } => of.iter().all(|alt| subsumes(p, alt)),
    }
}

fn ge_opt(child: Option<i64>, parent: Option<i64>) -> bool {
    match (child, parent) { (_, None) => true, (Some(c), Some(p)) => c >= p, (None, Some(_)) => false }
}
fn le_opt(child: Option<i64>, parent: Option<i64>) -> bool {
    match (child, parent) { (_, None) => true, (Some(c), Some(p)) => c <= p, (None, Some(_)) => false }
}

/// Glob solo con '*' (sin '?'), backtracking iterativo O(n·m) peor caso, O(1) memoria.
pub fn glob_match(pat: &str, s: &str) -> bool {
    let (p, t) = (pat.as_bytes(), s.as_bytes());
    let (mut pi, mut ti, mut star, mut mark) = (0, 0, usize::MAX, 0);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == t[ti]) { pi += 1; ti += 1; }
        else if pi < p.len() && p[pi] == b'*' { star = pi; mark = ti; pi += 1; }
        else if star != usize::MAX { pi = star + 1; mark += 1; ti = mark; }
        else { return false; }
    }
    while pi < p.len() && p[pi] == b'*' { pi += 1; }
    pi == p.len()
}
