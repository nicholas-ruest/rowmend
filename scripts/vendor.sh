#!/usr/bin/env bash
# Re-creates vendor/ from the pinned upstream revisions. Rust sources are copied byte for
# byte; only Cargo.toml is rewritten to remove upstream workspace inheritance.
# Usage: scripts/vendor.sh <metaharness checkout> <RuCelium checkout> <output dir>
set -euo pipefail
MH=$1; RC=$2; OUT=$3
test "$(git -C "$MH" rev-parse HEAD)" = 206c837c1470a5b3d46a430e4a99e6bb0a5510c3
test "$(git -C "$RC" rev-parse HEAD)" = da9794bfb9f264862677a9240ee47fd66ab854c6
rm -rf "$OUT"
mkdir -p "$OUT/metaharness/crates/kernel" "$OUT/RuCelium/crates/rucelium-core" "$OUT/RuCelium/crates/rucelium-notary"
cp -R "$MH/crates/kernel/src" "$MH/crates/kernel/build.rs" "$OUT/metaharness/crates/kernel/"
for f in packages/kernel-js/__tests__/fixtures/session-fixture.jsonl packages/kernel-js/__tests__/fixtures/session-fixture.hash packages/projects/__tests__/fixtures/autonomous-cases.json; do
  mkdir -p "$OUT/metaharness/$(dirname "$f")"; cp "$MH/$f" "$OUT/metaharness/$f"
done
cp "$MH/LICENSE" "$OUT/metaharness/"; cp "$RC/LICENSE" "$OUT/RuCelium/"
for c in rucelium-core rucelium-notary; do cp -R "$RC/crates/$c/src" "$OUT/RuCelium/crates/$c/"; done
head_() { printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2021"\nlicense = "MIT"\nrepository = "%s"\ndescription = "%s"\n%s\n[dependencies]\n' "$1" "$2" "$3" "$4"; }
{ head_ ruflo-kernel https://github.com/ruvnet/metaharness "Vendored ruflo-kernel at 206c837c" 'autobenches = false'
  printf 'serde = { version = "1.0", features = ["derive"] }\nserde_json = "1.0"\nthiserror = "1.0"\ned25519-dalek = { version = "3", default-features = false }\nsha2 = { version = "0.10", default-features = false }\nhex = { version = "0.4", default-features = false, features = ["alloc"] }\n\n[dev-dependencies]\nanyhow = "1.0"\n'
} > "$OUT/metaharness/crates/kernel/Cargo.toml"
{ head_ rucelium-core https://github.com/ruvnet/RuCelium "Vendored rucelium-core at da9794bf" ""
  printf 'serde = { version = "1.0", features = ["derive"] }\nserde_json = { version = "1.0", features = ["float_roundtrip"] }\nsha2 = "0.10"\n'
} > "$OUT/RuCelium/crates/rucelium-core/Cargo.toml"
{ head_ rucelium-notary https://github.com/ruvnet/RuCelium "Vendored rucelium-notary at da9794bf" ""
  printf 'rucelium-core = { version = "0.1.0", path = "../rucelium-core" }\nsha2 = "0.10"\ned25519-dalek = "2.1"\nserde = { version = "1.0", features = ["derive"] }\nserde_json = { version = "1.0", features = ["float_roundtrip"] }\n'
} > "$OUT/RuCelium/crates/rucelium-notary/Cargo.toml"
