//! Pattern acceptance and sign-off commands, and their view projections.

use crate::view::{PatternView, SignoffView};
use crate::{refuse, Refused, Workspace};
use rm_merge::Side;
use rm_signoff::Standing;

impl Workspace {
    /// Decides every undecided member of a pattern from `left` or `right`.
    pub fn accept_pattern(&mut self, id: usize, side: &str) -> Result<usize, Refused> {
        let side = match side {
            "left" => Side::Left,
            "right" => Side::Right,
            _ => return Err(Refused("choose the legacy or the new value".into())),
        };
        let mut next = self.session.clone();
        let mut book = self.patterns.clone();
        let count = book.accept(id, side, &mut next).map_err(refuse)?;
        self.commit(next);
        self.patterns = book;
        Ok(count)
    }

    /// Submits the settled state for a second person's approval.
    pub fn submit(&mut self, name: &str) -> Result<(), Refused> {
        let digest = self.state_digest();
        let open = self.probe().cells.len();
        self.signoff
            .submit(name, &digest, self.session.events().len(), open)
            .map_err(refuse)
    }

    /// Approves the waiting submission.
    pub fn approve(&mut self, name: &str) -> Result<(), Refused> {
        self.signoff.approve(name).map_err(refuse)
    }

    pub(crate) fn pattern_views(&self) -> Vec<PatternView> {
        self.patterns
            .patterns()
            .iter()
            .map(|p| {
                let example = p
                    .keys
                    .first()
                    .and_then(|key| {
                        let at = rm_resolution::Address {
                            key: key.clone(),
                            column: Some(p.column.clone()),
                        };
                        let cell = self.session.conflict(&at)?;
                        Some(format!(
                            "{} → {}",
                            cell.prefer(Side::Left).render(),
                            cell.prefer(Side::Right).render()
                        ))
                    })
                    .unwrap_or_default();
                PatternView {
                    id: p.id,
                    label: crate::project::label(&p.column),
                    relation: p.relation.describe(),
                    records: p.keys.len(),
                    undecided: self.patterns.undecided(p.id, &self.session).len(),
                    example,
                }
            })
            .collect()
    }

    pub(crate) fn signoff_view(&self, ledger: &rm_witness::Ledger) -> SignoffView {
        let open = self.probe().cells.len();
        let (state, detail) = match self.signoff.standing() {
            Standing::Open if open > 0 => (
                "locked",
                format!("Opens when every check is settled ({open} conflicts to go)."),
            ),
            Standing::Open => ("open", "Ready to submit for a second person.".to_owned()),
            Standing::Submitted { by, .. } => (
                "submitted",
                format!("Submitted by {by}. Waiting for approval."),
            ),
            Standing::Approved {
                submitter,
                approver,
                ..
            } => (
                "approved",
                format!("Submitted by {submitter}, approved by {approver}."),
            ),
            Standing::Stale { entries } => (
                "stale",
                format!(
                    "Approval withdrawn: {} journal entries were written since it was submitted.",
                    ledger.written_since(*entries)
                ),
            ),
        };
        SignoffView {
            state: state.to_owned(),
            detail,
        }
    }
}
