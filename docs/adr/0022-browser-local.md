# ADR 0022: Everything runs in the browser from a static host
Status: accepted (2026-12-29)

## Context
Billing and CRM exports are sensitive. Asking a cutover team to upload them to a new service would end most evaluations before the first screen.

## Alternatives considered
- Hosted service with accounts and storage: collaboration, and custody of customer data.
- Desktop application: no custody, but installation approval.
- Rust compiled to WebAssembly, served as static files.

## Decision
No server component. Files are read in the tab, state is kept in localStorage, and the deploy is a static directory.

## Tradeoffs
Several megabytes of WebAssembly to download; inputs limited to 2 MB and 5000 rows; storage is not encrypted; two reviewers cannot share a live session, so sign-off travels as a saved workspace.

## Consequences
The privacy claim is inspectable: browser journeys fail on unexpected console errors or HTTP failures, and there is no endpoint to send data to.

## Validation
Production-build journeys in `web/e2e`.
