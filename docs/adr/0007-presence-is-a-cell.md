# ADR 0007: Represent row existence as a boolean cell

Status: accepted (2026-12-29)

## Context
Rows deleted or added on one side are decisions too.

## Alternatives considered
Separate orphan report; presence cell.

## Decision
Deletion of an untouched row wins; delete-versus-edit and unexplained orphans become conflicts.

## Tradeoffs
A new row with a snapshot present is accepted without review.

## Consequences
The same filter covers inserts and deletes.

## Validation
rm-merge presence_follows_ancestor.
