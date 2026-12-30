# ADR 0004: Enumerate completions per row with a fixed cap

Status: accepted (2026-12-29)

## Context
Contributions are independent between rows.

## Alternatives considered
Global enumeration (exponential); symbolic intervals; per-row enumeration.

## Decision
Enumerate at most 4096 completions per row per check; above that keep every read cell.

## Tradeoffs
Wide rows lose pruning but never soundness.

## Consequences
Cost is linear in rows.

## Validation
rm-necessity probe.rs; soundness test.
