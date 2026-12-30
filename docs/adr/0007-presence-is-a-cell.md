# ADR 0007: Whether a record exists is one more cell
Status: accepted (2026-12-29)

## Context
Accounts created, deleted or never copied are as consequential as differing values: they move counts and totals. Handling them in a separate report would give them a second, weaker decision path.

## Alternatives considered
- A separate orphan report outside the journal: decisions on it would not be reversible or witnessed.
- Treat a missing row as a row of nulls: conflates "deleted" with "blank" and corrupts sums.
- A boolean presence cell beside each row's columns.

## Decision
Presence follows the three-way rule: an untouched row deleted on one side is dropped, delete-against-edit and unexplained orphans stay open, and the necessity filter and journal treat presence like any column.

## Tradeoffs
A row added on one side when a snapshot exists is accepted without review. Presence uses a reserved column index inside the filter, which every consumer must handle.

## Consequences
Keep or drop is journalled, reversible, reflected in reverse patches and emitted as insert or delete steps in the change plan (ADR 0033).

## Validation
`rm-merge` presence-follows-ancestor test; `rm-patch` inverse tests restore removed and inserted rows.
