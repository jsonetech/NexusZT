//! Verificación de assertion WebAuthn (W3C WebAuthn L3 §7.2) [V·spec].
//! Cripto por puerto AssertionCrypto: el core no enlaza P-256/EdDSA (G11).
use crate::{challenge, ports::AssertionCrypto, sha256_hex, Code, Denial, Exit, HumanProof};
use serde::Deserialize;

pub const UP: u8 = 0x01;  // user present
pub const UV: u8 = 0x04;  // user verified
pub const BE: u8 = 0x08;  // backup eligible
pub const BS: u8 = 0x10;  // backup state
pub const AT: u8 = 0x40;  // attested credential data
pub const ED: u8 = 0x80;  // extension data

#[derive(Clone, Copy, Debug)]
pub struct AuthData { pub rp_id_hash: [u8; 32], pub flags: u8, pub sign_count: u32 }

/// Mínimo 37 bytes: rpIdHash(32)‖flags(1)‖signCount(4 BE).
pub fn parse_auth_data(b: &[u8]) -> Result<AuthData, Exit> {
    if b.len() < 37 { return Err(Exit::Format); }
    let mut rp = [0u8; 32]; rp.copy_from_slice(&b[..32]);
    let flags = b[32];
    let sc = u32::from_be_bytes([b[33], b[34], b[35], b[36]]);
    // BS sin BE es un estado imposible según spec ⇒ FORMAT. M7.
    if flags & BS != 0 && flags & BE == 0 { return Err(Exit::Format); }
    Ok(AuthData { rp_id_hash: rp, flags, sign_count: sc })
}

/// clientDataJSON: se permiten claves extra (extensibilidad de spec) pero
/// los tres campos requeridos deben ser strings exactos. [D]
#[derive(Debug, Deserialize)]
pub struct ClientData {
    #[serde(rename = "type")] pub typ: String,
    pub challenge: String,
    pub origin: String,
}

#[derive(Clone, Debug)]
pub struct AnchoredCredential {
    pub credential_id: Vec<u8>,
    pub originator: String,
    pub alg: i64,             // -7 ES256, -8 EdDSA, -257 RS256
    pub cose_pk: Vec<u8>,
    pub sign_count: u32,
    pub uv_required: bool,
}

#[derive(Clone, Debug)]
pub struct AssertionInput<'a> {
    pub client_data_json: &'a [u8],
    pub authenticator_data: &'a [u8],
    pub signature: &'a [u8],
    pub credential_id: &'a [u8],
    pub expected_challenge: &'a [u8; 32],
    pub decided_ms: u64,
    pub shown_context_hash: Option<String>,
}

#[derive(Clone, Debug)]
pub struct VerifyCtx<'a> {
    pub rp_id: &'a str,
    pub allowed_origins: &'a [String],
    pub require_uv: bool,
    pub crypto: &'a dyn AssertionCrypto,
}

/// Orden de evaluación determinista. Devuelve (proof, nuevo_sign_count).
pub fn verify_assertion(
    cred: &AnchoredCredential, inp: &AssertionInput, ctx: &VerifyCtx,
) -> Result<(HumanProof, u32), Denial> {
    // 1 · clientDataJSON
    let cd: ClientData = serde_json::from_slice(inp.client_data_json)
        .map_err(|_| Denial::new(Code::Format, "clientDataJSON malformado", "reintentar ceremonia"))?;
    if cd.typ != "webauthn.get" {
        return Err(Denial::new(Code::Policy, "type != webauthn.get", "usar ceremonia de assertion"));
    }
    if !ctx.allowed_origins.iter().any(|o| o == &cd.origin) {
        return Err(Denial::new(Code::Policy, "origin fuera de allow-list", "usar el RP correcto"));
    }
    let got = challenge::b64url_canonical(&cd.challenge)
        .map_err(|_| Denial::new(Code::Format, "challenge no canónico", "b64url sin padding"))?;
    if got.as_slice() != inp.expected_challenge.as_slice() {
        return Err(Denial::new(Code::Policy,
            "challenge no vincula este mandato (M1)", "firmar el mandato exacto mostrado"));
    }
    // 2 · authenticatorData
    let ad = parse_auth_data(inp.authenticator_data)
        .map_err(|_| Denial::new(Code::Format, "authenticatorData malformado o BS sin BE", "reintentar"))?;
    if ad.rp_id_hash != sha256_bytes(ctx.rp_id.as_bytes()) {
        return Err(Denial::new(Code::Policy, "rpIdHash no coincide", "RP incorrecto"));
    }
    if ad.flags & UP == 0 {
        return Err(Denial::new(Code::Policy, "UP ausente: sin presencia humana", "requerir touch"));
    }
    if (ctx.require_uv || cred.uv_required) && ad.flags & UV == 0 {
        return Err(Denial::new(Code::Policy, "UV requerida y ausente", "PIN/biometría obligatoria"));
    }
    // 3 · contador: regresión ⇒ posible clon. ambos 0 ⇒ sin soporte, se marca.
    if (ad.sign_count != 0 || cred.sign_count != 0) && ad.sign_count <= cred.sign_count {
        return Err(Denial::new(Code::Policy,
            "signCount no avanza: posible credencial clonada", "revocar credencial e investigar"));
    }
    // 4 · firma sobre authData ‖ H(clientDataJSON)
    let cd_hash = sha256_bytes(inp.client_data_json);
    let mut signed = Vec::with_capacity(inp.authenticator_data.len() + 32);
    signed.extend_from_slice(inp.authenticator_data);
    signed.extend_from_slice(&cd_hash);
    let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ctx.crypto.verify(cred.alg, &cred.cose_pk, &signed, inp.signature)
    })).unwrap_or(false);
    if !ok {
        return Err(Denial::new(Code::Crypto, "assertion signature inválida", "reintentar ceremonia"));
    }
    Ok((HumanProof {
        originator: cred.originator.clone(),
        credential_id_hash: sha256_hex(cred.credential_id_ref()),
        challenge_hash: challenge::challenge_hash_hex(inp.expected_challenge),
        rp_id_hash: hex32(&ad.rp_id_hash),
        origin: cd.origin,
        user_present: ad.flags & UP != 0,
        user_verified: ad.flags & UV != 0,
        backup_eligible: ad.flags & BE != 0,
        backup_state: ad.flags & BS != 0,
        sign_count: ad.sign_count,
        client_data_hash: sha256_hex(inp.client_data_json),
        authenticator_data_hash: sha256_hex(inp.authenticator_data),
        assertion_sig_hash: sha256_hex(inp.signature),
        decided_ms: inp.decided_ms,
        shown_context_hash: inp.shown_context_hash.clone(),
    }, ad.sign_count))
}

impl AnchoredCredential { pub fn credential_id_ref(&self) -> &[u8] { &self.credential_id } }

fn sha256_bytes(b: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256}; Sha256::digest(b).into()
}
fn hex32(b: &[u8; 32]) -> String {
    use std::fmt::Write; let mut s = String::with_capacity(64);
    for x in b { let _ = write!(s, "{x:02x}"); } s
}
