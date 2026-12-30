# Rowmend final record: INCOMPLETE, not released (2026-12-29 Toronto)

**Why it was relevant:** after a migration, two exports disagree and every differing cell gets reviewed by hand.
**Who would use it:** the engineer or operator who owns a system cutover.
**What it does:** shows which conflicts can change an acceptance number, settles them reversibly, records a two-person sign-off, and writes a guarded change plan for the target with a drift check.

An independent reviewer failed four of five verdicts, so the release gate is closed. There is no public demo, no success-ledger entry and no Core Memory outcome.

## Exact evidence
- Repository (public, checked anonymously): https://github.com/nicholas-ruest/rowmend. It was renamed from `rowmend-dream-machine-20261229` during the evening, not by this session; the old name redirects.
- Hosted-validated commit: `e0f8cae02f0514f5bb8a14d01900c4d1e67f8ff5`
- Hosted run: https://github.com/nicholas-ruest/rowmend/actions/runs/52673052275 — **failure** on the four review gates only; `pages` job skipped.
- Artifact 18209261767, `sha256:9dbf59e09a43df57cf55fdca842b76510db00a7443fc9fd315761cec534af72b`
- Local: `bash scripts/validate.sh` exits 1 on the same four gates. The working folder is not a git checkout; the public tree at `0312b8a` matched it file for file (190 files).
- Commits after `e0f8cae` add this record and correct the repository link in `Cargo.toml` and the page footer. Their hosted result is not recorded here.
- Live demo: none. Both Pages addresses return 404. No browser journey against a public URL was possible.
- Screenshots and trace (local production build):
  - `docs/assets/desktop.png` `94308d88ddc53e3297835718597fcb8aa112ff237f39e936adfbc3910f055c23`
  - `docs/assets/mobile.png` `56ea20dc585a2771b2d475c8f91d46c1b9594b8b86639783a86097a44f52864f`
  - `docs/assets/approved.png` `177ef92d96b58937419bb0f37fb11b101298c574e7c8ab27f02b052a214dbb02`
  - `docs/assets/trace.zip` `bcf8a75069f1e7c328be5d4311efbf441679c5fdc62e1ea50dcbb3f5731bc0bb`

## Engineering: passed
Formatting, warning-denied Clippy, Rust unit and acceptance tests, held-out benchmark, release build, warning-free docs, workspace packaging, unsafe-code check, RustSec (13 allowed maintenance warnings), vendor diff, typecheck, lint, TypeScript tests, production build, production npm audit, 26 browser journeys on desktop and phone profiles.

Inventory: 27 first-party crates (24 counted as production), 34 decision records, 10 listed bounded contexts, 4 animated SVGs. Non-blank lines: Rust 7408 (2577 test), hand-written TypeScript 1103, generated TypeScript 207, TypeScript tests 340, runtime JavaScript 0, CSS 166.

## Independent review ([full summary](docs/review.md))
| Verdict | Result | Main reason |
|---|---|---|
| Crates | FAIL | about 18 of 24 qualify; several very small or overlapping |
| Bounded contexts | FAIL | about 5 behave as domain contexts; no repository or port traits |
| Decision records | PASS | |
| Integrations | FAIL | rvm-witness adds little, RuCelium proofs are redundant, no enterprise integration is indispensable |
| Concept | FAIL, 61/100 (needs 85) | demand is inferred, use is occasional, method is classic certain answers |

The concept score is the blocker that more code would not fix: no real user or issue asks for this tool.

A separate test writer added 19 tests; 9 failed against the build. All now pass. Those defects, and the reviewer's defects in preflight, restore and equivalence handling, were fixed **after** the review and have not been re-reviewed.

## Frontier mechanism
Per-row certain-answer necessity filter adapted from Farsight (arXiv 2612.38503 v1, 23 December 2026). Held-out, 200 synthetic datasets: 2900 decisions against 4095 for column/predicate pushdown and 10076 for reviewing everything, with zero answer mismatches. Limits the reviewer raised: the baseline is not an earlier certain-answer method, the candidate stops adaptively while the baseline is a fixed count, and the synthetic data never exercises missing rows.

## Integrations
Enterprise: Meta starlark-rust 0.14.3, Amazon ion-rust 1.4.0, Microsoft monaco-editor 0.58.0. Ruvnet: rvm-witness 0.1.1, RuCelium `rucelium-notary`, metaharness `ruflo-kernel`. Revisions and roles are in the README. The reviewer did not accept them as sufficient. Tonight's slot 5 also uses starlark-rust and monaco-editor; neither build succeeded, so neither starts a cooldown.

## Other open items
- No public deployment or deployed-SHA journey.
- The three-concept comparison was written after implementation began.
- No distinctive visualization beyond the record editor and progress bar.
- Some persistence, signing-seed storage and rule-run orchestration remains in TypeScript.
- The README lacks vendored and documentation line counts.
- Preflight and SQL use canonical column names; binary Ion cannot be opened from the browser.
- Earlier commits' `trace.zip` contained local file paths (including the macOS username). The current file is scrubbed; history was not rewritten.
- Core Memory guidance from the run folder is marked unscreened; it was treated as past evidence only and is not copied here. The Core Memory server was unavailable to this session.
- This session verified slot 3 only. The other four applications belong to their own slots.
