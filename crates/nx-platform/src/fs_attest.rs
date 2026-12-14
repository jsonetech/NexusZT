use std::path::Path;
use std::time::{Duration, Instant};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FsAttestError {
    #[error("path escapes root after canonicalization")]
    SymlinkEscape,
    #[error("i/o error resolving path")]
    Io,
}

#[derive(Clone, Debug)]
pub struct FsAttestation {
    pub no_symlink_escape: bool,
    pub resolved_at: Instant,
    pub ttl: Duration,
}

impl FsAttestation {
    pub fn is_valid(&self, now: Instant) -> bool {
        self.no_symlink_escape && now.saturating_duration_since(self.resolved_at) <= self.ttl
    }
}

/// Resolves symlinks/junctions via OS canonicalization and verifies containment within `root`.
pub fn resolve_containment(
    path: &Path,
    root: &Path,
    ttl: Duration,
) -> Result<FsAttestation, FsAttestError> {
    let canon_root = std::fs::canonicalize(root).map_err(|_| FsAttestError::Io)?;
    let canon_path = std::fs::canonicalize(path).map_err(|_| FsAttestError::Io)?;
    if !canon_path.starts_with(&canon_root) {
        return Err(FsAttestError::SymlinkEscape);
    }
    Ok(FsAttestation {
        no_symlink_escape: true,
        resolved_at: Instant::now(),
        ttl,
    })
}
