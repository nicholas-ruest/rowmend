# ADR 0032: An approval holds only for the exact state it was given for
Status: accepted (2026-12-29)

## Context
The dangerous case is approve, then change one value, then ship the old approval.

## Alternatives considered
- Freeze the workspace after approval: prevents legitimate corrections.
- Show a "modified since approval" hint computed in the browser.
- Bind submission and approval to a digest of inputs and journal, and invalidate on mismatch.

## Decision
The digest is the input fingerprint joined to the journal's Merkle root. Every accepted command that changes the journal re-observes it; a difference appends `Invalidated` and the standing becomes stale, with the number of entries written since.

## Tradeoffs
Undoing and redoing the same choice also invalidates, because the history differs even when the values do not.

## Consequences
A stale approval cannot be revived; the state must be submitted and approved again.

## Validation
`rm-signoff` digest test; `rm-app` approval-falls-when-data-changes test; browser undo after approval.
