# Bounded contexts

One Rust workspace; each context is a crate with its own types and no access to another context's internals.
`rm-app` is the only application service: it calls commands, and it translates between contexts.

```mermaid
flowchart LR
  subgraph Intake
    Ingestion --> Alignment --> Identity --> Divergence
    Alignment --> Profiling
  end
  Divergence --> Necessity
  Divergence --> Patterns
  Divergence --> Resolution
  Policy --> Resolution
  Patterns --> Resolution
  Resolution --> Necessity --> Review
  Resolution --> Ledger --> Signoff
  Resolution --> Cutover
  Signoff --> Attestation
  Cutover --> Attestation
```

Relationships: Intake is upstream of everything and publishes plain tables and a `Merged` dataset. Resolution is the
core domain. Necessity, Patterns, Cutover and Ledger are downstream of it and never write to it except through its
commands. External systems are reached only through adapters: CSV, serde_json and ion-rs (ingestion), starlark-rust
(Policy), rvm-witness (Ledger), rucelium-notary and ruflo-kernel (Provenance and Attestation), and SQL text (Cutover).

## Contexts

| ID | Context (crate) | Aggregate / consistency boundary | Domain events |
|---|---|---|---|
| BC1 | Alignment (`rm-schema`) | `Mapping` | `ColumnsAligned` |
| BC2 | Identity (`rm-identity`) | `Indexed` | `RowsIdentified` |
| BC3 | Divergence (`rm-merge`) | `Merged` | `DivergenceFound` |
| BC4 | Profiling (`rm-profile`) | `Profile` | `ProfileEvent` |
| BC5 | Necessity (`rm-necessity`, `rm-checks`) | `Necessity` over a check set | `CheckSettled` |
| BC6 | Resolution (`rm-resolution`) | `Session` | `Event::Decided`, `Event::Reverted` |
| BC7 | Systematic differences (`rm-pattern`) | `PatternBook` | `PatternEvent` |
| BC8 | Sign-off (`rm-signoff`) | `Signoff` | `SignoffEvent` |
| BC9 | Cutover (`rm-cutover`) | `Plan` | `CutoverEvent` |
| BC10 | Decision ledger (`rm-witness`) | `Ledger` | `LedgerEvent` |

### Alignment
*Language:* rename, casefold, trim, ignore, canonical column. *Invariants:* a rename never makes two columns collide;
equivalences affect comparison only and keep the legacy spelling. *Port:* `apply(Table)`, `same(column, a, b)`.
*Tests:* `rm-schema`.

### Identity
*Language:* key, identified row. *Invariants:* the key column exists; no blank or repeated key; a refusal refuses the
whole import. *Port:* `Indexed::new(table, key)`. *Tests:* `rm-identity`, duplicate-key browser journey.

### Divergence
*Language:* candidate, side, settled, open, presence. *Invariants:* an open cell holds at least two distinct values,
each held by a named side; a one-sided change against the snapshot settles; an untouched row deleted on one side is
dropped. *Port:* `merge(base, left, right, same)`. *Tests:* `rm-merge`.

### Profiling
*Language:* mixed column, type drift, one-sided column, key candidate. *Invariants:* a key candidate is filled and
unique in every export; findings never change data. *Port:* `Profile::of(left, right, base).events()`.
*Tests:* `rm-profile`.

### Necessity
*Language:* check, contribution, pivotal, certain, settled. *Invariants:* a check reported settled has one answer under
every completion; doubt keeps a cell. *Port:* `necessary(merged, checks)`; `newly_settled(before, after)`.
*Tests:* brute-force equivalence in `rm-necessity`, `rm-bench`.

### Resolution
*Language:* decision, reopen, actor, journal. *Invariants:* only held values; one active decision per cell; history is
append-only; replay re-applies every rule. *Port:* `decide`, `revert`, `replay`. *Tests:* `rm-resolution`, `rm-app`
acceptance.

### Systematic differences
*Language:* relation, pattern, member, accept. *Invariants:* at least three members all satisfying the relation; no
cell in two patterns; accept is all or nothing and never overwrites an earlier decision. *Port:* `detect`, `accept`.
*Anti-corruption:* writes only through `Session::decide`. *Tests:* `rm-pattern`.

### Sign-off
*Language:* submit, approve, stale, state digest. *Invariants:* nothing submitted while a check is open; approver is
another name; any digest change invalidates; restore replays the history. *Port:* `submit`, `approve`, `observe`,
`replay`. *Tests:* `rm-signoff`.

### Cutover
*Language:* plan, step, drift, preflight, rollback. *Invariants:* apply yields the merged rows; rollback yields the
reviewed rows; drift blocks apply. *Port:* `draft`, `preflight`, `apply`, `rollback`, `sql`.
*Anti-corruption:* `rm-app/src/cutover.rs` maps a fresh export into keyed rows in plan column order.
*Tests:* `rm-cutover`.

### Decision ledger
*Language:* record, epoch, link, binding, reopening. *Invariants:* one record per journal entry; epochs drain before
the ring overwrites; a record verifies only under the inputs it was written for. *Port:* `record`, `verify`.
*Anti-corruption:* upstream `WitnessRecord` never leaves the crate; callers see `Kind` and `Link`.
*Tests:* `rm-witness`.

## Supporting crates, not counted as contexts
Ingestion (`rm-ingest-csv`, `-json`, `-ion`) and Policy (`rm-policy`) are adapters that return values or refusals.
Provenance receipts (`rm-notary`), Attestation (`rm-attest`), Restoration (`rm-patch`, `rm-export`), Persistence
(`rm-workspace`) and Review ordering (`rm-review`) are services without an aggregate of their own. `rm-value` is the
shared kernel; `rm-app`, `rm-wasm` and `rm-contract` are application and adapter layers; `rm-sample` is synthetic data
and `rm-bench` is evaluation.

## Outcome traceability

| User outcome | Contexts | ADRs | Crates | Tests |
|---|---|---|---|---|
| Review only what can change acceptance numbers | BC5 | 2-5, 26 | rm-checks, rm-necessity, rm-review | soundness, heldout_threshold, happy-path journey |
| Settle a one-reason difference once | BC7, BC6 | 30 | rm-pattern, rm-resolution | rm-pattern, cutover journey |
| Never lose or corrupt accepted work | BC1-4, BC6 | 8, 10, 14, 21, 34 | ingest, schema, identity, profile, policy, workspace | adversarial and restart journeys |
| Change your mind or roll back | BC6, BC9 | 15, 18, 33 | rm-resolution, rm-patch, rm-cutover | replay, inverse, rollback |
| Prove who decided and approved what | BC8, BC10 | 16, 17, 28, 31, 32 | rm-witness, rm-notary, rm-attest, rm-signoff | tamper, self-approval, receipt journey |
| Cut over without overwriting newer data | BC9 | 33 | rm-cutover | drift preflight |
