# ADR 0025: Monaco provides the rule editor and the long-value comparison
Status: accepted (2026-12-29)

## Context
Two places need more than form controls: writing rules against column names, and spotting a few changed characters inside long values. An earlier build used Monaco only as a highlighted textarea, which the reviewer judged replaceable.

## Alternatives considered
- A textarea and two stacked strings.
- A lighter editor without a diff view.
- Microsoft's Monaco: custom language, providers, markers and diff editor.

## Decision
Register a `rowmend-rules` language with its own tokenizer, completions from the open workspace's columns and sides, hover help, live markers from the Rust checker, and a read-only diff editor for values over twenty characters. All of it loads on first use.

## Tradeoffs
The largest script in the build; contributions must be imported explicitly or completion and hover silently do nothing, which a browser test now catches.

## Consequences
Removing it loses completion, inline diagnostics and character-level comparison.

## Validation
`web/e2e/cutover.spec.ts` checks warning and error markers, column completion and the diff dialog with focus return.
