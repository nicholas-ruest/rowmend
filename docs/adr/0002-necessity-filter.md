# ADR 0002: Review only cells that can change a cutover answer
Status: accepted (2026-12-29)

## Context
A migration can differ in thousands of cells while the go/no-go decision rests on a handful of totals. Farsight (arXiv 2612.38503 v1, 23 December 2026) skips language-model calls for table cells that cannot change a SQL answer. The same question applies to a human reviewer: can any choice for this cell move a number someone will sign?

## Alternatives considered
- Review every conflict: safe and simple; 10076 decisions on the held-out set.
- Column and predicate pushdown: review conflicts in columns a check reads, skipping rows a filter on agreed cells rules out; 4095 decisions. This is the baseline a competent engineer would build.
- Per-row certain-answer probing: enumerate what each row could contribute under every candidate choice and keep a cell only if some choice changes some answer.

## Decision
Adopt per-row probing. A completion of Farsight's missing cell is replaced by one held candidate. A cell is necessary for a check when flipping it alone changes its row's contribution and the row can still affect the aggregate.

## Tradeoffs
The guarantee holds only for the closed check language (ADR 0003). The paper's cost model (model calls) does not transfer, and nothing here measures reviewer time or error rate.

## Consequences
2900 decisions on 200 held-out seeds, 29% fewer than pushdown, with zero answer mismatches. Decisions move from "everything that differs" to "what the acceptance numbers depend on".

## Validation
`rm-necessity` compares the filter with brute force over 399 generated datasets; `rm-bench::heldout_threshold` runs the preregistered ablation (ADR 0026).
