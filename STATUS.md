# Rowmend — build status (slot 3, 2026-12-29 Toronto)

## Log
- 20:53 discovery start. Free disk 14 GiB. Read automation memory/ledger, Dec 29 Radar and Frontier Scout.
- 21:0x Verified frontier source: arXiv 2612.38503 (Farsight), v1 Wed 23 Dec 2026 07:45:33 UTC. No author code repo located (gh repository search returned none).
- 21:0x Verified starlark 0.14.3, ion-rs 1.4.0, rvm-witness 0.1.1, rucelium-notary @da9794bf compile to wasm32.
- Source writing started.

## Relevance brief (winner)
User: engineer/operator cutting a system over (CRM, billing, datastore) who holds two exports that disagree.
Pain: thousands of differing cells, reviewed by hand, although only some can change the cutover acceptance numbers; hand edits are not reversible.
Evidence (dated): (1) 2026-12-29 Frontier Scout: query-relevant judgment pruning (Farsight, Dec 23); (2) slot-3 brief from the automation owner, 2026-12-29; (3) 2026-12-28 Retry Quilt / Envfold entries show recurring "which historical state still applies" reconciliation friction.
Shortfall: no direct customer interview or issue asking for this tool; demand evidence is inferential.

## Resumed session (21:00 Toronto)
- User directive: public repo nicholas-ruest/rowmend-dream-machine-20261229 (verified PUBLIC, Pages build_type=workflow); a sync worker mirrors this tree to main. Publish the real demo even though publication-eligibility gates will not all pass.
- Core guidance read (unscreened; deduplicated). Applied: held-out cases separate from development seeds; no persisted evaluator state; production-only npm audit; evidence bound to exact head SHA; no union merges.
- Prior UIs reviewed: keepset and oracle-kiln screenshots. Both lead with an oversized hero and summary cards. Rowmend opens directly into the editor instead.
- Crates written and tested so far: value, csv, json, ion, schema, identity, merge, checks, necessity (exhaustive soundness test over 399 random datasets).
