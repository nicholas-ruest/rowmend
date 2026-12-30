# ADR 0002: Adapt the Farsight necessity filter to migration conflicts

Status: accepted (2026-12-29)

## Context
Most differing cells cannot change acceptance numbers. arXiv 2612.38503 v1 (23 Dec 2026) prunes model calls for cells that cannot change a SQL answer.

## Alternatives considered
Review everything; column and predicate pushdown; per-row certain-answer probing.

## Decision
A completion of a missing cell is one candidate value; keep a cell only if it can change some check.

## Tradeoffs
Answers are exact only for the supported check language. Human review cost replaces model call cost, which the paper does not study.

## Consequences
29.2% fewer reviews than pushdown on 200 held-out synthetic seeds.

## Validation
rm-necessity exhaustive soundness test; rm-bench heldout_threshold.
