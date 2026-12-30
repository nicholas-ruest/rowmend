# ADR 0003: Checks are a small closed language, not SQL
Status: accepted (2026-12-29)

## Context
Soundness of the filter depends on knowing, for each aggregate, when a row's change can reach the answer: a sum moves with any contribution, a maximum only above the current floor, a distinct count only when a new value can appear. An arbitrary expression language gives no such knowledge.

## Alternatives considered
- Embed a SQL engine and probe it as a black box: every completion combination must be executed, which is exponential across rows.
- Accept SQL and analyse a safe subset: users would discover the subset by refusals.
- A line language with `count`, `sum`, `max`, `distinct` and top-N, conjunctive `where` filters and one `by` column.

## Decision
The five-verb language, parsed by `rm-checks` with column names validated against the merged schema at load. Unknown syntax refuses the whole workspace instead of being skipped.

## Tradeoffs
No joins, averages, `OR` or `HAVING`. An average has to be reviewed as its sum and count. Users with richer acceptance queries must approximate them.

## Consequences
Each verb has a specific pruning rule that can be tested exhaustively, and a check's source text is shown verbatim next to its status so the reviewer signs what they wrote.

## Validation
`rm-checks` parser and evaluation tests; `rm-necessity` tests cover every verb, including ties and empty groups.
