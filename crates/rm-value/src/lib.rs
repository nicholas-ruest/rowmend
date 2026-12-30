//! Typed cells and bounded tables shared by every context.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::fmt;

/// Largest accepted number of data rows per export.
pub const MAX_ROWS: usize = 5_000;
/// Largest accepted number of columns per export.
pub const MAX_COLS: usize = 48;
/// Largest accepted cell length in bytes.
pub const MAX_CELL: usize = 1_024;
/// Largest accepted export size in bytes.
pub const MAX_BYTES: usize = 2_000_000;

const SCALE: i128 = 10_000;

/// A fixed-point decimal with four fractional digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Dec(pub i64);

impl Dec {
    /// Parses a decimal; refuses anything that would be rounded or truncated.
    pub fn parse(s: &str) -> Option<Dec> {
        let (neg, body) = match s.strip_prefix('-') {
            Some(b) => (true, b),
            None => (false, s),
        };
        let (int, frac) = body.split_once('.').unwrap_or((body, ""));
        let digits = |x: &str| x.bytes().all(|b| b.is_ascii_digit());
        if int.is_empty() || int.len() > 13 || !digits(int) || !digits(frac) || frac.len() > 4 {
            return None;
        }
        if body.ends_with('.') || (int.len() > 1 && int.starts_with('0')) {
            return None;
        }
        let whole: i128 = int.parse().ok()?;
        let part: i128 = format!("{frac:0<4}").parse().ok()?;
        let v = whole * SCALE + part;
        i64::try_from(if neg { -v } else { v }).ok().map(Dec)
    }

    /// Builds a whole number.
    pub fn int(v: i64) -> Dec {
        Dec(v.saturating_mul(SCALE as i64))
    }
}

impl fmt::Display for Dec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = i128::from(self.0);
        let sign = if v < 0 { "-" } else { "" };
        let a = v.abs();
        if a % SCALE == 0 {
            write!(f, "{sign}{}", a / SCALE)
        } else {
            let frac = format!("{:04}", a % SCALE);
            write!(f, "{sign}{}.{}", a / SCALE, frac.trim_end_matches('0'))
        }
    }
}

/// One cell value.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Value {
    /// Missing or empty.
    Null,
    /// Boolean.
    Bool(bool),
    /// Fixed-point number.
    Num(Dec),
    /// Text, including identifiers with leading zeros.
    Text(String),
}

impl Value {
    /// Infers a type from untyped (CSV) text. A number is inferred only when it
    /// renders back to the identical text, so `1.10`, `-0` and `007` stay text.
    pub fn infer(s: &str) -> Value {
        match s {
            "" => Value::Null,
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            _ => match Dec::parse(s) {
                Some(d) if d.to_string() == s => Value::Num(d),
                _ => Value::Text(s.to_owned()),
            },
        }
    }

    /// Human and export rendering.
    pub fn render(&self) -> String {
        match self {
            Value::Null => String::new(),
            Value::Bool(b) => b.to_string(),
            Value::Num(d) => d.to_string(),
            Value::Text(t) => t.clone(),
        }
    }
}

/// Why a table was refused.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum TableError {
    /// Size bound exceeded.
    #[error("export exceeds the {0} limit")]
    TooLarge(&'static str),
    /// Header missing, blank or repeated.
    #[error("bad header: {0}")]
    Header(String),
    /// A row has the wrong width.
    #[error("row {0} does not match the header width")]
    Width(usize),
}

/// A validated rectangular export.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    /// Column names, unique and non-blank.
    pub columns: Vec<String>,
    /// Data rows, each as wide as the header.
    pub rows: Vec<Vec<Value>>,
}

impl Table {
    /// Validates bounds, header uniqueness and row width.
    pub fn new(columns: Vec<String>, rows: Vec<Vec<Value>>) -> Result<Table, TableError> {
        if columns.len() > MAX_COLS {
            return Err(TableError::TooLarge("column"));
        }
        if rows.len() > MAX_ROWS {
            return Err(TableError::TooLarge("row"));
        }
        if columns.is_empty() {
            return Err(TableError::Header("no columns".into()));
        }
        for (i, c) in columns.iter().enumerate() {
            if c.trim().is_empty() || c.len() > 64 || columns[..i].contains(c) {
                return Err(TableError::Header(format!(
                    "blank, long or repeated column {c:?}"
                )));
            }
        }
        for (i, r) in rows.iter().enumerate() {
            if r.len() != columns.len() {
                return Err(TableError::Width(i + 1));
            }
            if r.iter()
                .any(|v| matches!(v, Value::Text(t) if t.len() > MAX_CELL))
            {
                return Err(TableError::TooLarge("cell length"));
            }
        }
        Ok(Table { columns, rows })
    }

    /// Index of a column by exact name.
    pub fn col(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decimals_are_exact_or_text() {
        assert_eq!(Dec::parse("12.50").unwrap().to_string(), "12.5");
        assert_eq!(Dec::parse("-0.0001").unwrap().to_string(), "-0.0001");
        for exact in ["007", "1.10", "-0", "12.50"] {
            assert_eq!(Value::infer(exact).render(), exact);
            assert_eq!(Value::infer(exact), Value::Text(exact.into()));
        }
        assert_eq!(Value::infer("1.00001"), Value::Text("1.00001".into()));
    }
    #[test]
    fn ragged_and_duplicate_headers_are_refused() {
        assert!(Table::new(vec!["a".into(), "a".into()], vec![]).is_err());
        assert_eq!(
            Table::new(vec!["a".into()], vec![vec![]]),
            Err(TableError::Width(1))
        );
    }
}
