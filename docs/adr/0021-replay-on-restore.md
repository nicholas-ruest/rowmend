# ADR 0021: Restore replays history through the aggregates
Status: accepted (2026-12-29)

## Context
A saved workspace is untrusted input. Deserialising aggregate state directly would let a hand-edited file create states no command could produce.

## Alternatives considered
- Deserialize state as written.
- Validate the deserialized state with a second set of rules that can drift from the commands.
- Re-run ingestion and merge from saved inputs and replay every event.

## Decision
Check version and digest, rebuild from inputs, replay decisions through `Session`, verify the witness records, then replay sign-off events through `Signoff` and re-observe the current digest.

## Tradeoffs
Restore costs a full merge, and older snapshot versions are refused rather than migrated.

## Consequences
Invariants, including four-eyes approval, are rechecked by the same code that enforced them. A failed restore leaves the open workspace as it was and keeps the unreadable copy downloadable.

## Validation
`rm-workspace` refusal tests; `rm-app` forged-journal and forged-sign-off tests; browser restart journey.
