//! Signed cutover receipts.
//!
//! The manifest shape, canonical bytes, Ed25519 signing and verification are
//! `ruflo_kernel::witness` (ruvnet/metaharness). A receipt fingerprints every file of a
//! cutover so a recipient can tell which one was altered. It proves the holder of the key
//! signed these hashes; it does **not** prove who holds the key. Compare the public key
//! through a channel you already trust.
#![forbid(unsafe_code)]

use ed25519_dalek::SigningKey;
use ruflo_kernel::witness::{
    sha256_hex, sign_manifest, verify_manifest, WitnessEntry, WitnessManifest,
};

const HARNESS: &str = "rowmend";

/// Why a receipt or file was rejected.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum AttestError {
    /// Not a readable manifest.
    #[error("not a readable Rowmend receipt")]
    Format,
    /// Signature does not cover these contents.
    #[error("the receipt signature does not match its contents")]
    Signature,
    /// The receipt has no file of that name.
    #[error("the receipt does not list {0}")]
    Unlisted(String),
    /// File bytes differ from what was signed.
    #[error("{0} has changed since it was signed")]
    Changed(String),
}

/// One artifact to fingerprint.
pub struct Artifact<'a> {
    /// File name as downloaded.
    pub name: &'a str,
    /// What it is.
    pub role: &'a str,
    /// Exact bytes.
    pub bytes: &'a [u8],
}

/// Signs fingerprints of `artifacts` with a 32-byte seed.
pub fn sign(seed: &[u8; 32], artifacts: &[Artifact]) -> Result<String, AttestError> {
    let entries = artifacts
        .iter()
        .map(|a| WitnessEntry {
            id: a.name.to_owned(),
            desc: a.role.to_owned(),
            marker: a.name.to_owned(),
            sha256: sha256_hex(a.bytes),
        })
        .collect();
    let manifest = sign_manifest(
        &SigningKey::from_bytes(seed),
        HARNESS,
        env!("CARGO_PKG_VERSION"),
        entries,
    )
    .map_err(|_| AttestError::Format)?;
    serde_json::to_string_pretty(&manifest).map_err(|_| AttestError::Format)
}

fn open(receipt: &str) -> Result<WitnessManifest, AttestError> {
    if receipt.len() > 200_000 {
        return Err(AttestError::Format);
    }
    let m: WitnessManifest = serde_json::from_str(receipt).map_err(|_| AttestError::Format)?;
    if m.harness != HARNESS {
        return Err(AttestError::Format);
    }
    match verify_manifest(&m) {
        Ok(true) => Ok(m),
        Ok(false) => Err(AttestError::Signature),
        Err(_) => Err(AttestError::Format),
    }
}

/// Checks the signature, then one file. Returns the signing public key.
pub fn check(receipt: &str, name: &str, bytes: &[u8]) -> Result<String, AttestError> {
    let m = open(receipt)?;
    let entry = m
        .entries
        .iter()
        .find(|e| e.id == name)
        .ok_or_else(|| AttestError::Unlisted(name.to_owned()))?;
    if entry.sha256 != sha256_hex(bytes) {
        return Err(AttestError::Changed(name.to_owned()));
    }
    Ok(m.public_key)
}

/// Checks a file against every entry, for when it was renamed after download.
pub fn identify(receipt: &str, bytes: &[u8]) -> Result<(String, String), AttestError> {
    let m = open(receipt)?;
    let digest = sha256_hex(bytes);
    m.entries
        .iter()
        .find(|e| e.sha256 == digest)
        .map(|e| (e.id.clone(), m.public_key.clone()))
        .ok_or_else(|| AttestError::Changed("this file".to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn receipt() -> String {
        sign(
            &[9; 32],
            &[Artifact {
                name: "merged.csv",
                role: "merged",
                bytes: b"a,b\n",
            }],
        )
        .unwrap()
    }

    #[test]
    fn accepts_the_signed_file_only() {
        let r = receipt();
        assert_eq!(check(&r, "merged.csv", b"a,b\n").unwrap().len(), 64);
        assert_eq!(identify(&r, b"a,b\n").unwrap().0, "merged.csv");
        assert_eq!(
            check(&r, "merged.csv", b"a,c\n"),
            Err(AttestError::Changed("merged.csv".into()))
        );
        assert_eq!(
            check(&r, "other", b""),
            Err(AttestError::Unlisted("other".into()))
        );
    }

    #[test]
    fn edited_receipts_are_refused() {
        let r = receipt();
        assert_eq!(
            check(
                &r.replace("\"merged\"", "\"swapped\""),
                "merged.csv",
                b"a,b\n"
            ),
            Err(AttestError::Signature)
        );
        assert_eq!(check("{}", "merged.csv", b""), Err(AttestError::Format));
    }
}
