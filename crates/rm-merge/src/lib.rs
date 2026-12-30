//! Three-way divergence: every cell is agreed, or has a finite candidate domain.
#![forbid(unsafe_code)]

use rm_identity::Indexed;
use rm_value::Value;
use serde::{Deserialize, Serialize};

/// Which export supplied a candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Side {
    /// Common ancestor export.
    Base,
    /// Legacy system export.
    Left,
    /// Target system export.
    Right,
}

/// One possible value of an open cell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    /// Proposed value.
    pub value: Value,
    /// Exports that hold it.
    pub sides: Vec<Side>,
}

/// A merged cell.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cell {
    /// Agreed, or auto-merged because only one side changed.
    Settled(Value),
    /// Conflicting; at least two distinct candidates.
    Open(Vec<Candidate>),
}

impl Cell {
    /// Candidate values (one for a settled cell).
    pub fn domain(&self) -> Vec<&Value> {
        match self {
            Cell::Settled(v) => vec![v],
            Cell::Open(c) => c.iter().map(|c| &c.value).collect(),
        }
    }

    /// The value from one side, falling back to the first candidate.
    pub fn prefer(&self, side: Side) -> &Value {
        match self {
            Cell::Settled(v) => v,
            Cell::Open(c) => {
                &c.iter()
                    .find(|c| c.sides.contains(&side))
                    .unwrap_or(&c[0])
                    .value
            }
        }
    }
}

/// A merged row. `presence` is a boolean cell: should the row exist at all?
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    /// Stable identity.
    pub key: String,
    /// Existence after migration.
    pub presence: Cell,
    /// One cell per merged column.
    pub cells: Vec<Cell>,
}

/// A merge finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DivergenceFound {
    /// Distinct keys.
    pub records: usize,
    /// Cells needing a choice.
    pub conflicts: usize,
    /// Rows removed because one side deleted them untouched.
    pub dropped: usize,
}

/// The merged, partially undecided dataset.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Merged {
    /// Canonical column order.
    pub columns: Vec<String>,
    /// Rows ordered by key.
    pub rows: Vec<Row>,
}

impl Merged {
    /// Domain event: what the merge settled alone and what it could not.
    pub fn diverged(&self) -> DivergenceFound {
        let orphaned = self
            .rows
            .iter()
            .filter(|r| r.presence.domain() == vec![&Value::Bool(false)])
            .count();
        DivergenceFound {
            records: self.rows.len(),
            conflicts: self.open_count(),
            dropped: orphaned,
        }
    }

    /// Count of undecided cells including row presence.
    pub fn open_count(&self) -> usize {
        let open = |c: &Cell| usize::from(matches!(c, Cell::Open(_)));
        self.rows
            .iter()
            .map(|r| open(&r.presence) + r.cells.iter().map(open).sum::<usize>())
            .sum()
    }
}

/// Column equality under the caller's normalization.
pub type Same<'a> = dyn Fn(&str, &Value, &Value) -> bool + 'a;

fn choose(
    base: Option<&Value>,
    left: &Value,
    right: &Value,
    eq: &dyn Fn(&Value, &Value) -> bool,
) -> Cell {
    if eq(left, right) {
        return Cell::Settled(left.clone());
    }
    if let Some(b) = base {
        if eq(b, left) {
            return Cell::Settled(right.clone());
        }
        if eq(b, right) {
            return Cell::Settled(left.clone());
        }
    }
    let mut c = vec![
        Candidate {
            value: left.clone(),
            sides: vec![Side::Left],
        },
        Candidate {
            value: right.clone(),
            sides: vec![Side::Right],
        },
    ];
    if let Some(b) = base {
        c.push(Candidate {
            value: b.clone(),
            sides: vec![Side::Base],
        });
    }
    Cell::Open(c)
}

fn flag(v: bool, side: Side) -> Candidate {
    Candidate {
        value: Value::Bool(v),
        sides: vec![side],
    }
}

/// Merges two exports and an optional common ancestor.
pub fn merge(base: Option<&Indexed>, left: &Indexed, right: &Indexed, same: &Same) -> Merged {
    let mut columns = left.table.columns.clone();
    for c in &right.table.columns {
        if !columns.contains(c) {
            columns.push(c.clone());
        }
    }
    let mut keys: Vec<&String> = left.rows.keys().chain(right.rows.keys()).collect();
    keys.sort();
    keys.dedup();
    let rows = keys
        .into_iter()
        .map(|key| {
            let (l, r) = (left.rows.contains_key(key), right.rows.contains_key(key));
            let anc = base.filter(|b| b.rows.contains_key(key));
            // A column an export does not carry is "no opinion", not an empty value.
            let cells: Vec<Cell> = columns
                .iter()
                .map(|col| {
                    let b = anc.and_then(|b| b.value(key, col));
                    match (left.value(key, col), right.value(key, col)) {
                        // Rows were matched by the key text: its type is not a conflict.
                        (Some(_), Some(z)) if col == left.key => Cell::Settled(z.clone()),
                        (Some(a), Some(z)) => choose(b, a, z, &|x, y| same(col, x, y)),
                        (Some(a), None) => Cell::Settled(a.clone()),
                        (None, Some(z)) => Cell::Settled(z.clone()),
                        (None, None) => Cell::Settled(Value::Null),
                    }
                })
                .collect();
            let presence = if l && r {
                Cell::Settled(Value::Bool(true))
            } else {
                let (side, kept) = if l { (Side::Left, left) } else { (Side::Right, right) };
                let other = if l { Side::Right } else { Side::Left };
                match anc {
                    // Deleted on one side and untouched on the other: the deletion wins.
                    Some(b) if kept.table.columns.iter().all(|col| {
                        matches!((b.value(key, col), kept.value(key, col)), (Some(x), Some(y)) if same(col, x, y))
                    }) => Cell::Settled(Value::Bool(false)),
                    // New row on one side only, with an ancestor export that lacks it.
                    None if base.is_some() => Cell::Settled(Value::Bool(true)),
                    _ => Cell::Open(vec![flag(true, side), flag(false, other)]),
                }
            };
            Row { key: key.clone(), presence, cells }
        })
        .collect();
    Merged { columns, rows }
}

#[cfg(test)]
mod tests;
