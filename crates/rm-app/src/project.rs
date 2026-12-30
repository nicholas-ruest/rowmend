//! Builds the view from the aggregate and the necessity probe.

use crate::view::{CheckView, Choice, FieldView, JournalView, RecordView, View};
use crate::Workspace;
use rm_checks::evaluate;
use rm_merge::{Cell, Side};
use rm_necessity::{necessary, CellRef, PRESENCE};
use rm_resolution::{Address, Event};
use rm_value::{Table, Value};
use std::collections::{BTreeMap, BTreeSet};

fn side(s: Side) -> &'static str {
    match s {
        Side::Base => "base",
        Side::Left => "left",
        Side::Right => "right",
    }
}

fn shown(v: &Value) -> String {
    v.render()
}

/// Source rows by rendered key, so that building the screen stays linear.
struct Keyed<'a> {
    table: &'a Table,
    rows: BTreeMap<String, usize>,
}

impl<'a> Keyed<'a> {
    fn new(table: &'a Table, key: &str) -> Keyed<'a> {
        let rows = table.col(key).map_or_else(BTreeMap::new, |k| {
            table
                .rows
                .iter()
                .enumerate()
                .map(|(i, r)| (r[k].render(), i))
                .collect()
        });
        Keyed { table, rows }
    }

    fn cell(&self, key: &str, column: &str) -> Option<String> {
        let c = self.table.col(column)?;
        self.rows.get(key).map(|&i| shown(&self.table.rows[i][c]))
    }
}

fn describe(e: &Event) -> String {
    let at = |a: &Address| {
        format!(
            "{} · {}",
            a.key,
            a.column.as_deref().unwrap_or("keep record")
        )
    };
    match e {
        Event::Decided {
            at: a,
            value,
            actor,
        } => {
            format!("{actor} set {} to \"{}\"", at(a), value.render())
        }
        Event::Reverted { at: a, actor } => format!("{actor} reopened {}", at(a)),
    }
}

/// `billing_email` reads as "Billing email"; short vowel-less codes as acronyms.
pub(crate) fn label(column: &str) -> String {
    let text = column.replace('_', " ");
    if text.len() <= 4 && !text.contains(['a', 'e', 'i', 'o', 'u']) {
        return text.to_uppercase();
    }
    let mut chars = text.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

pub(crate) fn view(w: &Workspace) -> View {
    let current = w.session.current();
    let original = w.session.base();
    let need = necessary(&current, &w.checks);
    let decided: BTreeSet<CellRef> = w
        .session
        .active()
        .keys()
        .filter_map(|a| {
            let row = original.rows.binary_search_by(|r| r.key.cmp(&a.key)).ok()?;
            let column = match &a.column {
                None => PRESENCE,
                Some(c) => original.columns.iter().position(|x| x == c)?,
            };
            Some(CellRef { row, column })
        })
        .collect();
    let navigator = rm_review::navigator(original, &need, &decided);
    let title_col = original
        .columns
        .iter()
        .position(|c| c == "company" || c == "name");

    let left_rows = Keyed::new(&w.left, &w.inputs.key);
    let right_rows = Keyed::new(&w.right, &w.inputs.key);
    let base_rows = w.base.as_ref().map(|t| Keyed::new(t, &w.inputs.key));
    let records = navigator
        .iter()
        .filter_map(|item| {
            let row = original
                .rows
                .binary_search_by(|r| r.key.cmp(&item.key))
                .ok()?;
            let r = &original.rows[row];
            let fields = std::iter::once((PRESENCE, &r.presence))
                .chain(r.cells.iter().enumerate())
                .filter(|(c, cell)| *c != PRESENCE || matches!(cell, Cell::Open(_)))
                .filter(|(c, _)| *c == PRESENCE || original.columns[*c] != w.inputs.key)
                .map(|(column, cell)| {
                    let at = CellRef { row, column };
                    let name = (column != PRESENCE).then(|| original.columns[column].clone());
                    let from = |t: Option<&Keyed>| match &name {
                        Some(n) => t.and_then(|t| t.cell(&r.key, n)),
                        None => t.map(|t| {
                            let has = t.rows.contains_key(&r.key);
                            if has { "present" } else { "absent" }.to_owned()
                        }),
                    };
                    let (left, right, base) = (
                        from(Some(&left_rows)),
                        from(Some(&right_rows)),
                        from(base_rows.as_ref()),
                    );
                    let address = Address {
                        key: r.key.clone(),
                        column: name.clone(),
                    };
                    let active = w.session.active().get(&address);
                    let choices: Vec<Choice> = match cell {
                        Cell::Settled(_) => Vec::new(),
                        Cell::Open(c) => c
                            .iter()
                            .enumerate()
                            .map(|(index, c)| Choice {
                                index,
                                value: if column == PRESENCE {
                                    if c.value == Value::Bool(true) {
                                        "Keep record"
                                    } else {
                                        "Drop record"
                                    }
                                    .to_owned()
                                } else {
                                    shown(&c.value)
                                },
                                sides: c.sides.iter().map(|s| side(*s).to_owned()).collect(),
                            })
                            .collect(),
                    };
                    let chosen =
                        active.and_then(|(v, _)| cell.domain().iter().position(|d| *d == v));
                    let state = match cell {
                        Cell::Open(_) if active.is_some() => "decided",
                        Cell::Open(_) if need.cells.contains_key(&at) => "needed",
                        Cell::Open(_) => "optional",
                        Cell::Settled(_) if left == right => "same",
                        Cell::Settled(_) => "auto",
                    };
                    let merged = match cell {
                        Cell::Settled(v) => Some(shown(v)),
                        Cell::Open(_) => active.map(|a| shown(&a.0)),
                    };
                    FieldView {
                        label: name
                            .as_deref()
                            .map_or_else(|| "Record exists".to_owned(), label),
                        column: name,
                        left,
                        right,
                        base,
                        merged,
                        state: state.to_owned(),
                        checks: need.cells.get(&at).cloned().unwrap_or_default(),
                        choices,
                        chosen,
                        actor: active.map(|a| a.1.clone()),
                    }
                })
                .collect();
            let title = title_col
                .map(|c| shown(r.cells[c].prefer(Side::Right)))
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| r.key.clone());
            Some(RecordView {
                key: r.key.clone(),
                title,
                fields,
            })
        })
        .collect();

    // A check is shown with an answer only when the filter proves there is just one.
    let rows: Vec<(&str, Vec<&Value>)> = current
        .rows
        .iter()
        .filter(|r| r.presence.prefer(Side::Right) == &Value::Bool(true))
        .map(|r| {
            (
                r.key.as_str(),
                r.cells.iter().map(|c| c.prefer(Side::Right)).collect(),
            )
        })
        .collect();
    let checks = w
        .checks
        .iter()
        .zip(&need.per_check)
        .map(|(c, &n)| CheckView {
            text: c.text.clone(),
            settled: n == 0,
            needed: n,
            answer: if n == 0 {
                evaluate(c, &rows).0
            } else {
                Vec::new()
            },
        })
        .collect();

    let next = rm_review::queue(&current, &need).first().map(|c| {
        let column = (c.column != PRESENCE).then(|| current.columns[c.column].clone());
        (current.rows[c.row].key.clone(), column)
    });
    // The session only ever holds a journal the witness log can record.
    let ledger = w.ledger().ok();
    let journal = w
        .session
        .events()
        .iter()
        .enumerate()
        .map(|(index, e)| JournalView {
            index,
            text: describe(e),
            link: ledger
                .as_ref()
                .map_or_else(String::new, |l| l.link_hex(index)),
        })
        .collect();
    let identical = original.rows.len() - navigator.len();
    View {
        conflicts: original.open_count(),
        needed: need.cells.len(),
        decided: decided.len(),
        identical,
        navigator,
        records,
        checks,
        next,
        journal,
        root: rm_notary::root(&w.entries()),
        report: w.report.clone(),
        patterns: w.pattern_views(),
        signoff: ledger
            .as_ref()
            .map_or_else(Default::default, |l| w.signoff_view(l)),
        activity: ledger.as_ref().map_or_else(Vec::new, |l| w.activity(l)),
    }
}
