//! Own datasets, merge and check evaluator, independent of the product code.

use rm_app::{Format, Inputs, Source, View};
use std::collections::{BTreeMap, BTreeSet};

// ---------- own datasets ----------

pub(crate) const COLS: [&str; 4] = ["st", "g", "n", "note"];
pub(crate) type Row = [String; 4];
pub(crate) type Data = BTreeMap<String, Row>;

pub(crate) struct Rng(pub(crate) u64);
impl Rng {
    pub(crate) fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

pub(crate) fn random_row(r: &mut Rng) -> Row {
    [
        ["a", "b"][r.below(2) as usize].into(),
        ["x", "y"][r.below(2) as usize].into(),
        (1 + r.below(4)).to_string(),
        ["p", "q", "r"][r.below(3) as usize].into(),
    ]
}

/// Base, left, right: edits and deletions on top of a shared ancestor.
pub(crate) fn random_sets(r: &mut Rng) -> (Data, Data, Data) {
    let (mut b, mut l, mut t) = (Data::new(), Data::new(), Data::new());
    for k in ["k1", "k2", "k3", "k4"] {
        let origin = random_row(r);
        if r.below(5) != 0 {
            b.insert(k.into(), origin.clone());
        }
        for side in [&mut l, &mut t] {
            if r.below(5) == 0 {
                continue;
            }
            let mut row = origin.clone();
            let other = random_row(r);
            for c in 0..4 {
                if r.below(3) == 0 {
                    row[c] = other[c].clone();
                }
            }
            side.insert(k.into(), row);
        }
    }
    (b, l, t)
}

pub(crate) fn csv(d: &Data) -> Source {
    let mut s = String::from("id,st,g,n,note\n");
    for (k, r) in d {
        s += &format!("{k},{}\n", r.join(","));
    }
    Source {
        format: Format::Csv,
        text: s,
    }
}

pub(crate) fn inputs(base: Option<&Data>, l: &Data, r: &Data, checks: &str) -> Inputs {
    Inputs {
        left: csv(l),
        right: csv(r),
        base: base.map(csv),
        key: "id".into(),
        mapping: String::new(),
        checks: checks.into(),
    }
}

// ---------- own merge and check oracle ----------

/// `(key, column)`; `None` is row existence.
pub(crate) type At = (String, Option<usize>);
pub(crate) const PRESENT: &str = "present";
pub(crate) const ABSENT: &str = "absent";

/// Every cell of every row with its possible values.
pub(crate) fn domains(base: Option<&Data>, l: &Data, r: &Data) -> BTreeMap<At, Vec<String>> {
    let mut out = BTreeMap::new();
    let keys: BTreeSet<&String> = l.keys().chain(r.keys()).collect();
    for k in keys {
        let anc = base.and_then(|b| b.get(k));
        for c in 0..4 {
            let d = match (l.get(k), r.get(k)) {
                (Some(a), Some(z)) if a[c] == z[c] => vec![a[c].clone()],
                (Some(a), Some(z)) => match anc {
                    Some(b) if b[c] == a[c] => vec![z[c].clone()],
                    Some(b) if b[c] == z[c] => vec![a[c].clone()],
                    Some(b) => vec![a[c].clone(), z[c].clone(), b[c].clone()],
                    None => vec![a[c].clone(), z[c].clone()],
                },
                (a, z) => vec![a.or(z).unwrap()[c].clone()],
            };
            out.insert((k.clone(), Some(c)), d);
        }
        let exists = match (l.get(k), r.get(k)) {
            (Some(_), Some(_)) => vec![PRESENT],
            (a, z) => {
                let kept = a.or(z).unwrap();
                match (base, anc) {
                    (_, Some(b)) if b == kept => vec![ABSENT],
                    (Some(_), None) => vec![PRESENT],
                    _ => vec![PRESENT, ABSENT],
                }
            }
        };
        out.insert(
            (k.clone(), None),
            exists.into_iter().map(String::from).collect(),
        );
    }
    out
}

pub(crate) type Ans = Vec<(String, String)>;

/// My own evaluator for the five check shapes used here.
pub(crate) fn answer(check: &str, world: &BTreeMap<At, String>) -> Ans {
    let keys: BTreeSet<&String> = world.keys().map(|a| &a.0).collect();
    let rows: Vec<(&String, [&str; 4])> = keys
        .into_iter()
        .filter(|k| world[&((*k).clone(), None)] == PRESENT)
        .map(|k| {
            (
                k,
                [0, 1, 2, 3].map(|c| world[&(k.clone(), Some(c))].as_str()),
            )
        })
        .collect();
    let num = |r: &[&str; 4]| r[2].parse::<i64>().unwrap();
    let a = || rows.iter().filter(|(_, r)| r[0] == "a");
    let group = |m: BTreeMap<&str, i64>| {
        m.into_iter()
            .map(|(g, n)| (g.to_owned(), n.to_string()))
            .collect()
    };
    match check {
        "count where st = a by g" => {
            let mut m = BTreeMap::new();
            a().for_each(|(_, r)| *m.entry(r[1]).or_insert(0) += 1);
            group(m)
        }
        "sum n where st = a" => {
            let mut m = BTreeMap::new();
            a().for_each(|(_, r)| *m.entry("overall").or_insert(0) += num(r));
            group(m)
        }
        "max n by g" => {
            let mut m = BTreeMap::new();
            rows.iter().for_each(|(_, r)| {
                let e = m.entry(r[1]).or_insert(0);
                *e = num(r).max(*e);
            });
            group(m)
        }
        "distinct g where st = a" => a()
            .map(|(_, r)| r[1])
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|g| (g.to_owned(), "present".to_owned()))
            .collect(),
        "top 2 n where st = a" => {
            let mut v: Vec<(i64, &String)> = a().map(|(k, r)| (num(r), *k)).collect();
            v.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(y.1)));
            v.into_iter()
                .take(2)
                .map(|(n, k)| (k.clone(), n.to_string()))
                .collect()
        }
        _ => panic!("unknown check"),
    }
}

