# ADR 0020: Fill irrelevant conflicts from the new platform

Status: accepted (2026-12-29)

## Context
Irrelevant cells still need a value in the output.

## Alternatives considered
Leave blank; ask anyway; default with disclosure.

## Decision
Use the new-platform value and list every defaulted cell in each reverse patch.

## Tradeoffs
A defaulted value may be wrong for reasons no check measures.

## Consequences
Visible, reversible default. Users should add a check for anything that matters.

## Validation
rm-patch Defaulted list.
