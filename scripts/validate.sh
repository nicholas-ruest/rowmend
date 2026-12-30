#!/usr/bin/env bash
# The one fixed validation command. Every gate fails closed; nothing deploys unless this exits 0.
set -euo pipefail
cd "$(dirname "$0")/.."
echo "sha=$(git rev-parse HEAD 2>/dev/null || echo unversioned) dirty=$(git status --porcelain 2>/dev/null | wc -l | tr -d ' ')"
OWN=(); for c in crates/*; do OWN+=(-p "$(basename "$c")"); done
THIRD=(--exclude ruflo-kernel --exclude rucelium-core --exclude rucelium-notary)

cargo fmt "${OWN[@]}" --check
cargo clippy --workspace "${THIRD[@]}" --all-targets --all-features --locked -- -D warnings
cargo test --workspace --exclude ruflo-kernel --all-features --locked
cargo test -p ruflo-kernel --locked
cargo test --release -p rm-bench --locked -- --ignored --nocapture
cargo build --workspace --release --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace "${THIRD[@]}" --no-deps --locked
# Cargo reuses an earlier extraction of an unpublished crate at the same version; verify fresh sources.
for c in crates/*; do rm -rf "${CARGO_HOME:-$HOME/.cargo}"/registry/src/-*/"$(basename "$c")-0.1.0"; done
cargo clean "${OWN[@]}" # only this workspace's crates; drops artifacts built from that stale copy
cargo package --workspace --locked --allow-dirty
for c in crates/*; do grep -q 'forbid(unsafe_code)' "$c/src/lib.rs" || { echo "missing forbid(unsafe_code): $c"; exit 1; }; done
cargo audit

up=$(mktemp -d); trap 'rm -rf "$up"' EXIT
for pin in metaharness:206c837c1470a5b3d46a430e4a99e6bb0a5510c3 RuCelium:da9794bfb9f264862677a9240ee47fd66ab854c6; do
  git init -q "$up/${pin%:*}"
  git -C "$up/${pin%:*}" fetch -q --depth 1 "https://github.com/ruvnet/${pin%:*}" "${pin#*:}"
  git -C "$up/${pin%:*}" checkout -q FETCH_HEAD
done
scripts/vendor.sh "$up/metaharness" "$up/RuCelium" "$up/vendor"
diff -r vendor "$up/vendor"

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
python3 -I scripts/gates.py
echo "VALIDATION PASSED"
