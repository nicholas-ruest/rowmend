# ADR 0022: Run entirely in the browser with Rust and WASM

Status: accepted (2026-12-29)

## Context
Exports often contain customer data.

## Alternatives considered
Hosted service; desktop app; static WASM.

## Decision
No server; files never leave the tab; state in localStorage.

## Tradeoffs
4.3 MB WASM download; 2 MB and 5000-row input limits; storage is unencrypted.

## Consequences
Static hosting suffices.

## Validation
E2E console and response monitoring.
