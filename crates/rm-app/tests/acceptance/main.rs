//! Acceptance tests through the public API only, with an independent oracle.
//! Written by a separate test-writing agent; split into modules afterwards.

mod commands;
mod cutover_signoff;
mod oracle;
mod plan_preflight;
mod soundness;
