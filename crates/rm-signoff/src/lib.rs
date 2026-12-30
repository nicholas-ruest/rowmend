//! Four-eyes sign-off of a finished reconciliation.
//!
//! One person submits the reviewed state, a different person approves it, and the approval
//! holds only for the exact state digest it was given for. Names are self-declared: this
//! records who said they approved, it does not authenticate them.
//!
//! Invariants: nothing can be submitted while a check is undetermined; approver and
//! submitter differ (case and surrounding space ignored); any change of digest invalidates.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

/// Longest accepted name.
pub const MAX_NAME: usize = 64;
/// Upper bound on history length.
pub const MAX_HISTORY: usize = 1_000;

/// Domain events; the aggregate is rebuilt from them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SignoffEvent {
    /// A reviewer submitted a state for approval.
    Submitted {
        /// Self-declared name.
        by: String,
        /// State digest.
        digest: String,
        /// Journal length at submission.
        entries: usize,
    },
    /// A second person approved that state.
    Approved {
        /// Self-declared name.
        by: String,
        /// State digest.
        digest: String,
    },
    /// The state changed after submission or approval.
    Invalidated {
        /// Digest that no longer holds.
        digest: String,
    },
}

/// Current standing.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Standing {
    /// Nothing submitted.
    #[default]
    Open,
    /// Waiting for a second person.
    Submitted {
        /// Who submitted.
        by: String,
        /// What.
        digest: String,
        /// Journal length.
        entries: usize,
    },
    /// Approved.
    Approved {
        /// Who submitted.
        submitter: String,
        /// Who approved.
        approver: String,
        /// What.
        digest: String,
        /// Journal length.
        entries: usize,
    },
    /// An earlier submission no longer matches.
    Stale {
        /// Journal length when it was submitted.
        entries: usize,
    },
}

/// Why a command was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SignoffError {
    /// Checks still open.
    #[error("{0} conflicts can still change a check; there is nothing to sign yet")]
    Unsettled(usize),
    /// Blank or overlong name.
    #[error("enter a name of at most 64 characters")]
    Name,
    /// Approver is the submitter.
    #[error("the approver must be a different person from the submitter")]
    SamePerson,
    /// Nothing is waiting.
    #[error("there is no submission waiting for approval")]
    NotSubmitted,
    /// Already submitted or approved.
    #[error("this state is already submitted")]
    Already,
    /// Too many events.
    #[error("the sign-off history is full")]
    Full,
}

/// Characters that render as nothing and so cannot distinguish two people.
fn invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{34f}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
}

fn name(n: &str) -> Result<String, SignoffError> {
    if n.trim().chars().any(char::is_control) {
        return Err(SignoffError::Name);
    }
    let visible: String = n.chars().filter(|c| !invisible(*c)).nfc().collect();
    let n = visible.split_whitespace().collect::<Vec<_>>().join(" ");
    if n.is_empty() || n.chars().count() > MAX_NAME {
        return Err(SignoffError::Name);
    }
    Ok(n)
}

/// Case-insensitive identity of a cleaned name (upper then lower also folds `ß` to `ss`).
fn folded(n: &str) -> String {
    n.to_uppercase().to_lowercase()
}

/// The sign-off aggregate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signoff {
    standing: Standing,
    events: Vec<SignoffEvent>,
}

impl Signoff {
    /// Current standing.
    pub fn standing(&self) -> &Standing {
        &self.standing
    }

    /// History, oldest first.
    pub fn events(&self) -> &[SignoffEvent] {
        &self.events
    }

    /// Submits a settled state.
    pub fn submit(
        &mut self,
        by: &str,
        digest: &str,
        entries: usize,
        unsettled: usize,
    ) -> Result<(), SignoffError> {
        if unsettled > 0 {
            return Err(SignoffError::Unsettled(unsettled));
        }
        if matches!(
            self.standing,
            Standing::Submitted { .. } | Standing::Approved { .. }
        ) {
            return Err(SignoffError::Already);
        }
        self.record(SignoffEvent::Submitted {
            by: name(by)?,
            digest: digest.to_owned(),
            entries,
        })
    }

