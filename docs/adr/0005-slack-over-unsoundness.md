# ADR 0005: Accept slack in max and top-N pruning

Status: accepted (2026-12-29)

## Context
Ties and group floors make minimal pruning subtle.

## Alternatives considered
Exact minimality by joint enumeration; bounded slack.

## Decision
Prune only with a guaranteed floor from other rows; keep ties.

## Tradeoffs
Some kept cells may turn out irrelevant.

## Consequences
No false exclusion; the reviewer may do slightly more work.

## Validation
Exhaustive test over 399 datasets.
