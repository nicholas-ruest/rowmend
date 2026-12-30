# ADR 0010: Infer types only when lossless

Status: accepted (2026-12-29)

## Context
Identifiers with leading zeros are common.

## Alternatives considered
Schema file; aggressive coercion; lossless inference.

## Decision
Leading zeros and over-precise numbers remain text.

## Tradeoffs
A numeric column with such values cannot be summed for those rows.

## Consequences
Exports round-trip.

## Validation
rm-value decimals_are_exact_or_text.
