use crate::{Check, Kind};
use rm_value::{Dec, Value};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A check's answer in canonical, comparable form: `(label, value)` pairs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer(pub Vec<(String, String)>);

/// Evaluates a check over concrete present rows given as `(key, cells)`.
pub fn evaluate(check: &Check, rows: &[(&str, Vec<&Value>)]) -> Answer {
    let hits = rows
        .iter()
        .filter_map(|(k, r)| check.contribution(r).map(|c| (*k, c)));
    let label = |v: &Value| {
        if *v == Value::Null {
            "overall".to_owned()
        } else {
            v.render()
        }
    };
    Answer(match check.kind {
        Kind::Count | Kind::Sum(_) | Kind::Max(_) => {
            let mut groups: BTreeMap<Value, i128> = BTreeMap::new();
            for (_, (g, m)) in hits {
                let n = match m {
                    Value::Num(d) => i128::from(d.0),
                    _ => 1,
                };
                match check.kind {
                    Kind::Max(_) => {
                        let e = groups.entry(g).or_insert(n);
                        *e = (*e).max(n);
                    }
                    _ => *groups.entry(g).or_insert(0) += n,
                }
            }
            groups
                .into_iter()
                .map(|(g, n)| {
                    let shown = if check.kind == Kind::Count {
                        n.to_string()
                    } else {
                        Dec(i64::try_from(n).unwrap_or(i64::MAX)).to_string()
                    };
                    (label(&g), shown)
                })
                .collect()
        }
        Kind::Distinct(_) => {
            let set: BTreeSet<Value> = hits.map(|(_, (_, m))| m).collect();
            set.into_iter()
                .map(|v| (v.render(), "present".to_owned()))
                .collect()
        }
        Kind::Top(k, _) => {
            let mut all: Vec<(Value, &str)> = hits.map(|(key, (_, m))| (m, key)).collect();
            all.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
            all.into_iter()
                .take(k)
                .map(|(m, key)| (key.to_owned(), m.render()))
                .collect()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;
    #[test]
    fn aggregates_are_canonical() {
        let cols: Vec<String> = ["s", "n"].map(String::from).to_vec();
        let checks = parse("count by s\nsum n\nmax n by s\ndistinct s\ntop 1 n", &cols).unwrap();
        let data = [("a", "x", "1.5"), ("b", "y", "2"), ("c", "x", "4")];
        let owned: Vec<(&str, Vec<Value>)> = data
            .iter()
            .map(|d| (d.0, vec![Value::infer(d.1), Value::infer(d.2)]))
            .collect();
        let rows: Vec<(&str, Vec<&Value>)> = owned
            .iter()
            .map(|(k, v)| (*k, v.iter().collect()))
            .collect();
        let got: Vec<Answer> = checks.iter().map(|c| evaluate(c, &rows)).collect();
        assert_eq!(
            got[0].0,
            [("x".into(), "2".into()), ("y".into(), "1".into())]
        );
        assert_eq!(got[1].0[0].1, "7.5");
        assert_eq!(got[2].0[0].1, "4");
        assert_eq!(got[3].0.len(), 2);
        assert_eq!(got[4].0, [("c".into(), "4".into())]);
    }
}
