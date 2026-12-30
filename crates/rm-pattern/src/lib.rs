//! Systematic differences: many conflicts that are one decision.
//!
//! A migration often differs for a single reason (cents instead of units, an owner seat now
//! counted, upper-cased codes). [`PatternBook`] groups open conflicts of one column by the
//! relation between the legacy and new values so they can be accepted together. A pattern
//! is evidence about the values, not about which side is right: nothing is applied until a
//! person picks a side.
//!
//! Invariants: a pattern has at least [`MIN_MEMBERS`] members, every member satisfies the
//! relation, no cell belongs to two patterns, and accepting is all or nothing.
#![forbid(unsafe_code)]

use rm_merge::{Cell, Merged, Side};
use rm_resolution::{Address, ResolveError, Session};
use rm_value::{Dec, Value};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Fewest conflicts that count as systematic.
pub const MIN_MEMBERS: usize = 3;

/// How the new value relates to the legacy value.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Relation {
    /// Equal once letter case is ignored.
    LetterCase,
    /// Equal once runs of white space are collapsed.
    Spacing,
    /// New is legacy multiplied by this whole factor.
    Scaled(i64),
    /// New is legacy plus this amount.
    Offset(Dec),
    /// New is legacy with this text appended.
    Suffix(String),
}

impl Relation {
    /// One sentence for the reviewer.
    pub fn describe(&self) -> String {
        match self {
            Relation::LetterCase => "differs only in letter case".into(),
            Relation::Spacing => "differs only in spacing".into(),
            Relation::Scaled(f) => format!("new is legacy × {f}"),
            Relation::Offset(d) if d.0 > 0 => format!("new is legacy + {d}"),
            Relation::Offset(d) => format!("new is legacy − {}", Dec(d.0.saturating_neg())),
            Relation::Suffix(s) => format!("new adds \"{s}\""),
        }
    }

    /// The single most specific relation between two different values, if any.
    pub fn between(left: &Value, right: &Value) -> Option<Relation> {
        match (left, right) {
            (Value::Num(l), Value::Num(r)) if l != r => {
                let factor = [10, 100, 1000]
                    .into_iter()
                    .find(|f| l.0 != 0 && l.0.checked_mul(*f) == Some(r.0));
                factor
                    .map(Relation::Scaled)
                    .or_else(|| r.0.checked_sub(l.0).map(|d| Relation::Offset(Dec(d))))
            }
            (Value::Text(l), Value::Text(r)) if l != r => {
                let squash = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
                if l.to_lowercase() == r.to_lowercase() {
                    Some(Relation::LetterCase)
                } else if squash(l) == squash(r) {
                    Some(Relation::Spacing)
                } else {
                    r.strip_prefix(l.as_str())
                        .filter(|s| !l.is_empty() && s.len() <= 24)
                        .map(|s| Relation::Suffix(s.to_owned()))
                }
            }
            _ => None,
        }
    }
}

/// A group of conflicts with one explanation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Pattern {
    /// Stable within one merge.
    pub id: usize,
    /// Column.
    pub column: String,
    /// Shared relation.
    pub relation: Relation,
    /// Row keys, ordered.
    pub keys: Vec<String>,
}

/// Domain events of the pattern book.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternEvent {
    /// Detection finished.
    Detected {
        /// Number of patterns.
        patterns: usize,
        /// Conflicts they cover.
        cells: usize,
    },
    /// A pattern's undecided members were decided together.
    Accepted {
        /// Column.
        column: String,
        /// Side kept.
        side: Side,
        /// Cells decided.
        cells: usize,
    },
}

/// Why a pattern command was refused.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PatternError {
    /// Unknown identifier.
    #[error("there is no such pattern")]
    Unknown,
    /// Every member already has a decision.
    #[error("every conflict in that pattern is already decided")]
    Nothing,
    /// The journal refused a member.
    #[error(transparent)]
    Resolve(#[from] ResolveError),
}

/// Aggregate over the patterns of one merge.
#[derive(Clone, Debug, Default)]
pub struct PatternBook {
    patterns: Vec<Pattern>,
    events: Vec<PatternEvent>,
}

impl PatternBook {
    /// Groups the open cells that have both a legacy and a new value.
    pub fn detect(merged: &Merged) -> PatternBook {
        let mut groups: BTreeMap<(usize, Relation), Vec<String>> = BTreeMap::new();
        for row in &merged.rows {
            for (column, cell) in row.cells.iter().enumerate() {
                let Cell::Open(candidates) = cell else {
                    continue;
                };
                let side = |s| candidates.iter().find(|c| c.sides.contains(&s));
                if let (Some(l), Some(r)) = (side(Side::Left), side(Side::Right)) {
                    if let Some(rel) = Relation::between(&l.value, &r.value) {
                        groups
                            .entry((column, rel))
                            .or_default()
                            .push(row.key.clone());
                    }
                }
            }
        }
        let patterns: Vec<Pattern> = groups
            .into_iter()
            .filter(|(_, keys)| keys.len() >= MIN_MEMBERS)
            .enumerate()
            .map(|(id, ((column, relation), keys))| Pattern {
                id,
                column: merged.columns[column].clone(),
                relation,
                keys,
            })
            .collect();
        let cells = patterns.iter().map(|p| p.keys.len()).sum();
        PatternBook {
            events: vec![PatternEvent::Detected {
                patterns: patterns.len(),
                cells,
            }],
            patterns,
        }
    }

