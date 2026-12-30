# ADR 0033: Emit the change to the target, and check the target has not moved
Status: accepted (2026-12-29)

## Context
A merged file is not what gets run. Someone must write the updates, and in the hours between review and cutover the target keeps changing.

## Alternatives considered
- Reload the whole merged file into the target: overwrites anything written since review.
- Generate updates without expected values.
- A plan of insert, update and delete steps that remembers the reviewed rows, with guarded SQL and rollback.

## Decision
`rm-cutover` diffs the new platform's export against the merged rows. Preflight compares a fresh export with every reviewed row, not only planned cells, since decisions were made looking at those values. SQL updates carry `IS NOT DISTINCT FROM` guards inside one transaction.

## Tradeoffs
SQL is ANSI-style with a placeholder table name and no knowledge of column types; it must be reviewed before running. Inserts and deletes are guarded only by preflight.

## Consequences
Drift is named by key and column before anything runs, and the rollback plan is derived from the same steps.

## Validation
`rm-cutover` apply-then-rollback identity, drift and quoting tests; `rm-app` and browser preflight journeys.
