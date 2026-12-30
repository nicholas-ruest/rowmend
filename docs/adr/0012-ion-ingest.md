# ADR 0012: Read Amazon Ion through ion-rs

Status: accepted (2026-12-29)

## Context
Some pipelines export typed Ion where decimals and timestamps matter.

## Alternatives considered
Hand parser; convert to JSON first; ion-rs.

## Decision
ion-rs reads text and binary Ion behind an anti-corruption layer that refuses nesting.

## Tradeoffs
Adds WASM size.

## Consequences
Typed decimals arrive without float conversion; Ion output is verified by reading it back.

## Validation
rm-ingest-ion and rm-export tests.
