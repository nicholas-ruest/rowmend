# Bounded contexts

One Rust workspace; context boundaries are crate boundaries. Some contexts are small services rather than rich
aggregates: that is stated in the table rather than dressed up.

```mermaid
flowchart LR
  Ingestion --> Alignment --> Identity --> Divergence
  Checks --> Necessity
  Divergence --> Necessity --> Triage --> App
  Divergence --> Resolution --> Necessity
  Policy --> Resolution
  Resolution --> Provenance --> App
  Resolution --> Restoration --> App
  App --> Persistence
  App --> Presentation
```

| ID | Context (crates) | Consistency boundary | Invariant | Events / outputs | Anti-corruption | Test |
|---|---|---|---|---|---|---|
| BC1 | Ingestion (rm-ingest-csv/json/ion) | `Table` | bounded, rectangular, unique headers, no rounding | table accepted or refused | CSV, serde_json, ion-rs adapters | crate tests |
| BC2 | Alignment (rm-schema) | `Mapping` | renames never collide | aligned table | declared statements only | renames_and_normalizes |
| BC3 | Identity (rm-identity) | `Indexed` | one non-blank row per key | identity index | none needed | duplicate_and_blank_keys |
| BC4 | Divergence (rm-merge) | `Merged` | open cells hold only exported values | settled or open cells | side labels | rm-merge tests |
| BC5 | Cutover checks (rm-checks) | `Check` | known columns, bounded grammar | canonical `Answer` | parser | rm-checks tests |
| BC6 | Necessity (rm-necessity) | `Necessity` | never drops a cell that matters | necessary cells per check | none needed | exhaustive soundness |
| BC7 | Policy (rm-policy) | rule evaluation | proposes only held values, bounded execution | `Proposal` | starlark-rust | hostile rules |
| BC8 | Resolution (rm-resolution) | `Session` aggregate | append-only; one active decision per cell | `Decided`, `Reverted` | replay port | decide_revert_replay |
| BC9 | Provenance (rm-witness, rm-notary) | journal chain and root | entry matches record and proof | witness links, receipts | rvm-witness, rucelium-notary | tamper tests |
| BC10 | Restoration (rm-patch, rm-export) | `Output` | inverse patch reproduces source | files, reverse steps | ion-rs writer check | inverse test |
| BC11 | Persistence (rm-workspace) | versioned envelope | digest and version verified before use | snapshot | replay through BC8 | round_trip_and_refusals |
| BC12 | Review triage and layout (rm-triage, rm-viz) | review queue | presence first; every conflict has one mark | queue, navigator | none needed | ordering tests |

Ubiquitous language: **export**, **snapshot**, **conflict**, **candidate**, **check**, **necessary**,
**settled**, **decision**, **reopen**, **reverse patch**.

## Outcome traceability

| User outcome | Contexts | ADRs | Crates | Tests |
|---|---|---|---|---|
| Review only what can change acceptance numbers | BC5, BC6, BC12 | 2-5, 26 | rm-checks, rm-necessity, rm-triage | soundness, heldout_threshold, E2E happy path |
| Never lose accepted work | BC1-3, BC7, BC11 | 8, 14, 21 | ingest, identity, policy, workspace | E2E adversarial and restart |
| Change your mind or roll back | BC8, BC10 | 15, 18 | rm-resolution, rm-patch | decide_revert_replay, inverse |
| Show who decided what | BC9 | 16, 17 | rm-witness, rm-notary | tamper tests |

Support crates outside the contexts: rm-value (shared types), rm-sample (synthetic data), rm-app (application
service), rm-contract (type generation), rm-wasm (browser adapter), rm-bench (evaluation).
