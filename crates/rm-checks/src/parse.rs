use crate::{Check, Filter, Kind, Op};
use rm_value::Value;

/// Why a check was refused.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum CheckError {
    /// Syntax not understood.
    #[error("check line {0} is not understood")]
    Syntax(usize),
    /// Unknown column.
    #[error("check line {0} names unknown column {1:?}")]
    Column(usize, String),
    /// Too many checks, or an unreasonable N.
    #[error("too many checks or N out of range")]
    Bounds,
}

fn tokens(line: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in line.chars() {
        if c == '"' {
            quoted = !quoted;
            cur.push('"');
        } else if c.is_whitespace() && !quoted {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    (!quoted).then_some(out)
}

fn literal(t: &str) -> Value {
    match t.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        Some(s) => Value::Text(s.to_owned()),
        None => Value::infer(t),
    }
}

/// Parses the check list against merged column names.
pub fn parse(text: &str, columns: &[String]) -> Result<Vec<Check>, CheckError> {
    let mut checks = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let n = i + 1;
        let bad = CheckError::Syntax(n);
        let t = tokens(line).ok_or(CheckError::Syntax(n))?;
        let col = |name: Option<&String>| -> Result<usize, CheckError> {
            let name = name.ok_or(CheckError::Syntax(n))?;
            columns
                .iter()
                .position(|c| c == name)
                .ok_or_else(|| CheckError::Column(n, name.clone()))
        };
        let (kind, mut at) = match t[0].as_str() {
            "count" => (Kind::Count, 1),
            "sum" => (Kind::Sum(col(t.get(1))?), 2),
            "max" => (Kind::Max(col(t.get(1))?), 2),
            "distinct" => (Kind::Distinct(col(t.get(1))?), 2),
            "top" => {
                let k: usize = t.get(1).and_then(|s| s.parse().ok()).ok_or(bad)?;
                if k == 0 || k > 50 {
                    return Err(CheckError::Bounds);
                }
                (Kind::Top(k, col(t.get(2))?), 3)
            }
            _ => return Err(bad),
        };
        let mut filters = Vec::new();
        let mut by = None;
        if t.get(at).map(String::as_str) == Some("where") {
            loop {
                let column = col(t.get(at + 1))?;
                let op = match t.get(at + 2).map(String::as_str) {
                    Some("=") => Op::Eq,
                    Some("!=") => Op::Ne,
                    Some(">") => Op::Gt,
                    Some(">=") => Op::Ge,
                    Some("<") => Op::Lt,
                    Some("<=") => Op::Le,
                    _ => return Err(CheckError::Syntax(n)),
                };
                let value = literal(t.get(at + 3).ok_or(CheckError::Syntax(n))?);
                filters.push(Filter { column, op, value });
                at += 4;
                if t.get(at).map(String::as_str) != Some("and") {
                    break;
                }
            }
        }
        if t.get(at).map(String::as_str) == Some("by") {
            if matches!(kind, Kind::Distinct(_) | Kind::Top(..)) {
                return Err(CheckError::Syntax(n));
            }
            by = Some(col(t.get(at + 1))?);
            at += 2;
        }
        if at != t.len() || filters.len() > 4 {
            return Err(CheckError::Syntax(n));
        }
        checks.push(Check {
            text: line.to_owned(),
            kind,
            filters,
            by,
        });
        if checks.len() > 16 {
            return Err(CheckError::Bounds);
        }
    }
    Ok(checks)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cols() -> Vec<String> {
        ["id", "status", "amount"].map(String::from).to_vec()
    }
    #[test]
    fn parses_full_grammar() {
        let c = parse(
            "# x\nsum amount where status = \"a b\" and amount > 2 by status\ntop 3 amount",
            &cols(),
        )
        .unwrap();
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].reads(), [1, 2]);
    }
    #[test]
    fn refuses_garbage() {
        assert_eq!(
            parse("sum nope", &cols()),
            Err(CheckError::Column(1, "nope".into()))
        );
        for s in [
            "drop table",
            "count where",
            "count extra",
            "distinct id by status",
            "count where id = \"x",
        ] {
            assert!(parse(s, &cols()).is_err(), "{s}");
        }
    }
}
