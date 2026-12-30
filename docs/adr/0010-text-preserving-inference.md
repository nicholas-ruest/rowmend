# ADR 0010: Infer types only when lossless

Status: accepted (2026-12-29)

## Context
Identifiers with leading zeros are common.

## Alternatives considered
Schema file; aggressive coercion; lossless inference.

## Decision
In untyped CSV a number is inferred only when it renders back to the identical text, so `1.10`, `-0`, leading zeros and over-precise numbers remain text. JSON and Ion strings stay strings.

## Tradeoffs
A numeric column with such values cannot be summed for those rows.

## Consequences
CSV text is never rewritten. A number typed as such in JSON or Ion is exported in canonical form (`1.50` becomes `1.5`). The same digits held as CSV number and JSON string show as a conflict.

## Validation
rm-value decimals_are_exact_or_text; rm-ingest-json strings_stay_strings.
