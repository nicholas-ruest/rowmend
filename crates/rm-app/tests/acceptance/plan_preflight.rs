//! Change plan, SQL, preflight and key typing, black box.

use crate::cutover_signoff::{all, csvs, open, settle, src};
use crate::oracle::*;
use rm_app::{Format, Source, Workspace};
use serde_json::Value as Json;

fn cell(v: &Json) -> String {
    if v == "Null" {
        String::new()
    } else if let Some(n) = v.get("Num") {
        (n.as_i64().unwrap() / 10_000).to_string()
    } else {
        v["Text"].as_str().unwrap().to_owned()
    }
}

/// My own interpreter of the plan; `from` and deleted cells must match.
fn run(steps: &Json, columns: &[String], rows: &mut Data) {
    for s in steps.as_array().unwrap() {
        let key = s["key"].as_str().unwrap().to_owned();
        let at = |name: &str| COLS.iter().position(|c| *c == name);
        match s["op"].as_str().unwrap() {
            "update" => {
                let c = at(s["column"].as_str().unwrap()).expect("key column updated");
                let row = rows.get_mut(&key).unwrap();
                assert_eq!(row[c], cell(&s["from"]));
                row[c] = cell(&s["to"]);
            }
            op => {
                let mut row = Row::default();
                for (name, v) in columns.iter().zip(s["cells"].as_array().unwrap()) {
                    if let Some(c) = at(name) {
                        row[c] = cell(v);
                    }
                }
                if op == "insert" {
                    assert!(rows.insert(key, row).is_none());
                } else {
                    assert_eq!(rows.remove(&key), Some(row));
                }
            }
        }
    }
}

fn parse_csv(text: &str) -> Data {
    text.lines()
        .skip(1)
        .map(|l| {
            let c: Vec<String> = l.split(',').map(String::from).collect();
            (c[0].clone(), c[1..].to_vec().try_into().unwrap())
        })
        .collect()
}

#[test]
fn plan_reaches_the_merged_rows_rolls_back_and_preflights() {
    let mut r = Rng(4242);
    for trial in 0..120 {
        let (b, l, t) = random_sets(&mut r);
        if l.is_empty() || t.is_empty() {
            continue;
        }
        let mut w = Workspace::open(inputs(Some(&b), &l, &t, CHECKS[trial % 5])).unwrap();
        while let Some((k, c)) = w.view().next {
            let choice = r.below(2) as usize;
            w.decide(&k, c.as_deref(), choice).unwrap();
        }
        let plan: Json = serde_json::from_str(&w.export("plan").unwrap()).unwrap();
        let columns: Vec<String> = serde_json::from_value(plan["columns"].clone()).unwrap();
        let mut rows = t.clone();
        run(&plan["apply"], &columns, &mut rows);
        assert_eq!(rows, parse_csv(&w.export("csv").unwrap()), "trial {trial}");
        run(&plan["rollback"], &columns, &mut rows);
        assert_eq!(rows, t, "trial {trial}");

        let same = csv(&t);
        let clean = w.preflight(same.format, same.text).unwrap();
        assert!(clean.starts_with("Preflight clean"), "{clean}");
        let mut moved = t.clone();
        let (k, row) = moved.iter_mut().next_back().unwrap();
        row[3] = "zz".into();
        let k = k.clone();
        let drift = w.preflight(Format::Csv, csv(&moved).text).unwrap();
        assert!(
            drift.contains("drifted") && drift.contains(&k) && drift.contains("zz"),
            "{drift}"
        );
    }
}

fn assert_unchanged_target_is_clean(w: &mut Workspace, target: Source) {
    settle(w);
    let before = all(w);
    let got = w.preflight(target.format, target.text);
    assert!(
        matches!(&got, Ok(m) if m.starts_with("Preflight clean")),
        "unchanged target export: {got:?}"
    );
    assert_eq!(all(w), before);
}

