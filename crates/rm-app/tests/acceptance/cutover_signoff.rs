//! Patterns, sign-off and their persistence, black box.

use rm_app::{Format, Inputs, Source, Workspace};
use serde_json::{json, Value as Json};
use sha2::{Digest, Sha256};

pub(crate) fn src(format: Format, text: &str) -> Source {
    Source {
        format,
        text: text.into(),
    }
}

pub(crate) fn open(left: Source, right: Source, mapping: &str, checks: &str) -> Workspace {
    Workspace::open(Inputs {
        left,
        right,
        base: None,
        key: "id".into(),
        mapping: mapping.into(),
        checks: checks.into(),
    })
    .unwrap()
}

pub(crate) fn csvs(left: &str, right: &str, checks: &str) -> Workspace {
    open(src(Format::Csv, left), src(Format::Csv, right), "", checks)
}

/// Three records with one offset (+9) in `n`, plus an unrelated conflict `m` on `a`.
fn patterned() -> Workspace {
    csvs(
        "id,n,m\na,11,1\nb,12,5\nc,13,5\n",
        "id,n,m\na,20,7\nb,21,5\nc,22,5\n",
        "sum n\nsum m\n",
    )
}

pub(crate) fn settle(w: &mut Workspace) {
    while let Some((k, c)) = w.view().next {
        w.decide(&k, c.as_deref(), 0).unwrap();
    }
}

/// Everything observable.
pub(crate) fn all(w: &Workspace) -> (String, String) {
    (w.save().unwrap(), serde_json::to_string(&w.view()).unwrap())
}

fn state(w: &Workspace) -> String {
    w.view().signoff.state
}

fn approved() -> Workspace {
    let mut w = patterned();
    settle(&mut w);
    w.submit("Ana").unwrap();
    w.approve("Bo").unwrap();
    w
}

