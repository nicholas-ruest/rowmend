# ADR 0008: The user names the key; Rowmend never guesses a join
Status: accepted (2026-12-29)

## Context
A wrong join silently merges two customers and every downstream number looks plausible. This is the most damaging failure the product could have.

## Alternatives considered
- Fuzzy entity resolution: helpful on dirty data, but its errors are invisible in an aggregate.
- Match by row order: breaks on any sort difference.
- One named key column that must be present, filled and unique in every export.

## Decision
Require the key. A missing column, blank value or duplicate refuses the whole import and names the offender. `rm-profile` may list columns that qualify, but selection stays with the user.

## Tradeoffs
Composite keys and near-matches must be prepared before import.

## Consequences
Every decision address is (key, column), stable across reload, restore and re-ordered input files.

## Validation
`rm-identity` tests; the browser journey with a duplicated key keeps the previously accepted workspace.
