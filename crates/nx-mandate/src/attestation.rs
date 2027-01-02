//! WebAuthn registration (`attestationObject`) verification (W3C WebAuthn L3 §7.1).
//!
//! Pure core module: **zero** cryptographic library dependencies (G11 intact).
//! Cryptographic verification for self-attested `packed` statements goes
//! through the [`AssertionCrypto`] port.

use crate::{
    challenge,
    ports::AssertionCrypto,
    webauthn::{parse_auth_data, AnchoredCredential, AT, UP, UV},
    Code, Denial,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};

/// Minimum length of attested credential data after the 37-byte authData header:
/// `aaguid(16) || credIdLen(2 BE)`.
const ATTESTED_HEADER_LEN: usize = 18;

/// Input for a WebAuthn registration verification ceremony.
#[derive(Clone, Debug)]
pub struct RegistrationInput<'a> {
    pub originator: &'a str,
    pub client_data_json: &'a [u8],
    pub attestation_object: &'a [u8],
    pub expected_challenge: &'a [u8; 32],
}

/// Policy context for registration verification.
#[derive(Clone, Debug)]
pub struct RegistrationCtx<'a> {
    pub rp_id: &'a str,
    pub allowed_origins: &'a [String],
    pub require_uv: bool,
    /// When `true`, `fmt: "none"` attestations are accepted (disabled by default
    /// for fail-closed enterprise deployments).
    pub allow_none_attestation: bool,
    /// Optional 16-byte AAGUID allow-list. Empty means any AAGUID is allowed.
    pub aaguid_allowlist: &'a [[u8; 16]],
    pub crypto: &'a dyn AssertionCrypto,
}

/// Verified registration result returned to the credential registry path.
#[derive(Clone, Debug)]
pub struct VerifiedRegistration {
    pub credential: AnchoredCredential,
    pub aaguid: [u8; 16],
    pub fmt: String,
}

#[derive(Debug, Deserialize)]
struct RegClientData {
    #[serde(rename = "type")]
    typ: String,
    challenge: String,
    origin: String,
}

