# ADR 0027: System context, data provenance, privacy and acceptance

Status: accepted (2026-12-29)

## Context
A cutover owner brings observed data (their exports), declared data (mapping, checks, rules), derived data (merge, necessity) and, in the sample, synthetic data. Each must stay distinguishable.

## Alternatives considered
A server application; a desktop tool; a single browser-local application with Rust owning every rule.

## Decision
Inputs enter through the ingestion adapters; all derivations are recomputed from saved inputs plus the decision journal; the sample is labelled synthetic in the footer; nothing is predicted or inferred by a model.

Interfaces: `rm_app::Workspace` (commands and view), the generated `contract.ts`, and the `rm-wasm` adapter.

Invariants: refused commands change nothing; open cells hold only exported values; merged export requires settled checks.

Privacy and security: no network calls after page load; inputs bounded; text rendered with textContent only.

Acceptance: the primary journey, the adversarial journey and the restart journey in `web/e2e`.

Non-claims: not a database migration runner, not entity resolution, not proof of who signed a receipt, no human-time savings measured.

## Tradeoffs
Everything runs on the user's device, so there is no shared team state.

## Consequences
One place states what the system may claim.

## Validation
web/e2e journeys; rm-app tests.
