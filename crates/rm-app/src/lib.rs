//! Application service: commands in, view out. A refused command changes nothing.
#![forbid(unsafe_code)]

mod project;
mod view;

pub use view::{CheckView, Choice, FieldView, JournalView, RecordView, View};

use rm_checks::Check;
use rm_identity::Indexed;
use rm_merge::{merge, Side};
use rm_resolution::{Address, Event, Session};
use rm_schema::Mapping;
use rm_value::Table;
use serde::{Deserialize, Serialize};

/// Export encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// Comma separated.
    Csv,
    /// Array of objects.
    Json,
    /// Amazon Ion.
    Ion,
}

/// One uploaded export.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Source {
    /// Encoding.
    pub format: Format,
    /// Contents.
    pub text: String,
}

/// Everything needed to rebuild a workspace.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inputs {
    /// Legacy export.
    pub left: Source,
    /// New export.
    pub right: Source,
    /// Optional common ancestor.
    pub base: Option<Source>,
    /// Key column after renames.
    pub key: String,
    /// Mapping rules.
    pub mapping: String,
    /// Cutover checks.
    pub checks: String,
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    inputs: Inputs,
    events: Vec<Event>,
    witness: Vec<rm_witness::Link>,
}

/// A refusal, already phrased for the user.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct Refused(pub String);

fn refuse(e: impl std::fmt::Display) -> Refused {
    Refused(e.to_string())
}

fn read(name: &str, s: &Source) -> Result<Table, Refused> {
    match s.format {
        Format::Csv => rm_ingest_csv::read(&s.text).map_err(refuse),
        Format::Json => rm_ingest_json::read(&s.text).map_err(refuse),
        Format::Ion => rm_ingest_ion::read(s.text.as_bytes()).map_err(refuse),
    }
    .map_err(|e| Refused(format!("{name} export: {e}")))
}

/// A loaded reconciliation.
#[derive(Clone, Debug)]
pub struct Workspace {
    inputs: Inputs,
    left: Table,
    right: Table,
    base: Option<Table>,
    checks: Vec<Check>,
    session: Session,
    report: Vec<String>,
}

impl Workspace {
    /// Ingests, aligns, matches and merges the exports.
    pub fn open(inputs: Inputs) -> Result<Workspace, Refused> {
        let mapping = Mapping::parse(&inputs.mapping).map_err(refuse)?;
        let load = |name: &str, s: &Source| -> Result<Table, Refused> {
            mapping
                .apply(&read(name, s)?)
                .map_err(|e| Refused(format!("{name} export: {e}")))
        };
        let left = load("Legacy", &inputs.left)?;
        let right = load("New", &inputs.right)?;
        let base = inputs
            .base
            .as_ref()
            .map(|s| load("Snapshot", s))
            .transpose()?;
        let index = |name: &str, t| {
            Indexed::new(t, &inputs.key).map_err(|e| Refused(format!("{name} export: {e}")))
        };
        let l = index("Legacy", &left)?;
        let r = index("New", &right)?;
        let b = base.as_ref().map(|t| index("Snapshot", t)).transpose()?;
        let merged = merge(b.as_ref(), &l, &r, &|c, x, y| mapping.same(c, x, y));
        if merged.columns.len() > rm_value::MAX_COLS || merged.rows.len() > rm_value::MAX_ROWS {
            return Err(Refused("the merged result exceeds the size limits".into()));
        }
        let checks = rm_checks::parse(&inputs.checks, &merged.columns).map_err(refuse)?;
        if checks.is_empty() {
            return Err(Refused("add at least one cutover check".into()));
        }
        Ok(Workspace {
            session: Session::new(merged),
            inputs,
            left,
            right,
            base,
            checks,
        })
    }

    /// The current screen.
    pub fn view(&self) -> View {
        project::view(self)
    }

    fn entries(&self) -> Vec<Vec<u8>> {
        self.session
            .events()
            .iter()
            .map(|e| serde_json::to_vec(e).unwrap_or_default())
            .collect()
    }

    /// Picks candidate `choice` for a conflict.
    pub fn decide(
        &mut self,
        key: &str,
        column: Option<&str>,
        choice: usize,
    ) -> Result<(), Refused> {
        let at = Address {
            key: key.to_owned(),
            column: column.map(str::to_owned),
        };
        let value = self
            .session
            .conflict(&at)
            .and_then(|c| c.domain().get(choice).map(|v| (*v).clone()))
            .ok_or_else(|| Refused("that choice does not exist".into()))?;
        // Changing an existing decision is a revert followed by a decision, both journalled.
        if self.session.active().contains_key(&at) {
            self.session.revert(&at, "reviewer").map_err(refuse)?;
        }
        self.session
            .decide(at, value, "reviewer")
            .map(|_| ())
            .map_err(refuse)
    }

