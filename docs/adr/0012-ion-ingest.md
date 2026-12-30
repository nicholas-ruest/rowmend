# ADR 0012: Read and write Amazon Ion through ion-rs
Status: accepted (2026-12-29)

## Context
Some data pipelines export Ion because it carries decimals and binary form without JSON's float ambiguity. Re-implementing its binary encoding would be a large source of silent misreads.

## Alternatives considered
- Ask users to convert to JSON first: loses decimal typing, the reason they chose Ion.
- Hand-written reader: large, security-sensitive and unmaintained.
- Amazon's `ion-rs`, wrapped by an adapter.

## Decision
`rm-ingest-ion` accepts text or binary streams (the browser supplies text only) of flat structs, refuses nesting, repeated fields and inexact numbers; `rm-export` formats Ion text itself and uses `ion-rs` to read it back to check it parses with the same row count.

## Tradeoffs
Adds WASM size. The export verification confirms structure, not every value. Timestamps and symbols are read as text.

## Consequences
Without this integration there is no Ion input and no verification of Ion output; CSV and JSON remain.

## Validation
`rm-ingest-ion` typed-value and malformed-stream tests; `rm-export` tests; acceptance tests export every format.
