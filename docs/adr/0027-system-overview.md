# ADR 0027: System context, data provenance, privacy and acceptance
Status: accepted (2026-12-29)

## Context
A cutover owner brings observed data (exports), declared intent (mapping, checks, rules, pattern choices, sign-off names), and receives derived data (merge, necessity, patterns, plan). Each must stay distinguishable, and the sample must not be mistaken for anyone's records.

## Alternatives considered
- A server application.
- A desktop tool.
- A browser-local application in which Rust owns every rule.

## Decision
Inputs enter only through the ingestion adapters; derivations are recomputed from inputs plus the journal; the sample is labelled synthetic; no model predicts or infers any value. Interfaces are `rm_app::Workspace`, the generated `contract.ts` and the `rm-wasm` adapter.

## Tradeoffs
Everything on one device means no shared team state and no identity system.

## Consequences
Stated invariants: refused commands change nothing; open cells hold only exported values; merged outputs require settled checks; approvals bind to one state digest. Non-claims: not a migration runner, not entity resolution, not authentication, no measured human time saved.

## Validation
Primary, adversarial and restart journeys in `web/e2e`; `rm-app` acceptance tests.
