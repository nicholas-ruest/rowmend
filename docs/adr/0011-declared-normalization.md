# ADR 0011: Equivalences are declared per column
Status: accepted (2026-12-29)

## Context
Whether `AP@x` and `ap@x` are the same address is a business fact. So is whether trailing spaces matter. A tool that decides this on its own hides differences.

## Alternatives considered
- Always case-fold and trim: fewer conflicts, some real ones erased.
- Never normalize: noise on every email column.
- `casefold` and `trim` statements per column in the mapping.

## Decision
`rm-schema` applies declared equivalences to comparison only; the legacy spelling is what gets kept when two values compare equal, and the change plan leaves the target's own spelling untouched when the two are equivalent. Renames are applied first and may never make two columns collide.

## Tradeoffs
Users write extra lines, and the line format cannot express richer rules such as phone number formats.

## Consequences
The mapping is part of the inputs bound into the ledger and approval digest (ADR 0016, 0032), so changing an equivalence after review is detectable.

## Validation
`rm-schema` rename and collision tests; the sample declares one case-fold.