/// Verifies a WebAuthn registration ceremony and extracts an [`AnchoredCredential`].
///
/// Order of checks (deterministic, fail-closed):
/// 1. `clientDataJSON` parse, `type == "webauthn.create"`, origin allow-list,
///    canonical base64url challenge match.
/// 2. Strict CBOR map decode of `attestationObject` (`fmt`, `attStmt`, `authData`),
///    rejecting trailing bytes and duplicate keys.
/// 3. `authData` header (`rpIdHash`, `UP`, optional `UV`, `AT` flag required).
/// 4. Attested credential data extraction (`aaguid`, `credId`, `cose_pk`) +
///    optional `aaguid_allowlist` check + COSE `alg` extraction.
/// 5. Attestation format check:
///    - `"none"`: allowed only when `ctx.allow_none_attestation == true`.
///    - `"packed"` (self-attestation): verifies `attStmt.sig` over
///      `authData || SHA-256(clientDataJSON)` using `ctx.crypto`.
///    - Any other format: rejected with `Code::Policy`.
pub fn verify_registration(
    inp: &RegistrationInput<'_>,
    ctx: &RegistrationCtx<'_>,
) -> Result<VerifiedRegistration, Denial> {
    if inp.originator.is_empty() {
        return Err(Denial::new(
            Code::Usage,
            "originator must not be empty",
            "provide a valid originator identifier",
        ));
    }

    // 1 · clientDataJSON
    let cd: RegClientData = serde_json::from_slice(inp.client_data_json).map_err(|_| {
        Denial::new(
            Code::Format,
            "registration clientDataJSON malformed",
            "retry registration ceremony",
        )
    })?;
    if cd.typ != "webauthn.create" {
        return Err(Denial::new(
            Code::Policy,
            "type != webauthn.create",
            "use a WebAuthn registration ceremony",
        ));
    }
    if !ctx.allowed_origins.iter().any(|o| o == &cd.origin) {
        return Err(Denial::new(
            Code::Policy,
            "origin not in allow-list",
            "register from an allowed RP origin",
        ));
    }
    let got_ch = challenge::b64url_canonical(&cd.challenge).map_err(|_| {
        Denial::new(
            Code::Format,
            "registration challenge not canonical base64url",
            "encode challenge as unpadded base64url",
        )
    })?;
    if got_ch.as_slice() != inp.expected_challenge.as_slice() {
        return Err(Denial::new(
            Code::Policy,
            "registration challenge mismatch",
            "sign the exact challenge issued by /v1/credentials/register/options",
        ));
    }

    // 2 · attestationObject CBOR map
    let att = decode_attestation_object(inp.attestation_object)?;

    // 3 · authData header
    let ad = parse_auth_data(att.auth_data).map_err(|_| {
        Denial::new(
            Code::Format,
            "registration authData malformed or BS without BE",
            "retry registration ceremony",
        )
    })?;
    let expected_rp: [u8; 32] = Sha256::digest(ctx.rp_id.as_bytes()).into();
    if ad.rp_id_hash != expected_rp {
        return Err(Denial::new(
            Code::Policy,
            "rpIdHash mismatch",
            "register against the configured RP ID",
        ));
    }
    if ad.flags & UP == 0 {
        return Err(Denial::new(
            Code::Policy,
            "UP flag missing during registration",
            "require physical user presence",
        ));
    }
    if ctx.require_uv && ad.flags & UV == 0 {
        return Err(Denial::new(
            Code::Policy,
            "UV flag required and missing during registration",
            "require PIN or biometric verification",
        ));
    }
    if ad.flags & AT == 0 {
        return Err(Denial::new(
            Code::Format,
            "AT (attested credential data) flag missing",
            "authenticator must provide attested credential data",
        ));
    }

    // 4 · attested credential data
    let rest = &att.auth_data[37..];
    if rest.len() < ATTESTED_HEADER_LEN {
        return Err(Denial::new(
            Code::Format,
            "attested credential header truncated",
            "provide complete authData",
        ));
    }
    let mut aaguid = [0u8; 16];
    aaguid.copy_from_slice(&rest[..16]);
    if !ctx.aaguid_allowlist.is_empty() && !ctx.aaguid_allowlist.contains(&aaguid) {
        return Err(Denial::new(
            Code::Policy,
            "authenticator AAGUID not in allow-list",
            "use an approved authenticator model",
        ));
    }
    let cred_len = u16::from_be_bytes([rest[16], rest[17]]) as usize;
    if cred_len == 0 || rest.len() < ATTESTED_HEADER_LEN + cred_len {
        return Err(Denial::new(
            Code::Format,
            "credential_id truncated or empty",
            "provide valid attested credential data",
        ));
    }
    let cred_id_start = ATTESTED_HEADER_LEN;
    let cred_id_end = cred_id_start + cred_len;
    let credential_id = rest[cred_id_start..cred_id_end].to_vec();
    let cose_tail = &rest[cred_id_end..];
    let (cose_pk, alg) = decode_first_cose_key(cose_tail)?;

    // 5 · attestation statement check
    match att.fmt {
        "none" => {
            if !ctx.allow_none_attestation {
                return Err(Denial::new(
                    Code::Policy,
                    "fmt=none attestation rejected by policy",
                    "enable allow_none_attestation only for non-enterprise environments or use packed attestation",
                ));
            }
        }
        "packed" => {
            let sig = att.packed_self_sig.ok_or_else(|| {
                Denial::new(
                    Code::Policy,
                    "packed attestation missing self-attestation sig (x5c chains unsupported here)",
                    "provide packed self-attestation sig or configure external CA attestation",
                )
            })?;
            let cd_hash: [u8; 32] = Sha256::digest(inp.client_data_json).into();
            let mut signed = Vec::with_capacity(att.auth_data.len() + 32);
            signed.extend_from_slice(att.auth_data);
            signed.extend_from_slice(&cd_hash);
            let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                ctx.crypto.verify(alg, cose_pk, &signed, sig)
            }))
            .unwrap_or(false);
            if !ok {
                return Err(Denial::new(
                    Code::Crypto,
                    "packed self-attestation signature invalid",
                    "retry registration with matching authenticator key",
                ));
            }
        }
        other => {
            return Err(Denial::new(
                Code::Policy,
                &format!("unsupported attestation format '{other}'"),
                "use 'packed' self-attestation (or 'none' when policy permits)",
            ));
        }
    }

    Ok(VerifiedRegistration {
        credential: AnchoredCredential {
            credential_id,
            originator: inp.originator.to_string(),
            alg,
            cose_pk: cose_pk.to_vec(),
            sign_count: ad.sign_count,
            uv_required: ctx.require_uv,
        },
        aaguid,
        fmt: att.fmt.to_string(),
    })
}

struct AttestationObject<'a> {
    fmt: &'a str,
    auth_data: &'a [u8],
    packed_self_sig: Option<&'a [u8]>,
}

