# ADR 0025: Load Microsoft's Monaco editor only for rules

Status: accepted (2026-12-29)

## Context
A code editor is large and rarely needed.

## Alternatives considered
Plain textarea; eager Monaco; dynamic import.

## Decision
Import on opening Rules.

## Tradeoffs
First open takes longer.

## Consequences
Initial script stays small.

## Validation
Production build emits a separate chunk; E2E opens it.
