# Rowmend — build status (slot 3, 2026-12-29 Toronto)

## Log
- 20:53 discovery start. Free disk 14 GiB. Read automation memory/ledger, Dec 29 Radar and Frontier Scout.
- 21:0x Verified frontier source: arXiv 2612.38503 (Farsight), v1 Wed 23 Dec 2026 07:45:33 UTC. No author code repo located (gh repository search returned none).
- 21:0x Verified starlark 0.14.3, ion-rs 1.4.0, rvm-witness 0.1.1, rucelium-notary @da9794bf compile to wasm32.
- Source writing started.

## Relevance brief (winner)
User: engineer/operator cutting a system over (CRM, billing, datastore) who holds two exports that disagree.
Pain: thousands of differing cells, reviewed by hand, although only some can change the cutover acceptance numbers; hand edits are not reversible.
Evidence (dated): (1) 2026-12-29 Frontier Scout: query-relevant judgment pruning (Farsight, Dec 23); (2) slot-3 brief from the automation owner, 2026-12-29; (3) 2026-12-28 Retry Quilt / Envfold entries show recurring "which historical state still applies" reconciliation friction.
Shortfall: no direct customer interview or issue asking for this tool; demand evidence is inferential.

## Resumed session (21:00 Toronto)
- User directive: public repo nicholas-ruest/rowmend-dream-machine-20261229 (verified PUBLIC, Pages build_type=workflow); a sync worker mirrors this tree to main. Publish the real demo even though publication-eligibility gates will not all pass.
- Core guidance read (unscreened; deduplicated). Applied: held-out cases separate from development seeds; no persisted evaluator state; production-only npm audit; evidence bound to exact head SHA; no union merges.
- Prior UIs reviewed: keepset and oracle-kiln screenshots. Both lead with an oversized hero and summary cards. Rowmend opens directly into the editor instead.
- Crates written and tested so far: value, csv, json, ion, schema, identity, merge, checks, necessity (exhaustive soundness test over 399 random datasets).

## Release gates made fail-closed (2026-12-29, late evening)
- `scripts/gates.py` replaces the inventory script that could be ignored; CI no longer has `|| true`; Pages deploys only after validation passes.
- Independent test writer: 9 of 11 acceptance tests passed; 2 real defects (refused decision change could revert the old decision; a saveable workspace could be unrestorable). Both fixed; 11/11 pass.
- Production dependency audit found DOMPurify advisories via Monaco 0.58.0; overridden to 3.5.2; audit now clean.
- `bash scripts/validate.sh`: every step passes, including held-out benchmark, packaging, RustSec (allowed maintenance warnings only) and 14 browser tests. It exits 1 on the independent review gate, which is still pending.
- The disk filled up once (shared by the five builds); only this slot's scratch copies were removed.

## Outcome: INCOMPLETE, not deployed (2026-12-29)
- Independent review verdict: crates, contexts, ADRs and integrations all FAIL (verbatim in docs/review.md).
- Its six correctness findings are fixed and tested (not re-reviewed).
- `bash scripts/validate.sh` passes every engineering step (held-out 2900 vs 4095 vs 10076, 20 browser tests, audits, packaging) and exits 1 only on the review gate.
- No Pages deployment, no success-ledger or Core Memory entry (Core Memory server also failed to connect).
- To finish: replace or deepen rvm-witness and monaco so three ruvnet and three enterprise integrations are substantive; give 10+ contexts real aggregates and events; consolidate the artificial crate splits and reach 20 substantive production crates; rewrite the decision records with real analysis; then obtain a new independent review.
- Frontier benchmark data is synthetic. Tonight's slot 5 also uses starlark-rust and monaco-editor. Earlier tonight this session deleted build output in the shared cargo target directory, which may have forced other builds to recompile.

## Final receipt (2026-12-29, 22:10 Toronto)
| Item | Result |
|---|---|
| Source commit validated | `6c0b4fed99d3db34189633c965671e28500b5cde` (all 169 files matched the local tree; later commits only append this receipt) |
| Hosted CI | run 52666694009: `validate` failed at the review gate only; `pages` skipped; artifact `rowmend-evidence-6c0b4fed…` |
| Hosted results before the gate | tests passed, 20/20 browser tests, production dependency audit 0 findings |
| Reproduce | `bash scripts/validate.sh` (expected exit 1 until the review passes) |
| Held-out (seeds 1000–1199) | every conflict 10076, pushdown 4095, necessity 2900; 0 mismatches |
| Screenshots and trace | `docs/assets/desktop.png`, `mobile.png`, `trace.zip` (local run, visually inspected) |
| Public demo | none (URL returns 404) |
| Ledger / Core Memory | not recorded |

## Independent verification session (2026-12-29, about 22:07-22:45) — INCOMPLETE, not deployed
- Added pattern, sign-off, cutover-plan and profiling crates; deepened the rvm ledger and Monaco integrations; rewrote 34 decision records.
- A fresh reviewer FAILED crates, bounded contexts, integrations and concept (61/100, needs 85); decision records PASSED. An independent test writer found 9 defects in the new work and preflight; all 9 now pass, and reviewer defects in preflight, restore and equivalence handling are fixed. The fixes were not re-reviewed.
- `bash scripts/validate.sh`: every engineering step passes (116 Rust unit tests and the acceptance suite, held-out benchmark, audits, packaging, 26 browser tests); exits 1 on the four review gates.
- No deployment, no success-ledger entry, no Core Memory outcome.
- 22:55 hosted run 52673052275 on e0f8cae failed on the four review gates only; Pages skipped. Final record: FINAL.md.
