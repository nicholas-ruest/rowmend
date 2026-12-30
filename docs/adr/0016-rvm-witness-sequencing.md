# ADR 0016: Sequence the journal with rvm-witness, and say what it does not cover

Status: accepted (2026-12-29)

## Context
A journal needs detectable gaps and reordering.

## Alternatives considered
Own counter; rvm-witness records.

## Decision
Use upstream records and chain verification; add a SHA-256 payload binding locally.

## Tradeoffs
Upstream 0.1.1 chain hashes cover only previous hash and sequence, not contents.

## Consequences
The chain is corruption detection, not tamper proofing.

## Validation
rm-witness detects_edit_drop_and_reorder.
