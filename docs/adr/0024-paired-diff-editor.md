# ADR 0024: One record at a time, sources side by side, progress in words
Status: accepted (2026-12-29)

## Context
A grid of thousands of cells hides which choice matters. The reviewer needs to see the competing values, what they affect and what is left.

## Alternatives considered
- Spreadsheet grid with highlighted cells.
- A wizard that serves one conflict at a time without record context.
- A record navigator plus a three-column comparison of the selected record.

## Decision
Records needing a decision are listed first. Each disputed field is a radio group over legacy, new and snapshot; kept and unused values are marked in words and style, not colour alone. Secondary file operations sit in one menu; phones stack the choices and keep a pager.

## Tradeoffs
Comparing many records at once is weaker than in a grid; patterns (ADR 0030) cover the commonest reason to want that.

## Consequences
The workflow is operable by keyboard alone and announces outcomes to screen readers.

## Validation
Keyboard and axe journey on desktop and phone profiles; overflow assertions with long values.
