// SPDX-License-Identifier: Apache-2.0

//! Clean-room wire protocol envelopes for NexusZT ARTEX (Option A).
//!
//! Strictly rejects unknown fields and oversized frames fail-closed.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

pub const WIRE_SCHEMA_V1: &str = "nexus.artex.wire.v1";
pub const MAX_FRAME_BYTES: usize = 1024 * 1024;

#[derive(Debug, Error)]
pub enum WireError {
    #[error("frame exceeds limit: {len} > {max}")]
    FrameTooLarge { len: usize, max: usize },
    #[error("unsupported schema: {0}")]
    UnsupportedSchema(String),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireEnvelope {
    pub schema: String,
    pub request_id: Uuid,
    pub task_id: Uuid,
    pub kind: String,
    pub payload: serde_json::Value,
}

impl WireEnvelope {
    pub fn encode(&self) -> Result<Vec<u8>, WireError> {
        if self.schema != WIRE_SCHEMA_V1 {
            return Err(WireError::UnsupportedSchema(self.schema.clone()));
        }
        let bytes = serde_json::to_vec(self)?;
        if bytes.len() > MAX_FRAME_BYTES {
            return Err(WireError::FrameTooLarge {
                len: bytes.len(),
                max: MAX_FRAME_BYTES,
            });
        }
        Ok(bytes)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        if bytes.len() > MAX_FRAME_BYTES {
            return Err(WireError::FrameTooLarge {
                len: bytes.len(),
                max: MAX_FRAME_BYTES,
            });
        }
        let env: Self = serde_json::from_slice(bytes)?;
        if env.schema != WIRE_SCHEMA_V1 {
            return Err(WireError::UnsupportedSchema(env.schema));
        }
        Ok(env)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_envelope_roundtrips_and_rejects_unknown_fields() {
        let env = WireEnvelope {
            schema: WIRE_SCHEMA_V1.into(),
            request_id: Uuid::new_v4(),
            task_id: Uuid::new_v4(),
            kind: "intent.dispatch".into(),
            payload: serde_json::json!({"target": "example.com"}),
        };
        let bytes = env.encode().unwrap();
        assert_eq!(WireEnvelope::decode(&bytes).unwrap(), env);

        let extra = br#"{"schema":"nexus.artex.wire.v1","request_id":"00000000-0000-0000-0000-000000000001","task_id":"00000000-0000-0000-0000-000000000002","kind":"x","payload":{},"evil":true}"#;
        assert!(WireEnvelope::decode(extra).is_err());
    }
}
