# ADR 0020: Irrelevant conflicts default to the new platform, visibly
Status: accepted (2026-12-29)

## Context
Cells no check depends on still need a value in the output, and asking about them would undo the point of ADR 0002.

## Alternatives considered
- Emit blanks: corrupts the target.
- Ask anyway.
- Default to the new platform and disclose each default.

## Decision
Materialization prefers the new-platform value and records every defaulted cell with its value in each reverse patch.

## Tradeoffs
A default can be wrong for a reason no check measures. The remedy is to add a check or decide the cell; systematic ones are surfaced as patterns (ADR 0030).

## Consequences
The change plan against the new platform stays minimal, since defaults produce no steps.

## Validation
`rm-patch` defaulted-list tests; acceptance tests compare exports after full review.
