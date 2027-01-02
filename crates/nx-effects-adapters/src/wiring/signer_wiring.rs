//! CHECKLIST WIRE-4..5:
//!  WIRE-4  Formato real de export de claves públicas de nx-signer-service
//!          (directorio, JSON, PEM…). Convertir a AnchoredKey; longitudes
//!          32/1952 validadas por SignerTrust::new (fail-closed en arranque).
//!  WIRE-5  Confirmar que el envelope v2 (0x02||64||3309) no colisiona con un
//!          formato de doble firma ya existente para AAT/mandatos. Si existe
//!          uno, adoptarlo y documentar; si no, v2 queda como estándar [D].
//!  CryptoVerify: implementar llamando al verify REAL del DoubleSigner
//!          (nexus-crypto / nx-signer-service). PROHIBIDO traer un stack PQ
//!          nuevo a producción (P7). Funciones totales: malformed ⇒ false.
use crate::signer::{AnchoredKey, CryptoVerify, SignerTrust};

#[derive(Debug)]
pub struct RealCrypto;
impl CryptoVerify for RealCrypto {
    fn ed25519(&self, _pk: &[u8; 32], _msg: &[u8], _sig: &[u8]) -> bool {
        unimplemented!("WIRE-5: verify Ed25519 del producto (aws-lc-rs/dalek existente)")
    }
    fn mldsa65(&self, _pk: &[u8], _msg: &[u8], _sig: &[u8]) -> bool {
        unimplemented!("WIRE-5: verify ML-DSA-65 del DoubleSigner real")
    }
}

pub fn trust_from_env() -> SignerTrust {
    let _ = std::any::type_name::<AnchoredKey>();
    unimplemented!("WIRE-4: cargar anchors + bindings iss/originator + RealCrypto + SystemClock")
}