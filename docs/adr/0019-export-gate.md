# ADR 0019: Merged files stay locked while any check can still move
Status: accepted (2026-12-29)

## Context
A merged file is what gets loaded into the target. If an undecided cell can still change a total, the file silently embeds an arbitrary choice.

## Alternatives considered
- Allow export with a warning banner: warnings are dismissed.
- Require every conflict decided: discards the value of the filter.
- Require zero necessary conflicts.

## Decision
`csv`, `json`, `ion`, the change plan and the receipt require the necessity set to be empty. The journal and sign-off record are exportable at any time.

## Tradeoffs
No partial export for someone who wants to inspect an intermediate state in the target format.

## Consequences
Possession of a merged file implies every declared check had one possible answer when it was written.

## Validation
`rm-app` primary-workflow test asserts refusal before and success after; browser export journey.
