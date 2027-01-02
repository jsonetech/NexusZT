//! nx-mandate — emisión de mandatos con prueba humana vinculada.
//! Núcleo determinista: parseo WebAuthn, binding de challenge, política,
//! máquina de estados. Cripto y sellado por puertos. NO ejecuta efectos.
#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod attestation;
pub mod ceremony;
pub mod challenge;
pub mod policy;
pub mod ports;
pub mod registry;
pub mod service;
pub mod webauthn;

pub use nx_effects::{sha256_hex, Code, Denial, Exit};
use serde::{Deserialize, Serialize};

/// Prueba humana verificada. Todo lo que un auditor necesita para
/// re-verificar la assertion sin confiar en el servicio.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HumanProof {
    pub originator: String,
    pub credential_id_hash: String,
    pub challenge_hash: String,
    pub rp_id_hash: String,
    pub origin: String,
    pub user_present: bool,
    pub user_verified: bool,
    pub backup_eligible: bool,
    pub backup_state: bool,
    pub sign_count: u32,
    pub client_data_hash: String,
    pub authenticator_data_hash: String,
    pub assertion_sig_hash: String,
    pub decided_ms: u64,
    pub shown_context_hash: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SignedMandate {
    pub mandate: nx_effects::mandate::Mandate,
    pub signer_key_id: String,
    pub human_proof: HumanProof,
    pub authorized_receipt: nx_effects::ports::ReceiptRef,
    pub created_receipt: nx_effects::ports::ReceiptRef,
}

pub fn deny(code: Code, reason: &str, fix: &str) -> Denial {
    Denial::new(code, reason, fix)
}
