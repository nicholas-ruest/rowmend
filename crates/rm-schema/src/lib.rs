//! Schema alignment: renames and comparison normalization declared by the user.
//!
//! Language, one statement per line:
//! `rename <export column> -> <canonical>`, `casefold <column>`, `trim <column>`, `ignore <column>`.
#![forbid(unsafe_code)]

use rm_value::{Table, Value};
use serde::{Deserialize, Serialize};

/// Why a mapping or alignment was refused.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SchemaError {
    /// Unknown statement.
    #[error("mapping line {0} is not understood")]
    Line(usize),
    /// Renaming produced a repeated column.
    #[error("renaming makes column {0:?} appear twice")]
    Collision(String),
}

/// Columns were renamed or dropped as declared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColumnsAligned {
    /// Renamed columns.
    pub renamed: usize,
    /// Ignored columns.
    pub ignored: usize,
}

/// Parsed alignment rules.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mapping {
    renames: Vec<(String, String)>,
    casefold: Vec<String>,
    trim: Vec<String>,
    ignore: Vec<String>,
}

impl Mapping {
    /// Parses the mapping text; `#` starts a comment.
    pub fn parse(text: &str) -> Result<Mapping, SchemaError> {
        let mut m = Mapping::default();
        for (i, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let (verb, rest) = line.split_once(' ').ok_or(SchemaError::Line(i + 1))?;
            let rest = rest.trim().to_owned();
            match verb {
                "casefold" => m.casefold.push(rest),
                "trim" => m.trim.push(rest),
                "ignore" => m.ignore.push(rest),
                "rename" => {
                    let (a, b) = rest.split_once("->").ok_or(SchemaError::Line(i + 1))?;
                    m.renames.push((a.trim().to_owned(), b.trim().to_owned()));
                }
                _ => return Err(SchemaError::Line(i + 1)),
            }
        }
        Ok(m)
    }

    /// Applies renames and ignores to one export.
    pub fn apply(&self, t: &Table) -> Result<Table, SchemaError> {
        let names: Vec<String> = t
            .columns
            .iter()
            .map(|c| {
                self.renames
                    .iter()
                    .find(|r| &r.0 == c)
                    .map_or_else(|| c.clone(), |r| r.1.clone())
            })
            .collect();
        let keep: Vec<usize> = (0..names.len())
            .filter(|&i| !self.ignore.contains(&names[i]))
            .collect();
        let columns: Vec<String> = keep.iter().map(|&i| names[i].clone()).collect();
        for (i, c) in columns.iter().enumerate() {
            if columns[..i].contains(c) {
                return Err(SchemaError::Collision(c.clone()));
            }
        }
        let rows = t
            .rows
            .iter()
            .map(|r| keep.iter().map(|&i| r[i].clone()).collect())
            .collect();
        Ok(Table { columns, rows })
    }

    /// Domain event: what alignment did to one export.
    pub fn aligned(&self, before: &Table, after: &Table) -> ColumnsAligned {
        let renamed = before
            .columns
            .iter()
            .filter(|c| self.renames.iter().any(|r| &&r.0 == c))
            .count();
        ColumnsAligned {
            renamed,
            ignored: before.columns.len() - after.columns.len(),
        }
    }

    /// Whether two values are the same after the declared normalization.
    pub fn same(&self, column: &str, a: &Value, b: &Value) -> bool {
        let norm = |v: &Value| match v {
            Value::Text(s) => {
                let mut s = s.clone();
                if self.trim.iter().any(|c| c == column) {
                    s = s.trim().to_owned();
                }
                if self.casefold.iter().any(|c| c == column) {
                    s = s.to_lowercase();
                }
                Value::Text(s)
            }
            other => other.clone(),
        };
        norm(a) == norm(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renames_and_normalizes() {
        let m = Mapping::parse("rename Email -> email\ncasefold email # ci\ntrim email").unwrap();
        let t = Table {
            columns: vec!["Email".into()],
            rows: vec![],
        };
        assert_eq!(m.apply(&t).unwrap().columns, ["email"]);
        assert_eq!(
            m.aligned(&t, &m.apply(&t).unwrap()),
            ColumnsAligned {
                renamed: 1,
                ignored: 0
            }
        );
        assert!(m.same(
            "email",
            &Value::Text("A@x ".into()),
            &Value::Text("a@x".into())
        ));
    }
    #[test]
    fn collisions_and_unknown_verbs_fail() {
        assert_eq!(Mapping::parse("frobnicate a"), Err(SchemaError::Line(1)));
        let m = Mapping::parse("rename a -> b").unwrap();
        let t = Table {
            columns: vec!["a".into(), "b".into()],
            rows: vec![],
        };
        assert_eq!(m.apply(&t), Err(SchemaError::Collision("b".into())));
    }
}
