# ADR 0009: Numbers are four-place fixed point
Status: accepted (2026-12-29)

## Context
The checks are mostly money and seat totals. Binary floating point makes two equal sums compare unequal and makes 0.1+0.2 a visible defect in a sign-off document.

## Alternatives considered
- `f64`: fast and familiar, inexact.
- Arbitrary precision decimals: exact, at the price of a dependency in every context and unbounded work on hostile input.
- `i64` scaled by ten thousand.

## Decision
`Dec(i64)`. Parsing refuses anything that would be rounded: more than four fraction digits or too large a magnitude stays text in CSV and is rejected for typed JSON and Ion numbers.

## Tradeoffs
Range is about 9e14 with four places. Currencies or rates needing more precision cannot be summed by checks.

## Consequences
Equality, ordering and addition are exact, so settled answers are stable and two replays give identical bytes.

## Validation
`rm-value` decimal tests; Ion ingestion tests refuse an over-precise decimal.
