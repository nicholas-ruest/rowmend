# ADR 0003: Use a small closed check language, not SQL

Status: accepted (2026-12-29)

## Context
The filter's soundness depends on knowing each aggregate's monotonicity.

## Alternatives considered
Embed a SQL engine; accept arbitrary expressions; a five-verb language.

## Decision
count, sum, max, distinct and top-N with conjunctive filters and one grouping column.

## Tradeoffs
No joins, averages, OR or HAVING.

## Consequences
Each verb has a specific sound pruning rule.

## Validation
rm-checks parser tests; rm-necessity tests cover every verb.
