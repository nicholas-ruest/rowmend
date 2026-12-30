//! Consumes the domain events of every context into one plain-language session summary.

use crate::Workspace;
use rm_cutover::CutoverEvent;
use rm_pattern::PatternEvent;
use rm_signoff::SignoffEvent;
use rm_witness::LedgerEvent;

impl Workspace {
    pub(crate) fn activity(&self, ledger: &rm_witness::Ledger) -> Vec<String> {
        let mut out = Vec::new();
        for e in self.patterns.events() {
            out.push(match e {
                PatternEvent::Detected { patterns, cells } => {
                    format!("{patterns} systematic differences cover {cells} conflicts")
                }
                PatternEvent::Accepted { column, cells, .. } => {
                    format!("Accepted a pattern: {cells} {column} conflicts decided together")
                }
            });
        }
        for e in self.signoff.events() {
            out.push(match e {
                SignoffEvent::Submitted { by, .. } => format!("{by} submitted for approval"),
                SignoffEvent::Approved { by, .. } => format!("{by} approved"),
                SignoffEvent::Invalidated { .. } => "A change withdrew the approval".into(),
            });
        }
        if let Ok(CutoverEvent::Drafted {
            inserts,
            updates,
            deletes,
        }) = self.plan().map(|p| p.drafted())
        {
            out.push(format!(
                "Change plan for the new platform so far: {inserts} inserts, {updates} updates, {deletes} deletes"
            ));
        }
        let sealed: usize = ledger
            .events()
            .iter()
            .map(|LedgerEvent::EpochSealed { records, .. }| records)
            .sum();
        out.push(format!(
            "{sealed} journal entries witnessed, {} of them reopenings",
            ledger.reopenings()
        ));
        out
    }
}
