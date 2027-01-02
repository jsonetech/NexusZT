//! Challenge con framing sin ambigüedad (longitudes prefijadas) y separación
//! de dominio. Un byte distinto del mandato ⇒ challenge distinto ⇒ la
//! assertion previa no sirve. M1.
use crate::{sha256_hex, Exit};
use base64::Engine;
use sha2::{Digest, Sha256};

pub const DOMAIN: &[u8] = b"nexus-mandate-sign/v1";
const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// H( u16(len(domain))‖domain ‖ u16(len(rp_id))‖rp_id ‖ nonce(16)
///    ‖ u64_be(expires_ms) ‖ u32(len(mandate))‖mandate )
pub fn derive(rp_id: &str, nonce: &[u8; 16], expires_ms: u64, mandate_canonical: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update((DOMAIN.len() as u16).to_be_bytes()); h.update(DOMAIN);
    h.update((rp_id.len() as u16).to_be_bytes());  h.update(rp_id.as_bytes());
    h.update(nonce);
    h.update(expires_ms.to_be_bytes());
    h.update((mandate_canonical.len() as u32).to_be_bytes());
    h.update(mandate_canonical);
    h.finalize().into()
}

pub fn b64url(b: &[u8]) -> String { B64.encode(b) }

/// Canónico o FORMAT(4): re-encodear debe devolver la MISMA cadena (I7 análogo).
pub fn b64url_canonical(s: &str) -> Result<Vec<u8>, Exit> {
    let raw = B64.decode(s).map_err(|_| Exit::Format)?;
    if B64.encode(&raw) != s { return Err(Exit::Format); }
    Ok(raw)
}

pub fn challenge_hash_hex(ch: &[u8; 32]) -> String { sha256_hex(ch) }