    /// Approves the waiting submission.
    pub fn approve(&mut self, by: &str) -> Result<(), SignoffError> {
        let Standing::Submitted {
            by: submitter,
            digest,
            ..
        } = &self.standing
        else {
            return Err(SignoffError::NotSubmitted);
        };
        let by = name(by)?;
        if folded(&by) == folded(submitter) {
            return Err(SignoffError::SamePerson);
        }
        let digest = digest.clone();
        self.record(SignoffEvent::Approved { by, digest })
    }

    /// Tells the aggregate the current state; a different digest invalidates.
    pub fn observe(&mut self, current: &str) {
        let held = match &self.standing {
            Standing::Submitted { digest, .. } | Standing::Approved { digest, .. } => digest,
            _ => return,
        };
        if held != current {
            let digest = held.clone();
            let event = SignoffEvent::Invalidated { digest };
            self.apply(&event);
            // `submit` reserved this slot.
            self.events.push(event);
        }
    }

    fn record(&mut self, event: SignoffEvent) -> Result<(), SignoffError> {
        // Room for this event and for the withdrawal that may follow it.
        if self.events.len() + 2 > MAX_HISTORY {
            return Err(SignoffError::Full);
        }
        self.apply(&event);
        self.events.push(event);
        Ok(())
    }

    fn apply(&mut self, event: &SignoffEvent) {
        let previous = std::mem::take(&mut self.standing);
        self.standing = match (event, previous) {
            (
                SignoffEvent::Submitted {
                    by,
                    digest,
                    entries,
                },
                _,
            ) => Standing::Submitted {
                by: by.clone(),
                digest: digest.clone(),
                entries: *entries,
            },
            (
                SignoffEvent::Approved { by, .. },
                Standing::Submitted {
                    by: submitter,
                    digest,
                    entries,
                },
            ) => Standing::Approved {
                submitter,
                approver: by.clone(),
                digest,
                entries,
            },
            (
                SignoffEvent::Invalidated { .. },
                Standing::Submitted { entries, .. } | Standing::Approved { entries, .. },
            ) => Standing::Stale { entries },
            (_, previous) => previous,
        };
    }

    /// Rebuilds from history, re-checking every rule.
    pub fn replay(events: &[SignoffEvent]) -> Result<Signoff, SignoffError> {
        let mut s = Signoff::default();
        for e in events {
            match e {
                SignoffEvent::Submitted {
                    by,
                    digest,
                    entries,
                } => s.submit(by, digest, *entries, 0)?,
                SignoffEvent::Approved { by, .. } => s.approve(by)?,
                SignoffEvent::Invalidated { .. } => s.observe(""),
            }
        }
        if s.events != events {
            return Err(SignoffError::NotSubmitted);
        }
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_eyes_and_digest_binding() {
        let mut s = Signoff::default();
        assert_eq!(s.submit("Ana", "d1", 3, 2), Err(SignoffError::Unsettled(2)));
        assert_eq!(s.approve("Bo"), Err(SignoffError::NotSubmitted));
        assert_eq!(s.submit("  ", "d1", 3, 0), Err(SignoffError::Name));
        s.submit("Ana", "d1", 3, 0).unwrap();
        assert_eq!(s.approve(" ana "), Err(SignoffError::SamePerson));
        s.approve("Bo").unwrap();
        s.observe("d1");
        assert!(matches!(s.standing(), Standing::Approved { .. }));
        s.observe("d2");
        assert_eq!(s.standing(), &Standing::Stale { entries: 3 });
        assert_eq!(Signoff::replay(s.events()).unwrap(), s);
        s.submit("Ana", "d2", 4, 0).unwrap();
    }

    #[test]
    fn forged_history_is_refused() {
        let forged = [
            SignoffEvent::Submitted {
                by: "a".into(),
                digest: "d".into(),
                entries: 0,
            },
            SignoffEvent::Approved {
                by: "a".into(),
                digest: "d".into(),
            },
        ];
        assert_eq!(Signoff::replay(&forged), Err(SignoffError::SamePerson));
    }
}
