//! Framed local IPC wire protocol for the K2 isolated signer service.
//!
//! Uses a strict 4-byte big-endian length prefix capped at `max_message_size`
//! before allocating buffers, followed by strict `deny_unknown_fields` JSON.
//! Never exposes any key-read operation.

use std::io::{self, Read, Write};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use nx_assurance::spi::KeyId;
use serde::{Deserialize, Serialize};

use crate::backend::decode_hex;
use crate::{IpcChannel, PeerPrincipal, SignerService};

/// Framed signing request sent by an allowed local peer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IpcSignRequest {
    pub request_id: String,
    pub key_id_hex: String,
    pub message_b64: String,
}

/// Framed signing response returned by [`SignerService`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IpcSignResponse {
    pub request_id: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub algorithm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature_b64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl IpcSignResponse {
    fn err(request_id: impl Into<String>, msg: impl Into<String>) -> Self {
        Self {
            request_id: request_id.into(),
            ok: false,
            algorithm: None,
            signature_b64: None,
            error: Some(msg.into()),
        }
    }
}

/// Writes one length-prefixed frame (`u32 BE len || payload`).
pub fn write_frame<W: Write>(writer: &mut W, payload: &[u8], max_len: usize) -> io::Result<()> {
    if payload.len() > max_len || payload.len() > u32::MAX as usize {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "IPC frame exceeds max_message_size",
        ));
    }
    let len = payload.len() as u32;
    writer.write_all(&len.to_be_bytes())?;
    writer.write_all(payload)?;
    writer.flush()
}

/// Reads one length-prefixed frame, enforcing `max_len` strictly before allocation.
pub fn read_frame<R: Read>(reader: &mut R, max_len: usize) -> io::Result<Vec<u8>> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf)?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len == 0 || len > max_len {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid IPC frame length {len} (max {max_len})"),
        ));
    }
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    Ok(buf)
}

/// Processes one IPC request payload enforcing size cap, rate limit, ACL,
/// principal separation (A4), and constant-time `key_id` comparison.
pub fn dispatch_ipc_frame(
    service: &SignerService,
    channel: &mut IpcChannel,
    peer: &PeerPrincipal,
    payload: &[u8],
) -> IpcSignResponse {
    if payload.len() > channel.max_message_size() {
        return IpcSignResponse::err("", "frame exceeds max_message_size");
    }
    if !channel.rate_ok(&peer.id) {
        return IpcSignResponse::err("", "rate limit exceeded for peer");
    }
    let req: IpcSignRequest = match serde_json::from_slice(payload) {
        Ok(r) => r,
        Err(_) => return IpcSignResponse::err("", "malformed IPC sign request"),
    };
    let kid_bytes = match decode_hex(req.key_id_hex.trim()) {
        Ok(b) if b.len() == 8 => b,
        _ => return IpcSignResponse::err(req.request_id, "key_id_hex must be 16 hex chars"),
    };
    let mut kid = [0u8; 8];
    kid.copy_from_slice(&kid_bytes);
    let msg = match BASE64.decode(req.message_b64.trim()) {
        Ok(m) => m,
        Err(_) => return IpcSignResponse::err(req.request_id, "invalid base64 message"),
    };
    match service.sign_for_peer(peer, &KeyId(kid), &msg) {
        Ok(sig) => IpcSignResponse {
            request_id: req.request_id,
            ok: true,
            algorithm: Some(service.algorithm().to_owned()),
            signature_b64: Some(BASE64.encode(&sig.0)),
            error: None,
        },
        Err(err) => IpcSignResponse::err(req.request_id, err.to_string()),
    }
}

/// Binds a Unix domain socket with owner-only `0o600` permissions.
#[cfg(unix)]
pub fn bind_unix_socket(path: &std::path::Path) -> io::Result<std::os::unix::net::UnixListener> {
    use std::os::unix::fs::PermissionsExt;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    let listener = std::os::unix::net::UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}
