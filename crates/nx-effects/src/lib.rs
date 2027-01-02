//! nx-effects — A0 (Agent-First AF-A1): el único componente que ejecuta efectos.
//! Determinista: ninguna decisión depende de un modelo. Puertos para cripto/IO.
#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod capability;
pub mod constraint;
pub mod contract;
pub mod executor;
pub mod journal;
pub mod ledger;
pub mod mandate;
pub mod ports;

use serde::{Deserialize, Serialize};

/// Contrato de salida ZeroTrust [V·repo]: 0/2/3/4/10/17/18. Inmutable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Exit { Ok = 0, Usage = 2, Read = 3, Format = 4, Crypto = 10, Quorum = 17, Policy = 18 }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Code {
    Usage, Read, Format, Crypto, Quorum, Policy,
    ConflictState, IdempotencyConflict, TargetUnavailable, SealFailed,
}

impl Code {
    pub fn exit(self) -> Exit {
        match self {
            Code::Usage | Code::IdempotencyConflict => Exit::Usage,
            Code::Read => Exit::Read,
            Code::Format => Exit::Format,
            Code::Crypto => Exit::Crypto,
            Code::Quorum => Exit::Quorum,
            _ => Exit::Policy, // fail-closed: todo lo demás mapea a denegación de política
        }
    }
}

/// Error accionable por máquina (AF-A10): code estable + retryable + remediation.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Denial {
    pub code: Code,
    pub exit: u8,
    pub retryable: bool,
    pub retry_after_ms: Option<u64>,
    pub reason: String,
    pub remediation: String,
    pub receipt_id: Option<String>, // toda denegación se sella (meta-evidencia)
}

impl Denial {
    pub fn new(code: Code, reason: &str, remediation: &str) -> Self {
        Self {
            code, exit: code.exit() as u8,
            retryable: matches!(code, Code::TargetUnavailable),
            retry_after_ms: if matches!(code, Code::TargetUnavailable) { Some(1000) } else { None },
            reason: reason.into(), remediation: remediation.into(), receipt_id: None,
        }
    }
}

pub fn sha256_hex(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let h = Sha256::digest(b);
    let mut s = String::with_capacity(64);
    for x in h { use std::fmt::Write; let _ = write!(s, "{x:02x}"); }
    s
}

/// base64 canónico o FORMAT(4) — I7. Aceptar ⇒ re-encodear devuelve la MISMA cadena.
pub fn b64_canonical(s: &str) -> Result<Vec<u8>, Exit> {
    use base64::Engine;
    let e = base64::engine::general_purpose::STANDARD;
    let raw = e.decode(s).map_err(|_| Exit::Format)?;
    if e.encode(&raw) != s { return Err(Exit::Format); }
    Ok(raw)
}
