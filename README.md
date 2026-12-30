# 🧵 Rowmend

> **Status: not released.** An independent review failed this build on the acceptance bar ([report](docs/review.md)), so the deployment gate is closed and there is no public demo. It runs locally.

**Two exports disagree after a migration. Rowmend shows which disagreements can change your cutover numbers, lets you settle them (one by one or one cause at a time), has a second person approve, and writes the guarded change script for the target.**

It is for the person who owns a system cutover: billing, CRM or account data exported from the old platform and the new one. The recurring problem is that every differing cell gets reviewed by hand, although many cannot change any acceptance check, and spreadsheet edits cannot be reversed or shown to anyone afterwards. Everything runs in your browser; no file leaves your machine.

![Reconciliation editor, desktop](docs/assets/desktop.png)

## Built on

### Enterprise open source
| Project | Maintainer | License | Release and revision | Role and source location | Tested success / rejection | Without it |
|---|---|---|---|---|---|---|
| [facebook/starlark-rust](https://github.com/facebook/starlark-rust) | Meta | Apache-2.0 | 0.14.3 @ `e6bcc4effd90` | runs and lints your resolution rules; `crates/rm-policy` | proposals applied / runaway or wrong-typed rules refused | no rule-based resolution |
| [amazon-ion/ion-rust](https://github.com/amazon-ion/ion-rust) | Amazon | Apache-2.0 | 1.4.0 @ `e3f830e48db4` | typed Ion text input, and read-back verification of the Ion export; `crates/rm-ingest-ion`, `crates/rm-export` | typed values read / malformed stream refused | no Ion input, and Ion output goes unverified |
| [microsoft/monaco-editor](https://github.com/microsoft/monaco-editor) | Microsoft | MIT | 0.58.0, tag `a310cd1f26fa` | rules language with column completion, hover and live Rust diagnostics; character diff of long values; `web/src/monaco.ts` | completion, markers and diff journeys / error marked, data unchanged | no completion, inline diagnostics or character-level comparison |

### ruvnet
| Project | Maintainer | License | Release and revision | Role and source location | Tested success / rejection | Without it |
|---|---|---|---|---|---|---|
| [ruvnet/rvm](https://github.com/ruvnet/rvm) (`rvm-witness`) | ruvnet | MIT OR Apache-2.0 | 0.1.1 @ `76eeb132e8ef` | the decision ledger: `WitnessLog::signed_append`, HMAC signer, epoch snapshots, chain verification, record queries; `crates/rm-witness` | untouched workspace restores / edited journal refused | restore cannot verify history (**indispensable**) |
| [ruvnet/RuCelium](https://github.com/ruvnet/RuCelium) (`rucelium-notary`) | ruvnet | MIT | 0.1.0 @ `da9794bfb9f2` | Merkle inclusion proof per decision, checked when a journal is verified against a receipt; `crates/rm-notary` | entries prove inclusion / altered or missing entry fails | no per-decision inclusion proof |
| [ruvnet/metaharness](https://github.com/ruvnet/metaharness) (`ruflo-kernel`) | ruvnet | MIT | 0.1.0 @ `206c837c1470` | Ed25519 signed cutover receipt; `crates/rm-attest` | genuine file verifies / altered file or receipt refused | no signed receipt |

Monaco 0.58.0 ships a DOMPurify release with published advisories, so `web/package.json` overrides it to 3.5.2; the production dependency audit then reports no findings.

The upstream chain hash covers sequence and previous hash, so Rowmend binds each entry's contents with a SHA-256 payload that the upstream HMAC tag then covers, keyed by the inputs. That is integrity, not authorship. RuCelium and metaharness sources are vendored unchanged ([ADR 29](docs/adr/0029-vendored-upstreams.md)).

## How it works
![Merging two exports](docs/assets/merge.svg)
![Only conflicts that can change a check need a decision](docs/assets/necessity.svg)
![Every decision is journalled](docs/assets/journal.svg)
![A reverse patch restores either source](docs/assets/reverse.svg)

```mermaid
flowchart LR
  F[CSV / JSON / Ion exports] --> I[ingestion adapters] --> S[schema + identity] --> M[merge]
  M --> N[necessity filter] --> R[resolution journal]
  P[Starlark rules] --> R
  R --> W[witness + signature] --> X[merged export, reverse patches, receipt]
  N --> V[rm-wasm] --> U[TypeScript presentation]
  R --> V
```

Architecture: [bounded contexts](docs/contexts.md), [decision records](docs/adr/), [system overview](docs/adr/0027-system-overview.md), [discovery record](docs/discovery.md), [independent review](docs/review.md).

![Phone layout](docs/assets/mobile.png)

## What else it does before a cutover
- **Systematic differences:** conflicts with one cause (a factor, an offset, letter case, a suffix) are grouped and can be accepted together.
- **Profiling:** type drift and one-sided columns are named at import.
- **Sign-off:** one name submits, a different one approves; any later change withdraws it.
- **Change plan:** insert, update and delete steps for the target, with rollback and guarded SQL.
- **Preflight:** a fresh target export is compared with what was reviewed, and drift is named.

## Using it
1. The page opens with a fictional billing cutover. Pick a value for the record in view (click, or keys 1/2/3); Undo reverts.
2. **Files** opens your own exports, the rule editor, save/restore, preflight and receipt verification.
3. **Export** gives the merged data, reverse patches, the change plan, the sign-off record and a signed receipt. Merged export stays blocked while a check could still change.

## Set up and verify
Needs Rust (stable, `wasm32-unknown-unknown`), `wasm-pack`, `cargo-audit`, Node 22, and network access for dependencies.
```bash
cd web && npm ci && npx playwright install chromium && npm run wasm && npm run build && npx vite preview
# from the repository root, the single fixed validation:
bash scripts/validate.sh
```
It runs formatting, clippy with warnings denied, all tests, the held-out benchmark, release build, docs, packaging, unsafe-code check, RustSec, vendor diff, frontend checks, browser journeys and the inventory gates. Any failure stops it, and nothing deploys.

## Measured frontier mechanism
The necessity filter adapts [Farsight (arXiv 2612.38503 v1, 23 December 2026)](https://arxiv.org/abs/2612.38503): spend effort only on unknowns that can change a query's answer. [Preregistration](benchmarks/preregistration.md) preceded the first run on 200 held-out synthetic datasets (seeds 1000–1199):

| Strategy | Cells a person must decide |
|---|---|
| Review every conflict | 10076 |
| Query-column pushdown (baseline) | 4095 |
| Necessity filter | 2900 (29% fewer than baseline) |

Zero answer mismatches. This measures decision counts on synthetic data, not human time.

## Language inventory
Non-blank lines, `bash scripts/inventory.sh`: Rust 6900 (about 2100 test), hand-written TypeScript presentation 1103, generated TypeScript 207, TypeScript tests 340, hand-written runtime JavaScript 0, CSS 166. Rust is about 81% of handwritten functional lines; all merge, check, pattern, sign-off, plan, journal and receipt logic is Rust.

## Privacy and security
No server, telemetry or network calls after load. Exports stay in memory; saving writes to this browser's storage, including a signing key. Inputs are size-bounded and rendered as text. Rules have no file, network or clock access and have execution limits.

## Limits and non-claims
- The signing key is trust-on-first-use: compare the public key with the sender.
- Rows are matched by an exact key; no fuzzy matching.
- Reverse patches restore each export as mapped. Ignored columns, original headers and row order are not in them; keep the original files.
- Rules are stopped after 4 seconds.
- Completion enumeration is capped per record; past the cap a cell is treated as needed.
- The browser opens text files only, so binary Ion needs converting to text first; Ion timestamps are read as text.
- The change plan and SQL use the canonical column names after `rename`; if your mapping renames target columns, rename them back before running.
- Sign-off names are typed, not authenticated. The SQL has a placeholder table name and no column types; review it before running.
- Not a migration runner, no shared team state.
- Patterns, sign-off and the change plan are not covered by the benchmark; no measured benefit is claimed for them.
- No "first of its kind" claim; see the [searches and prior art](docs/discovery.md).

MIT © 2026 Nicholas Ruest. Vendored code keeps its upstream license.
