# ADR 0028: Sign cutover receipts with the metaharness witness kernel
Status: accepted (2026-12-29)

## Context
Digests, roots and witness links can be recomputed by whoever edits a file. A recipient needs to know that the files are the ones a particular key holder produced.

## Alternatives considered
- Publish bare SHA-256 sums.
- Hand-rolled Ed25519 manifest format.
- `ruflo_kernel::witness` manifests from metaharness.

## Decision
Fingerprint the inputs, each merged format, both reverse patches, the journal, the change plan in JSON and SQL, and the sign-off record; sign with a per-browser seed; verification checks the signature before the file.

## Tradeoffs
The seed is in localStorage and identity is trust-on-first-use, so the recipient must compare the public key through another channel. The dependency is vendored (ADR 0029).

## Consequences
An altered file or receipt is named and refused. Without the integration there is no signed receipt and no Verify action.

## Validation
`rm-attest` tests; `web/e2e/receipt.spec.ts` accepts a genuine file and rejects an edited one.
