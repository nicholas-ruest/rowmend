//! Application service: commands in, view out. A refused command changes nothing.
#![forbid(unsafe_code)]

mod activity;
mod cutover;
mod export;
mod project;
mod review;
mod view;

pub use view::{
    CheckView, Choice, FieldView, JournalView, PatternView, RecordView, SignoffView, View,
};

use rm_checks::Check;
use rm_identity::Indexed;
use rm_merge::merge;
use rm_pattern::PatternBook;
use rm_resolution::{Address, Event, Session};
use rm_schema::Mapping;
use rm_signoff::{Signoff, SignoffEvent, Standing};
use rm_value::Table;
use rm_witness::{Kind, Ledger};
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
    signoff: Vec<SignoffEvent>,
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
    patterns: PatternBook,
    signoff: Signoff,
    binding: String,
}

impl Workspace {
    /// Ingests, aligns, matches and merges the exports.
    pub fn open(inputs: Inputs) -> Result<Workspace, Refused> {
        let mapping = Mapping::parse(&inputs.mapping).map_err(refuse)?;
        let mut report = Vec::new();
        let mut load = |name: &str, s: &Source| -> Result<Table, Refused> {
            let raw = read(name, s)?;
            let aligned = mapping
                .apply(&raw)
                .map_err(|e| Refused(format!("{name} export: {e}")))?;
            let did = mapping.aligned(&raw, &aligned);
            report.push(format!(
                "{name}: {} rows, {} columns renamed, {} ignored",
                aligned.rows.len(),
                did.renamed,
                did.ignored
            ));
            Ok(aligned)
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
        report.push(format!(
            "Matched by {}: {} legacy keys, {} new keys",
            inputs.key,
            l.identified().rows,
            r.identified().rows
        ));
        let found = merged.diverged();
        report.push(format!(
            "{} records, {} conflicting cells, {} dropped because one side deleted them unchanged",
            found.records, found.conflicts, found.dropped
        ));
        report.extend(
            rm_profile::Profile::of(&left, &right, base.as_ref())
                .events()
                .iter()
                .map(ToString::to_string),
        );
        let binding = rm_workspace::fingerprint(&inputs).map_err(refuse)?;
        let patterns = PatternBook::detect(&merged);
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
            report,
            patterns,
            signoff: Signoff::default(),
            binding,
        })
    }

    /// The current screen.
    pub fn view(&self) -> View {
        project::view(self)
    }

    fn entries(&self) -> Vec<Vec<u8>> {
        self.witnessed().into_iter().map(|e| e.1).collect()
    }

    fn witnessed(&self) -> Vec<(Kind, Vec<u8>)> {
        self.session
            .events()
            .iter()
            .map(|e| {
                let kind = match e {
                    Event::Decided { .. } => Kind::Decision,
                    Event::Reverted { .. } => Kind::Reopening,
                };
                (kind, serde_json::to_vec(e).unwrap_or_default())
            })
            .collect()
    }

    /// The digest an approval is bound to: inputs plus the whole journal.
    fn state_digest(&self) -> String {
        format!("{}:{}", self.binding, rm_notary::root(&self.entries()))
    }

    /// The journal written through the witness log.
    fn ledger(&self) -> Result<Ledger, Refused> {
        Ledger::record(&self.binding, &self.witnessed()).map_err(refuse)
    }

    /// Installs a new journal; an approval of the old state falls.
    fn commit(&mut self, next: Session) {
        self.session = next;
        if matches!(
            self.signoff.standing(),
            Standing::Submitted { .. } | Standing::Approved { .. }
        ) {
            let digest = self.state_digest();
            self.signoff.observe(&digest);
        }
    }

    fn probe(&self) -> rm_necessity::Necessity {
        rm_necessity::necessary(&self.session.current(), &self.checks)
    }

    /// Picks candidate `choice` for a conflict; returns the checks it settled.
    pub fn decide(
        &mut self,
        key: &str,
        column: Option<&str>,
        choice: usize,
    ) -> Result<Vec<String>, Refused> {
        let before = self.probe();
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
        // Work on a copy so that a refused decision leaves the earlier one in force.
        let mut next = self.session.clone();
        if next.active().contains_key(&at) {
            next.revert(&at, "reviewer").map_err(refuse)?;
        }
        next.decide(at, value, "reviewer").map_err(refuse)?;
        self.commit(next);
        Ok(rm_necessity::newly_settled(&before, &self.probe())
            .iter()
            .map(|e| self.checks[e.check].text.clone())
            .collect())
    }

    /// Reopens one decision.
    pub fn revert(&mut self, key: &str, column: Option<&str>) -> Result<(), Refused> {
        let at = Address {
            key: key.to_owned(),
            column: column.map(str::to_owned),
        };
        let mut next = self.session.clone();
        next.revert(&at, "reviewer").map_err(refuse)?;
        self.commit(next);
        Ok(())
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
        self.revert(&at.key, at.column.as_deref())?;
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
        self.commit(next);
        Ok(count)
    }

    /// Durable snapshot.
    pub fn save(&self) -> Result<String, Refused> {
        rm_workspace::save(&Snapshot {
            inputs: self.inputs.clone(),
            events: self.session.events().to_vec(),
            witness: self.ledger()?.links(),
            signoff: self.signoff.events().to_vec(),
        })
        .map_err(refuse)
    }

    /// Rebuilds from a snapshot by replaying every decision through the aggregate.
    pub fn restore(text: &str) -> Result<Workspace, Refused> {
        let s: Snapshot = rm_workspace::load(text).map_err(refuse)?;
        let mut w = Workspace::open(s.inputs)?;
        w.session = Session::replay(w.session.base().clone(), &s.events).map_err(refuse)?;
        Ledger::verify(&s.witness, &w.binding, &w.witnessed()).map_err(refuse)?;
        w.signoff = Signoff::replay(&s.signoff).map_err(refuse)?;
        let digest = w.state_digest();
        w.signoff.observe(&digest);
        // A file cannot carry a submission the commands would have refused.
        if matches!(
            w.signoff.standing(),
            Standing::Submitted { .. } | Standing::Approved { .. }
        ) && !w.probe().cells.is_empty()
        {
            return Err(Refused(
                "the saved sign-off covers a state with open checks".into(),
            ));
        }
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

    /// Parse and lint diagnostics for a rule file.
    pub fn lint_rules(source: &str) -> Vec<rm_policy::Diagnostic> {
        rm_policy::check(source)
    }

    /// Example rule file.
    pub fn sample_rules() -> &'static str {
        rm_sample::RULES
    }
}

#[cfg(test)]
mod tests;
