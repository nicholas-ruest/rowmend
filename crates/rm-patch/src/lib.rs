//! Materializes the migrated table and, for each source, the inverse patch back to it.
#![forbid(unsafe_code)]

use rm_merge::{Cell, Merged, Side};
use rm_value::Value;
use serde::{Deserialize, Serialize};

/// A cell the output took from a default because no one reviewed it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Defaulted {
    /// Row key.
    pub key: String,
    /// Column, or `None` for row existence.
    pub column: Option<String>,
    /// Value used.
    pub value: Value,
}

/// The migrated dataset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    /// Column names.
    pub columns: Vec<String>,
    /// `(key, cells)` for rows that exist.
    pub rows: Vec<(String, Vec<Value>)>,
    /// Every unreviewed conflict and what filled it.
    pub defaulted: Vec<Defaulted>,
}

/// One step that turns the output back into a source export.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Inverse {
    /// Restore one cell.
    Set {
        /// Row key.
        key: String,
        /// Column.
        column: String,
        /// Source value.
        value: Value,
    },
    /// The source did not contain this row.
    Remove {
        /// Row key.
        key: String,
    },
    /// The source had this row but the output dropped it.
    Insert {
        /// Row key.
        key: String,
        /// Source cells in output column order.
        cells: Vec<Value>,
    },
}

/// Applies the merge, filling undecided cells from `fallback`.
pub fn materialize(m: &Merged, fallback: Side) -> Output {
    let mut out = Output {
        columns: m.columns.clone(),
        rows: Vec::new(),
        defaulted: Vec::new(),
    };
    for r in &m.rows {
        let mut take = |column: Option<&String>, c: &Cell| {
            let v = c.prefer(fallback).clone();
            if matches!(c, Cell::Open(_)) {
                out.defaulted.push(Defaulted {
                    key: r.key.clone(),
                    column: column.cloned(),
                    value: v.clone(),
                });
            }
            v
        };
        let present = take(None, &r.presence);
        if present != Value::Bool(true) {
            continue;
        }
        let cells = m
            .columns
            .iter()
            .zip(&r.cells)
            .map(|(n, c)| take(Some(n), c))
            .collect();
        out.rows.push((r.key.clone(), cells));
    }
    out
}

/// Source rows in output column order, keyed.
pub type SourceRows = Vec<(String, Vec<Value>)>;

/// Steps that transform `output` back into `source`.
pub fn inverse(output: &Output, source: &SourceRows) -> Vec<Inverse> {
    let mut steps = Vec::new();
    for (key, cells) in &output.rows {
        match source.iter().find(|s| &s.0 == key) {
            None => steps.push(Inverse::Remove { key: key.clone() }),
            Some((_, original)) => {
                for ((column, now), was) in output.columns.iter().zip(cells).zip(original) {
                    if now != was {
                        steps.push(Inverse::Set {
                            key: key.clone(),
                            column: column.clone(),
                            value: was.clone(),
                        });
                    }
                }
            }
        }
    }
    for (key, cells) in source {
        if !output.rows.iter().any(|r| &r.0 == key) {
            steps.push(Inverse::Insert {
                key: key.clone(),
                cells: cells.clone(),
            });
        }
    }
    steps
}

/// Applies inverse steps; used to prove reversibility before export.
pub fn undo(output: &Output, steps: &[Inverse]) -> SourceRows {
    let mut rows = output.rows.clone();
    for s in steps {
        match s {
            Inverse::Set { key, column, value } => {
                if let (Some(r), Some(i)) = (
                    rows.iter_mut().find(|r| &r.0 == key),
                    output.columns.iter().position(|c| c == column),
                ) {
                    r.1[i] = value.clone();
                }
            }
            Inverse::Remove { key } => rows.retain(|r| &r.0 != key),
            Inverse::Insert { key, cells } => rows.push((key.clone(), cells.clone())),
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_merge::{Candidate, Row};
    #[test]
    fn inverse_restores_each_source_exactly() {
        let v = Value::infer;
        let c = |x: &str, s| Candidate {
            value: v(x),
            sides: vec![s],
        };
        let m = Merged {
            columns: vec!["n".into()],
            rows: vec![Row {
                key: "a".into(),
                presence: Cell::Settled(Value::Bool(true)),
                cells: vec![Cell::Open(vec![c("1", Side::Left), c("2", Side::Right)])],
            }],
        };
        let out = materialize(&m, Side::Right);
        assert_eq!(out.defaulted.len(), 1);
        for source in [
            vec![("a".to_owned(), vec![v("1")])],
            vec![("b".to_owned(), vec![v("9")])],
            vec![],
        ] {
            assert_eq!(undo(&out, &inverse(&out, &source)), source);
        }
    }
}
