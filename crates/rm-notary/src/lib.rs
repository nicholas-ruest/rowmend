//! Seals the journal under a RuCelium notary Merkle root with per-entry inclusion proofs.
#![forbid(unsafe_code)]

use rucelium_notary::tree::{leaf_hash, verify_inclusion, InclusionProof, MerkleTree};
use serde::{Deserialize, Serialize};

/// Why a proof was rejected.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SealError {
    /// Index outside the journal.
    #[error("no such journal entry")]
    Index,
    /// Proof or root does not match the entry.
    #[error("entry is not included under this root")]
    NotIncluded,
    /// Proof document unreadable.
    #[error("unreadable proof")]
    Format,
}

/// A portable inclusion receipt for one decision.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Receipt {
    /// Exact journal entry text.
    pub entry: String,
    /// Hex Merkle root.
    pub root: String,
    /// Upstream inclusion proof.
    pub proof: InclusionProof,
}

fn tree(entries: &[Vec<u8>]) -> MerkleTree {
    MerkleTree::build(entries.iter().map(|e| leaf_hash(e)).collect())
}

fn hex(b: &[u8; 32]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<[u8; 32]> {
    let mut out = [0u8; 32];
    if s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

/// Root over every journal entry.
pub fn root(entries: &[Vec<u8>]) -> String {
    hex(&tree(entries).root())
}

/// Receipt for one entry.
pub fn receipt(entries: &[Vec<u8>], index: usize) -> Result<Receipt, SealError> {
    let t = tree(entries);
    let proof = t.prove(index).ok_or(SealError::Index)?;
    let entry = String::from_utf8(entries[index].clone()).map_err(|_| SealError::Format)?;
    Ok(Receipt {
        entry,
        root: hex(&t.root()),
        proof,
    })
}

/// A receipt for every entry, from one tree.
pub fn receipts(entries: &[Vec<u8>]) -> Result<Vec<Receipt>, SealError> {
    let t = tree(entries);
    let root = hex(&t.root());
    entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            Ok(Receipt {
                entry: String::from_utf8(e.clone()).map_err(|_| SealError::Format)?,
                root: root.clone(),
                proof: t.prove(i).ok_or(SealError::Index)?,
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct Journal {
    root: String,
    receipts: Vec<Receipt>,
}

/// Verifies every inclusion proof in an exported journal and that the entries,
/// in order, are exactly the ones under its root. Returns the entry count.
pub fn verify_journal(json: &str) -> Result<usize, SealError> {
    let j: Journal = serde_json::from_str(json).map_err(|_| SealError::Format)?;
    let expected = unhex(&j.root).ok_or(SealError::Format)?;
    for r in &j.receipts {
        if r.root != j.root
            || !verify_inclusion(&leaf_hash(r.entry.as_bytes()), &r.proof, &expected)
        {
            return Err(SealError::NotIncluded);
        }
    }
    let entries: Vec<Vec<u8>> = j
        .receipts
        .iter()
        .map(|r| r.entry.clone().into_bytes())
        .collect();
    if root(&entries) != j.root {
        return Err(SealError::NotIncluded);
    }
    Ok(entries.len())
}

/// Checks a receipt against the root the recipient was given out of band.
pub fn verify(receipt_json: &str, expected_root: &str) -> Result<String, SealError> {
    let r: Receipt = serde_json::from_str(receipt_json).map_err(|_| SealError::Format)?;
    let root = unhex(expected_root).ok_or(SealError::Format)?;
    if r.root == expected_root && verify_inclusion(&leaf_hash(r.entry.as_bytes()), &r.proof, &root)
    {
        Ok(r.entry)
    } else {
        Err(SealError::NotIncluded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipt_verifies_and_tampering_fails() {
        let e: Vec<Vec<u8>> = (0..5).map(|i| format!("d{i}").into_bytes()).collect();
        let r = receipt(&e, 3).unwrap();
        let json = serde_json::to_string(&r).unwrap();
        assert_eq!(verify(&json, &root(&e)).unwrap(), "d3");
        assert_eq!(
            verify(&json.replace("d3", "d4"), &root(&e)),
            Err(SealError::NotIncluded)
        );
        assert_eq!(verify(&json, &root(&e[..4])), Err(SealError::NotIncluded));
        assert_eq!(receipt(&e, 9).unwrap_err(), SealError::Index);
        let doc = serde_json::json!({ "root": root(&e), "receipts": receipts(&e).unwrap() });
        assert_eq!(verify_journal(&doc.to_string()), Ok(5));
        for bad in [
            doc.to_string().replace("d3", "d9"),
            serde_json::json!({ "root": root(&e), "receipts": receipts(&e).unwrap()[..4] })
                .to_string(),
        ] {
            assert_eq!(verify_journal(&bad), Err(SealError::NotIncluded));
        }
    }
}
