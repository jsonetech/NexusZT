#![forbid(unsafe_code)]

use alloc::{string::String, vec::Vec};
use ed25519_dalek::{Signature as EdSignature, VerifyingKey};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum KillLevel {
    Operational = 0,
    Throttled = 1,
    PassThrough = 2,
    Quarantined = 3,
}

/// Domain separation prefix for de-escalation override signatures.
pub const OVERRIDE_DOMAIN: &[u8] = b"nexus-assurance/kill-override/v1\0";

/// Ed25519 public key bytes identifying the authorized signer.
pub type SignerId = [u8; 32];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedOverride {
    /// Human-readable, informational label. Not part of the signed payload;
    /// authority is established exclusively by `signer_id`.
    pub actor: String,
    pub reason: String,
    pub signature: Vec<u8>,
    pub signer_id: SignerId,
}

impl SignedOverride {
    /// Canonical, domain-separated bytes signed for a specific transition.
    ///
    /// Encoding: domain || current (u8) || target (u8) || reason length (u32 LE)
    /// || reason bytes || signer_id (32 bytes). All fields are fixed-width or
    /// explicitly length-prefixed, so the encoding is deterministic and has no
    /// ambiguous concatenations. `actor` is intentionally excluded: it is a
    /// display label, not an authority claim.
    pub fn canonical_message(&self, current: KillLevel, target: KillLevel) -> Vec<u8> {
        let mut message = Vec::with_capacity(
            OVERRIDE_DOMAIN.len() + 2 + 4 + self.reason.len() + self.signer_id.len(),
        );
        message.extend_from_slice(OVERRIDE_DOMAIN);
        message.push(current as u8);
        message.push(target as u8);
        message.extend_from_slice(&(self.reason.len() as u32).to_le_bytes());
        message.extend_from_slice(self.reason.as_bytes());
        message.extend_from_slice(&self.signer_id);
        message
    }

    /// Verify the Ed25519 signature with `verify_strict` over the canonical
    /// bytes for `current -> target`. Never accepts an empty, malformed,
    /// unsigned or wrong-key override.
    pub fn validate(&self, current: KillLevel, target: KillLevel) -> Result<(), &'static str> {
        if self.reason.is_empty() || self.signature.is_empty() {
            return Err("invalid signed override");
        }

