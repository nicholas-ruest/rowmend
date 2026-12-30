# ADR 0029: Vendor git-only upstream crates byte for byte
Status: accepted (2026-12-29)

## Context
`ruflo-kernel` is not on crates.io and `rucelium-notary` needs its sibling core crate. Git dependencies cannot be packaged, and packaging is one of the fixed gates.

## Alternatives considered
- Keep git dependencies and drop the packaging gate.
- Copy the needed functions into first-party code, losing provenance.
- Vendor the crates at a pinned revision and verify the copy.

## Decision
`scripts/vendor.sh` copies sources unchanged from the pinned revisions and rewrites only manifests; validation fetches those revisions again and diffs the tree. Upstream licences travel with the code.

## Tradeoffs
Updates are manual, and validation needs network access. Feature unification changes JSON number handling for one upstream test, so upstream kernel tests run in isolation.

## Consequences
Vendored code is excluded from first-party crate and line counts, so it cannot inflate the inventory.

## Validation
Vendor diff and `cargo package --workspace` steps in `scripts/validate.sh`.
