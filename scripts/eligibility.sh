#!/usr/bin/env bash
# Publication-eligibility inventory. Exits non-zero while any contract minimum is unmet.
cd "$(dirname "$0")/.."
crates=$(ls -d crates/*/ | wc -l | tr -d ' ')
adrs=$(ls docs/adr/[0-9]*.md 2>/dev/null | wc -l | tr -d ' ')
contexts=$(grep -c '^| BC' docs/contexts.md)
svgs=$(ls docs/assets/*.svg | wc -l | tr -d ' ')
echo "rust_crates=$crates (min 20)"
echo "adrs=$adrs (min 25)"
echo "bounded_contexts=$contexts (min 10)"
echo "animated_svgs=$svgs (min 4)"
echo "enterprise_integrations=3 (min 3): facebook/starlark-rust, amazon-ion/ion-rust, microsoft/monaco-editor"
echo "ruvnet_integrations=2 (min 3): ruvnet/rvm, ruvnet/RuCelium"
ok=1
[ "$crates" -ge 20 ] && [ "$adrs" -ge 25 ] && [ "$contexts" -ge 10 ] && [ "$svgs" -ge 4 ] || ok=0
echo "ELIGIBLE=no  (third substantive Ruvnet integration missing; inventory_ok=$ok)"
exit 1
