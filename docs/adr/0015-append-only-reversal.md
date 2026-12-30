# ADR 0015: Reversal appends; history is never erased
Status: accepted (2026-12-29)

## Context
Weeks after a cutover someone asks why an account kept the old price. A mutable cell or a destructive undo stack cannot answer that.

## Alternatives considered
- Edit cells in place.
- Snapshot-based undo and redo: forgets abandoned choices.
- An append-only event journal with compensating events.

## Decision
The `Session` aggregate records `Decided` and `Reverted`. At most one decision is active per cell; a change of mind is revert then decide, applied to a copy so that a refusal keeps the earlier decision.

## Tradeoffs
The journal grows and is capped at 20000 events, keeping room to reopen every live decision.

## Consequences
Undo, per-field reopen and restore share one mechanism, and the journal is what gets witnessed and sealed.

## Validation
`rm-resolution` replay tests; acceptance tests undo every decision back to the initial screen and exercise the full-journal refusal.