    /// Reopens one decision.
    pub fn revert(&mut self, key: &str, column: Option<&str>) -> Result<(), Refused> {
        let at = Address {
            key: key.to_owned(),
            column: column.map(str::to_owned),
        };
        self.session
            .revert(&at, "reviewer")
            .map(|_| ())
            .map_err(refuse)
    }

    /// Reopens the most recent decision that is still in force.
    pub fn undo(&mut self) -> Result<Address, Refused> {
        let at = self
            .session
            .events()
            .iter()
            .rev()
            .find_map(|e| match e {
                Event::Decided { at, .. } if self.session.active().contains_key(at) => {
                    Some(at.clone())
                }
                _ => None,
            })
            .ok_or_else(|| Refused("there is nothing to undo".into()))?;
        self.session.revert(&at, "reviewer").map_err(refuse)?;
        Ok(at)
    }

    /// Applies Starlark rules to undecided conflicts; all or nothing.
    pub fn apply_rules(&mut self, source: &str) -> Result<usize, Refused> {
        let proposals = rm_policy::propose(source, &self.session.current()).map_err(refuse)?;
        let mut next = self.session.clone();
        let count = proposals.len();
        for p in proposals {
            let at = Address {
                key: p.key,
                column: p.column,
            };
            next.decide(at, p.value, "rules").map_err(refuse)?;
        }
        self.session = next;
        Ok(count)
    }

    /// `csv`, `json`, `ion`, `reverse-left`, `reverse-right` or `journal`.
    pub fn export(&self, kind: &str) -> Result<String, Refused> {
        if kind == "journal" {
            let entries = self.entries();
            let receipts: Result<Vec<_>, _> = (0..entries.len())
                .map(|i| rm_notary::receipt(&entries, i))
                .collect();
            let doc = serde_json::json!({ "root": rm_notary::root(&entries), "receipts": receipts.map_err(refuse)? });
            return serde_json::to_string_pretty(&doc).map_err(refuse);
        }
        let open = self.view().needed;
        if open > 0 {
            return Err(Refused(format!(
                "{open} conflicts can still change a check; decide them before exporting"
            )));
        }
        let output = rm_patch::materialize(&self.session.current(), Side::Right);
        let source = |t: &Table| -> rm_patch::SourceRows {
            let k = t.col(&self.inputs.key).unwrap_or(0);
            let mut rows: rm_patch::SourceRows = t
                .rows
                .iter()
                .map(|r| {
                    let cells = output
                        .columns
                        .iter()
                        .map(|c| t.col(c).map_or(rm_value::Value::Null, |i| r[i].clone()));
                    (r[k].render(), cells.collect())
                })
                .collect();
            rows.sort_by(|a, b| a.0.cmp(&b.0));
            rows
        };
        let reverse = |t: &Table| -> Result<String, Refused> {
            let rows = source(t);
            let steps = rm_patch::inverse(&output, &rows);
            if rm_patch::undo(&output, &steps) != rows {
                return Err(Refused("reverse patch failed its round-trip check".into()));
            }
            serde_json::to_string_pretty(
                &serde_json::json!({ "steps": steps, "defaulted": output.defaulted }),
            )
            .map_err(refuse)
        };
        match kind {
            "csv" => Ok(rm_export::csv(&output)),
            "json" => Ok(rm_export::json(&output)),
            "ion" => rm_export::ion(&output).map_err(refuse),
            "reverse-left" => reverse(&self.left),
            "reverse-right" => reverse(&self.right),
            _ => Err(Refused("unknown export".into())),
        }
    }

    /// Durable snapshot.
    pub fn save(&self) -> Result<String, Refused> {
        rm_workspace::save(&Snapshot {
            inputs: self.inputs.clone(),
            events: self.session.events().to_vec(),
        })
        .map_err(refuse)
    }

    /// Rebuilds from a snapshot by replaying every decision through the aggregate.
    pub fn restore(text: &str) -> Result<Workspace, Refused> {
        let s: Snapshot = rm_workspace::load(text).map_err(refuse)?;
        let mut w = Workspace::open(s.inputs)?;
        w.session = Session::replay(w.session.base().clone(), &s.events).map_err(refuse)?;
        rm_witness::verify(&rm_witness::chain(&w.entries()), &w.entries()).map_err(refuse)?;
        Ok(w)
    }

    /// The synthetic billing cutover shown on first load.
    pub fn sample_inputs() -> Inputs {
        Inputs {
            left: Source {
                format: Format::Csv,
                text: rm_sample::LEFT_CSV.into(),
            },
            right: Source {
                format: Format::Json,
                text: rm_sample::RIGHT_JSON.into(),
            },
            base: Some(Source {
                format: Format::Csv,
                text: rm_sample::BASE_CSV.into(),
            }),
            key: rm_sample::KEY.into(),
            mapping: rm_sample::MAPPING.into(),
            checks: rm_sample::CHECKS.into(),
        }
    }

    /// Example rule file.
    pub fn sample_rules() -> &'static str {
        rm_sample::RULES
    }
}

#[cfg(test)]
mod tests;
