use super::*;

fn sample() -> Workspace {
    Workspace::open(Workspace::sample_inputs()).unwrap()
}

fn finish(w: &mut Workspace) -> usize {
    let mut n = 0;
    while let Some((key, column)) = w.view().next {
        w.decide(&key, column.as_deref(), 0).unwrap();
        n += 1;
    }
    n
}

#[test]
fn primary_workflow_settles_checks_with_fewer_than_all_reviews() {
    let mut w = sample();
    let start = w.view();
    assert!(start.needed > 0 && start.needed < start.conflicts);
    assert!(w.export("csv").is_err());
    let reviews = finish(&mut w);
    assert!(reviews < start.conflicts);
    let done = w.view();
    assert!(done
        .checks
        .iter()
        .all(|c| c.settled && !c.answer.is_empty()));
    assert!(w.export("csv").unwrap().starts_with("account,"));
    for kind in ["json", "ion", "reverse-left", "reverse-right", "journal"] {
        assert!(!w.export(kind).unwrap().is_empty(), "{kind}");
    }
    assert!(w.export("nope").is_err());
}

#[test]
fn save_restore_and_undo_are_deterministic() {
    let mut w = sample();
    finish(&mut w);
    let saved = w.save().unwrap();
    let again = Workspace::restore(&saved).unwrap();
    assert_eq!(again.view().root, w.view().root);
    assert_eq!(again.export("json").unwrap(), w.export("json").unwrap());
    assert!(Workspace::restore(&saved.replace("reviewer", "intruder")).is_err());
    let before = w.view().decided;
    w.undo().unwrap();
    assert_eq!(w.view().decided, before - 1);
}

#[test]
fn refused_commands_change_nothing() {
    let mut w = sample();
    let root = w.view().root;
    assert!(w.decide("AC-9999", Some("mrr"), 0).is_err());
    assert!(w.decide("AC-1001", Some("mrr"), 9).is_err());
    assert!(w
        .apply_rules("def resolve(k, c, s): return 'sideways'")
        .is_err());
    assert_eq!(w.view().root, root);
    let mut bad = Workspace::sample_inputs();
    bad.right.text = "[{".into();
    assert!(Workspace::open(bad)
        .unwrap_err()
        .0
        .starts_with("New export"));
}

#[test]
fn rules_apply_atomically_and_are_attributed() {
    let mut w = sample();
    let n = w.apply_rules(Workspace::sample_rules()).unwrap();
    assert!(n > 0);
    assert!(w.view().journal.iter().all(|j| j.text.starts_with("rules")));
}

#[test]
fn signed_receipt_accepts_real_files_and_rejects_edits() {
    let mut w = sample();
    assert!(
        w.receipt(&[1; 32]).is_err(),
        "unsettled work cannot be signed"
    );
    finish(&mut w);
    let receipt = w.receipt(&[1; 32]).unwrap();
    let csv = w.export("csv").unwrap();
    assert!(Workspace::verify_receipt(&receipt, csv.as_bytes())
        .unwrap()
        .starts_with("rowmend-merged.csv"));
    assert!(
        Workspace::verify_receipt(&receipt, csv.replace("AC-1001", "AC-0000").as_bytes()).is_err()
    );
    assert!(w
        .view()
        .report
        .iter()
        .any(|l| l.contains("conflicting cells")));
}

#[test]
fn restore_refuses_a_journal_whose_witness_links_disagree() {
    let mut w = sample();
    finish(&mut w);
    let mut body: Snapshot = rm_workspace::load(&w.save().unwrap()).unwrap();
    body.events.pop();
    let forged = rm_workspace::save(&body).unwrap();
    assert!(Workspace::restore(&forged)
        .unwrap_err()
        .0
        .contains("journal"));
}

#[test]
fn deciding_reports_the_checks_it_settles() {
    let mut w = sample();
    let mut settled = 0;
    while let Some((key, column)) = w.view().next {
        settled += w.decide(&key, column.as_deref(), 0).unwrap().len();
    }
    assert_eq!(settled, 2);
}

#[test]
fn a_systematic_difference_is_accepted_as_one_step() {
    let mut w = sample();
    let pattern = w.view().patterns[0].clone();
    assert!(pattern.records >= 3, "{pattern:?}");
    assert!(w.accept_pattern(pattern.id, "base").is_err());
    let decided = w.accept_pattern(pattern.id, "right").unwrap();
    assert_eq!(decided, pattern.records);
    assert_eq!(w.view().patterns[0].undecided, 0);
    let again = Workspace::restore(&w.save().unwrap()).unwrap();
    assert_eq!(again.view().root, w.view().root);
}

#[test]
fn approval_needs_two_people_and_falls_when_the_data_changes() {
    let mut w = sample();
    assert!(w.submit("Ana").is_err());
    finish(&mut w);
    w.submit("Ana").unwrap();
    assert!(w.approve("ana").is_err());
    w.approve("Bo").unwrap();
    let restored = Workspace::restore(&w.save().unwrap()).unwrap();
    assert_eq!(restored.view().signoff.state, "approved");
    w.undo().unwrap();
    assert_eq!(w.view().signoff.state, "stale");
}

#[test]
fn the_plan_preflights_cleanly_until_the_target_drifts() {
    let mut w = sample();
    finish(&mut w);
    let fresh = Workspace::sample_inputs().right.text;
    assert!(w
        .preflight(Format::Json, fresh.clone())
        .unwrap()
        .starts_with("Preflight clean"));
    let moved = fresh
        .replace("\"status\":\"cancelled\"", "\"status\":\"paused\"")
        .replace("\"mrr\":560", "\"mrr\":1");
    let report = w.preflight(Format::Json, moved).unwrap();
    assert!(report.contains("drifted"), "{report}");
    assert!(w.export("plan-sql").unwrap().contains("COMMIT;"));
    assert!(w.preflight(Format::Json, "[".into()).is_err());
}
