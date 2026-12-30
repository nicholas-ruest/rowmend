# ADR 0014: Apply rule output all or nothing

Status: accepted (2026-12-29)

## Context
A rule failing half way would leave an unexplained state.

## Alternatives considered
Apply as evaluated; stage then commit.

## Decision
Evaluate every conflict, apply to a clone, swap on success.

## Tradeoffs
Memory for one clone.

## Consequences
Refused rules change nothing.

## Validation
rm-app refused_commands_change_nothing.
