//! Layout model for the conflict navigator and the "seam": one stitch per conflict,
//! grouped by record, so the whole remaining job is visible at a glance.
#![forbid(unsafe_code)]

use rm_merge::{Cell, Merged};
use rm_necessity::{CellRef, Necessity, PRESENCE};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// State of one conflict.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum Stitch {
    /// Can still change a check.
    Needed,
    /// Cannot change any check.
    Optional,
    /// Decided by a person or rule.
    Decided,
}

/// Navigator entry for one differing record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
pub struct NavItem {
    /// Row key.
    pub key: String,
    /// Stitches in column order, existence first.
    pub stitches: Vec<Stitch>,
    /// Count still needed.
    pub needed: usize,
}

/// Builds navigator entries for records with at least one conflict, needed first.
pub fn navigator(original: &Merged, need: &Necessity, decided: &BTreeSet<CellRef>) -> Vec<NavItem> {
    let mut items: Vec<NavItem> = original
        .rows
        .iter()
        .enumerate()
        .filter_map(|(row, r)| {
            let stitches: Vec<Stitch> = std::iter::once((PRESENCE, &r.presence))
                .chain(r.cells.iter().enumerate())
                .filter(|(_, c)| matches!(c, Cell::Open(_)))
                .map(|(column, _)| {
                    let at = CellRef { row, column };
                    if decided.contains(&at) {
                        Stitch::Decided
                    } else if need.cells.contains_key(&at) {
                        Stitch::Needed
                    } else {
                        Stitch::Optional
                    }
                })
                .collect();
            let needed = stitches.iter().filter(|s| **s == Stitch::Needed).count();
            (!stitches.is_empty()).then(|| NavItem {
                key: r.key.clone(),
                stitches,
                needed,
            })
        })
        .collect();
    items.sort_by(|a, b| {
        (a.needed == 0)
            .cmp(&(b.needed == 0))
            .then_with(|| a.key.cmp(&b.key))
    });
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_merge::{Candidate, Row, Side};
    use rm_value::Value;
    #[test]
    fn needed_records_sort_first_and_states_are_visible() {
        let open = Cell::Open(vec![
            Candidate {
                value: Value::Null,
                sides: vec![Side::Left],
            },
            Candidate {
                value: Value::Bool(true),
                sides: vec![Side::Right],
            },
        ]);
        let row = |k: &str| Row {
            key: k.into(),
            presence: Cell::Settled(Value::Bool(true)),
            cells: vec![open.clone()],
        };
        let m = Merged {
            columns: vec!["c".into()],
            rows: vec![row("a"), row("b")],
        };
        let mut need = Necessity::default();
        need.cells.insert(CellRef { row: 1, column: 0 }, vec![0]);
        let nav = navigator(&m, &need, &BTreeSet::new());
        assert_eq!(
            (nav[0].key.as_str(), nav[0].stitches[0]),
            ("b", Stitch::Needed)
        );
        assert_eq!(nav[1].stitches[0], Stitch::Optional);
    }
}
