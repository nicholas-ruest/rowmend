# ADR 0006: Use an optional ancestor snapshot

Status: accepted (2026-12-29)

## Context
Without history, a one-sided edit looks like a conflict.

## Alternatives considered
Two-way diff only; require a snapshot; optional snapshot.

## Decision
A side equal to the snapshot yields to the other side; no snapshot means both stay candidates.

## Tradeoffs
An intentional revert to the snapshot value is treated as unchanged.

## Consequences
Far fewer false conflicts when a snapshot exists.

## Validation
rm-merge one_sided_change test.
