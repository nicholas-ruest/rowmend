# ADR 0013: Bulk rules are Starlark, checked before they run
Status: accepted (2026-12-29)

## Context
After the necessity filter there can still be hundreds of conflicts with an obvious policy ("the new platform owns plan names"). The rule language must be expressive, deterministic and safe to run on a stranger's file.

## Alternatives considered
- Dropdown rule builder: safe and too weak for conditions on several sides.
- JavaScript `eval`: full access to the page and storage.
- Meta's `starlark-rust`, a deterministic Python-like dialect without I/O.

## Decision
`resolve(key, column, sides)` returns a side or None for every open cell. Execution has tick, heap and call-stack limits. `rm-policy::check` also parses and runs upstream lints without executing, and the editor shows those diagnostics while typing.

## Tradeoffs
Starlark adds significant binary size. Its limits do not cover every costly builtin, which is why the browser adds a wall-clock stop (ADR 0014).

## Consequences
Proposals are data: they still pass the resolution aggregate, so a rule cannot introduce a value or overwrite a decision.

## Validation
`rm-policy` tests for hostile loops, wrong return types, `load`, and line-numbered diagnostics.