#[test]
fn unchanged_target_is_clean_when_legacy_has_an_extra_column() {
    let right = src(Format::Csv, "id,n\na,1\nb,2\n");
    let mut w = open(
        src(Format::Csv, "id,n,old\na,1,x\nb,2,y\n"),
        right.clone(),
        "",
        "sum n",
    );
    assert_unchanged_target_is_clean(&mut w, right);
}

#[test]
fn unchanged_target_is_clean_with_renames_ignores_and_a_new_column() {
    let right = src(
        Format::Json,
        r#"[{"ID":"a","N":1,"junk":2,"extra":"e"},{"ID":"b","N":3,"junk":4,"extra":null}]"#,
    );
    let mut w = open(
        src(Format::Csv, "id,n\na,1\nb,2\n"),
        right.clone(),
        "rename ID -> id\nrename N -> n\nignore junk",
        "sum n",
    );
    assert_unchanged_target_is_clean(&mut w, right);
}

#[test]
fn refused_preflight_changes_nothing_and_odd_text_stays_quoted() {
    let mut w = csvs(
        "id,n,\"we\"\"ird\"\na,1,\"O'Hara'); DROP TABLE t;--\"\nb,2,\"line\nbreak\"\n",
        "id,n,\"we\"\"ird\"\na,1,x\nb,2,\"\"\n",
        "count where n > 0",
    );
    settle(&mut w);
    w.decide("a", Some("we\"ird"), 0).unwrap();
    w.decide("b", Some("we\"ird"), 0).unwrap();
    let sql = w.export("plan-sql").unwrap();
    assert!(
        sql.contains("\"we\"\"ird\" = 'O''Hara''); DROP TABLE t;--'"),
        "{sql}"
    );
    assert!(
        sql.contains("\"we\"\"ird\" IS NOT DISTINCT FROM NULL"),
        "{sql}"
    );
    let before = all(&w);
    for bad in [
        "",
        "id,n\n",
        "id\na\n",
        "id,n,\"we\"\"ird\"\na,1,x\na,1,x\n",
    ] {
        assert!(w.preflight(Format::Csv, bad.into()).is_err(), "{bad:?}");
    }
    assert!(w.preflight(Format::Json, "{".into()).is_err());
    let gone = w
        .preflight(Format::Csv, "id,n,\"we\"\"ird\"\n".into())
        .unwrap();
    assert!(gone.contains("drifted: 2"), "{gone}");
    assert_eq!(all(&w), before);
}

/// Numeric ids: text in one export, a number in the other. The key matches the rows, so it
/// must not appear as a conflict no screen field offers.
#[test]
fn numeric_keys_typed_differently_leave_no_hidden_conflict() {
    let w = open(
        src(Format::Csv, "id,n\n1,5\n2,6\n"),
        src(Format::Json, r#"[{"id":"1","n":5},{"id":"2","n":6}]"#),
        "",
        "sum n",
    );
    let v = w.view();
    let offered = v
        .records
        .iter()
        .flat_map(|r| &r.fields)
        .filter(|f| !f.choices.is_empty())
        .count();
    assert_eq!(
        v.conflicts, offered,
        "{} conflicts counted, {offered} offered for decision; report: {:?}",
        v.conflicts, v.report
    );
}

/// The same numeric ids, with a check that reads the key: the suggested next record must be
/// one the screen lets a person decide.
#[test]
fn numeric_keys_typed_differently_do_not_block_on_an_undecidable_cell() {
    let w = open(
        src(Format::Csv, "id,n\n1,5\n2,6\n"),
        src(Format::Json, r#"[{"id":"1","n":5},{"id":"2","n":6}]"#),
        "",
        "distinct id",
    );
    let v = w.view();
    if let Some((key, column)) = &v.next {
        let offered = v.records.iter().filter(|r| &r.key == key).any(|r| {
            r.fields
                .iter()
                .any(|f| &f.column == column && !f.choices.is_empty())
        });
        assert!(
            offered,
            "needed = {}, next = {key} {column:?} has no field with choices; export: {:?}",
            v.needed,
            w.export("csv").map(|_| ()).map_err(|e| e.0)
        );
    }
}
