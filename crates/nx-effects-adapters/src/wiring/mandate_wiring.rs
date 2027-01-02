// crates/nx-effects-adapters/src/wiring/mandate_wiring.rs
//! WIRE-8..10 (leer el fuente real antes de escribir):
//!  WIRE-8  Verify ES256/EdDSA con el stack YA presente (aws-lc-rs) — no traer
//!          p256/ring nuevos a producción (palanca P7). Decodificar COSE_Key
//!          (-7: x,y de P-256; -8: x de Ed25519) a formato del verificador.
//!  WIRE-9  DoubleSigner real: firmar con nx-signer-service (Vault/OpenBao
//!          Transit o local) y componer con encode_double_signature(ed, pq).
//!  WIRE-10 CredentialRegistry persistente: registro vía ceremonia WebAuthn
//!          de attestation, con receipt credential_registered. La API de
//!          firma JAMÁS acepta claves públicas.
use crate::signer::encode_double_signature;
use nx_mandate::ports::{AssertionCrypto, MandateSigner, SignError};

#[derive(Debug)] pub struct RealAssertionCrypto;
impl AssertionCrypto for RealAssertionCrypto {
    fn verify(&self, _alg: i64, _cose_pk: &[u8], _signed: &[u8], _sig: &[u8]) -> bool {
        unimplemented!("WIRE-8: COSE→pk + verify con aws-lc-rs; total, malformed⇒false")
    }
}

#[derive(Debug)] pub struct RealMandateSigner;
impl MandateSigner for RealMandateSigner {
    fn key_id(&self) -> &str { unimplemented!("WIRE-9: key_id del DoubleSigner") }
    fn sign_envelope(&self, _msg: &[u8]) -> Result<String, SignError> {
        let _ = encode_double_signature; // reuso del envelope v2 existente
        unimplemented!("WIRE-9: ed25519(64)+mldsa65(3309) → encode_double_signature")
    }
}
