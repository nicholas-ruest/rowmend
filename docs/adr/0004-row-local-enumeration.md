# ADR 0004: Enumerate completions row by row, with a cap
Status: accepted (2026-12-29)

## Context
Across rows the number of completions is the product of every conflict's domain size, which is hopeless beyond a few dozen conflicts. A row's contribution to a single-table aggregate, however, does not depend on other rows' cells.

## Alternatives considered
- Global enumeration: exact and exponential in the number of conflicts.
- Symbolic interval analysis: scales, but loses exactness for grouping and distinct values.
- Per-row enumeration of the cells the check reads, then combination by aggregate-specific rules.

## Decision
Enumerate per row, per check. Record the distinct outcomes, which columns are pivotal, and whether the row certainly belongs to one group with a lowest measure. Above 4096 completions, keep every read cell and certify nothing.

## Tradeoffs
Cost is O(rows x checks x completions). The cap trades pruning, never soundness. With at most three candidates and the columns one check can read, current inputs stay below it, so the fallback is defensive and untested by real data; that is stated rather than counted as coverage.

## Consequences
A 5000-row input stays interactive because work is linear in rows, and the profile of one row can be reasoned about in isolation.

## Validation
`rm-necessity` brute-force equivalence tests; input limits in `rm-value`.
