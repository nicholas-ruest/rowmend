# ADR 0017: Issue per-decision receipts with the RuCelium notary tree

Status: accepted (2026-12-29)

## Context
A row owner may need proof of one decision without the whole journal.

## Alternatives considered
Sign the file; hash list; Merkle inclusion proofs.

## Decision
Use rucelium-notary's domain-separated tree; export root and receipts.

## Tradeoffs
Unsigned: the root must travel by a trusted route.

## Consequences
Single-entry verification.

## Validation
rm-notary tamper test.
