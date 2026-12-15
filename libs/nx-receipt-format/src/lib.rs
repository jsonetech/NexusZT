#![forbid(unsafe_code)]

pub mod canonical;

use serde::{Deserialize, Serialize};

/// Supported receipt schema versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReceiptVersion {
    #[serde(rename = "1.1")]
    V1_1,
    #[serde(rename = "1.2")]
    V1_2,
}

/// Receipt kind. Additive variants do not alter canonical bytes of existing kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReceiptKind {
    Decision,
    Observation,
    AuditGap,
    Posture,
    SessionEnd,
}

/// Optional reference to a posture receipt, omitted when None.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostureRef {
    pub seq: u64,
    pub hash: String,
}

/// Optional reference to a predecessor chain after respawn/rollback, omitted when None.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PredecessorRef {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    #[serde(rename = "lastSeq")]
    pub last_seq: u64,
    #[serde(rename = "terminalHash")]
    pub terminal_hash: String,
}

/// Fine-grained mechanism evidence attached to a posture receipt.
///
/// Every field is optional and omitted when absent so adding a new probe never
/// changes the canonical bytes of a receipt that does not carry that evidence.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeEvidence {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landlock_abi: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub appcontainer: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kvm: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tpm2: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub se: Option<bool>,
}

/// Payload for `ReceiptKind::Posture`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosturePayload {
    pub e_tier: u8,
    pub i_tier: u8,
    pub a_tier: u8,
    pub k_tier: u8,
    pub platform: String,
    pub degraded: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_is_nested: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probe_evidence: Option<ProbeEvidence>,
    /// Version of the emitting agent, pinned by the production receipt path.
    ///
    /// Omitted when absent so the canonical bytes of frozen vectors are unchanged.
    #[serde(rename = "agentVersion", skip_serializing_if = "Option::is_none")]
    pub agent_version: Option<String>,
}

/// Payload for `ReceiptKind::SessionEnd` (close record).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionEndPayload {
    pub record_count: u64,
    pub session_hash: String,
    pub duration_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_payload() -> PosturePayload {
        PosturePayload {
            e_tier: 1,
            i_tier: 0,
            a_tier: 1,
            k_tier: 1,
            platform: "windows-x86_64".to_owned(),
            degraded: true,
            host_is_nested: None,
            probe_evidence: None,
            agent_version: None,
        }
    }

    #[test]
    fn posture_payload_omits_absent_optional_fields() {
        let json = serde_json::to_value(base_payload()).unwrap();
        assert!(json.get("probe_evidence").is_none());
        assert!(json.get("host_is_nested").is_none());
        assert!(json.get("agentVersion").is_none());
        assert_eq!(json["e_tier"], 1);
    }

    #[test]
    fn posture_payload_carries_agent_version_when_present() {
        let mut payload = base_payload();
        payload.agent_version = Some("nexus-sentinel/0.1.0".to_owned());
        let json = serde_json::to_value(payload).unwrap();
        assert_eq!(json["agentVersion"], "nexus-sentinel/0.1.0");
    }

    #[test]
    fn posture_payload_carries_probe_evidence_when_present() {
        let mut payload = base_payload();
        payload.probe_evidence = Some(ProbeEvidence {
            appcontainer: Some(false),
            tpm2: Some(true),
            ..ProbeEvidence::default()
        });
        let json = serde_json::to_value(payload).unwrap();
        assert_eq!(json["probe_evidence"]["appcontainer"], false);
        assert_eq!(json["probe_evidence"]["tpm2"], true);
        assert!(json["probe_evidence"].get("kvm").is_none());
    }
}