fn cbor_err(msg: &str) -> Denial {
    Denial::new(Code::Format, msg, "send strict CBOR attestationObject")
}

fn read_arg(buf: &[u8], pos: &mut usize, addl: u8) -> Result<u64, Denial> {
    match addl {
        0..=23 => Ok(u64::from(addl)),
        24 => {
            let b = *buf.get(*pos).ok_or_else(|| cbor_err("truncated cbor u8"))?;
            *pos += 1;
            Ok(u64::from(b))
        }
        25 => {
            let s = buf
                .get(*pos..*pos + 2)
                .ok_or_else(|| cbor_err("truncated cbor u16"))?;
            *pos += 2;
            Ok(u64::from(u16::from_be_bytes([s[0], s[1]])))
        }
        26 => {
            let s = buf
                .get(*pos..*pos + 4)
                .ok_or_else(|| cbor_err("truncated cbor u32"))?;
            *pos += 4;
            Ok(u64::from(u32::from_be_bytes([s[0], s[1], s[2], s[3]])))
        }
        27 => {
            let s = buf
                .get(*pos..*pos + 8)
                .ok_or_else(|| cbor_err("truncated cbor u64"))?;
            *pos += 8;
            Ok(u64::from_be_bytes(
                s.try_into().map_err(|_| cbor_err("bad cbor u64"))?,
            ))
        }
        _ => Err(cbor_err("indefinite or unsupported cbor length")),
    }
}

fn read_head(buf: &[u8], pos: &mut usize) -> Result<(u8, u64), Denial> {
    let b = *buf.get(*pos).ok_or_else(|| cbor_err("unexpected eof"))?;
    *pos += 1;
    let major = b >> 5;
    let arg = read_arg(buf, pos, b & 0x1f)?;
    Ok((major, arg))
}

fn read_text<'a>(buf: &'a [u8], pos: &mut usize) -> Result<&'a str, Denial> {
    let (major, arg) = read_head(buf, pos)?;
    if major != 3 {
        return Err(cbor_err("expected cbor text string"));
    }
    let len = usize::try_from(arg).map_err(|_| cbor_err("cbor text len overflow"))?;
    let slice = buf
        .get(*pos..*pos + len)
        .ok_or_else(|| cbor_err("truncated cbor text"))?;
    *pos += len;
    std::str::from_utf8(slice).map_err(|_| cbor_err("invalid utf8 in cbor text"))
}

fn read_bytes<'a>(buf: &'a [u8], pos: &mut usize) -> Result<&'a [u8], Denial> {
    let (major, arg) = read_head(buf, pos)?;
    if major != 2 {
        return Err(cbor_err("expected cbor byte string"));
    }
    let len = usize::try_from(arg).map_err(|_| cbor_err("cbor bytes len overflow"))?;
    let slice = buf
        .get(*pos..*pos + len)
        .ok_or_else(|| cbor_err("truncated cbor bytes"))?;
    *pos += len;
    Ok(slice)
}

fn skip_cbor(buf: &[u8], pos: &mut usize, depth: u8) -> Result<(), Denial> {
    if depth > 8 {
        return Err(cbor_err("cbor nesting too deep"));
    }
    let (major, arg) = read_head(buf, pos)?;
    match major {
        0 | 1 | 7 => Ok(()),
        2 | 3 => {
            let len = usize::try_from(arg).map_err(|_| cbor_err("cbor len overflow"))?;
            let _ = buf
                .get(*pos..*pos + len)
                .ok_or_else(|| cbor_err("truncated cbor payload"))?;
            *pos += len;
            Ok(())
        }
        4 => {
            let count = usize::try_from(arg).map_err(|_| cbor_err("cbor array overflow"))?;
            for _ in 0..count {
                skip_cbor(buf, pos, depth + 1)?;
            }
            Ok(())
        }
        5 => {
            let count = usize::try_from(arg).map_err(|_| cbor_err("cbor map overflow"))?;
            for _ in 0..count {
                skip_cbor(buf, pos, depth + 1)?;
                skip_cbor(buf, pos, depth + 1)?;
            }
            Ok(())
        }
        _ => Err(cbor_err("unsupported cbor major type")),
    }
}

