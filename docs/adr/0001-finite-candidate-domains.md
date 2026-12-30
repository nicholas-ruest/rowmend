# ADR 0001: Model a conflict as a finite candidate set

Status: accepted (2026-12-29)

## Context
Divergent exports disagree cell by cell. A reviewer needs the set of values that can actually be chosen.

## Alternatives considered
Free-text override; last-write-wins; a finite domain of values held by some export.

## Decision
Every open cell carries only values present in an export. No invented values.

## Tradeoffs
A correct value held by no system cannot be typed in.

## Consequences
Necessity can be enumerated exactly; decisions are checkable.

## Validation
rm-merge tests; rm-resolution NotCandidate test.
