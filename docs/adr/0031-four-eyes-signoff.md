# ADR 0031: A second person approves; the aggregate enforces that it is another name
Status: accepted (2026-12-29)

## Context
Cutover acceptance is rarely one person's call. Without a recorded approval the evidence shows what was chosen but not that anyone checked it.

## Alternatives considered
- Leave approval to a ticket outside the tool, unlinked from the data.
- Require real authentication, which a static page cannot provide.
- Record self-declared names with a two-person rule and say what it does not prove.

## Decision
`Signoff` moves from open to submitted to approved. Submission requires settled checks; the approver's name must differ from the submitter's ignoring case, spacing, invisible characters and Unicode composition. Look-alike letters from other scripts are not detected. Submitting and approving are refused unless the history also has room to record a later withdrawal. History is events, replayed on restore.

## Tradeoffs
One person can type two names. This is a record of a claim, not a control, and the screen says so.

## Consequences
The record is exported and signed with the other files, so a recipient sees who is said to have approved exactly what.

## Validation
`rm-signoff` tests including forged history; `rm-app` and browser journeys refuse self-approval.
