# ADR 0006: Use the pre-split snapshot when one exists
Status: accepted (2026-12-29)

## Context
During a migration window both systems are often written to. With only two exports, a legitimate one-sided edit is indistinguishable from a conflict, inflating the review queue with cells nobody disputes.

## Alternatives considered
- Two-way comparison only: needs nothing extra and asks about every difference.
- Require a snapshot: rules out the many cutovers where none was taken.
- Optional snapshot as a common ancestor.

## Decision
If one side equals the snapshot under the declared equivalence, take the other side. Otherwise, or without a snapshot, every distinct value remains a candidate, the snapshot included.

## Tradeoffs
A deliberate revert to the old value looks like "unchanged" and loses to the other side's edit. Users who cannot accept that can omit the snapshot.

## Consequences
Automatically merged fields are listed per record under "Merged without you", so the reviewer can see what was decided for them.

## Validation
`rm-merge` one-sided-change tests; the sample exercises both branches and the acceptance tests compare against the unreviewed state.
