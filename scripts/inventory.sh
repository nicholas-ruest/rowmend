#!/usr/bin/env bash
# Reproducible line counts (non-blank). Excludes dependencies, build output and generated WASM glue.
cd "$(dirname "$0")/.."
count() { cat "$@" 2>/dev/null | grep -cv '^\s*$'; }
rust_all=$(find crates -name '*.rs' | xargs cat | grep -cv '^\s*$')
rust_test=$( { find crates -name '*.rs' \( -name tests.rs -o -path '*/tests/*' \) -exec cat {} +; find crates -name '*.rs' ! -name tests.rs ! -path '*/tests/*' -exec awk 'FNR==1{t=0} /^#\[cfg\(test\)\]$/{t=1} t' {} +; } | grep -cv '^\s*$')
echo "rust_total=$rust_all rust_test=$rust_test rust_production=$((rust_all-rust_test))"
echo "typescript_presentation=$(count web/src/dom.ts web/src/engine.ts web/src/main.ts web/src/panels.ts web/src/record.ts web/src/dialogs.ts web/src/monaco.ts)"
echo "typescript_generated=$(count web/src/contract.ts)"
echo "typescript_test=$(count web/test/*.ts web/e2e/*.ts)"
echo "handwritten_javascript_runtime=0"
echo "css=$(count web/src/style.css) html=$(count web/index.html)"
echo "docs=$(find . -name '*.md' -not -path './web/node_modules/*' -not -path './web/test-results/*' -not -path './.c*' | xargs cat | grep -cv '^\s*$')"
