//! Seeded divergent datasets with a hidden correct value for every change.

use rm_value::{Dec, Table, Value};

/// Two divergent exports, their ancestor, and the hidden truth.
#[derive(Clone, Debug)]
pub struct Scenario {
    /// Ancestor.
    pub base: Table,
    /// Legacy export.
    pub left: Table,
    /// Target export.
    pub right: Table,
    /// Truth picks the right-hand value when the bit for `(row, column)` is set.
    pub truth_right: Vec<Vec<bool>>,
}

fn next(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn field(s: &mut u64, column: usize, row: usize) -> Value {
    let pick = |s: &mut u64, o: &[&str]| Value::Text(o[next(s) as usize % o.len()].to_owned());
    match column {
        1 => pick(s, &["Starter", "Team", "Enterprise"]),
        2 => pick(s, &["active", "active", "active", "trial", "cancelled"]),
        3 => Value::Num(Dec::int((next(s) % 400) as i64 * 10)),
        4 => Value::Num(Dec::int((next(s) % 150) as i64 + 1)),
        5 => pick(s, &["East", "West", "North"]),
        _ => Value::Text(format!("contact{}-{row}@example.test", next(s) % 90)),
    }
}

/// Builds `rows` accounts; each non-key cell diverges on both sides with ~12% probability.
pub fn scenario(seed: u64, rows: usize) -> Scenario {
    let mut s = seed ^ 0x5EED;
    let columns: Vec<String> = [
        "account", "plan", "status", "mrr", "seats", "region", "email",
    ]
    .map(String::from)
    .to_vec();
    let mut base = Vec::new();
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut truth = Vec::new();
    for r in 0..rows {
        let mut b = vec![Value::Text(format!("A{r:04}"))];
        for c in 1..columns.len() {
            b.push(field(&mut s, c, r));
        }
        let (mut l, mut rt, mut t) = (b.clone(), b.clone(), vec![false]);
        for c in 1..columns.len() {
            if next(&mut s) % 100 < 12 {
                l[c] = field(&mut s, c, r);
                rt[c] = field(&mut s, c, r);
            }
            t.push(next(&mut s).is_multiple_of(2));
        }
        base.push(b);
        left.push(l);
        right.push(rt);
        truth.push(t);
    }
    let table = |rows| Table {
        columns: columns.clone(),
        rows,
    };
    Scenario {
        base: table(base),
        left: table(left),
        right: table(right),
        truth_right: truth,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_and_divergent() {
        let a = scenario(7, 20);
        assert_eq!(a.left, scenario(7, 20).left);
        assert_ne!(a.left, scenario(8, 20).left);
        assert_ne!(a.left, a.right);
    }
}