    /// Detected patterns.
    pub fn patterns(&self) -> &[Pattern] {
        &self.patterns
    }

    /// Events so far.
    pub fn events(&self) -> &[PatternEvent] {
        &self.events
    }

    /// Members of a pattern that have no decision yet.
    pub fn undecided(&self, id: usize, session: &Session) -> Vec<Address> {
        self.patterns.get(id).map_or_else(Vec::new, |p| {
            p.keys
                .iter()
                .map(|key| Address {
                    key: key.clone(),
                    column: Some(p.column.clone()),
                })
                .filter(|at| !session.active().contains_key(at))
                .collect()
        })
    }

    /// Decides every undecided member from one side; on any refusal nothing changes.
    /// Earlier individual decisions are kept.
    pub fn accept(
        &mut self,
        id: usize,
        side: Side,
        session: &mut Session,
    ) -> Result<usize, PatternError> {
        let column = self
            .patterns
            .get(id)
            .ok_or(PatternError::Unknown)?
            .column
            .clone();
        let members = self.undecided(id, session);
        if members.is_empty() {
            return Err(PatternError::Nothing);
        }
        let mut next = session.clone();
        let cells = members.len();
        for at in members {
            let value = next
                .conflict(&at)
                .ok_or(ResolveError::NotOpen)?
                .prefer(side)
                .clone();
            next.decide(at, value, "pattern")?;
        }
        *session = next;
        self.events.push(PatternEvent::Accepted {
            column,
            side,
            cells,
        });
        Ok(cells)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_merge::{Candidate, Row};

    fn merged(pairs: &[(&str, &str)]) -> Merged {
        let rows = pairs
            .iter()
            .enumerate()
            .map(|(i, (l, r))| Row {
                key: format!("k{i}"),
                presence: Cell::Settled(Value::Bool(true)),
                cells: vec![Cell::Open(vec![
                    Candidate {
                        value: Value::infer(l),
                        sides: vec![Side::Left],
                    },
                    Candidate {
                        value: Value::infer(r),
                        sides: vec![Side::Right],
                    },
                ])],
            })
            .collect();
        Merged {
            columns: vec!["v".into()],
            rows,
        }
    }

    #[test]
    fn relations_are_specific_and_exact() {
        let rel = |l, r| Relation::between(&Value::infer(l), &Value::infer(r));
        assert_eq!(rel("5", "500"), Some(Relation::Scaled(100)));
        assert_eq!(rel("13", "14"), Some(Relation::Offset(Dec::int(1))));
        assert_eq!(rel("eur", "EUR"), Some(Relation::LetterCase));
        assert_eq!(rel("a  b", "a b"), Some(Relation::Spacing));
        assert_eq!(
            rel("Acme", "Acme Inc."),
            Some(Relation::Suffix(" Inc.".into()))
        );
        assert_eq!(rel("cat", "dog"), None);
        assert_eq!(rel("1", "x"), None);
    }

    #[test]
    fn small_groups_are_not_patterns() {
        let book = PatternBook::detect(&merged(&[("1", "2"), ("3", "4")]));
        assert!(book.patterns().is_empty());
    }

    #[test]
    fn accepting_is_atomic_and_keeps_earlier_decisions() {
        let m = merged(&[("1", "2"), ("3", "4"), ("5", "6"), ("7", "9")]);
        let mut book = PatternBook::detect(&m);
        assert_eq!(book.patterns()[0].keys, ["k0", "k1", "k2"]);
        let mut s = Session::new(m);
        let at = Address {
            key: "k0".into(),
            column: Some("v".into()),
        };
        s.decide(at.clone(), Value::Num(Dec::int(1)), "reviewer")
            .unwrap();
        assert_eq!(book.accept(0, Side::Right, &mut s), Ok(2));
        assert_eq!(s.active()[&at].0, Value::Num(Dec::int(1)));
        assert_eq!(
            book.accept(0, Side::Right, &mut s),
            Err(PatternError::Nothing)
        );
        assert_eq!(
            book.accept(9, Side::Right, &mut s),
            Err(PatternError::Unknown)
        );
        assert!(matches!(
            book.events()[1],
            PatternEvent::Accepted { cells: 2, .. }
        ));
    }
}
