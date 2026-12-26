//! Leader election and monotonic fencing epoch state machine.
//!
//! Ensures at most one active writer can append to RFC 9162 receipt chains at
//! any point in time.

use std::sync::{Arc, RwLock};

use crate::ha::{HaError, HaRole, HaStatus};

/// Shared handle updated by the leader-election loop and read by `/readyz`.
pub type SharedHaStatus = Arc<RwLock<HaStatus>>;

/// Abstract fencing-epoch arbiter used for both in-memory failover tests and
/// the PostgreSQL advisory-lock implementation.
pub trait FencingArbiter: Send + Sync {
    /// Attempts to acquire leadership for `holder_id`, returning the new
    /// strictly increasing `fencing_epoch` if acquired.
    fn try_acquire(&self, holder_id: &str) -> Result<Option<i64>, HaError>;

    /// Releases leadership if held by `holder_id`.
    fn release(&self, holder_id: &str) -> Result<(), HaError>;

    /// Checks whether `epoch` is still the current active fencing epoch.
    fn verify_epoch(&self, epoch: i64) -> Result<(), HaError>;
}

struct LeaseSlot {
    holder: Option<String>,
    epoch: i64,
}

/// Deterministic in-memory leader elector for unit tests and simulations.
pub struct InMemoryFencingArbiter {
    slot: RwLock<LeaseSlot>,
}

impl Default for InMemoryFencingArbiter {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryFencingArbiter {
    #[must_use]
    pub fn new() -> Self {
        Self {
            slot: RwLock::new(LeaseSlot {
                holder: None,
                epoch: 0,
            }),
        }
    }

    #[must_use]
    pub fn current_epoch(&self) -> i64 {
        self.slot.read().map(|g| g.epoch).unwrap_or(0)
    }

    #[must_use]
    pub fn current_holder(&self) -> Option<String> {
        self.slot.read().ok().and_then(|g| g.holder.clone())
    }
}

impl FencingArbiter for InMemoryFencingArbiter {
    fn try_acquire(&self, holder_id: &str) -> Result<Option<i64>, HaError> {
        let mut guard = self
            .slot
            .write()
            .map_err(|_| HaError::Backend("lease mutex poisoned".to_owned()))?;
        match guard.holder.as_deref() {
            None => {
                guard.epoch += 1;
                guard.holder = Some(holder_id.to_owned());
                Ok(Some(guard.epoch))
            }
            Some(existing) if existing == holder_id => Ok(Some(guard.epoch)),
            Some(_) => Ok(None),
        }
    }

    fn release(&self, holder_id: &str) -> Result<(), HaError> {
        let mut guard = self
            .slot
            .write()
            .map_err(|_| HaError::Backend("lease mutex poisoned".to_owned()))?;
        if guard.holder.as_deref() == Some(holder_id) {
            guard.holder = None;
        }
        Ok(())
    }

    fn verify_epoch(&self, epoch: i64) -> Result<(), HaError> {
        let guard = self
            .slot
            .read()
            .map_err(|_| HaError::Backend("lease mutex poisoned".to_owned()))?;
        if guard.holder.is_some() && guard.epoch == epoch {
            Ok(())
        } else {
            Err(HaError::Fenced { attempted: epoch })
        }
    }
}

/// Applies an acquired epoch or standby transition into [`SharedHaStatus`].
pub fn update_status(status: &SharedHaStatus, role: HaRole, epoch: i64, error: Option<String>) {
    if let Ok(mut guard) = status.write() {
        guard.role = role;
        if epoch > guard.fencing_epoch {
            guard.fencing_epoch = epoch;
        }
        guard.last_error = error;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failover_bumps_epoch_and_fences_stale_writer() {
        let arbiter = InMemoryFencingArbiter::new();

        // Node A acquires epoch 1; Node B sees standby.
        let epoch_a = arbiter.try_acquire("node-a").unwrap().expect("node-a wins");
        assert_eq!(epoch_a, 1);
        assert_eq!(arbiter.try_acquire("node-b").unwrap(), None);
        assert!(arbiter.verify_epoch(epoch_a).is_ok());

        // Node A fails/releases; Node B promotes to epoch 2.
        arbiter.release("node-a").unwrap();
        let epoch_b = arbiter
            .try_acquire("node-b")
            .unwrap()
            .expect("node-b promotes");
        assert_eq!(epoch_b, 2);

        // Stale writer (Node A with epoch 1) is fenced!
        assert!(matches!(
            arbiter.verify_epoch(epoch_a),
            Err(HaError::Fenced { attempted: 1 })
        ));
        assert!(arbiter.verify_epoch(epoch_b).is_ok());
    }
}
