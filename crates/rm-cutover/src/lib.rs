//! The change plan for the target system: what to run, what to check first, how to go back.
//!
//! A [`Plan`] is the difference between the new platform's export and the merged result.
//! The plan remembers the rows it was drafted from, so a fresh export taken just before
//! cutover can be checked for any drift since the review ([`Plan::preflight`]), and SQL
//! updates never overwrite a cell that changed meanwhile.
//!
//! Invariants: applying the plan to the rows it was drafted from yields the merged rows,
//! and rolling back yields the drafted-from rows again.
#![forbid(unsafe_code)]

use rm_value::Value;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Rows keyed by identity; cells follow the plan's column order.
pub type Rows = BTreeMap<String, Vec<Value>>;

/// One change to the target.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Step {
    /// Create a missing row.
    Insert {
        /// Row key.
        key: String,
        /// Cells in column order.
        cells: Vec<Value>,
    },
    /// Change one cell.
    Update {
        /// Row key.
        key: String,
        /// Column.
        column: String,
        /// Value expected now.
        from: Value,
        /// Value after.
        to: Value,
    },
    /// Remove a row.
    Delete {
        /// Row key.
        key: String,
        /// Cells expected now.
        cells: Vec<Value>,
    },
}

/// A place where the target no longer matches what was reviewed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Drift {
    /// Row key.
    pub key: String,
    /// Column, or `None` for the row itself.
    pub column: Option<String>,
    /// What was reviewed.
    pub expected: String,
    /// What the fresh export holds.
    pub found: String,
}

/// Domain events of a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CutoverEvent {
    /// The plan was drafted.
    Drafted {
        /// Rows to create.
        inserts: usize,
        /// Cells to change.
        updates: usize,
        /// Rows to remove.
        deletes: usize,
    },
    /// A preflight ran.
    Preflighted {
        /// Differences from the reviewed export.
        drifted: usize,
    },
}

/// Why a plan could not be drafted or applied.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum CutoverError {
    /// Row width does not match the columns.
    #[error("row {0:?} does not have one value per column")]
    Width(String),
    /// A step's expectation does not hold.
    #[error("row {0:?} has drifted since the plan was drafted")]
    Drifted(String),
}

/// The change plan aggregate.
#[derive(Clone, Debug)]
pub struct Plan {
    columns: Vec<String>,
    key_column: String,
    steps: Vec<Step>,
    /// The reviewed target rows the steps were drafted from.
    base: Rows,
}

fn shown(v: &Value) -> String {
    v.render()
}

impl Plan {
    /// Drafts the steps turning `current` into `desired`.
    pub fn draft(
        columns: Vec<String>,
        key_column: &str,
        current: &Rows,
        desired: &Rows,
    ) -> Result<Plan, CutoverError> {
        if let Some((k, _)) = current
            .iter()
            .chain(desired)
            .find(|(_, r)| r.len() != columns.len())
        {
            return Err(CutoverError::Width(k.clone()));
        }
        let mut steps = Vec::new();
        for (key, cells) in desired {
            match current.get(key) {
                None => steps.push(Step::Insert {
                    key: key.clone(),
                    cells: cells.clone(),
                }),
                Some(now) => {
                    for ((column, from), to) in columns.iter().zip(now).zip(cells) {
                        if from != to {
                            steps.push(Step::Update {
                                key: key.clone(),
                                column: column.clone(),
                                from: from.clone(),
                                to: to.clone(),
                            });
                        }
                    }
                }
            }
        }
        for (key, cells) in current {
            if !desired.contains_key(key) {
                steps.push(Step::Delete {
                    key: key.clone(),
                    cells: cells.clone(),
                });
            }
        }
        Ok(Plan {
            columns,
            key_column: key_column.to_owned(),
            steps,
            base: current.clone(),
        })
    }

    /// The steps in order: inserts and updates by key, then deletes.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// Drafting event.
    pub fn drafted(&self) -> CutoverEvent {
        let count = |f: fn(&Step) -> bool| self.steps.iter().filter(|s| f(s)).count();
        CutoverEvent::Drafted {
            inserts: count(|s| matches!(s, Step::Insert { .. })),
            updates: count(|s| matches!(s, Step::Update { .. })),
            deletes: count(|s| matches!(s, Step::Delete { .. })),
        }
    }

    fn column(&self, name: &str) -> usize {
        self.columns.iter().position(|c| c == name).unwrap_or(0)
    }

    /// Everything that differs between the reviewed export and a fresh one. A change to a
    /// cell no step touches still matters: the decisions were made looking at the old value.
    pub fn preflight(&self, fresh: &Rows) -> (Vec<Drift>, CutoverEvent) {
        let mut drift = Vec::new();
        let mut note = |key: &String, column: Option<&String>, expected: String, found: String| {
            drift.push(Drift {
                key: key.clone(),
                column: column.cloned(),
                expected,
                found,
            });
        };
        for (key, was) in &self.base {
            let Some(now) = fresh.get(key) else {
                note(key, None, "the reviewed row".into(), "no row".into());
                continue;
            };
            for ((column, a), b) in self.columns.iter().zip(was).zip(now) {
                if a != b {
                    note(key, Some(column), shown(a), shown(b));
                }
            }
        }
        for key in fresh.keys().filter(|k| !self.base.contains_key(*k)) {
            note(key, None, "no row".into(), "a new row".into());
        }
        let event = CutoverEvent::Preflighted {
            drifted: drift.len(),
        };
        (drift, event)
    }

