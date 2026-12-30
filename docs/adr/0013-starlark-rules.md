# ADR 0013: Express bulk rules in Starlark

Status: accepted (2026-12-29)

## Context
Reviewers need to apply a policy to many optional conflicts.

## Alternatives considered
Fixed rule dropdowns; JavaScript eval; starlark-rust.

## Decision
resolve(key, column, sides) proposes a side; tick, heap and stack limits apply.

## Tradeoffs
Binary size; users learn a small language.

## Consequences
Deterministic, no I/O.

## Validation
rm-policy hostile rule test.
