# ADR 0021: Restore by replaying through the aggregate

Status: accepted (2026-12-29)

## Context
A saved file is untrusted input.

## Alternatives considered
Deserialize state directly; replay.

## Decision
Verify version and digest, re-merge from saved inputs, replay each event.

## Tradeoffs
Restore costs a full merge.

## Consequences
Invariants are rechecked.

## Validation
rm-workspace and rm-app restore tests.
