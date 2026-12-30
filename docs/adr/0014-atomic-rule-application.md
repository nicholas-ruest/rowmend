# ADR 0014: A rule file applies completely or not at all, and can be stopped
Status: accepted (2026-12-29)

## Context
A rule that fails on row 900 must not leave 899 unexplained decisions. A rule that never finishes must not freeze the tab; a single big-integer expression ran for minutes under Starlark's own limits during review.

## Alternatives considered
- Apply proposals as they are produced: partial state on error.
- Only tighten interpreter limits: they do not measure time inside one builtin.
- Stage on a copy, and run the whole evaluation in a Web Worker with a four-second kill.

## Decision
The application clones the session, applies every proposal and swaps on success. The browser runs that in a worker on a saved snapshot, and accepts the result only if the workspace did not change meanwhile.

## Tradeoffs
Legitimately slow rules on large inputs are refused. The worker re-opens the workspace, which costs a merge.

## Consequences
Failure of any kind (error, limit, timeout, crash) leaves the accepted state untouched.

## Validation
`rm-app` rules-are-atomic tests; `web/e2e/limits.spec.ts` runaway-rule journey.
