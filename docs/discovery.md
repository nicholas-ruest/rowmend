# Discovery record (2026-12-29 Toronto)

**Process deviation, stated plainly:** the concept was chosen and implementation started at about 20:54 on the slot brief
("reconcile divergent structured exports with reversible row-level resolution"). The comparison of three concepts and the
wider candidate table below were written down afterwards, the same evening. Scores are self-assessed.

## Concepts
| Concept | Relevance /30 | Pain /20 | Repeat /15 | Differentiation /15 | Integration /10 | Feasibility /10 | Total |
|---|---|---|---|---|---|---|---|
| Query-aware migration reconciliation (chosen) | 24 | 17 | 11 | 14 | 7 | 9 | 82 |
| Versioned semantic-judgment reuse for support analytics (Dec 29 Frontier Scout) | 23 | 14 | 12 | 11 | 7 | 6 | 73 |
| Agent skill to offline-task fixture reviewer (Dec 29 Radar, Skill2Env) | 21 | 13 | 10 | 9 | 6 | 7 | 66 |

The chosen concept misses the 88 target. Demand evidence is inferential: no customer issue asks for this tool.

## Relevance brief
- **User:** the engineer or operator who owns a system cutover and holds two exports that disagree.
- **Recurring job:** decide which value survives, and prove acceptance numbers are right.
- **Failure today:** every differing cell is reviewed by hand, although many cannot change an acceptance number; spreadsheet edits cannot be reversed.
- **Why existing tools fall short:** diff and merge tools show all differences; none found in the searches below ranks them by whether they can change a declared query.
- **Dated signals:** Dec 29 Frontier Scout (query-relevant judgment pruning); Dec 29 slot brief; Dec 28 ledger notes on recurring "which historical state still applies" reconciliation.

## Enterprise candidates checked with `gh api` (repository, licence, last push, head)
| Repository | Licence | Pushed | Head |
|---|---|---|---|
| facebook/starlark-rust (selected) | Apache-2.0 | 2026-12-30 | a0321e49030b |
| amazon-ion/ion-rust (selected) | Apache-2.0 | 2026-12-23 | e3f830e48db4 |
| microsoft/monaco-editor (selected) | MIT | 2026-12-29 | 0418f2436ebd |
| microsoft/accordant | MIT | 2026-12-29 | 005213d4a840 |
| microsoft/conductor | MIT | 2026-12-29 | 6cdb1f618361 |
| huggingface/Repo2RLEnv | Apache-2.0 | 2026-12-28 | 98bfe1afe414 |
| apache/datafusion | Apache-2.0 | 2026-12-29 | f54ba460a5b7 |
| delta-io/delta-rs | Apache-2.0 | 2026-12-29 | 39965f082736 |
| duckdb/duckdb | MIT | 2026-12-29 | dcb7f0c7bbab |
| cloudflare/workers-rs | Apache-2.0 | 2026-12-30 | 9ccf53969bf3 |
| mozilla/uniffi-rs | MPL-2.0 | 2026-12-29 | 78f6105179d5 |
| bytedance/monoio | Apache-2.0 | 2026-10-16 | 8675e9406ea7 |
| intel/dffml | MIT | 2024-08-25 | d19fe776e8b8 |
| IBM/sarama | MIT | 2026-12-26 | 5e10cf984d69 |
| uber/h3 | Apache-2.0 | 2026-12-28 | 41ee4ef6497b |
| Netflix/zuul | Apache-2.0 | 2026-12-17 | 18868457026b |
| openai/codex | Apache-2.0 | 2026-12-28 | cfbdbdcc4a63 |
| anthropics/buffa | Apache-2.0 | 2026-12-28 | bf467e179bb7 |
| bloomberg/blazingmq | Apache-2.0 | 2026-12-29 | f5609da27ff1 |

Pinned versions used: starlark-rust 0.14.3 (`e6bcc4effd90`), ion-rust 1.4.0 (`e3f830e48db4`), monaco-editor 0.58.0 (`a310cd1f26fa`).

## Ruvnet candidates
| Repository | Licence | Pushed | Head | Outcome |
|---|---|---|---|---|
| ruvnet/rvm | MIT OR Apache-2.0 (crate metadata; GitHub reports none) | 2026-12-30 | 257d0b73d302 | selected: rvm-witness 0.1.1 |
| ruvnet/RuCelium | MIT | 2026-11-11 | da9794bfb9f2 | selected: rucelium-notary |
| ruvnet/metaharness | MIT | 2026-12-29 | 206c837c1470 | selected: ruflo-kernel witness |
| ruvnet/ruflo | MIT | 2026-12-29 | 781dc157bfb0 | no natural in-browser Rust role |
| ruvnet/worldgraph | Apache-2.0 | 2026-11-23 | 48465cc6e5c2 | spatial node model does not fit rows |
| ruvnet/agenticow | MIT | 2026-11-11 | a6467863e250 | vector branching, not tabular |
| ruvnet/dream-machine | MIT | 2026-12-29 | 71d607bea660 | TypeScript only; would move logic out of Rust |
| ruvnet/agentic-flow | none reported | 2026-11-11 | 5b23c747dfd7 | licence unclear |
| ruvnet/ruv-drone | Apache-2.0 | 2026-11-12 | 1e10f44def93 | unrelated domain |
| ruvnet/PhotonLayer | MIT | 2026-10-10 | fe86c9fad9a1 | unrelated domain |

## Frontier source and novelty search
- Source: Farsight, arXiv 2612.38503, v1 Wed 23 Dec 2026 07:45:33 UTC. No author code repository was found with `gh api search/repositories q='farsight semantic query enrichment'`.
- Derivation: a "missing cell" becomes an undecided conflict; its domain is the set of exported candidates; a cell is necessary if some completion lets it change a check (paper Definition 2.2). The paper compiles SQL probes; here completions are enumerated per row, which is possible because domains are tiny.
- Searches (all 2026-12-29): GitHub repositories "query-aware data reconciliation", "necessity filter migration conflicts", "certain answers data migration merge conflicts" (0 results each); arXiv API `"certain answers" AND "merge conflicts"` (0); crates.io "three-way merge conflict resolution csv" (csvdb, crossly, weave-core and others: merge tools, none query-aware by description); npm "data reconciliation conflict three-way" (generic diff and merge packages).
- Closest prior art: certain answers over incomplete databases (Imieliński and Lipski, 1984); Farsight; three-way table merge tools.
- Uncertainty: the searches are narrow. No "first" or "never done" claim is made.

## Cooldowns (against the 16 successes in the ledger)
- Meta last succeeded 2026-12-15, Amazon (awslabs) 2026-12-20, Microsoft 2026-12-19: all outside the three-success organisation window (23, 22, 21).
- None of starlark-rust, ion-rust, monaco-editor, rvm, RuCelium appears in the ledger. metaharness last appeared 2026-12-13; ten successes have followed it, so it is just eligible.
- Archetype, workflow, mechanism and visualization: no match in the ledger.
- Tonight's slot 5 also lists starlark-rust and monaco-editor. Neither slot had succeeded when this was written; only the first to qualify may count them.
