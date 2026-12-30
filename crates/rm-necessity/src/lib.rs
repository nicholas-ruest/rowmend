//! Necessity filter: which undecided cells can still change a cutover check?
//!
//! Adapts the necessity-filter principle of Farsight (arXiv 2612.38503 v1, 23 Dec 2026)
//! from unevaluated semantic-model cells to undecided migration conflicts. A missing
//! cell's "completion" is here one of the finite candidates held by the exports.
//!
//! Soundness invariant: if the filter returns nothing for a check, the check has the
//! same answer under every combination of candidates. The filter may keep a cell it
//! cannot rule out (slack); it must never drop one that matters.
//!
//! Cost: O(rows × checks × completions per row), completions capped at
//! [`MAX_COMPLETIONS`]; above the cap every read cell of that row is kept.
#![forbid(unsafe_code)]

mod probe;
#[cfg(test)]
mod tests;

pub use probe::{profile, RowProfile};

use rm_checks::{Check, Kind};
use rm_merge::{Cell, Merged};
use rm_value::Value;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Per-row completion cap.
pub const MAX_COMPLETIONS: usize = 4_096;

/// Column index used for the row-presence cell.
pub const PRESENCE: usize = usize::MAX;

/// An undecided cell address.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CellRef {
    /// Row position in the merged dataset.
    pub row: usize,
    /// Column position, or [`PRESENCE`].
    pub column: usize,
}

/// Result of probing all checks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Necessity {
    /// Necessary cells with the indexes of checks each one can change.
    pub cells: BTreeMap<CellRef, Vec<usize>>,
    /// Necessary-cell count per check; zero means settled.
    pub per_check: Vec<usize>,
}

/// A check reached exactly one possible answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckSettled {
    /// Check position.
    pub check: usize,
}

/// Domain events between two probes: checks that just became settled.
pub fn newly_settled(before: &Necessity, after: &Necessity) -> Vec<CheckSettled> {
    before
        .per_check
        .iter()
        .zip(&after.per_check)
        .enumerate()
        .filter(|(_, (b, a))| **b > 0 && **a == 0)
        .map(|(check, _)| CheckSettled { check })
        .collect()
}

/// Runs the filter for every check.
pub fn necessary(merged: &Merged, checks: &[Check]) -> Necessity {
    let mut out = Necessity::default();
    for (i, check) in checks.iter().enumerate() {
        let profiles: Vec<RowProfile> = merged.rows.iter().map(|r| profile(r, check)).collect();
        let keep = survivors(check, &profiles);
        let mut n = 0;
        for (row, p) in profiles.iter().enumerate() {
            if keep.contains(&row) {
                for &column in &p.pivotal {
                    out.cells
                        .entry(CellRef { row, column })
                        .or_default()
                        .push(i);
                    n += 1;
                }
            }
        }
        out.per_check.push(n);
    }
    out
}

/// Rows whose variation can reach the aggregate answer.
fn survivors(check: &Check, profiles: &[RowProfile]) -> BTreeSet<usize> {
    let varying = profiles
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.pivotal.is_empty());
    match check.kind {
        // Additive: any change to one row's contribution changes the total.
        Kind::Count | Kind::Sum(_) => varying.map(|(i, _)| i).collect(),
        Kind::Max(_) => {
            // Two best guaranteed floors per group, so a row never certifies itself out.
            let mut floors: BTreeMap<&Value, Vec<(&Value, usize)>> = BTreeMap::new();
            for (i, p) in profiles.iter().enumerate() {
                if let Some((g, floor)) = &p.certain {
                    let f = floors.entry(g).or_default();
                    f.push((floor, i));
                    f.sort_by(|a, b| b.0.cmp(a.0));
                    f.truncate(2);
                }
            }
            varying
                .filter(|(i, p)| {
                    p.outcomes.iter().flatten().any(|(g, m)| {
                        floors
                            .get(g)
                            .and_then(|f| f.iter().find(|x| x.1 != *i))
                            .is_none_or(|x| m > x.0)
                    })
                })
                .map(|(i, _)| i)
                .collect()
        }
        Kind::Distinct(_) => {
            // Values guaranteed by at least one row, remembering up to two witnesses.
            let mut held: BTreeMap<&Value, Vec<usize>> = BTreeMap::new();
            for (i, p) in profiles.iter().enumerate() {
                if let [Some((_, v))] = p.outcomes.as_slice() {
                    held.entry(v).or_default().push(i);
                }
            }
            varying
                .filter(|(i, p)| {
                    p.outcomes
                        .iter()
                        .flatten()
                        .any(|(_, v)| held.get(v).is_none_or(|w| w.iter().all(|x| x == i)))
                })
                .map(|(i, _)| i)
                .collect()
        }
        Kind::Top(k, _) => {
            // tau = k-th largest guaranteed floor; a row entirely below it cannot enter.
            let mut floors: Vec<&Value> = profiles
                .iter()
                .filter_map(|p| p.certain.as_ref().map(|c| &c.1))
                .collect();
            floors.sort_by(|a, b| b.cmp(a));
            let tau = floors.get(k - 1).copied();
            varying
                .filter(|(_, p)| {
                    p.outcomes
                        .iter()
                        .flatten()
                        .any(|(_, m)| tau.is_none_or(|t| m >= t))
                })
                .map(|(i, _)| i)
                .collect()
        }
    }
}

/// The prior-art baseline: column pushdown plus agreed-cell predicate pushdown.
pub fn pushdown_baseline(merged: &Merged, checks: &[Check]) -> BTreeSet<CellRef> {
    let mut out = BTreeSet::new();
    for check in checks {
        for (row, r) in merged.rows.iter().enumerate() {
            let ruled_out = matches!(&r.presence, Cell::Settled(Value::Bool(false)))
                || check
                    .filters
                    .iter()
                    .any(|f| matches!(&r.cells[f.column], Cell::Settled(v) if !f.holds(v)));
            if ruled_out {
                continue;
            }
            if matches!(r.presence, Cell::Open(_)) {
                out.insert(CellRef {
                    row,
                    column: PRESENCE,
                });
            }
            for column in check.reads() {
                if matches!(r.cells[column], Cell::Open(_)) {
                    out.insert(CellRef { row, column });
                }
            }
        }
    }
    out
}
