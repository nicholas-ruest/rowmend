# ADR 0023: Rust owns meaning; TypeScript draws it
Status: accepted (2026-12-29)

## Context
A second implementation of merge or state rules in TypeScript would drift, and the screen could claim a check is settled when the engine disagrees.

## Alternatives considered
- Compute view state in TypeScript from raw data.
- A Rust service with a hand-written TypeScript client type.
- A Rust view model with types generated from it.

## Decision
Rust decides every state word, label and example. `rm-contract` generates `contract.ts` with `ts-rs`, and a test fails if the checked-in file differs. There is no TypeScript fallback: if WebAssembly fails to start the page says so.

## Tradeoffs
More fields cross the boundary as JSON, and each action re-renders the screen from a full view.

## Consequences
Behaviour is tested once, in Rust; TypeScript tests cover rendering and keyboard handling.

## Validation
`rm-contract` checked-in-contract test; `web/test/panels.test.ts`.
