# ADR 0028: Sign cutover receipts with the metaharness witness kernel

Status: accepted (2026-12-29)

## Context
The Merkle root and witness links are unsigned, so whoever can edit a file can recompute them.

## Alternatives considered
Publish a bare SHA-256 list; hand-roll Ed25519; use `ruflo_kernel::witness` manifests.

## Decision
Fingerprint inputs, every merged format, both reverse patches and the journal in a `WitnessManifest`, signed with a per-browser seed. Verification checks the signature first, then the file.

## Tradeoffs
The key lives in localStorage and identity is trust-on-first-use; the recipient must compare the public key out of band.

## Consequences
A recipient can detect an altered merged file or an altered receipt. Without this dependency there is no signed receipt and no Verify action.

## Validation
rm-attest tests; web/e2e/receipt.spec.ts.
