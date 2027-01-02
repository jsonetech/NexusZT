//! MandateRegistry = replay del journal. Sin nueva fuente de verdad.
//! Active ⟺ existe mandate_created Y no existe mandate_revoked posterior.
//! Cualquier otra cosa ⇒ Unknown ⇒ A0 deniega (fail-closed).
use nx_effects::ports::{MandateRegistry, MandateStatus};
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct LogMandateRegistry { state: HashMap<String, MandateStatus> }

impl LogMandateRegistry {
    /// entries: (kind, payload) en orden de secuencia del journal.
    pub fn replay<'a, I: IntoIterator<Item = (&'a str, &'a serde_json::Value)>>(&mut self, entries: I) {
        for (kind, p) in entries {
            let id = p.get("mandate_id").and_then(|v| v.as_str()).unwrap_or("");
            if id.is_empty() { continue; }
            match kind {
                "mandate_created" => { self.state.insert(id.into(), MandateStatus::Active); }
                "mandate_revoked" => { self.state.insert(id.into(), MandateStatus::Revoked); }
                _ => {}
            }
        }
    }
}

impl MandateRegistry for LogMandateRegistry {
    fn status(&self, id: &str) -> MandateStatus {
        self.state.get(id).copied().unwrap_or(MandateStatus::Unknown)
    }
}
