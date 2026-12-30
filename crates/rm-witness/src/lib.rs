//! The decision ledger, built on `rvm-witness` (ruvnet/rvm).
//!
//! Every journal entry becomes one upstream [`WitnessRecord`], appended to an upstream
//! [`WitnessLog`] with [`WitnessLog::signed_append`]. The log is a fixed ring, so it is
//! drained in epochs with `checkpoint` / `snapshot_since` before anything is overwritten,
//! and each epoch is re-verified with `verify_chain_from`.
//!
//! What each layer catches: upstream chaining detects dropped or reordered records (its
//! hash covers sequence numbers, not contents); the record's payload binds the entry text;
//! the upstream HMAC tag covers payload and action, keyed by the fingerprint of the inputs,
//! so a journal moved onto different exports fails. The key is derivable by anyone holding
//! the inputs: this is integrity, **not** authentication (see `rm-attest` for signatures).
#![forbid(unsafe_code)]

use rvm_types::{ActionKind, WitnessRecord};
use rvm_witness::{
    query_by_action_kind, query_by_time_range, verify_chain_from, HmacWitnessSigner, WitnessLog,
    WitnessSigner,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Records per epoch (the upstream ring size).
pub const EPOCH: usize = 128;

/// What a journal entry did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A value was chosen (recorded as a capability grant).
    Decision,
    /// A choice was withdrawn (recorded as a revocation).
    Reopening,
}

impl Kind {
    fn action(self) -> u8 {
        match self {
            Kind::Decision => ActionKind::CapabilityGrant as u8,
            Kind::Reopening => ActionKind::CapabilityRevoke as u8,
        }
    }
}

/// Why a stored ledger was rejected.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum LedgerError {
    /// The log could not be drained.
    #[error("the witness log could not be read back")]
    Log,
    /// Sequence or link broken.
    #[error("witness chain is broken: {0}")]
    Chain(String),
    /// Record disagrees with the journal entry.
    #[error("witness record {0} does not match the journal")]
    Mismatch(usize),
    /// Tag does not verify under these inputs.
    #[error("witness record {0} was not written for these inputs")]
    Tag(usize),
}

/// Domain events of the ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerEvent {
    /// An epoch was drained and verified.
    EpochSealed {
        /// First sequence number.
        first: u64,
        /// Records in it.
        records: usize,
    },
}

/// The durable part of a record, stored in saved workspaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// Position.
    pub sequence: u64,
    /// Action kind.
    pub action: u8,
    /// Folded hash of the previous link.
    pub prev: u32,
    /// Folded hash of this link.
    pub hash: u32,
    /// Content digest prefix.
    pub payload: u64,
    /// HMAC tag.
    pub tag: [u8; 8],
}

impl Link {
    fn of(r: &WitnessRecord) -> Link {
        Link {
            sequence: r.sequence,
            action: r.action_kind,
            prev: r.prev_hash,
            hash: r.record_hash,
            payload: u64::from_le_bytes(r.payload),
            tag: r.aux,
        }
    }

    fn record(&self) -> WitnessRecord {
        let mut r = WitnessRecord::zeroed();
        r.sequence = self.sequence;
        r.timestamp_ns = self.sequence;
        r.action_kind = self.action;
        r.prev_hash = self.prev;
        r.record_hash = self.hash;
        r.payload = self.payload.to_le_bytes();
        r.aux = self.tag;
        r
    }
}

fn digest(entry: &[u8]) -> u64 {
    let h = Sha256::digest(entry);
    u64::from_le_bytes([h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]])
}

fn signer(binding: &str) -> HmacWitnessSigner {
    HmacWitnessSigner::new(Sha256::digest(binding.as_bytes()).into())
}

/// An append-only ledger over one journal.
#[derive(Clone, Debug)]
pub struct Ledger {
    records: Vec<WitnessRecord>,
    /// Upstream `(chain_hash, next_sequence)` before each epoch.
    anchors: Vec<(u64, u64)>,
    events: Vec<LedgerEvent>,
}

