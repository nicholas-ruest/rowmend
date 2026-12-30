# ADR 0017: Per-entry inclusion proofs with the RuCelium notary tree
Status: accepted (2026-12-29)

## Context
A row owner may need proof of one decision without receiving the whole journal, which holds other customers' keys and values.

## Alternatives considered
- Sign the whole journal file only: proof requires disclosing everything.
- A flat list of hashes: proof size grows with the journal.
- RuCelium's domain-separated Merkle tree with inclusion proofs.

## Decision
`rm-notary` builds one tree per export, emits the root and a proof per entry, and verifies every proof when a journal is checked against a signed receipt.

## Tradeoffs
A root alone is unsigned; it must travel inside the signed receipt or another trusted channel.

## Consequences
The product verifies all proofs of a journal together; `rm-notary` can check a single entry, but no screen offers that yet. The root is also half of the state digest approvals bind to (ADR 0032).

## Validation
`rm-notary` tamper and missing-entry tests; the receipt browser journey verifies an exported journal.
