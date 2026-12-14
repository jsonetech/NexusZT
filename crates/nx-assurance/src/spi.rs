#![forbid(unsafe_code)]

use alloc::{string::String, vec::Vec};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Tier {
    T0 = 0,
    T1 = 1,
    T2 = 2,
    T3 = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Posture {
    pub enforce: Tier,
    pub isolation: Tier,
    pub attest: Tier,
    pub custody: Tier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyId(pub [u8; 8]);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Measurement {
    pub digest: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageRef {
    pub id: String,
    pub expected_digest: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadHandle {
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotRef {
    pub id: String,
    pub digest: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttestEvidence {
    pub tier: Tier,
    pub nonce: [u8; 32],
    pub measurement: Measurement,
    pub raw_quote: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WrappedKey {
    pub key_id: KeyId,
    pub tier: Tier,
    pub blob: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature(pub Vec<u8>);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scope {
    pub session_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PolicyDecision {
    pub allow: bool,
    pub rule_id: String,
}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ProbeError {
    #[error("probe unavailable: {reason}")]
    Unavailable { reason: &'static str },
}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum EnforceError {
    #[error("enforcement failed: {reason}")]
    Failed { reason: &'static str },
}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum IsoError {
    #[error("isolation failed: {reason}")]
    Failed { reason: &'static str },
    #[error("unsupported in current tier")]
    Unsupported,
}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum AttestError {
    #[error("attestation failed: {reason}")]
    Failed { reason: &'static str },
    #[error("measurement mismatch")]
    Mismatch,
}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CustodyError {
    #[error("custody failed: {reason}")]
    Failed { reason: &'static str },
    #[error("key locked")]
    Locked,
}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum EntropyError {
    #[error("entropy source failed")]
    Failed,
}

pub trait EnforcementPort: Send + Sync {
    fn declared(&self) -> Tier;
    fn probe(&self) -> Result<Tier, ProbeError>;
    fn apply(&self, d: &PolicyDecision) -> Result<(), EnforceError>;
    fn revoke(&self, scope: &Scope) -> Result<(), EnforceError>;
}

pub trait IsolationPort: Send + Sync {
    fn declared(&self) -> Tier;
    fn probe(&self) -> Result<Tier, ProbeError>;
    fn spawn(&self, image: &ImageRef) -> Result<WorkloadHandle, IsoError>;
    fn freeze(&self, h: &WorkloadHandle) -> Result<SnapshotRef, IsoError>;
    fn destroy(&self, h: WorkloadHandle) -> Result<(), IsoError>;
}

pub trait AttestationPort: Send + Sync {
    fn declared(&self) -> Tier;
    fn measure(&self, image: &ImageRef) -> Result<Measurement, AttestError>;
    fn quote(&self, nonce: &[u8; 32]) -> Result<AttestEvidence, AttestError>;
    fn verify(&self, ev: &AttestEvidence, expect: &Measurement) -> Result<Tier, AttestError>;
}

pub trait KeyCustodyPort: Send + Sync {
    fn declared(&self) -> Tier;
    fn wrap(&self, key_id: &KeyId) -> Result<WrappedKey, CustodyError>;
    /// Only signing is exposed. `read_key()` does not exist by design.
    fn sign(&self, key_id: &KeyId, msg: &[u8]) -> Result<Signature, CustodyError>;
    fn lock(&self, key_id: &KeyId) -> Result<(), CustodyError>;
}

pub trait TimeSource: Send + Sync {
    fn monotonic_ns(&self) -> u64;
    fn wall_rfc3339(&self) -> String;
    fn skew_ms(&self) -> i64;
}

pub trait EntropySource: Send + Sync {
    fn fill(&self, buf: &mut [u8]) -> Result<(), EntropyError>;
}
