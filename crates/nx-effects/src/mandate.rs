//! El mandato dice PARA QUÉ se dio la autoridad; el token dice QUÉ se puede.
//! Ambos válidos o DENY (I22). El humano legisla ex-ante; A0 nunca auto-aprueba.
use crate::{capability::BlastRadius, ports::{SigVerifier, TrustStore}, Code, Denial};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mandate {
    pub mandate_id: String,
    pub originator: String,          // identidad humana/organizacional firmante
    pub outcome_hash: String,        // hash del outcome declarado (anti goal-hijack)
    pub tools_allowed: Vec<String>,
    pub tools_forbidden: Vec<String>,
    pub budget_units: u64,
    pub blast_radius: BlastRadius,
    pub deadline_ms: u64,
    pub irreversible_preapproved: bool, // aprobación humana ex-ante explícita
    pub sig: String,
}

impl Mandate {
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut m = self.clone(); m.sig = String::new();
        serde_json::to_vec(&m).expect("struct propio")
    }
    pub fn verify(&self, now_ms: u64, trust: &dyn TrustStore, sigv: &dyn SigVerifier)
        -> Result<(), Denial>
    {
        let key = trust.mandate_key(&self.originator).ok_or_else(|| {
            Denial::new(Code::Policy, "originator no anclado", "anclar clave del mandatante")
        })?;
        if !sigv.verify(&key, &self.canonical_bytes(), &self.sig) {
            return Err(Denial::new(Code::Crypto, "firma de mandato inválida", "re-firmar mandato"));
        }
        if now_ms >= self.deadline_ms {
            return Err(Denial::new(Code::Policy, "mandato expirado", "nuevo mandato"));
        }
        Ok(())
    }
    pub fn permits_tool(&self, tool: &str) -> bool {
        self.tools_allowed.iter().any(|t| t == tool)
            && !self.tools_forbidden.iter().any(|t| t == tool)
    }
}
