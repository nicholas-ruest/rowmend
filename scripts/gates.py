#!/usr/bin/env python3
"""Fail-closed release gates: inventories, substance checks, integration pins and the independent review."""
import json, re, sys, xml.dom.minidom
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
fail = []
def need(ok, msg):
    if not ok:
        fail.append(msg)
def text(p):
    f = ROOT / p
    return f.read_text() if f.exists() else ""

crates = sorted(p for p in (ROOT / "crates").iterdir() if (p / "Cargo.toml").exists())
tested = [c for c in crates if any("#[test]" in f.read_text() for f in c.rglob("*.rs"))]
production = [c for c in crates if c.name not in ("rm-bench", "rm-contract", "rm-sample")]
need(len(production) >= 20, f"production crates {len(production)} < 20")
need(len(tested) == len(crates), f"crates without tests: {sorted(c.name for c in set(crates) - set(tested))}")

adrs = sorted((ROOT / "docs/adr").glob("[0-9]*.md"))
need(len(adrs) >= 25, f"ADRs {len(adrs)} < 25")
need(len({a.name[:4] for a in adrs}) == len(adrs), "duplicate ADR numbers")
for a in adrs:
    body = a.read_text()
    for h in ("Status:", "## Context", "## Alternatives considered", "## Decision", "## Tradeoffs", "## Consequences", "## Validation"):
        need(h in body, f"{a.name} lacks {h}")
contexts = len(re.findall(r"^\| BC\d+ ", text("docs/contexts.md"), re.M))
need(contexts >= 10, f"contexts {contexts} < 10")

svgs = sorted((ROOT / "docs/assets").glob("*.svg"))
need(len(svgs) >= 4, f"animated SVGs {len(svgs)} < 4")
for s in svgs:
    body = s.read_text()
    xml.dom.minidom.parseString(body)
    need("<animate" in body and "<title" in body and "<desc" in body, f"{s.name} lacks animation or description")
readme = text("README.md")
for s in svgs:
    need(s.name in readme, f"README does not embed {s.name}")
for shot in ("docs/assets/desktop.png", "docs/assets/mobile.png"):
    need((ROOT / shot).exists() and Path(shot).name in readme, f"missing screenshot {shot}")

lock, weblock = text("Cargo.lock"), text("web/package-lock.json")
pins = {"starlark": "0.14.3", "ion-rs": "1.4.0", "rvm-witness": "0.1.1", "rucelium-notary": "0.1.0", "ruflo-kernel": "0.1.0"}
for name, version in pins.items():
    need(f'name = "{name}"\nversion = "{version}"' in lock, f"{name} {version} not locked")
need('"node_modules/monaco-editor"' in weblock and '"version": "0.58.0"' in weblock, "monaco-editor 0.58.0 not locked")
for repo in ("facebook/starlark-rust", "amazon-ion/ion-rust", "microsoft/monaco-editor", "ruvnet/rvm", "ruvnet/RuCelium", "ruvnet/metaharness"):
    need(repo in readme, f"README integration table lacks {repo}")
need(text("LICENSE").startswith("MIT License"), "LICENSE is not MIT")

review = text("docs/review.md")
for key in ("CRATES", "CONTEXTS", "ADRS", "INTEGRATIONS", "CONCEPT"):
    need(f"VERDICT {key}: PASS" in review, f"independent review has not passed {key}")

print(json.dumps({"crates": len(crates), "tested_crates": len(tested), "adrs": len(adrs), "contexts": contexts,
                  "animated_svgs": len(svgs), "failures": fail}, indent=2))
sys.exit(1 if fail else 0)
