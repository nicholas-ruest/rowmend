use crate::{MAX_COMPLETIONS, PRESENCE};
use rm_checks::{Check, Kind};
use rm_merge::{Cell, Row};
use rm_value::Value;

/// What one row can contribute to one check across all completions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowProfile {
    /// Distinct possible contributions; `None` means the row is not selected.
    pub outcomes: Vec<Option<(Value, Value)>>,
    /// Columns whose candidate choice alone can change the contribution.
    pub pivotal: Vec<usize>,
    /// Set when the row certainly belongs to one group: `(group, lowest measure)`.
    pub certain: Option<(Value, Value)>,
}

/// Enumerates the completions of the cells a check reads from one row.
pub fn profile(row: &Row, check: &Check) -> RowProfile {
    let reads = check.reads();
    let open: Vec<(usize, Vec<&Value>)> = std::iter::once((PRESENCE, &row.presence))
        .chain(reads.iter().map(|&c| (c, &row.cells[c])))
        .filter(|(_, cell)| matches!(cell, Cell::Open(_)))
        .map(|(c, cell)| (c, cell.domain()))
        .collect();
    let total = open
        .iter()
        .try_fold(1usize, |n, (_, d)| n.checked_mul(d.len()));
    let Some(total) = total.filter(|&t| t <= MAX_COMPLETIONS) else {
        // Too wide to enumerate: keep everything and certify nothing.
        let mut outcomes: Vec<Option<(Value, Value)>> = vec![None];
        if let Kind::Sum(c) | Kind::Max(c) | Kind::Distinct(c) | Kind::Top(_, c) = check.kind {
            let group_domain = check
                .by
                .map_or_else(|| vec![&Value::Null], |b| row.cells[b].domain());
            for g in group_domain {
                for m in row.cells[c].domain() {
                    outcomes.push(Some((g.clone(), m.clone())));
                }
            }
        }
        return RowProfile {
            outcomes,
            pivotal: open.iter().map(|o| o.0).collect(),
            certain: None,
        };
    };
    let base: Vec<&Value> = row.cells.iter().map(|c| c.domain()[0]).collect();
    let mut results = Vec::with_capacity(total);
    for n in 0..total {
        let mut values = base.clone();
        let mut present = row.presence.domain()[0] == &Value::Bool(true);
        let mut rest = n;
        for (column, domain) in &open {
            let v = domain[rest % domain.len()];
            rest /= domain.len();
            if *column == PRESENCE {
                present = v == &Value::Bool(true);
            } else {
                values[*column] = v;
            }
        }
        results.push(if present {
            check.contribution(&values)
        } else {
            None
        });
    }
    let mut stride = 1;
    let mut pivotal = Vec::new();
    for (column, domain) in &open {
        let len = domain.len();
        let differs = (0..total).any(|n| {
            let digit = (n / stride) % len;
            digit != 0 && results[n] != results[n - digit * stride]
        });
        if differs {
            pivotal.push(*column);
        }
        stride *= len;
    }
    let certain = results
        .iter()
        .map(|r| r.as_ref())
        .collect::<Option<Vec<_>>>()
        .filter(|all| all.windows(2).all(|w| w[0].0 == w[1].0))
        .and_then(|all| {
            all.iter()
                .map(|x| &x.1)
                .min()
                .map(|m| (all[0].0.clone(), m.clone()))
        });
    let mut outcomes = results;
    outcomes.sort();
    outcomes.dedup();
    RowProfile {
        outcomes,
        pivotal,
        certain,
    }
}
