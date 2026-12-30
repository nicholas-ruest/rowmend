# ADR 0001: A conflict is a finite set of values some export holds
Status: accepted (2026-12-29)

## Context
When two exports of one system disagree, the reviewer's question is not "what should this be?" but "which system is right here?". Modelling a disputed cell as free text would let a typo enter the target under the banner of reconciliation, and would leave the necessity analysis (ADR 0002) with an unbounded set of possible values to reason about.

## Alternatives considered
- Free-text override: maximum flexibility, but no decision can be checked against its sources and completions cannot be enumerated.
- Last write wins: needs modification timestamps that flat exports rarely carry, and silently discards the losing value.
- Finite candidate domain: the legacy, new and snapshot values actually present.

## Decision
An open cell is `Cell::Open` over two or three distinct candidates, each tagged with the sides that hold it. The resolution aggregate refuses any value outside that list (`ResolveError::NotCandidate`), and rules (ADR 0013) and patterns (ADR 0030) pass through the same refusal.

## Tradeoffs
If both systems are wrong, Rowmend cannot fix the cell; the correction has to happen at the source and the export be reloaded. That is deliberate: an invented value has no provenance.

## Consequences
Every output value is traceable to a named export. Per-row completion counts are at most 3 to the power of the columns a check reads, which makes exact enumeration affordable.

## Validation
`rm-resolution` tests refuse an unheld value; `rm-app` acceptance tests in `tests/acceptance` check that refused commands leave the saved workspace byte-identical.
