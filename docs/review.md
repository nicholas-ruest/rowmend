# Independent review of the current build (2026-12-29, fresh Claude agent, read-only)

Summary of the second reviewer's report. The gate reads the five verdict lines below.

- Crates: about 18 qualify of 24 counted; several are very small or overlap (rm-patch and rm-cutover).
- Bounded contexts: about 5 behave as domain contexts; pipeline values are presented as aggregates, and there are no repository or port traits.
- Decision records: more than 25 hold up.
- Integrations: rvm-witness adds little over the file digest, RuCelium proofs are redundant beside the signed receipt, and no enterprise integration is indispensable.
- Concept: 61/100 (relevance 19, pain 14, repeat use 7, differentiation 8, integration 4, feasibility 9).
- Also unmet: no public demo; concept comparison written after implementation began; no distinctive visualization; benchmark baseline is weak and candidate stopping is adaptive against hidden truth; some persistence and orchestration stays in TypeScript.

VERDICT CRATES: FAIL
VERDICT CONTEXTS: FAIL
VERDICT ADRS: PASS
VERDICT INTEGRATIONS: FAIL
VERDICT CONCEPT: FAIL

Fixed after this review, not re-reviewed: preflight with a legacy-only column; key typing creating undecidable conflicts; restore of a forged approval; self-approval through look-alike spacing or invisible characters; a lost withdrawal record; equivalent spellings rewriting the target; overstated Ion and inclusion-proof claims.

---

# Independent review (2026-12-29, separate Claude agent, read-only)

The reviewer's report follows verbatim, except that one sentence naming a local directory was replaced.
The gate reads the four verdict lines at the end.

---

**Rowmend review**

The tree was edited during my review (files changed at 21:38). The save/restore size mismatch and a non-atomic `decide` were fixed while I worked, so I left them out. My runtime tests used a copy taken before those edits; the code behind the findings below was unchanged when I rechecked. All paths are relative to the repository root.

**Necessity soundness held.** A brute-force fuzz confirmed about 1M "settled" cases, covering max, distinct, top-k, ties and presence cells, with no violation. It did not exercise the completion cap.

## Part 1: findings

1. **Critical: values are silently changed or merged** (`crates/rm-value/src/lib.rs:78`).
   - CSV `ver=1.10, n=-0` against `ver=1.1, n=0` gives 0 conflicts. The output is `1.1,0` and both reverse patches are empty.
   - JSON strings `"1.50"` and `"true"` export as number `1.5` and boolean `true`.
   - Keys `1.10` and `1.1` are treated as the same key.
   - Fix: infer a number only if it renders back to the identical string, and keep the source type and text.

2. **High: a Starlark rule can freeze the tab** (`crates/rm-policy/src/lib.rs:54-57`).
   - `x=3; for i in range(40): x=x*x` inside `resolve` ran about 8 minutes before I killed it.
   - `list(range(100000000))` took 39 s before the heap error.
   - Fix: run rules in a Web Worker with a wall-clock kill.

3. **High: duplicate JSON keys are silently dropped** (`crates/rm-ingest-json/src/lib.rs:42`).
   - `{"id":1,"d":5,"d":7}` imports as `d=7`.
   - Fix: use a deserializer that rejects repeated keys, as the Ion reader does.

4. **High: quadratic work freezes within the documented limits** (`crates/rm-app/src/export.rs:12-18,90`, `crates/rm-app/src/project.rs:24,105`).
   - With 1,000 rows and 10 conflicting columns, a receipt takes 2.6 s natively. Extrapolated to 5,000 rows, about a minute.
   - A journal export with 2,000 events takes 4.6 s; at the 20,000 limit, several minutes.
   - Fix: index source rows, build the Merkle tree once, and compute the view once.

5. **High: saved work can be lost** (`web/src/engine.ts:19,116`).
   - A `localStorage` quota error is swallowed silently.
   - If restore fails at startup, the sample loads and the next decision overwrites the saved workspace.
   - Fix: show the write failure, and keep the unreadable copy under another key.

6. **Medium: reversibility is overstated** (`crates/rm-app/src/export.rs:25-40`, `docs/contexts.md` BC10, ADR 0010, ADR 0018).
   - With `ignore secret` and differing secrets, both reverse patches are empty, so the column is unrecoverable.
   - Original column names, row order and number text are also lost. The round-trip check compares normalized data with itself.
   - Separately, the completion cap in ADR 0004 looks unreachable: at most 2×3^6 = 1,458 completions.
   - Fix: patch against the raw source, or narrow the claim.

## Part 2: acceptance verdict

**Overall: FAIL.**

**(a) Crates: FAIL.** There are 24 first-party crates, but only 21 are production (excluding bench, contract and sample). Several are very small (triage about 25 non-test lines, workspace 55, identity 54, viz 59). The triage/viz and witness/notary/attest splits look artificial, so 20 distinct responsibilities are not met.

**(b) Bounded contexts: FAIL.** There are 12 rows, but several have no aggregate or domain events, as `docs/contexts.md` partly admits. Several named "events" only feed report strings. I count about six substantive contexts, not 10.

**(c) ADRs: FAIL.** There are 29, mostly real decisions, but nearly all have one-sentence sections in an identical template. Several are minor or overlapping (for example 0009/0010, 0023, 0025), and 0010's "Exports round-trip" is false. I do not count 25 as substantive. This is the most judgement-dependent of the four.

**(d) Integrations: FAIL.** Only two enterprise and one ruvnet integration are substantive; each side needs three. One in each group is indispensable at runtime.

| Integration | Verdict | Reason |
|---|---|---|
| starlark-rust | Substantive | Real rule engine, though its limits are inadequate. |
| ion-rs | Substantive | Text and binary ingest with exact decimals. Export verification only checks parsing and row count. |
| monaco-editor | Thin | A small editor wrapper using Python highlighting; a textarea would do. |
| rvm-witness | Thin | Upstream hashes only the previous hash and sequence number; content binding is local code. |
| rucelium-notary | Thin | Tree and proof calls only; the product never verifies an inclusion proof. |
| ruflo-kernel witness | Substantive (marginal) | Signs and verifies receipts, a user-facing feature, through very few calls. |

I did not run the web end-to-end tests. My temporary `work/review3/` directory is deleted, and nothing in the reviewed tree was edited. Free disk is now about 1.3 GB.

---

## Changes made after the review (by the author, not re-reviewed)
The verdict lines below are unchanged.
1. Value fidelity: CSV numbers are inferred only when they render back identically; JSON and Ion strings stay strings.
2. Runaway rules: rules run in a Web Worker stopped after 4 seconds; browser test added.
3. Duplicate JSON keys are refused.
4. Quadratic work: one Merkle tree per journal export; indexed source lookups in the screen and reverse patches.
5. Storage: a failed write is shown; an unrestorable saved workspace is preserved and downloadable.
6. Reversibility claims narrowed to the mapped source tables; the unreachable completion cap is stated.

Also: inclusion proofs are now verified in the product, and rule errors are marked in the editor.
Not addressed: the crate, bounded-context and decision-record findings, and the thin rvm-witness integration.

---

Earlier verdict CRATES: FAIL
Earlier verdict CONTEXTS: FAIL
Earlier verdict ADRS: FAIL
Earlier verdict INTEGRATIONS: FAIL
