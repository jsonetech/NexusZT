//! CHECKLIST WIRE-6..7:
//!  WIRE-6  Tipo de veredicto real de nx-assurance → AssuranceVerdict (tabla).
//!  WIRE-7  Forma exacta del SPI no_std (¿slice de structs con operator como
//!          &str? ¿flags de política?). Ajustar CosigView si difiere; el
//!          contrato y el diferencial NO se tocan: son el árbitro.
use crate::assurance::{AssuranceQuorum, AssuranceVerdict, CosigView};

#[derive(Debug)]
pub struct RealAssurance;
impl AssuranceQuorum for RealAssurance {
    fn decide(&self, _f: &[CosigView<'_>], _min: usize, _keys: bool, _b1: bool) -> AssuranceVerdict {
        unimplemented!("WIRE-6/7: llamar al SPI real de nx-assurance")
    }
    fn distinct_verified_operators(&self, _f: &[CosigView<'_>]) -> usize {
        unimplemented!("WIRE-6: dedup B2 real por operador")
    }
}

pub fn upstream() -> RealAssurance { RealAssurance }