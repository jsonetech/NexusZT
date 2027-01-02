//! Perfil NexusZT-AAT v1 [D] sobre el I-D [V]. Cripto por puerto; cadena 100% offline.
//! Alcance v1: un solo emisor (single-AS). Cross-org queda fuera (estándares en draft).
use crate::{constraint::{subsumes, Arg, Constraint}, ports::{SigVerifier, TrustStore}, sha256_hex, Code, Denial};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectClass { Reversible, Irreversible }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlastRadius { pub max_records: u64, pub max_external_calls: u64 }

impl BlastRadius {
    pub fn within(&self, p: &BlastRadius) -> bool {
        self.max_records <= p.max_records && self.max_external_calls <= p.max_external_calls
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Capability {
    pub iss: String, pub jti: String, pub iat: u64, pub exp: u64,
    pub del_depth: u32, pub del_max_depth: u32,
    pub par_hash: Option<String>, // MUST en derivados / MUST NOT en raíz [V·I-D]
    pub mandate_id: String,
    pub tools: Vec<String>,
    pub argument_constraints: BTreeMap<String, Constraint>,
    pub budget_units: u64,
    pub blast_radius: BlastRadius,
    pub effect_class: EffectClass,
    pub sig: String, // opaco; verificado vía SigVerifier
}

impl Capability {
    /// Bytes canónicos = JSON con orden de campos fijo (struct serde), sig excluida.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut c = self.clone(); c.sig = String::new();
        serde_json::to_vec(&c).expect("serialización infalible de struct propio")
    }
}

fn deny(code: Code, r: &str, fix: &str) -> Denial { Denial::new(code, r, fix) }

/// Verificación de cadena: raíz anclada → cada eslabón firmado, atenuado y ligado.
pub fn verify_chain(
    chain: &[Capability], now_ms: u64,
    trust: &dyn TrustStore, sigv: &dyn SigVerifier,
) -> Result<(), Denial> {
    let root = chain.first().ok_or_else(|| deny(Code::Format, "cadena vacía", "enviar ≥1 token"))?;
    if root.par_hash.is_some() || root.del_depth != 0 {
        return Err(deny(Code::Policy, "raíz con par_hash o depth≠0", "raíz: par_hash ausente, del_depth=0"));
    }
    let key = trust.root_key(&root.iss)
        .ok_or_else(|| deny(Code::Policy, "emisor no anclado", "anclar root key en arranque"))?;
    let now_s = now_ms / 1000;
    for (i, t) in chain.iter().enumerate() {
        if !sigv.verify(&key, &t.canonical_bytes(), &t.sig) {
            return Err(deny(Code::Crypto, "firma de token inválida", "re-emitir token"));
        }
        if now_s >= t.exp || now_s < t.iat {
            return Err(deny(Code::Policy, "token expirado o aún no válido", "renovar token (exp corto)"));
        }
        if t.del_depth > t.del_max_depth {
            return Err(deny(Code::Policy, "del_depth excede del_max_depth", "no derivar más"));
        }
        if i == 0 { continue; }
        let p = &chain[i - 1];
        if t.par_hash.as_deref() != Some(sha256_hex(&p.canonical_bytes()).as_str()) {
            return Err(deny(Code::Policy, "par_hash no liga con el padre", "reconstruir cadena"));
        }
        if t.del_depth != p.del_depth + 1 || t.del_max_depth > p.del_max_depth {
            return Err(deny(Code::Policy, "profundidad no monótona", "depth = padre+1"));
        }
        if t.exp > p.exp || t.iss != p.iss || t.mandate_id != p.mandate_id {
            return Err(deny(Code::Policy, "exp/iss/mandate ampliado o distinto", "heredar límites del padre"));
        }
        if !t.tools.iter().all(|x| p.tools.contains(x)) {
            return Err(deny(Code::Policy, "tool no autorizada por el padre (I4)", "atenuar tools"));
        }
        for (k, c) in &t.argument_constraints {
            if let Some(pc) = p.argument_constraints.get(k) {
                if !subsumes(pc, c) {
                    return Err(deny(Code::Policy, "constraint no subsumida (I4)", "estrechar constraint"));
                }
            } // clave nueva en el hijo = restricción adicional = permitido
        }
        if t.budget_units > p.budget_units || !t.blast_radius.within(&p.blast_radius) {
            return Err(deny(Code::Policy, "budget/blast_radius ampliado", "reducir al padre"));
        }
        if t.effect_class == EffectClass::Irreversible && p.effect_class != EffectClass::Irreversible {
            return Err(deny(Code::Policy, "clase de efecto escalada", "no escalar a irreversible"));
        }
    }
    Ok(())
}

/// Comprueba args del efecto contra constraints de la hoja. Sin constraint ⇒ permitido
/// si el tool está autorizado; con constraint ⇒ allows(); Unknown ⇒ DENY.
pub fn args_permitted(leaf: &Capability, args: &BTreeMap<String, Arg>) -> Result<(), Denial> {
    for (k, a) in args {
        if let Some(c) = leaf.argument_constraints.get(k) {
            if !crate::constraint::allows(c, a) {
                return Err(deny(Code::Policy, &format!("argumento '{k}' viola constraint"),
                    "ajustar argumento al rango permitido"));
            }
        }
    }
    Ok(())
}