/// Recomputes the envelope digest after editing the saved body.
fn forge(saved: &str, edit: impl FnOnce(&mut Json)) -> String {
    let mut envelope: Json = serde_json::from_str(saved).unwrap();
    let mut body: Json = serde_json::from_str(envelope["body"].as_str().unwrap()).unwrap();
    edit(&mut body);
    let body = body.to_string();
    let sha: String = Sha256::digest(body.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    envelope["sha256"] = sha.into();
    envelope["body"] = body.into();
    envelope.to_string()
}

// ---------- patterns ----------

#[test]
fn a_pattern_is_accepted_without_overwriting_and_survives_restore() {
    for side in ["left", "right"] {
        let mut w = patterned();
        let p = w.view().patterns;
        assert_eq!(p.len(), 1);
        assert_eq!((p[0].records, p[0].undecided), (3, 3));
        w.decide("b", Some("n"), 0).unwrap(); // legacy value 12
        assert_eq!(w.accept_pattern(p[0].id, side).unwrap(), 2);
        settle(&mut w);
        let merged = w.export("csv").unwrap();
        assert!(merged.contains("\nb,12,"), "{merged}");
        let want = if side == "left" { "\na,11," } else { "\na,20," };
        assert!(merged.contains(want), "{merged}");

        let before = all(&w);
        assert!(w.accept_pattern(p[0].id, side).is_err());
        assert!(w.accept_pattern(99, side).is_err());
        assert!(w.accept_pattern(usize::MAX, side).is_err());
        assert!(w.accept_pattern(p[0].id, "base").is_err());
        assert!(w.accept_pattern(p[0].id, "Right").is_err());
        assert_eq!(all(&w), before);

        let r = Workspace::restore(&before.0).unwrap();
        assert_eq!(r.save().unwrap(), before.0);
        assert_eq!(r.export("csv").unwrap(), merged);
        assert_eq!(r.view().patterns[0].undecided, 0);
    }
}

#[test]
fn too_few_or_unrelated_differences_are_not_a_pattern() {
    let w = csvs(
        "id,n,t\na,1,x\nb,2,y\nc,3,z\n",
        "id,n,t\na,5,q\nb,9,r\nc,3,s\n",
        "sum n\n",
    );
    assert!(w.view().patterns.is_empty(), "{:?}", w.view().patterns);
}

#[test]
fn accepting_a_pattern_into_a_nearly_full_journal_is_all_or_nothing() {
    let mut w = patterned();
    w.decide("a", Some("m"), 0).unwrap();
    for i in 0..9_997 {
        w.decide("a", Some("m"), (i + 1) % 2).unwrap();
    }
    let before = all(&w);
    let id = w.view().patterns[0].id;
    match w.accept_pattern(id, "right") {
        Ok(n) => assert_eq!((n, w.view().patterns[0].undecided), (3, 0)),
        Err(e) => assert!(all(&w) == before, "refused ({e}) but state changed"),
    }
}

// ---------- sign-off ----------

type Change = fn(&mut Workspace);

#[test]
fn every_kind_of_change_withdraws_the_approval_and_restore_keeps_it_withdrawn() {
    let changes: [(&str, Change); 4] = [
        ("undo", |w| {
            w.undo().unwrap();
        }),
        ("revert", |w| w.revert("a", Some("m")).unwrap()),
        ("same choice again", |w| {
            w.decide("a", Some("m"), 0).unwrap();
        }),
        ("undo and redo", |w| {
            let at = w.undo().unwrap();
            w.decide(&at.key, at.column.as_deref(), 0).unwrap();
        }),
    ];
    for (name, change) in changes {
        let mut w = approved();
        change(&mut w);
        assert_eq!(state(&w), "stale", "{name}");
        assert!(w.approve("Cy").is_err(), "{name}");
        let r = Workspace::restore(&w.save().unwrap()).unwrap();
        assert_eq!(state(&r), "stale", "{name} after restore");
        assert_eq!(r.view().signoff.detail, w.view().signoff.detail);
    }
}

#[test]
fn accepting_a_pattern_or_rules_after_approval_withdraws_it() {
    // Approval is possible with optional conflicts still undecided.
    let setup = || {
        let mut w = csvs(
            "id,n,t\na,1,x\nb,2,y\nc,3,z\n",
            "id,n,t\na,1,X\nb,2,Y\nc,3,Z\n",
            "sum n\n",
        );
        w.submit("Ana").unwrap();
        w.approve("Bo").unwrap();
        w
    };
    let mut w = setup();
    w.accept_pattern(0, "left").unwrap();
    assert_eq!(state(&w), "stale");
    let mut w = setup();
    w.apply_rules("def resolve(k, c, s):\n  return 'left'\n")
        .unwrap();
    assert_eq!(state(&w), "stale");
}

#[test]
fn refused_signoff_commands_change_nothing() {
    let mut w = patterned();
    let before = all(&w);
    assert!(w.submit("Ana").is_err(), "checks are open");
    assert!(w.approve("Bo").is_err());
    assert_eq!(all(&w), before);
    settle(&mut w);
    let before = all(&w);
    for bad in ["", "   ", "a\nb", "a\0", &"x".repeat(65)] {
        assert!(w.submit(bad).is_err(), "{bad:?}");
    }
    assert_eq!(all(&w), before);
    w.submit("  Ana Lee ").unwrap();
    let before = all(&w);
    for bad in [
        "ana lee",
        "ANA LEE",
        "\tAna Lee\n",
        "\u{a0}Ana Lee\u{3000}",
        "",
    ] {
        assert!(w.approve(bad).is_err(), "{bad:?}");
    }
    assert!(w.submit("Cy").is_err());
    assert!(w.decide("a", Some("n"), 9).is_err());
    assert!(w.revert("zz", Some("n")).is_err());
    assert!(w.apply_rules("nonsense(").is_err());
    assert_eq!(all(&w), before);
    w.approve("Bo").unwrap();
    let before = all(&w);
    assert!(w.approve("Cy").is_err());
    assert!(w.submit("Cy").is_err());
    assert_eq!(all(&w), before);
    let r = Workspace::restore(&before.0).unwrap();
    assert_eq!(state(&r), "approved");
    assert_eq!(r.view().signoff.detail, w.view().signoff.detail);
    assert_eq!(r.receipt(&[1; 32]).unwrap(), w.receipt(&[1; 32]).unwrap());
}

/// Each pair is one person's name written two ways.
fn self_approval_accepted(pairs: &[(&str, &str)]) -> Vec<String> {
    let mut accepted = Vec::new();
    for (submitter, approver) in pairs {
        let mut w = patterned();
        settle(&mut w);
        w.submit(submitter).unwrap();
        if w.approve(approver).is_ok() {
            accepted.push(format!("{submitter:?} approved by {approver:?}"));
        }
    }
    accepted
}

/// ADR 31: the approver's name must differ "ignoring case and spacing".
#[test]
fn inner_spacing_does_not_make_a_second_person() {
    let got = self_approval_accepted(&[("Ana Lee", "Ana  Lee"), ("Ana Lee", "Ana\u{a0}Lee")]);
    assert!(got.is_empty(), "{got:?}");
}

#[test]
fn invisible_characters_do_not_make_a_second_person() {
    let got = self_approval_accepted(&[
        ("Ana", "Ana\u{200b}"),
        ("Ana", "A\u{200d}na"),
        ("Ana", "\u{feff}Ana"),
    ]);
    assert!(got.is_empty(), "{got:?}");
}

#[test]
fn the_same_name_in_another_unicode_form_or_case_is_the_same_person() {
    let got = self_approval_accepted(&[("Jos\u{e9}", "Jose\u{301}"), ("Wei\u{df}", "WEISS")]);
    assert!(got.is_empty(), "{got:?}");
}

#[test]
fn an_invisible_name_is_a_blank_name() {
    let mut w = patterned();
    settle(&mut w);
    assert!(w.submit("\u{200b}").is_err(), "{}", w.view().signoff.detail);
}

#[test]
fn a_saved_history_with_self_approval_or_another_state_is_not_approved() {
    let w = approved();
    let saved = w.save().unwrap();
    assert!(Workspace::restore(&forge(&saved, |b| {
        b["signoff"][1]["Approved"]["by"] = "ANA".into();
    }))
    .is_err());
    let r = Workspace::restore(&forge(&saved, |b| {
        b["signoff"][0]["Submitted"]["digest"] = "other".into();
        b["signoff"][1]["Approved"]["digest"] = "other".into();
    }));
    assert!(r.map_or(true, |r| state(&r) != "approved"));
}

/// contexts.md: "nothing submitted while a check is open; ... restore replays the history".
#[test]
fn restore_does_not_accept_a_submission_of_a_state_with_open_checks() {
    let w = patterned();
    let export: Json = serde_json::from_str(&w.export("signoff").unwrap()).unwrap();
    let digest = export["state"].clone();
    let text = forge(&w.save().unwrap(), |b| {
        b["signoff"] = json!([
            {"Submitted": {"by": "Ana", "digest": digest, "entries": 0}},
            {"Approved": {"by": "Bo", "digest": digest}},
        ]);
    });
    if let Ok(r) = Workspace::restore(&text) {
        let v = r.view();
        assert_ne!(
            v.signoff.state, "approved",
            "approved with {} conflicts still able to change a check: {}",
            v.needed, v.signoff.detail
        );
    }
}

/// The exported (and signed) record must not end on an approval that was withdrawn.
#[test]
fn a_withdrawal_is_recorded_even_after_very_many_rounds() {
    let mut w = patterned();
    settle(&mut w);
    let mut choice = 0;
    for _ in 0..499 {
        w.submit("Ana").unwrap();
        choice ^= 1;
        w.decide("a", Some("m"), choice).unwrap();
    }
    w.submit("Ana").unwrap();
    if w.approve("Bo").is_err() {
        return;
    }
    w.decide("a", Some("m"), choice ^ 1).unwrap();
    assert_eq!(state(&w), "stale");
    let record: Json = serde_json::from_str(&w.export("signoff").unwrap()).unwrap();
    let last = record["history"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert!(
        last.get("Invalidated").is_some(),
        "signed record ends with {last}"
    );
}
