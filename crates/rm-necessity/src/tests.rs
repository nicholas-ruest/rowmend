//! Exhaustive soundness check against every completion of small random datasets.
use super::*;
use rm_checks::{evaluate, parse, Answer};
use rm_merge::{Candidate, Row, Side};

fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn cell(s: &mut u64, values: &[Value]) -> Cell {
    let a = values[next(s) as usize % values.len()].clone();
    let b = values[next(s) as usize % values.len()].clone();
    if a == b || next(s).is_multiple_of(2) {
        return Cell::Settled(a);
    }
    Cell::Open(vec![
        Candidate {
            value: a,
            sides: vec![Side::Left],
        },
        Candidate {
            value: b,
            sides: vec![Side::Right],
        },
    ])
}

fn dataset(seed: u64) -> Merged {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let cats = [Value::Text("a".into()), Value::Text("b".into())];
    let nums: Vec<Value> = [1, 2, 3, 9]
        .iter()
        .map(|n| Value::infer(&n.to_string()))
        .collect();
    let flags = [Value::Bool(true), Value::Bool(false)];
    let rows = (0..4)
        .map(|i| Row {
            key: format!("k{i}"),
            presence: if next(&mut s).is_multiple_of(4) {
                cell(&mut s, &flags)
            } else {
                Cell::Settled(Value::Bool(true))
            },
            cells: vec![cell(&mut s, &cats), cell(&mut s, &nums)],
        })
        .collect();
    Merged {
        columns: vec!["g".into(), "n".into()],
        rows,
    }
}

fn answers(m: &Merged, checks: &[Check], pick: &dyn Fn(CellRef, usize) -> usize) -> Vec<Answer> {
    let value = |at: CellRef, c: &Cell| -> Value {
        let d = c.domain();
        d[pick(at, d.len())].clone()
    };
    let owned: Vec<(&str, Vec<Value>)> = m
        .rows
        .iter()
        .enumerate()
        .filter(|(i, r)| {
            value(
                CellRef {
                    row: *i,
                    column: PRESENCE,
                },
                &r.presence,
            ) == Value::Bool(true)
        })
        .map(|(i, r)| {
            let cells = r
                .cells
                .iter()
                .enumerate()
                .map(|(j, c)| value(CellRef { row: i, column: j }, c))
                .collect();
            (r.key.as_str(), cells)
        })
        .collect();
    let rows: Vec<(&str, Vec<&Value>)> = owned
        .iter()
        .map(|(k, v)| (*k, v.iter().collect()))
        .collect();
    checks.iter().map(|c| evaluate(c, &rows)).collect()
}

/// For every check: cells outside its necessary set may be chosen arbitrarily
/// without changing the answer, whatever the necessary cells are decided to be.
#[test]
fn excluded_cells_never_change_the_answer() {
    let text = "count\ncount by g\nsum n where g = \"a\"\nmax n\nmax n by g\ndistinct n\ndistinct g where n > 2\ntop 2 n\ntop 1 n where g = \"b\"";
    let checks = parse(text, &["g".into(), "n".into()]).unwrap();
    for seed in 1..400 {
        let m = dataset(seed);
        let open: Vec<CellRef> = m
            .rows
            .iter()
            .enumerate()
            .flat_map(|(row, r)| {
                std::iter::once((PRESENCE, &r.presence))
                    .chain(r.cells.iter().enumerate())
                    .filter(|(_, c)| matches!(c, Cell::Open(_)))
                    .map(move |(column, _)| CellRef { row, column })
            })
            .collect();
        let need = necessary(&m, &checks);
        let all: Vec<Vec<Answer>> = (0..1usize << open.len())
            .map(|mask| {
                answers(&m, &checks, &|at, len| {
                    open.iter()
                        .position(|&o| o == at)
                        .map_or(0, |b| (mask >> b & 1) % len)
                })
            })
            .collect();
        for (i, check) in checks.iter().enumerate() {
            let kept: usize = open
                .iter()
                .enumerate()
                .filter(|(_, c)| need.cells.get(c).is_some_and(|v| v.contains(&i)))
                .fold(0, |m, (b, _)| m | 1 << b);
            let mut seen: BTreeMap<usize, &Answer> = BTreeMap::new();
            for (mask, a) in all.iter().enumerate() {
                let first = seen.entry(mask & kept).or_insert(&a[i]);
                assert_eq!(
                    *first, &a[i],
                    "seed {seed} check {:?} data {m:?}",
                    check.text
                );
            }
        }
    }
}

#[test]
fn filtered_out_rows_need_no_review() {
    let checks = parse("sum n where g = \"a\"", &["g".into(), "n".into()]).unwrap();
    let mut m = dataset(1);
    for r in &mut m.rows {
        r.presence = Cell::Settled(Value::Bool(true));
        r.cells[0] = Cell::Settled(Value::Text("b".into()));
    }
    assert!(necessary(&m, &checks).cells.is_empty());
}

#[test]
fn settling_is_reported_once() {
    let was = Necessity {
        cells: BTreeMap::new(),
        per_check: vec![2, 0],
    };
    let now = Necessity {
        cells: BTreeMap::new(),
        per_check: vec![0, 0],
    };
    assert_eq!(newly_settled(&was, &now), [CheckSettled { check: 0 }]);
    assert!(newly_settled(&now, &now).is_empty());
}
