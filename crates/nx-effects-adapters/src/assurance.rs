//! nx-assurance es no_std [V·README]: la vista usa &str/bool, sin String/Vec
//! en la frontera. El adaptador convierte y mapea veredictos al contrato CLI.
//! DIFERENCIAL de dos niveles [D]:
//!   (a) PROPIEDADES DURAS siempre: Ok ⟺ keys∧b1∧distinct≥min; ¬keys ⇒ nunca Ok.
//!   (b) Igualdad EXACTA de exit solo con ≤1 clase de fallo presente. Con fallos
//!       concurrentes, la PRECEDENCIA de códigos puede diferir legítimamente:
//!       se reporta como hallazgo de baja severidad, no se silencia ni se rompe.
use nx_effects::contract::{quorum_decide, CosigFact};
use nx_effects::Exit;

#[derive(Clone, Copy, Debug)]
pub struct CosigView<'a> { pub operator: &'a str, pub verified: bool }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssuranceVerdict { Ok, Quorum, Policy, Format, Crypto }

impl AssuranceVerdict {
    pub fn exit(self) -> Exit {
        match self {
            Self::Ok => Exit::Ok, Self::Quorum => Exit::Quorum, Self::Policy => Exit::Policy,
            Self::Format => Exit::Format, Self::Crypto => Exit::Crypto,
        }
    }
}

/// Vista estrecha del SPI real. WIRE-6/7: mapear el tipo de veredicto y la
/// forma exacta del SPI no_std.
pub trait AssuranceQuorum: std::fmt::Debug {
    fn decide(&self, f: &[CosigView<'_>], min: usize, keys_provided: bool, b1_valid: bool)
        -> AssuranceVerdict;
    fn distinct_verified_operators(&self, f: &[CosigView<'_>]) -> usize;
}

#[derive(Debug)]
pub struct AssuranceBridge<U: AssuranceQuorum>(pub U);

impl<U: AssuranceQuorum> AssuranceBridge<U> {
    /// Closure lista para `nx_effects::contract::run_quorum_contract`.
    pub fn decide_fn(&self) -> impl Fn(&[CosigFact], usize, bool, bool) -> Exit + '_ {
        move |facts, min, keys, b1| {
            let views: Vec<CosigView<'_>> = facts.iter()
                .map(|c| CosigView { operator: &c.operator, verified: c.verified }).collect();
            self.0.decide(&views, min, keys, b1).exit()
        }
    }
}

/// ¿Cuántas clases de fallo independientes hay? (para el nivel (b) del diferencial)
pub fn fault_classes(facts: &[CosigFact], min: usize, keys: bool, b1: bool) -> u8 {
    let distinct = nx_effects::contract::distinct_verified_operators(facts);
    let a3 = facts.len() >= 2 && facts.iter().all(|c| !c.verified);
    // A3 implica quórum insuficiente: cuentan como UNA clase, no dos.
    let quorum_fault = distinct < min && !a3;
    (!keys as u8) + (!b1 as u8) + (a3 as u8) + (quorum_fault as u8)
}

/// Modelo de referencia del trait (solo tests pre-wiring): delega en el contrato.
#[derive(Debug)]
pub struct ReferenceAssurance;
impl AssuranceQuorum for ReferenceAssurance {
    fn decide(&self, f: &[CosigView<'_>], min: usize, keys: bool, b1: bool) -> AssuranceVerdict {
        let facts: Vec<CosigFact> = f.iter()
            .map(|v| CosigFact { operator: v.operator.into(), verified: v.verified }).collect();
        match quorum_decide(&facts, min, keys, b1) {
            Exit::Ok => AssuranceVerdict::Ok, Exit::Quorum => AssuranceVerdict::Quorum,
            Exit::Policy => AssuranceVerdict::Policy, Exit::Format => AssuranceVerdict::Format,
            _ => AssuranceVerdict::Crypto,
        }
    }
    fn distinct_verified_operators(&self, f: &[CosigView<'_>]) -> usize {
        let mut ops: Vec<&str> = f.iter().filter(|c| c.verified).map(|c| c.operator).collect();
        ops.sort_unstable(); ops.dedup(); ops.len()
    }
}