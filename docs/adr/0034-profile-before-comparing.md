# ADR 0034: Profile columns at import and name type drift
Status: accepted (2026-12-29)

## Context
When a numeric column gains `N/A` or a column is renamed without a mapping line, every row conflicts and the cause is buried in the queue.

## Alternatives considered
- Leave it to the reviewer to notice.
- Coerce values automatically, which ADR 0010 forbids.
- Count blanks, numbers, texts and distinct values per column and report mismatches.

## Decision
`rm-profile` adds warnings to the import report: mostly-numeric columns with text cells, numeric-versus-text across sides, and columns present on one side only. It also reports the columns unique and filled in every export. Each finding is a typed `ProfileEvent`.

## Tradeoffs
Warnings are heuristic and limited to these cases. Key candidates are reported, never selected automatically (ADR 0008).

## Consequences
The reviewer can fix the mapping or the export before deciding anything.

## Validation
`rm-profile` warning and key-candidate tests; the warnings appear under "What the import did".
