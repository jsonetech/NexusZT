//! Validación de mandato fail-closed. Se ejecuta al crear la ceremonia Y
//! otra vez en el instante de firmar (patrón A0: re-verificar antes del efecto).
use crate::{deny, Code, Denial};
use nx_effects::{capability::BlastRadius, mandate::Mandate};

#[derive(Clone, Debug)]
pub struct Policy {
    pub rp_id: String,
    pub allowed_origins: Vec<String>,
    pub min_deadline_secs: u64,
    pub max_deadline_secs: u64,
    pub max_budget_units: u64,
    pub require_uv: bool,
    pub min_decision_ms_high: u64,
    pub ceremonies_per_hour_per_originator: u32,
    pub irreversible_requires_human_quorum: usize, // [D] default 2
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            rp_id: "localhost".into(),
            allowed_origins: vec!["https://localhost".into()],
            min_deadline_secs: 60, max_deadline_secs: 604_800,
            max_budget_units: 100_000,
            require_uv: true,
            min_decision_ms_high: 8_000,
            ceremonies_per_hour_per_originator: 12,
            irreversible_requires_human_quorum: 2,
        }
    }
}

/// `quorum_humans`: nº de originadores DISTINTOS de la ceremonia ADR-0001
/// referenciada, resuelto server-side. None si no se aportó referencia.
pub fn validate(m: &Mandate, now_ms: u64, p: &Policy, quorum_humans: Option<usize>)
    -> Result<(), Denial>
{
    if m.mandate_id.is_empty() || m.mandate_id.len() > 64 {
        return Err(deny(Code::Usage, "mandate_id inválido", "id 1..64 chars"));
    }
    if m.outcome_hash.len() != 64 || !m.outcome_hash.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(deny(Code::Usage, "outcome_hash debe ser sha256 hex", "hash del outcome declarado"));
    }
    if m.tools_allowed.is_empty() {
        return Err(deny(Code::Policy, "tools_allowed vacío", "declarar al menos un tool"));
    }
    if m.tools_allowed.iter().any(|t| m.tools_forbidden.contains(t)) {
        return Err(deny(Code::Policy, "tool permitido y prohibido a la vez", "corregir listas"));
    }
    if m.budget_units == 0 || m.budget_units > p.max_budget_units {
        return Err(deny(Code::Policy, "budget fuera de rango", "1..max_budget_units"));
    }
    let delta = (m.deadline_ms.saturating_sub(now_ms)) / 1000;
    if delta < p.min_deadline_secs || delta > p.max_deadline_secs {
        return Err(deny(Code::Usage, "deadline fuera de ventana", "min..max deadline_secs"));
    }
    if !blast_sane(&m.blast_radius) {
        return Err(deny(Code::Policy, "blast_radius inválido", "max_records>0"));
    }
    if m.irreversible_preapproved {
        let n = quorum_humans.unwrap_or(0);
        if n < p.irreversible_requires_human_quorum {
            return Err(deny(Code::Policy,
                "irreversible pre-aprobado sin cuórum humano suficiente (D5)",
                "cerrar ceremonia ADR-0001 con ≥2 originadores distintos"));
        }
    }
    Ok(())
}

fn blast_sane(b: &BlastRadius) -> bool { b.max_records > 0 }
