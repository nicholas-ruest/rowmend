//! Acceptance tests through the public API only, with an independent oracle.

use rm_app::{Format, Inputs, Source, View, Workspace};
use std::collections::{BTreeMap, BTreeSet};

// ---------- own datasets ----------

const COLS: [&str; 4] = ["st", "g", "n", "note"];
type Row = [String; 4];
type Data = BTreeMap<String, Row>;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn random_row(r: &mut Rng) -> Row {
    [
        ["a", "b"][r.below(2) as usize].into(),
        ["x", "y"][r.below(2) as usize].into(),
        (1 + r.below(4)).to_string(),
        ["p", "q", "r"][r.below(3) as usize].into(),
    ]
}

/// Base, left, right: edits and deletions on top of a shared ancestor.
fn random_sets(r: &mut Rng) -> (Data, Data, Data) {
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

fn csv(d: &Data) -> Source {
    let mut s = String::from("id,st,g,n,note\n");
    for (k, r) in d {
        s += &format!("{k},{}\n", r.join(","));
    }
    Source {
        format: Format::Csv,
        text: s,
    }
}

fn inputs(base: Option<&Data>, l: &Data, r: &Data, checks: &str) -> Inputs {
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
type At = (String, Option<usize>);
const PRESENT: &str = "present";
const ABSENT: &str = "absent";

/// Every cell of every row with its possible values.
fn domains(base: Option<&Data>, l: &Data, r: &Data) -> BTreeMap<At, Vec<String>> {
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

type Ans = Vec<(String, String)>;

/// My own evaluator for the five check shapes used here.
fn answer(check: &str, world: &BTreeMap<At, String>) -> Ans {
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

const CHECKS: [&str; 5] = [
    "count where st = a by g",
    "sum n where st = a",
    "max n by g",
    "distinct g where st = a",
    "top 2 n where st = a",
];

/// Calls `f` with every world consistent with `fixed`.
fn every_world(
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

fn column(c: Option<usize>) -> Option<&'static str> {
    c.map(|c| COLS[c])
}

fn states(v: &View, state: &str) -> Vec<(String, Option<String>, usize)> {
    v.records
        .iter()
        .flat_map(|r| r.fields.iter().map(move |f| (r, f)))
        .filter(|(_, f)| f.state == state)
        .map(|(r, f)| (r.key.clone(), f.column.clone(), f.choices.len()))
        .collect()
}

/// Every check the screen calls settled must have that one answer in every world.
fn assert_settled_answers(
    v: &View,
    checks: &[&str],
    dom: &BTreeMap<At, Vec<String>>,
    fixed: &BTreeMap<At, String>,
    ctx: &str,
) {
    every_world(dom, fixed, |world| {
        for (shown, check) in v.checks.iter().zip(checks) {
            if shown.settled {
                assert_eq!(
                    shown.answer,
                    answer(check, world),
                    "{check} not settled\n{ctx}\n{world:?}"
                );
            }
        }
    });
}

#[test]
fn soundness_every_remaining_choice_gives_the_same_answers() {
    let mut r = Rng(0x9e3779b97f4a7c15);
    let (mut trials, mut left_open) = (0, 0);
    while trials < 600 {
        let (b, l, t) = random_sets(&mut r);
        if l.is_empty() || t.is_empty() {
            continue;
        }
        let base = (r.below(3) != 0).then_some(&b);
        let mut checks: Vec<&str> = vec![CHECKS[trials % 5]];
        if r.below(2) == 0 {
            checks.push(CHECKS[r.below(5) as usize]);
        }
        let dom = domains(base, &l, &t);
        let ins = inputs(base, &l, &t, &checks.join("\n"));
        let ctx = format!("trial {trials}: {ins:?}");
        let mut w = Workspace::open(ins).expect(&ctx);
        trials += 1;

        let mine: BTreeSet<(String, Option<String>)> = dom
            .iter()
            .filter(|(_, d)| d.len() > 1)
            .map(|((k, c), _)| (k.clone(), column(*c).map(String::from)))
            .collect();
        let v = w.view();
        let theirs: BTreeSet<_> = ["needed", "optional"]
            .iter()
            .flat_map(|s| states(&v, s))
            .map(|x| (x.0, x.1))
            .collect();
        assert_eq!(mine, theirs, "conflict sets differ\n{ctx}");

        let mut fixed = BTreeMap::new();
        loop {
            let v = w.view();
            assert_settled_answers(&v, &checks, &dom, &fixed, &ctx);
            let needed = states(&v, "needed");
            assert_eq!(v.needed, needed.len());
            if needed.is_empty() {
                assert!(v.checks.iter().all(|c| c.settled), "{ctx}");
                assert!(w.export("csv").is_ok(), "{ctx}");
                left_open += states(&v, "optional").len();
                break;
            }
            assert!(w.export("csv").is_err(), "export open while needed\n{ctx}");
            let (key, col, n) = needed[r.below(needed.len() as u64) as usize].clone();
            let choice = r.below(n as u64) as usize;
            let field = v.records.iter().find(|x| x.key == key).unwrap();
            let field = field.fields.iter().find(|f| f.column == col).unwrap();
            let value = match field.choices[choice].value.as_str() {
                "Keep record" => PRESENT,
                "Drop record" => ABSENT,
                other => other,
            };
            let c = col
                .as_deref()
                .map(|c| COLS.iter().position(|x| *x == c).unwrap());
            fixed.insert((key.clone(), c), value.to_owned());
            w.decide(&key, col.as_deref(), choice).unwrap();
        }
    }
    assert!(
        left_open > 100,
        "test is vacuous: only {left_open} conflicts left undecided"
    );
}

/// For additive and set checks, a conflict asked for must be able to change an answer.
/// (`max`/`top` slack is accepted by ADR 0005, so they are left out here.)
#[test]
fn only_conflicts_that_can_change_a_check_are_asked_for() {
    let mut r = Rng(12345);
    let mut asked = 0;
    for trial in 0..300 {
        let (b, l, t) = random_sets(&mut r);
        if l.is_empty() || t.is_empty() {
            continue;
        }
        let check = [CHECKS[0], CHECKS[1], CHECKS[3]][trial % 3];
        let dom = domains(Some(&b), &l, &t);
        let w = Workspace::open(inputs(Some(&b), &l, &t, check)).unwrap();
        for (key, col, _) in states(&w.view(), "needed") {
            let c = col
                .as_deref()
                .map(|c| COLS.iter().position(|x| *x == c).unwrap());
            let at = (key.clone(), c);
            let mut seen: BTreeMap<Vec<(At, String)>, Ans> = BTreeMap::new();
            let mut matters = false;
            every_world(&dom, &BTreeMap::new(), |world| {
                let mut others = world.clone();
                others.remove(&at);
                let a = answer(check, world);
                let first = seen
                    .entry(others.into_iter().collect())
                    .or_insert_with(|| a.clone());
                matters |= *first != a;
            });
            assert!(
                matters,
                "trial {trial}: {key} {col:?} can never change `{check}`: {b:?} {l:?} {t:?}"
            );
            asked += 1;
        }
    }
    assert!(asked > 50);
}

// ---------- commands, undo, persistence, export, receipts ----------

fn sample() -> Workspace {
    Workspace::open(Workspace::sample_inputs()).unwrap()
}

fn finish(w: &mut Workspace) {
    while let Some((k, c)) = w.view().next {
        w.decide(&k, c.as_deref(), 0).unwrap();
    }
}

/// Everything on screen apart from the append-only journal.
fn screen(w: &Workspace) -> String {
    let mut v = w.view();
    v.journal.clear();
    v.root.clear();
    serde_json::to_string(&v).unwrap()
}

#[test]
fn refused_input_and_commands_change_nothing() {
    let mut w = sample();
    let (k, c) = w.view().next.unwrap();
    w.decide(&k, c.as_deref(), 0).unwrap();
    let before = w.save().unwrap();
    assert!(w.decide("nope", Some("mrr"), 0).is_err());
    assert!(w.decide("AC-1001", Some("nope"), 0).is_err());
    assert!(
        w.decide("AC-1001", Some("region"), 0).is_err(),
        "agreed cell"
    );
    assert!(w.decide(&k, c.as_deref(), 99).is_err());
    assert!(w.revert("AC-1001", Some("region")).is_err());
    assert!(w
        .apply_rules("def resolve(k, c, s):\n  return 'up' if k == 'AC-1009' else 'right'\n")
        .is_err());
    assert!(w
        .apply_rules("def resolve(k, c, s):\n  return [1][5] if k == 'AC-1009' else 'right'\n")
        .is_err());
    assert!(w.apply_rules("syntax error(").is_err());
    for kind in [
        "csv",
        "json",
        "ion",
        "reverse-left",
        "reverse-right",
        "bogus",
    ] {
        assert!(w.export(kind).is_err(), "{kind} must be locked");
    }
    assert!(w.receipt(&[3; 32]).is_err());
    assert_eq!(w.save().unwrap(), before);
    assert!(sample().undo().is_err());

    let bad = |f: fn(&mut Inputs)| {
        let mut i = Workspace::sample_inputs();
        f(&mut i);
        assert!(Workspace::open(i).is_err());
    };
    bad(|i| i.key = "nope".into());
    bad(|i| i.checks = String::new());
    bad(|i| i.checks = "sum nope".into());
    bad(|i| i.mapping = "explode x".into());
    bad(|i| i.left.text += "AC-1001,x,x,x,1,1,x,x\n");
    bad(|i| i.left.text += "short,row\n");
}

#[test]
fn every_decision_can_be_undone() {
    let mut w = sample();
    let start = screen(&w);
    finish(&mut w);
    // Also change one decision and apply rules on a reopened workspace.
    let (k, c) = {
        let v = w.view();
        let d = states(&v, "decided");
        (d[0].0.clone(), d[0].1.clone())
    };
    w.decide(&k, c.as_deref(), 1).unwrap();
    w.apply_rules(Workspace::sample_rules()).unwrap();
    let n = w.view().decided;
    for left in (0..n).rev() {
        w.undo().unwrap();
        assert_eq!(w.view().decided, left);
    }
    assert!(w.undo().is_err());
    assert_eq!(screen(&w), start);
    let again = Workspace::restore(&w.save().unwrap()).unwrap();
    assert_eq!(again.save().unwrap(), w.save().unwrap());
}

/// Smallest workspace with one conflict.
fn one_conflict() -> Workspace {
    let row = |n: &str| Data::from([("k".to_owned(), ["a", "x", n, "p"].map(String::from))]);
    Workspace::open(inputs(None, &row("1"), &row("2"), "sum n")).unwrap()
}

/// Changing a decision when the journal has one slot left.
#[test]
fn a_refused_change_of_decision_keeps_the_old_decision() {
    let mut w = one_conflict();
    w.decide("k", Some("n"), 0).unwrap();
    let mut choice = 0;
    // 1 + 2 * 9999 = 19_999 events; the journal holds 20_000.
    for _ in 0..9_999 {
        choice ^= 1;
        w.decide("k", Some("n"), choice).unwrap();
    }
    let before = screen(&w);
    let outcome = w.decide("k", Some("n"), choice ^ 1);
    assert!(outcome.is_err());
    assert_eq!(
        screen(&w),
        before,
        "refused command {outcome:?} changed the workspace"
    );
}

#[test]
fn save_restore_reproduces_state_and_refuses_every_tampered_byte() {
    let mut w = sample();
    finish(&mut w);
    w.undo().unwrap();
    finish(&mut w);
    let saved = w.save().unwrap();
    let again = Workspace::restore(&saved).unwrap();
    assert_eq!(again.save().unwrap(), saved);
    assert_eq!(screen(&again), screen(&w));
    assert_eq!(again.view().root, w.view().root);
    assert_eq!(
        again.receipt(&[5; 32]).unwrap(),
        w.receipt(&[5; 32]).unwrap()
    );

    let bytes = saved.as_bytes();
    for i in 0..bytes.len() {
        let mut b = bytes.to_vec();
        b[i] = if b[i] == b'1' { b'2' } else { b'1' };
        if let Ok(text) = String::from_utf8(b) {
            if let Ok(x) = Workspace::restore(&text) {
                assert_eq!(x.save().unwrap(), saved, "tampered byte {i} accepted");
            }
        }
    }
    for cut in [0, 1, saved.len() / 2, saved.len() - 1] {
        assert!(Workspace::restore(&saved[..cut]).is_err());
    }
}

/// An editor who recomputes the file digest still cannot rewrite the journal.
#[test]
fn a_rewritten_journal_with_a_fresh_digest_is_refused() {
    use sha2::{Digest, Sha256};
    let mut w = sample();
    finish(&mut w);
    let saved: serde_json::Value = serde_json::from_str(&w.save().unwrap()).unwrap();
    let forge = |edit: fn(&mut serde_json::Value)| {
        let mut body: serde_json::Value =
            serde_json::from_str(saved["body"].as_str().unwrap()).unwrap();
        edit(&mut body);
        let body = body.to_string();
        let sha: String = Sha256::digest(body.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let mut envelope = saved.clone();
        envelope["sha256"] = sha.into();
        envelope["body"] = body.into();
        Workspace::restore(&envelope.to_string())
    };
    assert!(
        forge(|_| ()).is_ok(),
        "control: unchanged body with recomputed digest"
    );
    assert!(forge(|b| b["events"][0]["Decided"]["actor"] = "eve".into()).is_err());
    assert!(forge(|b| drop(b["events"].as_array_mut().unwrap().pop())).is_err());
    assert!(forge(|b| b["events"].as_array_mut().unwrap().swap(0, 1)).is_err());
}

/// Anything the app lets me save it must also let me restore.
#[test]
fn large_but_accepted_exports_survive_save_and_restore() {
    let row = |i: usize| {
        let fields: String = (0..40)
            .map(|c| {
                format!(
                    ",\"{}{}\":\"v\"",
                    (b'a' + c / 26) as char,
                    (b'a' + c % 26) as char
                )
            })
            .collect();
        format!("{{\"id\":\"{i}\"{fields}}}")
    };
    let text = format!("[{}]", (0..4_900).map(row).collect::<Vec<_>>().join(","));
    assert!(text.len() <= 2_000_000);
    let source = Source {
        format: Format::Json,
        text,
    };
    let w = Workspace::open(Inputs {
        left: source.clone(),
        right: source.clone(),
        base: Some(source),
        key: "id".into(),
        mapping: String::new(),
        checks: "count".into(),
    })
    .expect("within the documented limits");
    let saved = w.save().expect("save");
    let restored = Workspace::restore(&saved);
    assert!(
        restored.is_ok(),
        "saved {} bytes but restore says: {}",
        saved.len(),
        restored.unwrap_err()
    );
}

fn rendered(v: &serde_json::Value) -> String {
    if v == "Null" {
        String::new()
    } else if let Some(n) = v.get("Num") {
        (n.as_i64().unwrap() / 10_000).to_string()
    } else {
        v["Text"].as_str().unwrap().to_owned()
    }
}

/// Applies a downloaded reverse patch to the downloaded merged CSV, with my own code.
fn apply(merged_csv: &str, patch: &str) -> Data {
    let mut lines = merged_csv.lines();
    assert_eq!(lines.next(), Some("id,st,g,n,note"));
    let row = |s: Vec<String>| -> Row { s[1..].to_vec().try_into().unwrap() };
    let mut out: Data = lines
        .map(|l| {
            let c: Vec<String> = l.split(',').map(String::from).collect();
            (c[0].clone(), row(c))
        })
        .collect();
    let patch: serde_json::Value = serde_json::from_str(patch).unwrap();
    for step in patch["steps"].as_array().unwrap() {
        if let Some(s) = step.get("Set") {
            let c = COLS.iter().position(|c| s["column"] == *c).unwrap();
            out.get_mut(s["key"].as_str().unwrap()).unwrap()[c] = rendered(&s["value"]);
        } else if let Some(s) = step.get("Remove") {
            out.remove(s["key"].as_str().unwrap()).unwrap();
        } else {
            let s = &step["Insert"];
            let cells = s["cells"]
                .as_array()
                .unwrap()
                .iter()
                .map(rendered)
                .collect();
            out.insert(s["key"].as_str().unwrap().to_owned(), row(cells));
        }
    }
    out
}

#[test]
fn reverse_patches_recover_each_source() {
    let mut r = Rng(777);
    for trial in 0..200 {
        let (b, l, t) = random_sets(&mut r);
        if l.is_empty() || t.is_empty() {
            continue;
        }
        let mut w = Workspace::open(inputs(Some(&b), &l, &t, CHECKS[trial % 5])).unwrap();
        finish(&mut w);
        let merged = w.export("csv").unwrap();
        assert_eq!(
            apply(&merged, &w.export("reverse-left").unwrap()),
            l,
            "trial {trial}"
        );
        assert_eq!(
            apply(&merged, &w.export("reverse-right").unwrap()),
            t,
            "trial {trial}"
        );
    }
}

#[test]
fn exports_reread_with_the_same_check_answers() {
    let mut w = sample();
    finish(&mut w);
    let want: Vec<_> = w.view().checks.into_iter().map(|c| c.answer).collect();
    for (kind, format) in [
        ("csv", Format::Csv),
        ("json", Format::Json),
        ("ion", Format::Ion),
    ] {
        let source = Source {
            format,
            text: w.export(kind).unwrap(),
        };
        let mut i = Workspace::sample_inputs();
        i.mapping = String::new();
        i.left = source.clone();
        i.right = source;
        i.base = None;
        let v = Workspace::open(i).unwrap().view();
        assert_eq!(v.conflicts, 0, "{kind}");
        assert_eq!(
            v.checks.into_iter().map(|c| c.answer).collect::<Vec<_>>(),
            want,
            "{kind}"
        );
    }
}

#[test]
fn receipt_accepts_the_real_files_and_rejects_altered_ones() {
    let mut w = sample();
    finish(&mut w);
    let receipt = w.receipt(&[7; 32]).unwrap();
    let mut files = vec![(
        "rowmend-inputs.json",
        serde_json::to_string(&Workspace::sample_inputs()).unwrap(),
    )];
    for (kind, name) in [
        ("csv", "rowmend-merged.csv"),
        ("json", "rowmend-merged.json"),
        ("ion", "rowmend-merged.ion"),
        ("reverse-left", "rowmend-reverse-legacy.json"),
        ("reverse-right", "rowmend-reverse-new.json"),
        ("journal", "rowmend-journal.json"),
    ] {
        files.push((name, w.export(kind).unwrap()));
    }
    for (name, text) in &files {
        let ok = Workspace::verify_receipt(&receipt, text.as_bytes()).unwrap();
        assert!(ok.starts_with(name), "{ok}");
        for i in 0..text.len() {
            let mut b = text.as_bytes().to_vec();
            b[i] ^= 1;
            assert!(
                Workspace::verify_receipt(&receipt, &b).is_err(),
                "{name} byte {i}"
            );
        }
        assert!(Workspace::verify_receipt(&receipt, &text.as_bytes()[1..]).is_err());
    }
    // Editing the receipt may never re-label a file.
    let csv = files[1].1.as_bytes();
    let real = Workspace::verify_receipt(&receipt, csv).unwrap();
    for i in 0..receipt.len() {
        let mut b = receipt.as_bytes().to_vec();
        b[i] = if b[i] == b'a' { b'b' } else { b'a' };
        if let Ok(edited) = String::from_utf8(b) {
            if let Ok(msg) = Workspace::verify_receipt(&edited, csv) {
                assert_eq!(msg, real, "edited receipt byte {i}");
            }
        }
    }
}
