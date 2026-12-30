# ADR 0008: Require an explicit unique key

Status: accepted (2026-12-29)

## Context
Fuzzy matching silently merges different customers.

## Alternatives considered
Fuzzy entity resolution; positional matching; explicit key.

## Decision
One key column; blank or duplicate keys refuse the whole import.

## Tradeoffs
Users must prepare a key.

## Consequences
No silent mis-join.

## Validation
rm-identity tests; E2E duplicate-key journey.
