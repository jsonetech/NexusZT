//! Fronteras de nx-mandate. Cripto y sellado fuera del núcleo.
// [DEV-3C-4] Staged import `crate::AnchoredCredential` is unresolved: the type
// lives in `crate::webauthn` and lib.rs re-exports nothing. Same residue class
// as Challengeless (risk-register residual). Re-pointed to the real module;
// no type invented, no behavior change.
use crate::{webauthn::AnchoredCredential, Denial};
use std::fmt::Debug;

/// Verificación de assertion. alg: -7 ES256, -8 EdDSA, -257 RS256.
/// CONTRATO: función TOTAL — entrada malformada ⇒ false, nunca panic.
pub trait AssertionCrypto: Debug + Send + Sync {
    fn verify(&self, alg: i64, cose_pk: &[u8], signed_bytes: &[u8], sig: &[u8]) -> bool;
}

/// DoubleSigner del servicio. Devuelve el envelope v2 ya codificado
/// (0x02‖ed25519(64)‖mldsa65(3309), base64 canónico) — ADR-0002.
pub trait MandateSigner: Debug + Send {
    fn key_id(&self) -> &str;
    fn sign_envelope(&self, msg: &[u8]) -> Result<String, SignError>;
}

#[derive(Debug, thiserror::Error)]
pub enum SignError {
    #[error("custodia no disponible")] CustodyUnavailable,
    #[error("fallo de firma: {0}")] Other(String),
}

/// Registro de credenciales ancladas. Solo mutable en sign_count (monótono).
/// Ningún método permite inyectar claves públicas por API de firma.
pub trait CredentialRegistry: Debug + Send {
    fn get(&self, credential_id: &[u8]) -> Option<AnchoredCredential>;
    fn advance_sign_count(&mut self, credential_id: &[u8], new_count: u32) -> Result<(), Denial>;
}
