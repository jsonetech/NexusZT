#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum KillLevel {
    Operational = 0,
    Throttled = 1,
    PassThrough = 2,
    Quarantined = 3,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedOverride {
    pub actor: String,
    pub reason: String,
    pub signature: Vec<u8>,
}

/// Pure monotonic kill-switch state machine.
/// Invariant: level(t+1) >= level(t) unless a valid signed override is presented.
/// Invariant: level > Operational => never Allow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillSwitch {
    level: KillLevel,
}

impl Default for KillSwitch {
    fn default() -> Self {
        Self {
            level: KillLevel::Operational,
        }
    }
}

impl KillSwitch {
    pub fn level(&self) -> KillLevel {
        self.level
    }

    pub fn permits_allow(&self) -> bool {
        self.level == KillLevel::Operational
    }

    /// Monotonic escalation: never lowers the level.
    pub fn escalate(&mut self, target: KillLevel) -> KillLevel {
        if target > self.level {
            self.level = target;
        }
        self.level
    }

    /// De-escalation requires a non-empty signed override.
    pub fn deescalate(&mut self, target: KillLevel, ov: &SignedOverride) -> Result<KillLevel, &'static str> {
        if ov.signature.is_empty() || ov.reason.is_empty() {
            return Err("invalid signed override");
        }
        self.level = target;
        Ok(self.level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monotonic_and_fail_closed() {
        let mut ks = KillSwitch::default();
        assert!(ks.permits_allow());
        ks.escalate(KillLevel::PassThrough);
        assert!(!ks.permits_allow());
        // Cannot lower via escalate
        ks.escalate(KillLevel::Throttled);
        assert_eq!(ks.level(), KillLevel::PassThrough);
    }
}
