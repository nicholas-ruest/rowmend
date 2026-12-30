use super::*;
use rm_value::Table;

fn table(rows: &[[&str; 2]]) -> Table {
    Table {
        columns: vec!["id".into(), "v".into()],
        rows: rows
            .iter()
            .map(|r| r.iter().map(|s| Value::infer(s)).collect())
            .collect(),
    }
}

fn run(base: Option<&[[&str; 2]]>, l: &[[&str; 2]], r: &[[&str; 2]]) -> Merged {
    let (b, l, r) = (base.map(table), table(l), table(r));
    let bi = b.as_ref().map(|b| Indexed::new(b, "id").unwrap());
    merge(
        bi.as_ref(),
        &Indexed::new(&l, "id").unwrap(),
        &Indexed::new(&r, "id").unwrap(),
        &|_, a, b| a == b,
    )
}

#[test]
fn one_sided_change_merges_and_two_sided_conflicts() {
    let m = run(
        Some(&[["1", "a"], ["2", "a"]]),
        &[["1", "b"], ["2", "b"]],
        &[["1", "a"], ["2", "c"]],
    );
    assert_eq!(m.rows[0].cells[1], Cell::Settled(Value::Text("b".into())));
    assert_eq!(m.rows[1].cells[1].domain().len(), 3);
    assert_eq!(m.open_count(), 1);
}

#[test]
fn presence_follows_ancestor() {
    let m = run(
        Some(&[["1", "a"], ["2", "a"]]),
        &[["1", "a"], ["2", "z"]],
        &[["3", "n"]],
    );
    assert_eq!(m.rows[0].presence, Cell::Settled(Value::Bool(false)));
    assert_eq!(
        m.diverged(),
        DivergenceFound {
            records: 3,
            conflicts: m.open_count(),
            dropped: 1
        }
    );
    assert!(matches!(m.rows[1].presence, Cell::Open(_)));
    assert_eq!(m.rows[2].presence, Cell::Settled(Value::Bool(true)));
}

#[test]
fn orphan_without_ancestor_is_a_question() {
    let m = run(None, &[["1", "a"]], &[]);
    assert!(matches!(m.rows[0].presence, Cell::Open(_)));
}
