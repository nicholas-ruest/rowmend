# ADR 0023: Keep TypeScript to presentation

Status: accepted (2026-12-29)

## Context
Two implementations of merge rules would drift.

## Alternatives considered
TS view logic; Rust view model with generated types.

## Decision
Rust decides every state word; ts-rs generates the contract.

## Tradeoffs
More fields cross the boundary.

## Consequences
A stale contract fails cargo test.

## Validation
rm-contract checked_in_contract_matches.
