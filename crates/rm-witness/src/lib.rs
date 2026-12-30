//! Adapter over `rvm-witness` record sequencing.
//!
//! Upstream 0.1.1's chain hash covers only the previous hash and the sequence number,
//! **not** record contents. It therefore detects dropped or reordered records, not edits.
//! Content binding is added here (SHA-256 prefix in `payload`, re-checked on verify) and
//! by the Merkle seal in `rm-notary`. Neither is a signature against a hostile author.
#![forbid(unsafe_code)]

use rvm_types::WitnessRecord;
use rvm_witness::{compute_chain_hash, verify_chain};
use sha2::{Digest, Sha256};

/// Why a witness chain was rejected.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum WitnessError {
    /// Sequence or link broken.
    #[error("witness chain is broken: {0}")]
    Chain(String),
    /// Record count or payload disagrees with the journal.
    #[error("witness record {0} does not match the journal")]
    Mismatch(usize),
}

fn fold(v: u64) -> u32 {
    ((v >> 32) as u32) ^ (v as u32)
}

fn digest(entry: &[u8]) -> u64 {
    let h = Sha256::digest(entry);
    u64::from_le_bytes([h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]])
}

/// Builds one record per serialized journal entry.
pub fn chain(entries: &[Vec<u8>]) -> Vec<WitnessRecord> {
    let mut prev = 0u64;
    entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let seq = i as u64;
            let link = compute_chain_hash(prev, seq);
            let mut r = WitnessRecord::zeroed();
            r.sequence = seq;
            r.prev_hash = fold(prev);
            r.record_hash = fold(link);
            r.payload = digest(e).to_le_bytes();
            prev = link;
            r
        })
        .collect()
}

/// Verifies linkage with upstream, then binds each payload to its entry.
pub fn verify(records: &[WitnessRecord], entries: &[Vec<u8>]) -> Result<(), WitnessError> {
    if records.len() != entries.len() {
        return Err(WitnessError::Mismatch(records.len().min(entries.len())));
    }
    if records.is_empty() {
        return Ok(());
    }
    verify_chain(records).map_err(|e| WitnessError::Chain(format!("{e:?}")))?;
    for (i, (r, e)) in records.iter().zip(entries).enumerate() {
        if r.payload != digest(e).to_le_bytes() {
            return Err(WitnessError::Mismatch(i));
        }
    }
    Ok(())
}

/// The durable part of a record, stored in saved workspaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Link {
    /// Position.
    pub sequence: u64,
    /// Folded hash of the previous link.
    pub prev: u32,
    /// Folded hash of this link.
    pub hash: u32,
    /// Content digest prefix.
    pub payload: u64,
}

/// Links to persist for a journal.
pub fn links(entries: &[Vec<u8>]) -> Vec<Link> {
    chain(entries)
        .iter()
        .map(|r| Link {
            sequence: r.sequence,
            prev: r.prev_hash,
            hash: r.record_hash,
            payload: u64::from_le_bytes(r.payload),
        })
        .collect()
}

/// Verifies stored links against the journal that was actually loaded.
pub fn verify_links(stored: &[Link], entries: &[Vec<u8>]) -> Result<(), WitnessError> {
    let records: Vec<WitnessRecord> = stored
        .iter()
        .map(|l| {
            let mut r = WitnessRecord::zeroed();
            r.sequence = l.sequence;
            r.prev_hash = l.prev;
            r.record_hash = l.hash;
            r.payload = l.payload.to_le_bytes();
            r
        })
        .collect();
    verify(&records, entries)
}

/// Short hex form of a record link for display.
pub fn link_hex(r: &WitnessRecord) -> String {
    format!("{:08x}", r.record_hash)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_edit_drop_and_reorder() {
        let e: Vec<Vec<u8>> = vec![b"a".to_vec(), b"b".to_vec(), b"c".to_vec()];
        let c = chain(&e);
        assert_eq!(verify(&c, &e), Ok(()));
        let mut edited = e.clone();
        edited[1] = b"B".to_vec();
        assert_eq!(verify(&c, &edited), Err(WitnessError::Mismatch(1)));
        assert!(verify(&c[..2], &e).is_err());
        assert_eq!(verify_links(&links(&e), &e), Ok(()));
        assert!(verify_links(&links(&e), &e[..2]).is_err());
        assert!(verify_links(&links(&e[..2]), &e).is_err());
        let swapped = [c[1], c[0], c[2]];
        assert!(matches!(verify(&swapped, &e), Err(WitnessError::Chain(_))));
    }
}
