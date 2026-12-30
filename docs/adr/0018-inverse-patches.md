# ADR 0018: Export must prove it can get back to each source
Status: accepted (2026-12-29)

## Context
Cutovers are rolled back. A backup of the originals restores a system but does not say which cells the reconciliation changed.

## Alternatives considered
- Keep originals only.
- A human-readable diff report.
- An executable inverse patch per source, verified before it is offered.

## Decision
For each side, compute set, remove and insert steps from the merged output, apply them in memory and compare with the mapped source; a mismatch fails the export.

## Tradeoffs
What is restored is the mapped table: ignored columns, original headers, row order and number spelling in typed sources are not, so the originals must be kept.

## Consequences
Rollback data is checked rather than assumed, and defaulted cells are listed inside each patch.

## Validation
`rm-patch` exact-restore tests; `rm-app` exports both patches in the primary journey.
