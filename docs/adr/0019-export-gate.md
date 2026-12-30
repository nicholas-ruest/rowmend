# ADR 0019: Lock merged export until checks settle

Status: accepted (2026-12-29)

## Context
Exporting early hides an undecided number.

## Alternatives considered
Allow with warnings; block.

## Decision
Merged formats require zero necessary conflicts; the journal is always exportable.

## Tradeoffs
No partial export.

## Consequences
A merged file implies settled checks.

## Validation
rm-app primary_workflow.
