//! The resolution aggregate: decisions are appended, reverts are appended, nothing is erased.
#![forbid(unsafe_code)]

use rm_merge::{Cell, Merged};
use rm_value::Value;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Upper bound on journal length.
pub const MAX_EVENTS: usize = 20_000;

/// A cell address by row key and column name; `column: None` means row presence.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Address {
    /// Row key.
    pub key: String,
    /// Column name, or `None` for existence.
    pub column: Option<String>,
}

/// A journal entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// A candidate was chosen.
    Decided {
        /// Cell.
        at: Address,
        /// Chosen candidate.
        value: Value,
        /// `reviewer` or `policy`.
        actor: String,
    },
    /// A previous decision was withdrawn.
    Reverted {
        /// Cell reopened.
        at: Address,
        /// Who withdrew it.
        actor: String,
    },
}

/// Why a command was refused.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ResolveError {
    /// No conflicting cell there.
    #[error("there is no open conflict at that address")]
    NotOpen,
    /// The value is not one of the candidates.
    #[error("that value is not held by any export")]
    NotCandidate,
    /// Already decided; revert first.
    #[error("already decided; revert it first")]
    Decided,
    /// Nothing to revert.
    #[error("there is no decision to revert")]
    NothingToRevert,
    /// Journal full.
    #[error("the decision journal is full")]
    Full,
}

/// Merged data plus its decision journal.
#[derive(Clone, Debug)]
pub struct Session {
    base: Merged,
    events: Vec<Event>,
    active: BTreeMap<Address, (Value, String)>,
}

impl Session {
    /// Starts with an empty journal.
    pub fn new(base: Merged) -> Session {
        Session {
            base,
            events: Vec::new(),
            active: BTreeMap::new(),
        }
    }

    /// The undecided merge as ingested.
    pub fn base(&self) -> &Merged {
        &self.base
    }

    /// Journal in order.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// Live decisions with their actor.
    pub fn active(&self) -> &BTreeMap<Address, (Value, String)> {
        &self.active
    }

    /// The conflicting cell at an address, if any.
    pub fn conflict(&self, at: &Address) -> Option<&Cell> {
        let row = &self.base.rows[self
            .base
            .rows
            .binary_search_by(|r| r.key.cmp(&at.key))
            .ok()?];
        let cell = match &at.column {
            None => &row.presence,
            Some(c) => &row.cells[self.base.columns.iter().position(|x| x == c)?],
        };
        matches!(cell, Cell::Open(_)).then_some(cell)
    }

    /// Records a choice among the candidates.
    pub fn decide(
        &mut self,
        at: Address,
        value: Value,
        actor: &str,
    ) -> Result<&Event, ResolveError> {
        let cell = self.conflict(&at).ok_or(ResolveError::NotOpen)?;
        if !cell.domain().contains(&&value) {
            return Err(ResolveError::NotCandidate);
        }
        if self.active.contains_key(&at) {
            return Err(ResolveError::Decided);
        }
        // Keep room to reopen every live decision, including this one.
        if self.events.len() + self.active.len() + 2 > MAX_EVENTS {
            return Err(ResolveError::Full);
        }
        self.push(Event::Decided {
            at: at.clone(),
            value: value.clone(),
            actor: actor.to_owned(),
        })?;
        self.active.insert(at, (value, actor.to_owned()));
        Ok(&self.events[self.events.len() - 1])
    }

    /// Reopens a decided cell by appending a compensating event.
    pub fn revert(&mut self, at: &Address, actor: &str) -> Result<&Event, ResolveError> {
        if !self.active.contains_key(at) {
            return Err(ResolveError::NothingToRevert);
        }
        self.push(Event::Reverted {
            at: at.clone(),
            actor: actor.to_owned(),
        })?;
        self.active.remove(at);
        Ok(&self.events[self.events.len() - 1])
    }

    fn push(&mut self, e: Event) -> Result<(), ResolveError> {
        if self.events.len() >= MAX_EVENTS {
            return Err(ResolveError::Full);
        }
        self.events.push(e);
        Ok(())
    }

    /// Re-applies a saved journal through the same rules.
    pub fn replay(base: Merged, events: &[Event]) -> Result<Session, ResolveError> {
        let mut s = Session::new(base);
        for e in events {
            match e {
                Event::Decided { at, value, actor } => {
                    s.decide(at.clone(), value.clone(), actor)?
                }
                Event::Reverted { at, actor } => s.revert(at, actor)?,
            };
        }
        Ok(s)
    }

    /// The merge with live decisions settled.
    pub fn current(&self) -> Merged {
        let mut m = self.base.clone();
        for (at, (value, _)) in &self.active {
            if let Ok(i) = m.rows.binary_search_by(|r| r.key.cmp(&at.key)) {
                let cell = match &at.column {
                    None => Some(&mut m.rows[i].presence),
                    Some(c) => m
                        .columns
                        .iter()
                        .position(|x| x == c)
                        .map(|j| &mut m.rows[i].cells[j]),
                };
                if let Some(cell) = cell {
                    *cell = Cell::Settled(value.clone());
                }
            }
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_merge::{Candidate, Row, Side};

    fn session() -> Session {
        let c = |v: &str, s| Candidate {
            value: Value::infer(v),
            sides: vec![s],
        };
        Session::new(Merged {
            columns: vec!["n".into()],
            rows: vec![Row {
                key: "a".into(),
                presence: Cell::Settled(Value::Bool(true)),
                cells: vec![Cell::Open(vec![c("1", Side::Left), c("2", Side::Right)])],
            }],
        })
    }

    #[test]
    fn a_full_journal_refuses_decisions_but_never_reverts() {
        let mut s = session();
        let at = Address {
            key: "a".into(),
            column: Some("n".into()),
        };
        while s.decide(at.clone(), Value::infer("1"), "r").is_ok() {
            s.revert(&at, "r").unwrap();
        }
        assert!(s.events().len() <= MAX_EVENTS);
        assert!(s.active().is_empty());
    }

    #[test]
    fn decide_revert_replay() {
        let mut s = session();
        let at = Address {
            key: "a".into(),
            column: Some("n".into()),
        };
        assert_eq!(
            s.decide(at.clone(), Value::infer("3"), "r").unwrap_err(),
            ResolveError::NotCandidate
        );
        s.decide(at.clone(), Value::infer("2"), "r").unwrap();
        assert_eq!(s.current().open_count(), 0);
        assert_eq!(
            s.decide(at.clone(), Value::infer("1"), "r").unwrap_err(),
            ResolveError::Decided
        );
        s.revert(&at, "r").unwrap();
        assert_eq!(s.current(), *s.base());
        assert_eq!(s.events().len(), 2);
        assert_eq!(
            Session::replay(s.base().clone(), s.events())
                .unwrap()
                .events(),
            s.events()
        );
        assert_eq!(
            s.revert(&at, "r").unwrap_err(),
            ResolveError::NothingToRevert
        );
    }
}
