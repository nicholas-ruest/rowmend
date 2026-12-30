# ADR 0015: Reverse by appending, never deleting

Status: accepted (2026-12-29)

## Context
Migration decisions get questioned weeks later.

## Alternatives considered
Mutable cells; snapshot undo stack; event journal.

## Decision
Revert appends a compensating event.

## Tradeoffs
The journal grows.

## Consequences
Every change of mind stays visible.

## Validation
rm-resolution decide_revert_replay.
