//! Column profiles: what an export actually holds, before anyone compares it.
//!
//! A migration's type drift (a number column that gained `N/A`) makes every row conflict;
//! naming it at import is cheaper than reviewing it cell by cell. Also proposes key
//! columns, which must be present in every row and unique.
#![forbid(unsafe_code)]

use rm_value::{Table, Value};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fmt;

/// Summary of one column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Column {
    /// Name.
    pub name: String,
    /// Empty cells.
    pub blank: usize,
    /// Numeric cells.
    pub numbers: usize,
    /// Other non-empty cells.
    pub texts: usize,
    /// Distinct non-empty values.
    pub distinct: usize,
}

impl Column {
    /// Mostly numbers with a few exceptions.
    pub fn mixed(&self) -> bool {
        self.texts > 0 && self.numbers > self.texts
    }
}

/// Profiles every column.
pub fn profile(t: &Table) -> Vec<Column> {
    t.columns
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let mut c = Column {
                name: name.clone(),
                blank: 0,
                numbers: 0,
                texts: 0,
                distinct: 0,
            };
            let mut seen = BTreeSet::new();
            for row in &t.rows {
                match &row[i] {
                    Value::Null => c.blank += 1,
                    v => {
                        match v {
                            Value::Num(_) => c.numbers += 1,
                            _ => c.texts += 1,
                        }
                        seen.insert(v.render());
                    }
                }
            }
            c.distinct = seen.len();
            c
        })
        .collect()
}

/// Columns usable as a row key in every table, those named like identifiers first.
pub fn key_candidates(tables: &[&Table]) -> Vec<String> {
    let usable = |t: &&Table, name: &str| {
        profile(t)
            .iter()
            .any(|c| c.name == name && c.blank == 0 && c.distinct == t.rows.len())
    };
    let Some(first) = tables.first() else {
        return Vec::new();
    };
    let mut names: Vec<String> = first
        .columns
        .iter()
        .filter(|n| tables.iter().all(|t| usable(t, n)))
        .cloned()
        .collect();
    names.sort_by_key(|n| {
        let n = n.to_lowercase();
        !(n.ends_with("id") || n == "account" || n == "key" || n == "code")
    });
    names
}

/// Domain events of profiling: something about the exports that will distort review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileEvent {
    /// A mostly numeric column also holds text.
    MixedTypes {
        /// `legacy` or `new`.
        side: &'static str,
        /// Column.
        column: String,
        /// Text cells.
        texts: usize,
    },
    /// Numbers on one side, text on the other.
    TypeDrift {
        /// Column.
        column: String,
    },
    /// A column only one export has.
    OneSided {
        /// The export that has it.
        side: &'static str,
        /// Column.
        column: String,
    },
    /// Columns that could identify rows in every export.
    KeyCandidates {
        /// Identifier-like names first.
        columns: Vec<String>,
    },
}

impl fmt::Display for ProfileEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProfileEvent::MixedTypes {
                side,
                column,
                texts,
            } => write!(
                f,
                "{column} is mostly numbers but {texts} {side} cells are text"
            ),
            ProfileEvent::TypeDrift { column } => {
                write!(f, "{column} is numeric in legacy and text in new")
            }
            ProfileEvent::OneSided { side, column } => {
                write!(f, "{column} exists only in the {side} export")
            }
            ProfileEvent::KeyCandidates { columns } => {
                write!(f, "Unique in every export: {}", columns.join(", "))
            }
        }
    }
}

/// The profiles of both sides of one cutover.
#[derive(Clone, Debug)]
pub struct Profile {
    legacy: Vec<Column>,
    new: Vec<Column>,
    keys: Vec<String>,
}

impl Profile {
    /// Profiles the aligned exports and, if present, the snapshot.
    pub fn of(left: &Table, right: &Table, base: Option<&Table>) -> Profile {
        let mut tables = vec![left, right];
        tables.extend(base);
        Profile {
            legacy: profile(left),
            new: profile(right),
            keys: key_candidates(&tables),
        }
    }

    /// Everything worth telling the reviewer before they decide anything.
    pub fn events(&self) -> Vec<ProfileEvent> {
        let mut out = Vec::new();
        for (side, columns) in [("legacy", &self.legacy), ("new", &self.new)] {
            for c in columns.iter().filter(|c| c.mixed()) {
                out.push(ProfileEvent::MixedTypes {
                    side,
                    column: c.name.clone(),
                    texts: c.texts,
                });
            }
        }
        let find = |set: &[Column], name: &str| set.iter().find(|b| b.name == name).cloned();
        for a in &self.legacy {
            match find(&self.new, &a.name) {
                None => out.push(ProfileEvent::OneSided {
                    side: "legacy",
                    column: a.name.clone(),
                }),
                Some(b) if a.numbers > 0 && a.texts == 0 && b.texts > 0 && b.numbers == 0 => {
                    out.push(ProfileEvent::TypeDrift {
                        column: a.name.clone(),
                    });
                }
                Some(_) => {}
            }
        }
        for b in &self.new {
            if find(&self.legacy, &b.name).is_none() {
                out.push(ProfileEvent::OneSided {
                    side: "new",
                    column: b.name.clone(),
                });
            }
        }
        if !self.keys.is_empty() {
            out.push(ProfileEvent::KeyCandidates {
                columns: self.keys.clone(),
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(columns: &[&str], rows: &[&[&str]]) -> Table {
        Table {
            columns: columns.iter().map(|c| (*c).to_owned()).collect(),
            rows: rows
                .iter()
                .map(|r| r.iter().map(|v| Value::infer(v)).collect())
                .collect(),
        }
    }

    #[test]
    fn type_drift_and_missing_columns_are_named() {
        let l = table(
            &["id", "seats", "old"],
            &[&["a", "1", "x"], &["b", "2", "x"], &["c", "N/A", "x"]],
        );
        let r = table(&["id", "seats"], &[&["a", "one"]]);
        let w: Vec<String> = Profile::of(&l, &r, None)
            .events()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert!(w.iter().any(|x| x.starts_with("seats is mostly numbers")));
        assert!(w
            .iter()
            .any(|x| x == "old exists only in the legacy export"));
    }

    #[test]
    fn keys_must_be_unique_and_filled_everywhere() {
        let a = table(
            &["name", "user_id", "plan"],
            &[&["x", "1", "p"], &["y", "2", "p"]],
        );
        let b = table(&["name", "user_id"], &[&["x", "1"], &["x", "2"]]);
        assert_eq!(key_candidates(&[&a, &b]), ["user_id"]);
        assert_eq!(key_candidates(&[&a]), ["user_id", "name"]);
    }
}
