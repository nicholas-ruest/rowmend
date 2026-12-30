# ADR 0029: Vendor git-only upstream crates byte for byte

Status: accepted (2026-12-29)

## Context
ruflo-kernel is not published on crates.io and rucelium-notary is consumed with its core crate, so a git dependency blocks workspace packaging.

## Alternatives considered
Git dependencies without packaging; skip the packaging gate; vendor at a pinned revision.

## Decision
`scripts/vendor.sh` copies Rust sources unchanged from the pinned revisions and rewrites only Cargo.toml. Validation regenerates and diffs `vendor/`. Upstream licences travel with the code.

## Tradeoffs
Updates are manual. Under workspace feature unification one upstream session-canonicalisation test sees different JSON number handling, so upstream kernel tests run in isolation; the witness module uses only strings and integers.

## Consequences
Vendored code is excluded from first-party crate and line counts.

## Validation
scripts/validate.sh vendor diff and packaging steps.
