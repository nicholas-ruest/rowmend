# ADR 0016: The journal is an rvm-witness log, sealed in epochs
Status: accepted (2026-12-29)

## Context
A saved workspace is a file that can be truncated, reordered, edited or pasted onto different exports. The journal needs each of these to be detectable on restore. An earlier revision used only upstream's chain function, which the reviewer rightly judged thin.

## Alternatives considered
- A local hash chain: less code to depend on and one more home-made integrity format.
- Upstream chain linking alone: covers sequence numbers, not contents or provenance.
- Upstream `WitnessLog` with `signed_append`, its HMAC signer, checkpoint/`snapshot_since` draining and `verify_chain_from`, plus a content digest in the record payload.

## Decision
Each entry is a witness record whose action is grant (decision) or revoke (reopening), appended to the ring and drained every 128 records before anything is overwritten. The HMAC key is the fingerprint of the inputs. Restore verifies linkage per epoch, payload against the loaded entry, and tag.

## Tradeoffs
The HMAC key is derivable by anyone holding the inputs: this proves integrity and binding, not authorship (ADR 0028 covers signatures). Sequencing is linear in journal length, recomputed when the view or a save needs it.

## Consequences
A journal moved to different exports now fails, which the chain alone could not catch. Upstream queries provide reopening counts and entries written since a sign-off.

## Validation
`rm-witness` tests cover epochs past the ring size, edit, drop, reorder and transplant; `rm-app` refuses a forged journal.
