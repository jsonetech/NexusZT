//! Adaptador ACP. Invariantes que el adaptador fuerza INDEPENDIENTEMENTE del upstream:
//!  I10  tree_size estrictamente +1 por sello (escritor único por log).
//!  I11  log corrupto ⇒ SealError::CorruptLog, jamás ReceiptRef fabricado.
//!  LATCH: cualquier violación (corrupción o no-monotonía) envenena el sellador
//!         de forma PERMANENTE en este proceso. No hay unpoison: reinicio + operador.
//! [V·README] nexus-acp ya es fail-closed ante línea completa corrupta; el latch
//! es defensa adicional, no sustituto.
use nx_effects::ports::{ReceiptSealer, SealError};
use serde_json::Value;

/// Vista estrecha del log ACP real. El pegamento (wiring) la implementa. [D]
/// CONTRATO: append sella bytes canónicos YA producidos por ACP a partir del
/// payload; el leaf_hash devuelto es el que ACP calcula (RFC 9162), NUNCA
/// recalculado aquí. WIRE-3 es crítico: este JSON es el PAYLOAD del receipt,
/// no los "canonical v1.2 bytes" del receipt completo.
pub trait AcpLog: std::fmt::Debug + Send {
    fn append(&mut self, payload_canonical: &[u8]) -> Result<AcpAppend, AcpError>;
    fn head(&self) -> AcpHead;
}

#[derive(Clone, Debug)]
pub struct AcpAppend {
    pub tree_size: u64,
    pub leaf_hex: String,
    /// Id real del receipt si ACP lo expone; si None, el adaptador deriva uno estable.
    pub receipt_id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AcpHead { pub tree_size: u64, pub root_hex: String, pub last_leaf_hex: Option<String> }

#[derive(Debug, thiserror::Error)]
pub enum AcpError {
    #[error("log corrupto (fail-closed I11)")] Corrupt,
    #[error("fallo durable/otro: {0}")] Other(String),
}

#[derive(Debug)]
pub struct AcpSealer {
    upstream: Box<dyn AcpLog>,
    tenant: String,
    last_size: u64,
    last_leaf: Option<String>,
    poisoned: bool,
}

impl AcpSealer {
    pub fn new(upstream: Box<dyn AcpLog>, tenant: impl Into<String>) -> Self {
        let h = upstream.head();
        Self { upstream, tenant: tenant.into(), last_size: h.tree_size,
               last_leaf: h.last_leaf_hex, poisoned: false }
    }

    /// Serialización determinista inmune a feature-unification de
    /// `serde_json/preserve_order`: ordena claves lexicográficamente vía
    /// `BTreeMap` en cada nivel del árbol JSON.
    fn canonical(payload: &Value) -> Vec<u8> {
        let sorted = sort_json_value(payload);
        serde_json::to_vec(&sorted).expect("Value siempre serializable")
    }
}

fn sort_json_value(v: &Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_unstable();
            let mut out = serde_json::Map::with_capacity(map.len());
            for k in keys {
                out.insert(k.clone(), sort_json_value(&map[k]));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(sort_json_value).collect()),
        _ => v.clone(),
    }
}

impl ReceiptSealer for AcpSealer {
    fn seal(&mut self, event: &Value) -> Result<nx_effects::ports::ReceiptRef, SealError> {
        if self.poisoned {
            return Err(SealError::Durable(
                "sealer envenenado tras violación de invariante; requiere reinicio e intervención".into()));
        }
        let bytes = Self::canonical(event);
        let a = match self.upstream.append(&bytes) {
            Ok(a) => a,
            Err(AcpError::Corrupt) => { self.poisoned = true; return Err(SealError::CorruptLog); }
            Err(AcpError::Other(m)) => return Err(SealError::Durable(m)), // transitorio: NO latch
        };
        // I10: escritor único ⇒ exactamente +1. Salto o retroceso = split-brain/fence.
        if a.tree_size != self.last_size + 1 {
            self.poisoned = true;
            return Err(SealError::Durable(format!(
                "no-monotónico: esperado {}, devuelto {} (latch activado)", self.last_size + 1, a.tree_size)));
        }
        self.last_size = a.tree_size;
        self.last_leaf = Some(a.leaf_hex.clone());
        let receipt_id = a.receipt_id.unwrap_or_else(|| {
            // [D] Derivación estable solo si ACP no expone id (WIRE-2 decide).
            let pfx: String = a.leaf_hex.chars().take(16).collect();
            format!("rcpt:{}:{}:{}", self.tenant, a.tree_size, pfx)
        });
        Ok(nx_effects::ports::ReceiptRef { receipt_id, leaf_hash: a.leaf_hex, tree_size: a.tree_size })
    }

    fn head(&self) -> (u64, Option<String>) { (self.last_size, self.last_leaf.clone()) }
}