        let signature_bytes: [u8; 64] = self
            .signature
            .as_slice()
            .try_into()
            .map_err(|_| "malformed override signature")?;
        let verifying_key =
            VerifyingKey::from_bytes(&self.signer_id).map_err(|_| "invalid override signer key")?;
        let signature = EdSignature::from_bytes(&signature_bytes);
        verifying_key
            .verify_strict(&self.canonical_message(current, target), &signature)
            .map_err(|_| "override signature verification failed")
    }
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

    /// De-escalation requires a validly signed override for a strictly lower
    /// target. Escalation or equal-level changes are rejected here; use
    /// [`KillSwitch::escalate`] for monotonic escalation.
    pub fn deescalate(
        &mut self,
        target: KillLevel,
        ov: &SignedOverride,
    ) -> Result<KillLevel, &'static str> {
        if target >= self.level {
            return Err("override target must be strictly lower than current level");
        }
        ov.validate(self.level, target)?;
        self.level = target;
        Ok(self.level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use ed25519_dalek::{Signature as EdSignature, Signer as _, SigningKey, VerifyingKey};

    /// Build an override signed by a fresh Ed25519 key over the canonical bytes
    /// for the given `(current, target)` transition.
    fn signed_override(
        seed: u8,
        current: KillLevel,
        target: KillLevel,
        reason: &str,
    ) -> SignedOverride {
        let signing_key = SigningKey::from_bytes(&[seed; 32]);
        let signer_id = signing_key.verifying_key().to_bytes();
        let mut override_value = SignedOverride {
            actor: String::from("operator"),
            reason: String::from(reason),
            signature: Vec::new(),
            signer_id,
        };
        let message = override_value.canonical_message(current, target);
        override_value.signature = signing_key.sign(&message).to_bytes().to_vec();
        override_value
    }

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

    #[test]
    fn valid_signed_override_deescalates_and_can_restore_allow() {
        let mut ks = KillSwitch::default();
        ks.escalate(KillLevel::Quarantined);
        let override_value = signed_override(
            7,
            KillLevel::Quarantined,
            KillLevel::Throttled,
            "incident resolved",
        );

        assert_eq!(
            ks.deescalate(KillLevel::Throttled, &override_value),
            Ok(KillLevel::Throttled)
        );
        assert!(!ks.permits_allow());

        let restore = signed_override(
            7,
            KillLevel::Throttled,
            KillLevel::Operational,
            "verified clean",
        );
        assert_eq!(
            ks.deescalate(KillLevel::Operational, &restore),
            Ok(KillLevel::Operational)
        );
        assert!(ks.permits_allow());
    }

    #[test]
    fn forged_signature_is_rejected() {
        let mut ks = KillSwitch::default();
        ks.escalate(KillLevel::Quarantined);
        let mut override_value = signed_override(
            7,
            KillLevel::Quarantined,
            KillLevel::Throttled,
            "incident resolved",
        );
        // Flip one byte of an otherwise well-formed 64-byte Ed25519 signature.
        override_value.signature[0] ^= 0x01;

        assert!(ks
            .deescalate(KillLevel::Throttled, &override_value)
            .is_err());
        assert_eq!(ks.level(), KillLevel::Quarantined);
    }

    #[test]
    fn wrong_signer_key_is_rejected() {
        let mut ks = KillSwitch::default();
        ks.escalate(KillLevel::Quarantined);
        let mut override_value = signed_override(
            7,
            KillLevel::Quarantined,
            KillLevel::Throttled,
            "incident resolved",
        );
        let other_key = SigningKey::from_bytes(&[99; 32]);
        override_value.signer_id = other_key.verifying_key().to_bytes();

        assert!(ks
            .deescalate(KillLevel::Throttled, &override_value)
            .is_err());
        assert_eq!(ks.level(), KillLevel::Quarantined);
    }

    #[test]
    fn empty_and_malformed_signatures_are_rejected() {
        let mut ks = KillSwitch::default();
        ks.escalate(KillLevel::Quarantined);
        let mut override_value = signed_override(
            7,
            KillLevel::Quarantined,
            KillLevel::Throttled,
            "incident resolved",
        );

        override_value.signature = Vec::new();
        assert!(ks
            .deescalate(KillLevel::Throttled, &override_value)
            .is_err());

        override_value.signature = vec![0u8; 10];
        assert!(ks
            .deescalate(KillLevel::Throttled, &override_value)
            .is_err());
        assert_eq!(ks.level(), KillLevel::Quarantined);
    }

    #[test]
    fn signature_is_bound_to_transition_and_reason() {
        let mut ks = KillSwitch::default();
        ks.escalate(KillLevel::Quarantined);
        let override_value = signed_override(
            7,
            KillLevel::Quarantined,
            KillLevel::Throttled,
            "incident resolved",
        );

        // Same signature but a different target must not de-escalate.
        assert!(ks
            .deescalate(KillLevel::PassThrough, &override_value)
            .is_err());
        // Same signature but a different reason must not de-escalate.
        let mut tampered = override_value.clone();
        tampered.reason = String::from("totally different reason");
        assert!(ks.deescalate(KillLevel::Throttled, &tampered).is_err());
        assert_eq!(ks.level(), KillLevel::Quarantined);
    }

    #[test]
    fn empty_reason_is_rejected() {
        let mut ks = KillSwitch::default();
        ks.escalate(KillLevel::Quarantined);
        let override_value = signed_override(7, KillLevel::Quarantined, KillLevel::Throttled, "");
        assert!(ks
            .deescalate(KillLevel::Throttled, &override_value)
            .is_err());
        assert_eq!(ks.level(), KillLevel::Quarantined);
    }

    #[test]
    fn target_must_be_strictly_lower_than_current() {
        let mut ks = KillSwitch::default();
        ks.escalate(KillLevel::PassThrough);

        let same_level = signed_override(
            7,
            KillLevel::PassThrough,
            KillLevel::PassThrough,
            "no change",
        );
        assert!(ks.deescalate(KillLevel::PassThrough, &same_level).is_err());

        let escalation = signed_override(
            7,
            KillLevel::PassThrough,
            KillLevel::Quarantined,
            "higher level",
        );
        assert!(ks.deescalate(KillLevel::Quarantined, &escalation).is_err());
        assert_eq!(ks.level(), KillLevel::PassThrough);
    }

    #[test]
    fn canonical_message_is_domain_separated_and_deterministic() {
        let override_value = signed_override(
            7,
            KillLevel::Quarantined,
            KillLevel::Throttled,
            "incident resolved",
        );
        let first = override_value.canonical_message(KillLevel::Quarantined, KillLevel::Throttled);
        let second = override_value.canonical_message(KillLevel::Quarantined, KillLevel::Throttled);
        assert_eq!(first, second);
        assert!(first.starts_with(b"nexus-assurance/kill-override/v1\0"));
        // verify_strict accepts the very signature produced over these bytes.
        let key = VerifyingKey::from_bytes(&override_value.signer_id).unwrap();
        let signature = EdSignature::from_bytes(
            override_value
                .signature
                .as_slice()
                .try_into()
                .expect("64-byte signature"),
        );
        assert!(key.verify_strict(&first, &signature).is_ok());
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;
    use alloc::{string::String, vec::Vec};

    fn any_kill_level() -> KillLevel {
        let level: u8 = kani::any();
        kani::assume(level <= KillLevel::Quarantined as u8);
        match level {
            0 => KillLevel::Operational,
            1 => KillLevel::Throttled,
            2 => KillLevel::PassThrough,
            3 => KillLevel::Quarantined,
            _ => unreachable!(),
        }
    }

    #[kani::proof]
    #[kani::unwind(5)]
    fn monotonic_without_valid_override_and_allow_only_operational() {
        let mut switch = KillSwitch {
            level: any_kill_level(),
        };
        let unsigned_override = SignedOverride {
            actor: String::new(),
            reason: String::new(),
            signature: Vec::new(),
            signer_id: kani::any(),
        };
        let targets = [
            any_kill_level(),
            any_kill_level(),
            any_kill_level(),
            any_kill_level(),
        ];

        for target in targets {
            let before_escalation = switch.level();
            switch.escalate(target);
            kani::assert(
                switch.level() >= before_escalation,
                "escalation must never decrease the kill level",
            );
            kani::assert(
                switch.permits_allow() == (switch.level() == KillLevel::Operational),
                "only the operational level permits allow",
            );

            let before_rejected_deescalation = switch.level();
            let result = switch.deescalate(target, &unsigned_override);
            kani::assert(result.is_err(), "an unsigned override must be rejected");
            kani::assert(
                switch.level() == before_rejected_deescalation,
                "a rejected override must not change the kill level",
            );
            kani::assert(
                switch.level() >= before_escalation,
                "a transition without a valid override must remain monotonic",
            );
            kani::assert(
                switch.permits_allow() == (switch.level() == KillLevel::Operational),
                "only the operational level permits allow after de-escalation",
            );
        }
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use alloc::{string::String, vec::Vec};
    use proptest::prelude::*;

    fn kill_level() -> impl Strategy<Value = KillLevel> {
        (0..=3u8).prop_map(|level| match level {
            0 => KillLevel::Operational,
            1 => KillLevel::Throttled,
            2 => KillLevel::PassThrough,
            3 => KillLevel::Quarantined,
            _ => unreachable!(),
        })
    }

    proptest! {
        #[test]
        fn escalation_and_unsigned_override_preserve_monotonicity(
            initial in kill_level(),
            targets in prop::collection::vec(kill_level(), 1..16),
        ) {
            let mut switch = KillSwitch { level: initial };
            let unsigned_override = SignedOverride {
                actor: String::new(),
                reason: String::new(),
                signature: Vec::new(),
                signer_id: [0; 32],
            };

            for target in targets {
                let before_escalation = switch.level();
                switch.escalate(target);
                prop_assert!(switch.level() >= before_escalation);
                prop_assert_eq!(
                    switch.permits_allow(),
                    switch.level() == KillLevel::Operational
                );

                let before_rejected_deescalation = switch.level();
                prop_assert!(switch.deescalate(target, &unsigned_override).is_err());
                prop_assert_eq!(switch.level(), before_rejected_deescalation);
                prop_assert!(switch.level() >= before_escalation);
                prop_assert_eq!(
                    switch.permits_allow(),
                    switch.level() == KillLevel::Operational
                );
            }
        }
    }
}
