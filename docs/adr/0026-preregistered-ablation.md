# ADR 0026: Preregister the ablation and separate seeds

Status: accepted (2026-12-29)

## Context
A filter tuned on its evaluation data would look better than it is.

## Alternatives considered
Report demo counts; preregister.

## Decision
Thresholds written before running; seeds 1-50 for development, 1000-1199 held out.

## Tradeoffs
Synthetic data only.

## Consequences
The claim is narrow and reproducible.

## Validation
benchmarks/preregistration.md; rm-bench.