pub(crate) const CHECKS: [&str; 5] = [
    "count where st = a by g",
    "sum n where st = a",
    "max n by g",
    "distinct g where st = a",
    "top 2 n where st = a",
];

/// Calls `f` with every world consistent with `fixed`.
pub(crate) fn every_world(
    dom: &BTreeMap<At, Vec<String>>,
    fixed: &BTreeMap<At, String>,
    mut f: impl FnMut(&BTreeMap<At, String>),
) {
    let mut world: BTreeMap<At, String> = dom
        .iter()
        .map(|(a, d)| (a.clone(), fixed.get(a).unwrap_or(&d[0]).clone()))
        .collect();
    let free: Vec<(&At, &Vec<String>)> = dom
        .iter()
        .filter(|(a, d)| d.len() > 1 && !fixed.contains_key(a))
        .collect();
    let total: usize = free.iter().map(|x| x.1.len()).product();
    assert!(
        total <= 2_000_000,
        "dataset too wide to brute force: {total}"
    );
    for mut n in 0..total {
        for (a, d) in &free {
            *world.get_mut(*a).unwrap() = d[n % d.len()].clone();
            n /= d.len();
        }
        f(&world);
    }
}

pub(crate) fn column(c: Option<usize>) -> Option<&'static str> {
    c.map(|c| COLS[c])
}

pub(crate) fn states(v: &View, state: &str) -> Vec<(String, Option<String>, usize)> {
    v.records
        .iter()
        .flat_map(|r| r.fields.iter().map(move |f| (r, f)))
        .filter(|(_, f)| f.state == state)
        .map(|(r, f)| (r.key.clone(), f.column.clone(), f.choices.len()))
        .collect()
}
