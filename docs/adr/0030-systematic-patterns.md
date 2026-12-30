# ADR 0030: Detect one-reason differences and let them be settled together
Status: accepted (2026-12-29)

## Context
Migrations often differ for a single cause: amounts stored in cents, an owner now counted as a seat, codes upper-cased. Reviewing those cell by cell wastes attention and invites inconsistent answers.

## Alternatives considered
- Let users write a rule for each: requires noticing the pattern first.
- Cluster by edit distance: groups that cannot be explained cannot be trusted.
- Group by a small set of exact relations per column.

## Decision
`PatternBook` groups open cells of one column by letter case, spacing, a factor of 10, 100 or 1000, a constant offset, or an appended suffix; at least three members. Accepting a side decides only still-undecided members, atomically, attributed to `pattern`.

## Tradeoffs
Relations outside the list are missed. A shared offset may be coincidence, so nothing is applied without a person choosing a side, and each member can be reopened alone.

## Consequences
Accepting a pattern is ordinary journalled decisions: reversible, witnessed and counted in approvals. No benefit is claimed for the benchmark, which does not exercise it.

## Validation
`rm-pattern` tests for each relation, atomicity and preservation of earlier decisions; browser journey accepting the sample's seat offset.
