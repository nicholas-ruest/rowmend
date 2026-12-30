//! Necessity soundness and minimality against the oracle.

use crate::oracle::*;
use rm_app::{View, Workspace};
use std::collections::{BTreeMap, BTreeSet};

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
