#!/usr/bin/env bash
# The one fixed validation command. Engineering gates fail fast; publication-eligibility
# gates are reported by scripts/eligibility.sh and are deliberately not hidden here.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo test --release -p rm-bench --locked -- --ignored --nocapture
cargo build --workspace --release --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
for c in crates/*; do grep -rq 'forbid(unsafe_code)' "$c/src/lib.rs" || { echo "missing forbid(unsafe_code): $c"; exit 1; }; done
cargo audit
(
  cd web
  npm ci
  npm run wasm
  npm run typecheck
  npm run lint
  npm test
  npm run build
  npm audit --omit=dev
  npm run e2e
)
echo "VALIDATION PASSED"
