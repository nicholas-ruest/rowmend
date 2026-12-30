# ADR 0009: Store numbers as four-place fixed point

Status: accepted (2026-12-29)

## Context
Money sums must not drift.

## Alternatives considered
f64; arbitrary precision; i64 scaled by 10^4.

## Decision
Values needing rounding stay text (CSV) or are refused (JSON, Ion).

## Tradeoffs
Four decimal places and about 9e14 magnitude only.

## Consequences
Exact equality and addition.

## Validation
rm-value and rm-ingest-ion tests.