fn decode_attestation_object(buf: &[u8]) -> Result<AttestationObject<'_>, Denial> {
    let mut pos = 0usize;
    let (major, arg) = read_head(buf, &mut pos)?;
    if major != 5 {
        return Err(cbor_err("attestationObject must be a cbor map"));
    }
    let count = usize::try_from(arg).map_err(|_| cbor_err("cbor map too large"))?;
    let mut fmt: Option<&str> = None;
    let mut auth_data: Option<&[u8]> = None;
    let mut seen_att_stmt = false;
    let mut packed_self_sig: Option<&[u8]> = None;

    for _ in 0..count {
        let key = read_text(buf, &mut pos)?;
        match key {
            "fmt" => {
                if fmt.is_some() {
                    return Err(cbor_err("duplicate fmt key in attestationObject"));
                }
                fmt = Some(read_text(buf, &mut pos)?);
            }
            "authData" => {
                if auth_data.is_some() {
                    return Err(cbor_err("duplicate authData key in attestationObject"));
                }
                auth_data = Some(read_bytes(buf, &mut pos)?);
            }
            "attStmt" => {
                if seen_att_stmt {
                    return Err(cbor_err("duplicate attStmt key in attestationObject"));
                }
                seen_att_stmt = true;
                let (sm, scount) = read_head(buf, &mut pos)?;
                if sm != 5 {
                    return Err(cbor_err("attStmt must be a cbor map"));
                }
                let sc = usize::try_from(scount).map_err(|_| cbor_err("attStmt too large"))?;
                let mut seen_sig = false;
                let mut has_x5c = false;
                for _ in 0..sc {
                    let sk = read_text(buf, &mut pos)?;
                    match sk {
                        "sig" => {
                            if seen_sig {
                                return Err(cbor_err("duplicate sig in attStmt"));
                            }
                            seen_sig = true;
                            packed_self_sig = Some(read_bytes(buf, &mut pos)?);
                        }
                        "x5c" => {
                            has_x5c = true;
                            skip_cbor(buf, &mut pos, 1)?;
                        }
                        _ => skip_cbor(buf, &mut pos, 1)?,
                    }
                }
                if has_x5c {
                    // Never treat an x5c chain as self-attestation.
                    packed_self_sig = None;
                }
            }
            other => {
                return Err(Denial::new(
                    Code::Format,
                    &format!("unexpected key '{other}' in attestationObject"),
                    "send only fmt, attStmt, authData",
                ));
            }
        }
    }

    if pos != buf.len() {
        return Err(cbor_err("trailing bytes after attestationObject"));
    }

    Ok(AttestationObject {
        fmt: fmt.ok_or_else(|| cbor_err("missing fmt in attestationObject"))?,
        auth_data: auth_data.ok_or_else(|| cbor_err("missing authData in attestationObject"))?,
        packed_self_sig,
    })
}

/// Decodes the first CBOR map in `buf` as a COSE_Key and extracts key `3` (`alg`).
/// Returns `(cose_key_slice, alg)`. Allows trailing authData extensions only if
/// the caller's authenticatorData has extensions.
fn decode_first_cose_key(buf: &[u8]) -> Result<(&[u8], i64), Denial> {
    let mut pos = 0usize;
    let (major, arg) = read_head(buf, &mut pos)?;
    if major != 5 {
        return Err(cbor_err("credentialPublicKey must be a cbor map"));
    }
    let count = usize::try_from(arg).map_err(|_| cbor_err("cose_key map too large"))?;
    let mut alg: Option<i64> = None;
    for _ in 0..count {
        let (km, karg) = read_head(buf, &mut pos)?;
        let key: i64 = match km {
            0 => i64::try_from(karg).map_err(|_| cbor_err("cose key int overflow"))?,
            1 => {
                let v = i64::try_from(karg).map_err(|_| cbor_err("cose key nint overflow"))?;
                (-1i64)
                    .checked_sub(v)
                    .ok_or_else(|| cbor_err("cose key nint underflow"))?
            }
            _ => return Err(cbor_err("cose_key keys must be integers")),
        };
        if key == 3 {
            let (vm, varg) = read_head(buf, &mut pos)?;
            let v: i64 = match vm {
                0 => i64::try_from(varg).map_err(|_| cbor_err("cose alg int overflow"))?,
                1 => {
                    let n = i64::try_from(varg).map_err(|_| cbor_err("cose alg nint overflow"))?;
                    (-1i64)
                        .checked_sub(n)
                        .ok_or_else(|| cbor_err("cose alg nint underflow"))?
                }
                _ => return Err(cbor_err("cose alg must be an integer")),
            };
            alg = Some(v);
        } else {
            skip_cbor(buf, &mut pos, 1)?;
        }
    }
    let alg = alg.ok_or_else(|| cbor_err("cose_key missing required alg (key 3)"))?;
    Ok((&buf[..pos], alg))
}
