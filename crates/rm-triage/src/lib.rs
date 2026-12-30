//! Review order: cells that unblock the most checks first, then by record.
#![forbid(unsafe_code)]

use rm_merge::Merged;
use rm_necessity::{CellRef, Necessity, PRESENCE};

/// Necessary cells in the order a reviewer should take them.
pub fn queue(merged: &Merged, need: &Necessity) -> Vec<CellRef> {
    let mut rows: Vec<(usize, usize)> = Vec::new();
    for (cell, checks) in &need.cells {
        match rows.iter_mut().find(|r| r.0 == cell.row) {
            Some(r) => r.1 = r.1.max(checks.len()),
            None => rows.push((cell.row, checks.len())),
        }
    }
    // Finish one record before moving on; most influential record first.
    rows.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| merged.rows[a.0].key.cmp(&merged.rows[b.0].key))
    });
    let mut out = Vec::new();
    for (row, _) in rows {
        let mut cells: Vec<_> = need.cells.iter().filter(|(c, _)| c.row == row).collect();
        // Existence is decided before fields; then by influence and column order.
        cells.sort_by_key(|(c, k)| (c.column != PRESENCE, usize::MAX - k.len(), c.column));
        out.extend(cells.into_iter().map(|x| *x.0));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_merge::{Cell, Row};
    use rm_value::Value;
    #[test]
    fn most_influential_record_leads_and_presence_first() {
        let row = |k: &str| Row {
            key: k.into(),
            presence: Cell::Settled(Value::Bool(true)),
            cells: vec![],
        };
        let m = Merged {
            columns: vec![],
            rows: vec![row("a"), row("b")],
        };
        let mut n = Necessity::default();
        n.cells.insert(CellRef { row: 0, column: 0 }, vec![0]);
        n.cells.insert(CellRef { row: 1, column: 0 }, vec![0, 1]);
        n.cells.insert(
            CellRef {
                row: 1,
                column: PRESENCE,
            },
            vec![0],
        );
        let q = queue(&m, &n);
        assert_eq!(
            q.iter().map(|c| (c.row, c.column)).collect::<Vec<_>>(),
            [(1, PRESENCE), (1, 0), (0, 0)]
        );
    }
}
