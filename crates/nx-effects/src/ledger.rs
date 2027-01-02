//! Estado de efectos reconstruido 100% desde el journal. No hay modelo que re-invocar:
//! el replay ES determinista por construcción (AF-A6).
use crate::journal::Entry;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectStatus { Intent, Committed, Failed, Compensated }

#[derive(Clone, Debug)]
pub struct EffectRecord {
    pub idem: String, pub effect_hash: String, pub mandate_id: String,
    pub status: EffectStatus, pub external_ref: Option<String>, pub receipt_id: Option<String>,
}

#[derive(Debug, Default)]
pub struct Ledger { pub by_idem: HashMap<String, EffectRecord> }

impl Ledger {
    pub fn replay(entries: &[Entry]) -> Self {
        let mut l = Ledger::default();
        for e in entries {
            let get = |k: &str| e.payload.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            match e.kind.as_str() {
                "effect_intent" => {
                    l.by_idem.entry(get("idem")).or_insert(EffectRecord {
                        idem: get("idem"), effect_hash: get("effect_hash"),
                        mandate_id: get("mandate_id"),
                        status: EffectStatus::Intent, external_ref: None, receipt_id: None,
                    });
                }
                "effect_committed" => {
                    if let Some(r) = l.by_idem.get_mut(&get("idem")) {
                        r.status = EffectStatus::Committed;
                        r.external_ref = Some(get("external_ref"));
                        r.receipt_id = Some(get("receipt_id"));
                    }
                }
                "effect_failed" => {
                    if let Some(r) = l.by_idem.get_mut(&get("idem")) { r.status = EffectStatus::Failed; }
                }
                "effect_compensated" => {
                    if let Some(r) = l.by_idem.get_mut(&get("idem")) { r.status = EffectStatus::Compensated; }
                }
                _ => {}
            }
        }
        l
    }
    /// Presupuesto consumido por mandato (unidades = efectos comprometidos) [D v1].
    pub fn spent_units(&self, mandate_id: &str) -> u64 {
        self.by_idem.values()
            .filter(|r| r.mandate_id == mandate_id && r.status == EffectStatus::Committed)
            .count() as u64
    }
    pub fn pending(&self) -> Vec<EffectRecord> {
        self.by_idem.values()
            .filter(|r| matches!(r.status, EffectStatus::Intent | EffectStatus::Failed))
            .cloned().collect()
    }
}
