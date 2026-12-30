//! Preregistered ablation: reviews needed until every check has one possible answer.
#![forbid(unsafe_code)]

use rm_checks::{evaluate, parse, Answer, Check};
use rm_identity::Indexed;
use rm_merge::{merge, Cell, Merged, Side};
use rm_necessity::{necessary, pushdown_baseline, CellRef, PRESENCE};
use rm_value::Value;

/// Checks used for the held-out run.
pub const BENCH_CHECKS: &str = "sum mrr where status = \"active\" by region\ncount where status = \"active\" by plan\nmax seats where plan = \"Enterprise\"\ntop 3 mrr where status = \"active\"";

/// Outcome for one seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeedResult {
    /// All conflicting cells.
    pub naive: usize,
    /// Pushdown baseline reviews.
    pub baseline: usize,
    /// Reviews the necessity loop asked for.
    pub candidate: usize,
    /// Checks whose final answer differed from full truth (either fill).
    pub mismatches: usize,
}

fn answers(m: &Merged, checks: &[Check], fill: Side) -> Vec<Answer> {
    let rows: Vec<(&str, Vec<&Value>)> = m
        .rows
        .iter()
        .filter(|r| r.presence.prefer(fill) == &Value::Bool(true))
        .map(|r| {
            (
                r.key.as_str(),
                r.cells.iter().map(|c| c.prefer(fill)).collect(),
            )
        })
        .collect();
    checks.iter().map(|c| evaluate(c, &rows)).collect()
}

fn settle(m: &mut Merged, at: CellRef, right: bool) {
    let side = if right { Side::Right } else { Side::Left };
    let cell = if at.column == PRESENCE {
        &mut m.rows[at.row].presence
    } else {
        &mut m.rows[at.row].cells[at.column]
    };
    *cell = Cell::Settled(cell.prefer(side).clone());
}

/// Runs one seeded scenario of 120 accounts.
pub fn run_seed(seed: u64) -> Result<SeedResult, String> {
    let s = rm_sample::scenario(seed, 120);
    let index = |t| Indexed::new(t, "account").map_err(|e| e.to_string());
    let merged = merge(
        Some(&index(&s.base)?),
        &index(&s.left)?,
        &index(&s.right)?,
        &|_, a, b| a == b,
    );
    let checks = parse(BENCH_CHECKS, &merged.columns).map_err(|e| e.to_string())?;
    let truth = |at: CellRef| s.truth_right[at.row][at.column];

    let mut full = merged.clone();
    for (row, r) in merged.rows.iter().enumerate() {
        for (column, c) in r.cells.iter().enumerate() {
            if matches!(c, Cell::Open(_)) {
                settle(
                    &mut full,
                    CellRef { row, column },
                    truth(CellRef { row, column }),
                );
            }
        }
    }
    let expected = answers(&full, &checks, Side::Left);

    let mut work = merged.clone();
    let mut candidate = 0;
    loop {
        let need = necessary(&work, &checks);
        // One decision per probe: the cell touching the most checks.
        let Some(at) = need
            .cells
            .iter()
            .max_by_key(|(c, k)| (k.len(), std::cmp::Reverse(**c)))
            .map(|x| *x.0)
        else {
            break;
        };
        settle(&mut work, at, truth(at));
        candidate += 1;
    }
    let mismatches = [Side::Left, Side::Right]
        .into_iter()
        .map(|f| {
            answers(&work, &checks, f)
                .iter()
                .zip(&expected)
                .filter(|(a, b)| a != b)
                .count()
        })
        .sum();
    Ok(SeedResult {
        naive: merged.open_count(),
        baseline: pushdown_baseline(&merged, &checks).len(),
        candidate,
        mismatches,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Development seeds: used while building.
    #[test]
    fn development_seeds_are_sound() {
        for seed in 1..=50 {
            let r = run_seed(seed).unwrap();
            assert_eq!(r.mismatches, 0, "seed {seed}");
            assert!(r.candidate <= r.baseline && r.baseline <= r.naive);
        }
    }

    /// Held-out seeds with the preregistered thresholds (benchmarks/preregistration.md).
    #[test]
    #[ignore = "held-out: run only by the fixed validation command"]
    fn heldout_threshold() {
        let (mut naive, mut baseline, mut candidate) = (0, 0, 0);
        for seed in 1000..=1199 {
            let r = run_seed(seed).unwrap();
            assert_eq!(r.mismatches, 0, "seed {seed}");
            assert!(r.candidate <= r.baseline, "seed {seed}");
            naive += r.naive;
            baseline += r.baseline;
            candidate += r.candidate;
        }
        println!(
            "HELDOUT seeds=200 naive={naive} baseline={baseline} candidate={candidate} ratio={:.4}",
            candidate as f64 / baseline as f64
        );
        assert!(candidate * 100 <= baseline * 85);
    }
}