impl Ledger {
    /// Writes `entries` through the upstream log, sealing an epoch at a time.
    pub fn record(binding: &str, entries: &[(Kind, Vec<u8>)]) -> Result<Ledger, LedgerError> {
        let log = Box::new(WitnessLog::<EPOCH>::new());
        let signer = signer(binding);
        let mut ledger = Ledger {
            records: Vec::with_capacity(entries.len()),
            anchors: Vec::new(),
            events: Vec::new(),
        };
        let mut buffer = vec![WitnessRecord::zeroed(); EPOCH];
        for chunk in entries.chunks(EPOCH) {
            let from = log.checkpoint();
            for (kind, entry) in chunk {
                let mut r = WitnessRecord::zeroed();
                // Logical time: the journal position.
                r.timestamp_ns = log.total_emitted();
                r.action_kind = kind.action();
                r.payload = digest(entry).to_le_bytes();
                log.signed_append(r, &signer);
            }
            let sealed = log
                .snapshot_since(from, &mut buffer)
                .map_err(|_| LedgerError::Log)?;
            let epoch = &buffer[..sealed.count()];
            verify_chain_from(epoch, from.chain_hash(), from.next_sequence())
                .map_err(|e| LedgerError::Chain(format!("{e:?}")))?;
            ledger.records.extend_from_slice(epoch);
            ledger
                .anchors
                .push((from.chain_hash(), from.next_sequence()));
            ledger.events.push(LedgerEvent::EpochSealed {
                first: from.next_sequence(),
                records: sealed.count(),
            });
        }
        Ok(ledger)
    }

    /// Links to persist.
    pub fn links(&self) -> Vec<Link> {
        self.records.iter().map(Link::of).collect()
    }

    /// Checks stored links against the journal and inputs actually loaded.
    pub fn verify(
        stored: &[Link],
        binding: &str,
        entries: &[(Kind, Vec<u8>)],
    ) -> Result<(), LedgerError> {
        if stored.len() != entries.len() {
            return Err(LedgerError::Mismatch(stored.len().min(entries.len())));
        }
        let expected = Ledger::record(binding, entries)?;
        let records: Vec<WitnessRecord> = stored.iter().map(Link::record).collect();
        for (epoch, (hash, first)) in records.chunks(EPOCH).zip(&expected.anchors) {
            verify_chain_from(epoch, *hash, *first)
                .map_err(|e| LedgerError::Chain(format!("{e:?}")))?;
        }
        let signer = signer(binding);
        for (i, (r, (kind, entry))) in records.iter().zip(entries).enumerate() {
            if r.payload != digest(entry).to_le_bytes() || r.action_kind != kind.action() {
                return Err(LedgerError::Mismatch(i));
            }
            if !signer.verify(r) {
                return Err(LedgerError::Tag(i));
            }
        }
        Ok(())
    }

    /// Short chain hash of entry `i` for display.
    pub fn link_hex(&self, i: usize) -> String {
        self.records
            .get(i)
            .map_or_else(String::new, |r| format!("{:08x}", r.record_hash))
    }

    /// How many choices were later withdrawn.
    pub fn reopenings(&self) -> usize {
        query_by_action_kind(&self.records, Kind::Reopening.action()).count()
    }

    /// Entries written at or after journal position `from`, such as since an approval.
    pub fn written_since(&self, from: usize) -> usize {
        query_by_time_range(&self.records, from as u64, u64::MAX).count()
    }

    /// Epoch events.
    pub fn events(&self) -> &[LedgerEvent] {
        &self.events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(n: usize) -> Vec<(Kind, Vec<u8>)> {
        (0..n)
            .map(|i| {
                let kind = if i % 5 == 4 {
                    Kind::Reopening
                } else {
                    Kind::Decision
                };
                (kind, format!("entry {i}").into_bytes())
            })
            .collect()
    }

    #[test]
    fn long_journals_are_sealed_in_epochs_and_verify() {
        let e = entries(EPOCH * 2 + 3);
        let l = Ledger::record("inputs", &e).unwrap();
        assert_eq!(l.events().len(), 3);
        assert_eq!(Ledger::verify(&l.links(), "inputs", &e), Ok(()));
        assert_eq!(l.reopenings(), e.len() / 5);
        assert_eq!(l.written_since(e.len() - 2), 2);
    }

    #[test]
    fn edits_drops_reorders_and_transplants_are_refused() {
        let e = entries(6);
        let links = Ledger::record("inputs", &e).unwrap().links();
        let mut edited = e.clone();
        edited[1].1 = b"other".to_vec();
        assert_eq!(
            Ledger::verify(&links, "inputs", &edited),
            Err(LedgerError::Mismatch(1))
        );
        assert!(Ledger::verify(&links[..5], "inputs", &e).is_err());
        let mut swapped = links.clone();
        swapped.swap(0, 1);
        assert!(matches!(
            Ledger::verify(&swapped, "inputs", &e),
            Err(LedgerError::Chain(_))
        ));
        assert_eq!(
            Ledger::verify(&links, "other inputs", &e),
            Err(LedgerError::Tag(0))
        );
    }
}
