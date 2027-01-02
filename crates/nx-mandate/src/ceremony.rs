//! Created → Asserted → Signed → Sealed. Terminales: Expired, Rejected, Consumed.
//! El challenge se CONSUME en cada intento (exitoso o no): sin fuerza bruta
//! ni replay. El presupuesto de atención limita ceremonias, nunca auto-aprueba.
use crate::{challenge, deny, Code, Denial};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State { Created, Consumed, Expired, Rejected }

#[derive(Clone, Debug)]
pub struct Ceremony {
    pub ceremony_id: String,
    pub mandate_id: String,
    pub originator: String,
    pub mandate_hash: String,
    pub challenge: [u8; 32],
    pub nonce: [u8; 16],
    pub created_ms: u64,
    pub expires_ms: u64,
    pub state: State,
    pub high_consequence: bool,
    pub shown_context_hash: Option<String>,
}

#[derive(Debug, Default)]
pub struct Store {
    pub by_id: HashMap<String, Ceremony>,
    pub starts: HashMap<String, Vec<u64>>, // originator → timestamps (ventana 1h)
}

impl Store {
    /// Crea ceremonia aplicando presupuesto de atención. M13.
    pub fn create(
        &mut self, ceremony_id: String, mandate_id: &str, originator: &str,
        mandate_canonical: &[u8], rp_id: &str, now_ms: u64, ttl_ms: u64,
        per_hour: u32, high: bool, shown: Option<String>, nonce: [u8; 16],
    ) -> Result<Ceremony, Denial> {
        let win = &mut self.starts.entry(originator.into()).or_default();
        win.retain(|t| now_ms.saturating_sub(*t) < 3_600_000);
        if win.len() as u32 >= per_hour {
            return Err(deny(Code::Policy,
                "presupuesto de atención agotado: no se auto-aprueba",
                "esperar ventana o ampliar presupuesto explícitamente"));
        }
        let expires_ms = now_ms + ttl_ms;
        let ch = challenge::derive(rp_id, &nonce, expires_ms, mandate_canonical);
        let c = Ceremony {
            ceremony_id, mandate_id: mandate_id.into(), originator: originator.into(),
            mandate_hash: crate::sha256_hex(mandate_canonical),
            challenge: ch, nonce, created_ms: now_ms, expires_ms,
            state: State::Created, high_consequence: high, shown_context_hash: shown,
        };
        win.push(now_ms);
        self.by_id.insert(c.ceremony_id.clone(), c.clone());
        Ok(c)
    }

    /// Toma la ceremonia para un intento: la marca Consumed SIEMPRE. M2/M3/M15.
    pub fn take(&mut self, id: &str, now_ms: u64, min_decision_ms_high: u64)
        -> Result<Ceremony, Denial>
    {
        let c = self.by_id.get_mut(id)
            .ok_or_else(|| deny(Code::Usage, "ceremonia inexistente", "iniciar ceremonia"))?;
        if c.state != State::Created {
            return Err(deny(Code::ConflictState, "ceremonia ya usada/terminal", "nueva ceremonia"));
        }
        if now_ms >= c.expires_ms {
            c.state = State::Expired;
            return Err(deny(Code::Policy, "ceremonia expirada", "nueva ceremonia"));
        }
        if c.high_consequence && now_ms.saturating_sub(c.created_ms) < min_decision_ms_high {
            c.state = State::Consumed; // se consume: no se puede reintentar el mismo challenge
            return Err(deny(Code::Policy,
                "decisión demasiado rápida para alta consecuencia (anti rubber-stamp)",
                "revisar el diff y repetir ceremonia"));
        }
        c.state = State::Consumed;
        Ok(c.clone())
    }
}
