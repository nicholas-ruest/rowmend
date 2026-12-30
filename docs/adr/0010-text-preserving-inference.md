# ADR 0010: Infer a number from CSV only when the text survives the round trip
Status: accepted (2026-12-29)

## Context
CSV has no types. Postcodes, account numbers and version strings look numeric, and `007` turned into `7` is data loss that a migration tool must never cause. An independent review found exactly this class of bug in an earlier revision.

## Alternatives considered
- Require a schema file: correct and a barrier to first use.
- Coerce anything that parses: loses leading zeros and trailing fraction zeros.
- Coerce only when rendering the number reproduces the original text.

## Decision
`Value::infer` returns a number only if it renders back identically; `1.10`, `-0`, `007` and `true-ish` strings stay text. JSON and Ion strings are never re-typed.

## Tradeoffs
A numeric column containing such spellings is not summable for those rows, and the same digits held as a CSV number and a JSON string appear as a conflict. `rm-profile` warns when a column mixes types (ADR 0034).

## Consequences
CSV text is never rewritten on export. Typed JSON or Ion numbers are emitted canonically (`1.50` becomes `1.5`), which the README states.

## Validation
`rm-value` exact-or-text test; `rm-ingest-json` strings-stay-strings test.
