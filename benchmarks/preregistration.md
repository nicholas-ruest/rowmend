# Preregistration (written before any benchmark code was run)

Question: does the necessity filter reduce the number of conflicting cells a person must decide before every cutover check has a single possible answer?

- Candidate: rm-necessity (per-row certain-answer probe over finite candidate domains, after arXiv 2612.38503).
- Baseline A (naive): every conflicting cell.
- Baseline B (strongest reproducible prior): column + predicate pushdown — conflicting cells in columns a check reads (plus row presence), excluding rows that a filter on an agreed cell already rules out.
- Development seeds: 1..=50 (may be used to debug). Held-out seeds: 1000..=1199 (run only by the fixed benchmark).
- Pass requires ALL: (1) candidate total reviews <= 85% of baseline B on held-out seeds; (2) zero final-answer mismatches against full-truth resolution, with unreviewed cells filled both all-left and all-right; (3) candidate never needs more reviews than baseline B on any held-out seed.
- Non-claims: synthetic data; says nothing about human accuracy or review time.
