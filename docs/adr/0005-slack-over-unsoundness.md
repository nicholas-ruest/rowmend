# ADR 0005: Keep a doubtful cell rather than risk dropping one that matters
Status: accepted (2026-12-29)

## Context
For `max` and top-N, whether a row matters depends on values other rows are guaranteed to contribute, and on ties. Exactly minimal pruning requires reasoning jointly about several rows.

## Alternatives considered
- Joint enumeration for exact minimality: exponential again.
- A heuristic threshold taken from current values: can drop a cell that matters when another row's value is itself undecided.
- Prune only against floors that hold under every completion, and keep ties.

## Decision
A row is excluded from a `max` or top-N check only if it cannot reach a floor certified by other rows' lowest guaranteed measures. Equal values are kept.

## Tradeoffs
The reviewer is occasionally asked about a cell that turns out irrelevant. The claim is therefore "no cell that matters is hidden", not "the fewest possible cells".

## Consequences
Errors are one-sided and in the safe direction. The benchmark's zero-mismatch requirement is the property that matters; the reduction figure is what remains after paying for slack.

## Validation
Brute-force comparison over 399 datasets asserts no false exclusion; the independent reviewer separately fuzzed settled answers.
