//! Fronteras de A0. Los adaptadores reales (nexus-acp, nx-signer-service, nx-crypto-ct)
//! implementan estos traits FUERA de este crate. Aquí no hay cripto ni red.
use serde::{Deserialize, Serialize};
use std::fmt::Debug;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReceiptRef { pub receipt_id: String, pub leaf_hash: String, pub tree_size: u64 }

pub trait SigVerifier: Debug {
    /// true ⟺ firma válida bajo key_id. Implementación real: Ed25519+ML-DSA (DoubleSigner).
    fn verify(&self, key_id: &str, msg: &[u8], sig_b64: &str) -> bool;
}

pub trait TrustStore: Debug {
    /// Claves ancladas en ARRANQUE. Ningún método muta el store (I8, por construcción).
    fn root_key(&self, iss: &str) -> Option<String>;
    fn mandate_key(&self, originator: &str) -> Option<String>;
    fn tenant(&self) -> &str;
}

#[derive(Debug, thiserror::Error)]
pub enum SealError {
    #[error("log corrupto: sellado rechazado (fail-closed I11)")] CorruptLog,
    #[error("fallo durable")] Durable(String),
}

pub trait ReceiptSealer: Debug {
    /// Sella un evento (allow, deny, intent, committed…). Monotónico: tree_size crece (I10).
    fn seal(&mut self, event: &serde_json::Value) -> Result<ReceiptRef, SealError>;
    fn head(&self) -> (u64, Option<String>);
}

#[derive(Debug, thiserror::Error)]
pub enum TargetError {
    #[error("transporte perdido tras posible ejecución")] TransportLost,
    #[error("destino no disponible")] Unavailable,
    #[error("rechazo permanente del destino: {0}")] Permanent(String),
}

pub trait EffectTarget: Debug {
    /// Si false y el efecto es irreversible ⇒ aprobación ex-ante obligatoria (AF-16).
    fn supports_idempotency(&self) -> bool;
    /// Consulta de reconciliación: ¿ya existe el efecto bajo esta idempotency key?
    fn lookup(&self, idem: &str) -> Option<String>;
    /// Debe ser idempotente por `idem`. Devuelve external_ref.
    fn execute(&mut self, idem: &str, effect: &serde_json::Value) -> Result<String, TargetError>;
}

pub trait Clock: Debug { 
    fn now_ms(&self) -> u64;
}

#[derive(Debug)] pub struct SystemClock;
impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64).unwrap_or(0)
    }
}

/// Estado del mandato según el registro derivado del log (ADR-0003 D4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MandateStatus { Active, Revoked, Unknown }

/// Fail-closed: Unknown ⇒ DENY. Sin fuente de revocación cableada, A0 no
/// puede confirmar vigencia y debe rechazar. No existe impl no-op permisiva.
pub trait MandateRegistry: Debug + Send {
    fn status(&self, mandate_id: &str) -> MandateStatus;
}

/// Alias útil para el wiring.
pub type ReceiptSealerBox = Box<dyn ReceiptSealer + Send>;
