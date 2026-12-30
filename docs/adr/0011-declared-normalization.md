# ADR 0011: Normalize only what the user declares

Status: accepted (2026-12-29)

## Context
Casing differences are sometimes meaningful.

## Alternatives considered
Always casefold; never; per-column declaration.

## Decision
casefold and trim apply to comparison only and keep the legacy value.

## Tradeoffs
Users write one more line.

## Consequences
No hidden equivalences.

## Validation
rm-schema tests.
