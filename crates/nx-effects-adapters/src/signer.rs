//! DoubleSigner: aceptar ⟺ Ed25519 ∧ ML-DSA-65 (I14, todo-o-nada).
//! Claves ancladas en ARRANQUE, inmutables (I8/W1). Verificación 100% local:
//! jamás se llama a Vault/Transit para verificar (la custodia remota firma;
//! la verificación offline es el foso). [D]
//!
//! Envelope DoubleSignature v2 [D] para firmas de AAT/mandato:
//!   base64_canónico( 0x02 || ed25519_sig(64) || mldsa65_sig(3309) )  = 3374 B
//! WIRE-5: los receipts ACP pueden tener su propio formato de doble firma;
//! este envelope es para capability/mandate, documentado como distinto.
use nx_effects::ports::{Clock, SigVerifier, TrustStore};
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

pub const ED_SIG_LEN: usize = 64;
pub const MLDSA65_SIG_LEN: usize = 3309;   // [V] FIPS 204 ML-DSA-65
pub const MLDSA65_PK_LEN: usize = 1952;    // [V] FIPS 204 ML-DSA-65
pub const ENVELOPE_V2: u8 = 0x02;
pub const ENVELOPE_LEN: usize = 1 + ED_SIG_LEN + MLDSA65_SIG_LEN;

#[derive(Clone, Debug)]
pub struct AnchoredKey {
    pub key_id: String,
    pub ed25519_pk: [u8; 32],
    pub mldsa65_pk: Vec<u8>,          // 1952 B, validado en construcción
    pub not_before_ms: Option<u64>,
    pub not_after_ms: Option<u64>,
}

/// Cripto real del producto, vista estrecha. CONTRATO: funciones TOTALES
/// (nunca panic, nunca Err implícito): entrada malformada ⇒ false. [D]
/// El adaptador además envuelve en catch_unwind por defensa en profundidad.
pub trait CryptoVerify: std::fmt::Debug + Send + Sync {
    fn ed25519(&self, pk: &[u8; 32], msg: &[u8], sig: &[u8]) -> bool;
    fn mldsa65(&self, pk: &[u8], msg: &[u8], sig: &[u8]) -> bool;
}

#[derive(Debug, thiserror::Error)]
pub enum AnchorError {
    #[error("key_id duplicado: {0}")] Dup(String),
    #[error("pk ML-DSA-65 con longitud {0} ≠ 1952")] PqLen(usize),
    #[error("binding sin clave anclada: {0}")] Dangling(String),
}

#[derive(Debug)]
pub struct SignerTrust {
    tenant: String,
    keys: HashMap<String, AnchoredKey>,
    iss_root: HashMap<String, String>,        // iss → key_id
    originator_key: HashMap<String, String>,  // originator → key_id
    clock: Box<dyn Clock + Send + Sync>,
    crypto: Box<dyn CryptoVerify>,
}

impl SignerTrust {
    /// Fail-closed en ARRANQUE: cualquier binding colgante o pk malformada ⇒ Err.
    pub fn new(
        tenant: impl Into<String>, keys: Vec<AnchoredKey>,
        iss_root: HashMap<String, String>, originator_key: HashMap<String, String>,
        clock: Box<dyn Clock + Send + Sync>, crypto: Box<dyn CryptoVerify>,
    ) -> Result<Self, AnchorError> {
        let mut map = HashMap::new();
        for k in keys {
            if k.mldsa65_pk.len() != MLDSA65_PK_LEN { return Err(AnchorError::PqLen(k.mldsa65_pk.len())); }
            if map.insert(k.key_id.clone(), k).is_some() {
                return Err(AnchorError::Dup("key_id".into()));
            }
        }
        for (label, kid) in iss_root.iter().chain(originator_key.iter()) {
            if !map.contains_key(kid) { return Err(AnchorError::Dangling(label.clone())); }
        }
        Ok(Self { tenant: tenant.into(), keys: map, iss_root, originator_key, clock, crypto })
    }

    fn key_valid_now(&self, k: &AnchoredKey) -> bool {
        let now = self.clock.now_ms();
        k.not_before_ms.map_or(true, |b| now >= b) && k.not_after_ms.map_or(true, |a| now < a)
    }
}

impl TrustStore for SignerTrust {
    fn root_key(&self, iss: &str) -> Option<String> { self.iss_root.get(iss).cloned() }
    fn mandate_key(&self, o: &str) -> Option<String> { self.originator_key.get(o).cloned() }
    fn tenant(&self) -> &str { &self.tenant }
}

impl SigVerifier for SignerTrust {
    fn verify(&self, key_id: &str, msg: &[u8], sig_b64: &str) -> bool {
        let Some(k) = self.keys.get(key_id) else { return false };
        if !self.key_valid_now(k) { return false; }
        // I7: base64 canónico o rechazo (reutiliza el verificador de A0).
        let Ok(raw) = nx_effects::b64_canonical(sig_b64) else { return false };
        if raw.len() != ENVELOPE_LEN || raw[0] != ENVELOPE_V2 { return false; }
        let ed = &raw[1..1 + ED_SIG_LEN];
        let pq = &raw[1 + ED_SIG_LEN..];
        // I14: evaluar AMBAS (sin cortocircuito) y AND. Panic upstream ⇒ false.
        let a = catch_unwind(AssertUnwindSafe(|| self.crypto.ed25519(&k.ed25519_pk, msg, ed)))
            .unwrap_or(false);
        let b = catch_unwind(AssertUnwindSafe(|| self.crypto.mldsa65(&k.mldsa65_pk, msg, pq)))
            .unwrap_or(false);
        a && b
    }
}

/// Utilidad de codificación (la usará también el firmador de mandatos). [D]
pub fn encode_double_signature(ed: &[u8], pq: &[u8]) -> Result<String, &'static str> {
    if ed.len() != ED_SIG_LEN { return Err("ed25519 sig len"); }
    if pq.len() != MLDSA65_SIG_LEN { return Err("mldsa65 sig len"); }
    let mut v = Vec::with_capacity(ENVELOPE_LEN);
    v.push(ENVELOPE_V2); v.extend_from_slice(ed); v.extend_from_slice(pq);
    use base64::Engine;
    Ok(base64::engine::general_purpose::STANDARD.encode(v))
}