    fn run(&self, rows: &Rows) -> Rows {
        let mut out = rows.clone();
        for step in &self.steps {
            match step {
                Step::Insert { key, cells } => {
                    out.insert(key.clone(), cells.clone());
                }
                Step::Update {
                    key, column, to, ..
                } => {
                    if let Some(r) = out.get_mut(key) {
                        r[self.column(column)] = to.clone();
                    }
                }
                Step::Delete { key, .. } => {
                    out.remove(key);
                }
            }
        }
        out
    }

    /// Applies every step to `rows`, or nothing if they drifted from the reviewed rows.
    pub fn apply(&self, rows: &Rows) -> Result<Rows, CutoverError> {
        match self.preflight(rows).0.first() {
            Some(d) => Err(CutoverError::Drifted(d.key.clone())),
            None => Ok(self.run(rows)),
        }
    }

    /// The plan that undoes this one.
    pub fn rollback(&self) -> Plan {
        let steps = self
            .steps
            .iter()
            .rev()
            .map(|s| match s.clone() {
                Step::Insert { key, cells } => Step::Delete { key, cells },
                Step::Delete { key, cells } => Step::Insert { key, cells },
                Step::Update {
                    key,
                    column,
                    from,
                    to,
                } => Step::Update {
                    key,
                    column,
                    from: to,
                    to: from,
                },
            })
            .collect();
        Plan {
            columns: self.columns.clone(),
            key_column: self.key_column.clone(),
            steps,
            base: self.run(&self.base),
        }
    }

    /// Plan and rollback as JSON.
    pub fn json(&self) -> String {
        serde_json::json!({
            "key": self.key_column,
            "columns": self.columns,
            "apply": self.steps,
            "rollback": self.rollback().steps,
        })
        .to_string()
    }

    /// ANSI SQL for a table holding these columns. Review it before running: column types
    /// and the table name are yours.
    pub fn sql(&self, table: &str) -> String {
        let ident = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        let lit = |v: &Value| match v {
            Value::Null => "NULL".to_owned(),
            Value::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_owned(),
            Value::Num(d) => d.to_string(),
            Value::Text(t) => format!("'{}'", t.replace('\0', "").replace('\'', "''")),
        };
        let table = ident(table);
        let key = ident(&self.key_column);
        let at = |k: &str| format!("{key} = {}", lit(&Value::Text(k.to_owned())));
        let mut out = String::from("BEGIN;\n");
        for step in &self.steps {
            out += &match step {
                Step::Insert { cells, .. } => format!(
                    "INSERT INTO {table} ({}) VALUES ({});\n",
                    self.columns
                        .iter()
                        .map(|c| ident(c))
                        .collect::<Vec<_>>()
                        .join(", "),
                    cells.iter().map(lit).collect::<Vec<_>>().join(", ")
                ),
                Step::Update {
                    key: k,
                    column,
                    from,
                    to,
                } => format!(
                    "UPDATE {table} SET {c} = {} WHERE {} AND {c} IS NOT DISTINCT FROM {};\n",
                    lit(to),
                    at(k),
                    lit(from),
                    c = ident(column)
                ),
                Step::Delete { key: k, .. } => format!("DELETE FROM {table} WHERE {};\n", at(k)),
            };
        }
        out + "COMMIT;\n"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(v: &[(&str, &str)]) -> Rows {
        v.iter()
            .map(|(k, n)| {
                (
                    (*k).to_owned(),
                    vec![Value::Text((*k).into()), Value::infer(n)],
                )
            })
            .collect()
    }

    fn plan() -> (Plan, Rows, Rows) {
        let now = rows(&[("a", "1"), ("b", "2"), ("c", "3")]);
        let want = rows(&[("a", "1"), ("b", "O'Hara"), ("d", "4")]);
        let p = Plan::draft(vec!["id".into(), "n".into()], "id", &now, &want).unwrap();
        (p, now, want)
    }

    #[test]
    fn apply_then_rollback_is_identity() {
        let (p, now, want) = plan();
        assert_eq!(p.apply(&now).unwrap(), want);
        assert_eq!(p.rollback().apply(&want).unwrap(), now);
        assert_eq!(
            p.drafted(),
            CutoverEvent::Drafted {
                inserts: 1,
                updates: 1,
                deletes: 1
            }
        );
    }

    #[test]
    fn drift_blocks_application_and_is_named() {
        let (p, mut now, _) = plan();
        now.get_mut("b").unwrap()[1] = Value::infer("9");
        let (drift, event) = p.preflight(&now);
        assert_eq!((drift[0].key.as_str(), drift[0].found.as_str()), ("b", "9"));
        assert_eq!(event, CutoverEvent::Preflighted { drifted: 1 });
        assert_eq!(p.apply(&now), Err(CutoverError::Drifted("b".into())));
    }

    #[test]
    fn sql_quotes_values_and_guards_the_old_one() {
        let sql = plan().0.sql("acc\"ounts");
        assert!(sql.contains("UPDATE \"acc\"\"ounts\" SET \"n\" = 'O''Hara' WHERE \"id\" = 'b' AND \"n\" IS NOT DISTINCT FROM 2;"));
        assert!(sql.starts_with("BEGIN;") && sql.ends_with("COMMIT;\n"));
    }
}
