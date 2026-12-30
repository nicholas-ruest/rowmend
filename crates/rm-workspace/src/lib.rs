//! Versioned durable snapshot. A snapshot that fails any check is never applied.
#![forbid(unsafe_code)]

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Current format version.
pub const VERSION: u32 = 3;
/// Largest accepted snapshot.
pub const MAX_SNAPSHOT: usize = 48_000_000;

/// Why a snapshot was refused.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum WorkspaceError {
    /// Too large.
    #[error("workspace file is too large")]
    TooLarge,
    /// Unreadable.
    #[error("not a Rowmend workspace file")]
    Format,
    /// Wrong version.
    #[error("workspace version {0} is not supported")]
    Version(u32),
    /// Body changed since it was saved.
    #[error("workspace digest does not match its contents")]
    Digest,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    rowmend: u32,
    sha256: String,
    body: String,
}

fn hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Content fingerprint of a serializable value, used to bind journals and approvals to
/// the exact inputs they were made from.
pub fn fingerprint<T: Serialize>(value: &T) -> Result<String, WorkspaceError> {
    serde_json::to_vec(value)
        .map(|b| hex(&b))
        .map_err(|_| WorkspaceError::Format)
}

/// Wraps a serializable body.
pub fn save<T: Serialize>(body: &T) -> Result<String, WorkspaceError> {
    let body = serde_json::to_string(body).map_err(|_| WorkspaceError::Format)?;
    let text = serde_json::to_string(&Envelope {
        rowmend: VERSION,
        sha256: hex(body.as_bytes()),
        body,
    })
    .map_err(|_| WorkspaceError::Format)?;
    // Never write a file that `load` would refuse.
    if text.len() > MAX_SNAPSHOT {
        return Err(WorkspaceError::TooLarge);
    }
    Ok(text)
}

/// Verifies version and digest, then decodes.
pub fn load<T: DeserializeOwned>(text: &str) -> Result<T, WorkspaceError> {
    if text.len() > MAX_SNAPSHOT {
        return Err(WorkspaceError::TooLarge);
    }
    let e: Envelope = serde_json::from_str(text).map_err(|_| WorkspaceError::Format)?;
    if e.rowmend != VERSION {
        return Err(WorkspaceError::Version(e.rowmend));
    }
    if hex(e.body.as_bytes()) != e.sha256 {
        return Err(WorkspaceError::Digest);
    }
    serde_json::from_str(&e.body).map_err(|_| WorkspaceError::Format)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_refusals() {
        let s = save(&vec![1, 2, 3]).unwrap();
        assert_eq!(load::<Vec<u8>>(&s).unwrap(), [1, 2, 3]);
        assert_eq!(
            load::<Vec<u8>>(&s.replace("[1,2,3]", "[1,2,4]")),
            Err(WorkspaceError::Digest)
        );
        assert_eq!(
            load::<Vec<u8>>(&s.replace("\"rowmend\":3", "\"rowmend\":9")),
            Err(WorkspaceError::Version(9))
        );
        assert_eq!(load::<Vec<u8>>("{}"), Err(WorkspaceError::Format));
    }
}
