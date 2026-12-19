// SPDX-License-Identifier: Apache-2.0
//! Raw-layer ACP Proxy (`agent-client-protocol` v5) backed by `nexus-acp` SPI ports.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use agent_client_protocol::util::MatchDispatchFrom;
use agent_client_protocol::{
    is_cancel_request_notification, Agent, Client, Conductor, ConnectionTo, Dispatch,
    HandleDispatchFrom, Handled, Proxy, Stdio, UntypedMessage,
};
use nexus_acp::{
    build_posture, build_session_end, build_v1_1, build_v1_2, canonical, decide_elicitation,
    decide_with_context, ed25519_kat, guard_links, sha256_hex, sign_with_spi,
    validate_restore_predecessors, BudgetView, Clock, CompleteOnce, DecidedBy, Decision,
    DecisionContext, DecisionRef, EpochGuard, Policy, PolicySource, PostureBuildInput,
    PostureWithAgentVersion, PredecessorRef, ReceiptBuildInput, ReceiptError, ReceiptKind,
    ReceiptSigner, ReceiptSink, ReceiptV12BuildInput, Scope, SessionEndBuildInput, SignedReceipt,
    TurnCounterStore, GENESIS_PREV_HASH,
};
use serde_json::{json, Value};

/// ACP method name for tool permission requests.
pub const METHOD_REQUEST_PERMISSION: &str = "session/request_permission";
/// ACP method name for elicitation requests.
pub const METHOD_ELICITATION_CREATE: &str = "elicitation/create";

/// Returns `true` for unpermissioned filesystem or terminal operations that should
/// still emit an audit observation receipt (`O1.observed_operation`).
#[must_use]
pub fn is_observed_operation_method(method: &str) -> bool {
    method.starts_with("fs/") || method.starts_with("terminal/")
}

/// Static [`PolicySource`] holding an immutable [`Policy`] snapshot and its canonical hash.
#[derive(Debug, Clone)]
pub struct StaticPolicySource {
    policy: Arc<Policy>,
    policy_hash: String,
}

impl StaticPolicySource {
    /// Wraps `policy` and precomputes its canonical SHA-256 hash.
    #[must_use]
    pub fn new(policy: Policy) -> Self {
        let policy_val = serde_json::to_value(&policy).unwrap_or_default();
        let policy_hash = sha256_hex(&canonical(&policy_val));
        Self {
            policy: Arc::new(policy),
            policy_hash,
        }
    }
}

impl PolicySource for StaticPolicySource {
    fn snapshot(&self) -> Option<(Arc<Policy>, String)> {
        Some((Arc::clone(&self.policy), self.policy_hash.clone()))
    }
}

#[derive(Debug, Default)]
struct ChainState {
    seq: u64,
    prev_hash: String,
}

/// Production input for [`PolicyGate::emit_posture_receipt`].
///
/// `agent_version` is mandatory: the struct cannot be built without it, and the
/// emitter additionally rejects an empty value with [`PostureEmitError`].
#[derive(Debug, Clone, Copy)]
pub struct PostureReceiptInput<'a> {
    /// Session id whose chain receives the posture receipt.
    pub session_id: &'a str,
    /// Verified enforcement tier (`0..=3`).
    pub e_tier: u8,
    /// Verified isolation tier (`0..=3`).
    pub i_tier: u8,
    /// Verified attestation tier (`0..=3`).
    pub a_tier: u8,
    /// Verified key-custody tier (`0..=3`).
    pub k_tier: u8,
    /// Platform identifier the probe ran on.
    pub platform: &'a str,
    /// `true` when declared posture was degraded to match the probe.
    pub degraded: bool,
    /// Present when the host is nested; omitted when unknown.
    pub host_is_nested: Option<bool>,
    /// Optional fine-grained mechanism evidence.
    pub probe_evidence: Option<&'a Value>,
    /// Non-empty version of the emitting agent, pinned into the signed receipt.
    pub agent_version: &'a str,
}

/// Production input for [`PolicyGate::emit_session_end_receipt`].
///
/// `anchor` is resolved externally via `anchor_with_failover` (`Some(root)` when
/// a TSA provider succeeded = `AnchorStatus::Anchored`, `None` when all providers
/// failed = `AnchorStatus::Pending`). The proxy never fabricates an unsigned
/// local-clock anchor.
#[derive(Debug, Clone, Copy)]
pub struct SessionEndReceiptInput<'a> {
    /// Session id whose chain receives the close receipt.
    pub session_id: &'a str,
    /// Number of records in the session queue at close time.
    pub record_count: u64,
    /// Canonical SHA-256 hex over the session queue.
    pub session_hash: &'a str,
    /// Session lifetime in milliseconds.
    pub duration_ms: u64,
    /// TSA-anchored root hash, or `None` when all anchor providers failed.
    pub anchor: Option<&'a str>,
}

/// Failure modes of the production posture emitter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostureEmitError {
    /// The mandatory agent version was empty or whitespace-only.
    EmptyAgentVersion,
    /// Receipt signing failed.
    SignFailed,
    /// Durable sink append failed.
    SinkFailed,
    /// The session already has a close record: emitting another receipt for it
    /// would truncate/replay a closed queue, so it is rejected fail-closed.
    SessionClosed,
}

impl std::fmt::Display for PostureEmitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyAgentVersion => write!(f, "agent version is required for posture receipts"),
            Self::SignFailed => write!(f, "posture receipt could not be signed"),
            Self::SinkFailed => write!(f, "posture receipt could not be persisted"),
            Self::SessionClosed => {
                write!(f, "posture receipt rejected: session already closed")
            }
        }
    }
}

impl std::error::Error for PostureEmitError {}

/// Failure modes of the production session-close emitter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionEndEmitError {
    /// Receipt signing failed.
    SignFailed,
    /// Durable sink append failed.
    SinkFailed,
    /// A close record already exists for this session: truncate/replay is
    /// rejected fail-closed.
    SessionAlreadyClosed,
}

impl std::fmt::Display for SessionEndEmitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SignFailed => write!(f, "session end receipt could not be signed"),
            Self::SinkFailed => write!(f, "session end receipt could not be persisted"),
            Self::SessionAlreadyClosed => {
                write!(
                    f,
                    "session already has a close record; truncate/replay rejected"
                )
            }
        }
    }
}

impl std::error::Error for SessionEndEmitError {}

#[derive(Debug, Clone)]
struct ApprovedDecision {
    seq: u64,
    request_hash: String,
    target_path: Option<String>,
}

/// Error returned when [`PolicyGate::try_new`] fails startup self-tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateInitError {
    /// Boot Ed25519 Known-Answer Test (RFC 8032) failed.
    KatFailed,
}

impl std::fmt::Display for GateInitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::KatFailed => write!(f, "Ed25519 boot KAT self-test failed"),
        }
    }
}

impl std::error::Error for GateInitError {}

/// Stateful ACP policy gate handler implementing [`HandleDispatchFrom<Conductor>`].
pub struct PolicyGate<B, C, P, S, K> {
    tenant: String,
    budget_view: Arc<B>,
    clock: Arc<C>,
    policy_source: Arc<P>,
    signer: Arc<S>,
    sink: Arc<K>,
    counters: Arc<TurnCounterStore>,
    turn_epoch: Arc<EpochGuard>,
    turn_cancelled: Arc<AtomicBool>,
    pass_through_only: Arc<AtomicBool>,
    breaker_open: Arc<AtomicBool>,
    turn_id: Arc<Mutex<u64>>,
    chains: Arc<Mutex<BTreeMap<String, ChainState>>>,
    /// Serializes "read the chain position, sign, append to the sink, advance the chain".
    emit_lock: Arc<Mutex<()>>,
    seen_replays: Arc<Mutex<HashSet<String>>>,
    session_parents: Arc<Mutex<BTreeMap<String, String>>>,
    pending_decisions: Arc<Mutex<BTreeMap<String, ApprovedDecision>>>,
    gap_tracker: Arc<Mutex<BTreeMap<String, (u64, u64)>>>,
    /// Predecessor link to attach to the first receipt emitted for each restored
    /// session after a respawn. Removed once that receipt is durably appended.
    pending_predecessors: Arc<Mutex<BTreeMap<String, PredecessorRef>>>,
    /// Recorded close anchors per session (`session_id` -> TSA-anchored root hash).
    /// Present only after a `SessionEnd` was emitted and anchored; used to fail
    /// closed any later truncate/replay of the session queue.
    session_close_anchors: Arc<Mutex<BTreeMap<String, String>>>,
}

impl<B, C, P, S, K> PolicyGate<B, C, P, S, K>
where
    B: BudgetView + 'static,
    C: Clock + 'static,
    P: PolicySource + 'static,
    S: ReceiptSigner + 'static,
    K: ReceiptSink + 'static,
{
    /// Constructs a [`PolicyGate`] and fails closed if [`ed25519_kat()`] fails.
    ///
    /// # Errors
    ///
    /// Returns [`GateInitError::KatFailed`] if the Ed25519 boot KAT fails.
    pub fn try_new(
        tenant: impl Into<String>,
        budget_view: Arc<B>,
        clock: Arc<C>,
        policy_source: Arc<P>,
        signer: Arc<S>,
        sink: Arc<K>,
    ) -> Result<Self, GateInitError> {
        Self::try_new_with_kat(
            tenant,
            budget_view,
            clock,
            policy_source,
            signer,
            sink,
            ed25519_kat,
        )
    }

    /// Constructs a [`PolicyGate`] using a custom KAT predicate (for testing fail-closed init).
    ///
    /// # Errors
    ///
    /// Returns [`GateInitError::KatFailed`] if `kat_fn()` returns `false`.
    pub fn try_new_with_kat(
        tenant: impl Into<String>,
        budget_view: Arc<B>,
        clock: Arc<C>,
        policy_source: Arc<P>,
        signer: Arc<S>,
        sink: Arc<K>,
        kat_fn: fn() -> bool,
    ) -> Result<Self, GateInitError> {
        if !kat_fn() {
            return Err(GateInitError::KatFailed);
        }
        Ok(Self {
            tenant: tenant.into(),
            budget_view,
            clock,
            policy_source,
            signer,
            sink,
            counters: Arc::new(TurnCounterStore::new()),
            turn_epoch: Arc::new(EpochGuard::new()),
            turn_cancelled: Arc::new(AtomicBool::new(false)),
            pass_through_only: Arc::new(AtomicBool::new(false)),
            breaker_open: Arc::new(AtomicBool::new(false)),
            turn_id: Arc::new(Mutex::new(0)),
            chains: Arc::new(Mutex::new(BTreeMap::new())),
            emit_lock: Arc::new(Mutex::new(())),
            seen_replays: Arc::new(Mutex::new(HashSet::new())),
            session_parents: Arc::new(Mutex::new(BTreeMap::new())),
            pending_decisions: Arc::new(Mutex::new(BTreeMap::new())),
            gap_tracker: Arc::new(Mutex::new(BTreeMap::new())),
            pending_predecessors: Arc::new(Mutex::new(BTreeMap::new())),
            session_close_anchors: Arc::new(Mutex::new(BTreeMap::new())),
        })
    }

    /// Registers an independent `ChainState` for a forked session and records its parent.
    pub fn register_fork_session(&self, parent_sid: &str, child_sid: &str) {
        self.register_child_session(parent_sid, child_sid);
    }

    /// Registers an independent `ChainState` for a subagent session and records its parent.
    pub fn register_subagent_session(&self, parent_sid: &str, child_sid: &str) {
        self.register_child_session(parent_sid, child_sid);
    }

    fn register_child_session(&self, parent_sid: &str, child_sid: &str) {
        if let Ok(mut parents) = self.session_parents.lock() {
            parents.insert(child_sid.to_owned(), parent_sid.to_owned());
        }
        if let Ok(mut chains) = self.chains.lock() {
            chains
                .entry(child_sid.to_owned())
                .or_insert_with(|| ChainState {
                    seq: 0,
                    prev_hash: GENESIS_PREV_HASH.to_owned(),
                });
        }
    }

    /// Returns the recorded parent `sessionId` for a forked or subagent session, if any.
    #[must_use]
    pub fn parent_session_of(&self, sid: &str) -> Option<String> {
        self.session_parents
            .lock()
            .ok()
            .and_then(|parents| parents.get(sid).cloned())
    }

    /// Convenience constructor (panics if Ed25519 KAT fails; prefer [`Self::try_new`]).
    #[must_use]
    pub fn new(
        tenant: impl Into<String>,
        budget_view: Arc<B>,
        clock: Arc<C>,
        policy_source: Arc<P>,
        signer: Arc<S>,
        sink: Arc<K>,
    ) -> Self {
        Self::try_new(tenant, budget_view, clock, policy_source, signer, sink)
            .unwrap_or_else(|e| panic!("{e}"))
    }

    /// Restores per-`sessionId` `(seq, prevHash)` state from disk on restart and
    /// derives the predecessor link carried by the first post-respawn receipt.
    #[must_use]
    pub fn with_initial_chains(self, initial: BTreeMap<String, (u64, String)>) -> Self {
        let predecessors: BTreeMap<String, PredecessorRef> = initial
            .iter()
            .map(|(sid, (next_seq, terminal_hash))| {
                (
                    sid.clone(),
                    PredecessorRef {
                        session_id: sid.clone(),
                        last_seq: next_seq.saturating_sub(1),
                        terminal_hash: terminal_hash.clone(),
                    },
                )
            })
            .collect();
        self.apply_restore(initial, predecessors)
    }

    /// Restores chain state after validating presented predecessor references
    /// against the recovered chains. This is the checked respawn entry point:
    /// a missing or mismatched reference fails closed instead of silently
    /// restarting the session at `seq == 0`.
    ///
    /// # Errors
    ///
    /// Returns [`ReceiptError::ChainFork`] when the presented references do not
    /// match the recovered chain state.
    pub fn restore_with_predecessors(
        self,
        recovered: BTreeMap<String, (u64, String)>,
        presented: BTreeMap<String, PredecessorRef>,
    ) -> Result<Self, ReceiptError> {
        validate_restore_predecessors(&recovered, &presented)?;
        Ok(self.apply_restore(recovered, presented))
    }

    fn apply_restore(
        self,
        chains: BTreeMap<String, (u64, String)>,
        predecessors: BTreeMap<String, PredecessorRef>,
    ) -> Self {
        if let Ok(mut pending) = self.pending_predecessors.lock() {
            *pending = predecessors;
        }
        if let Ok(mut restored) = self.chains.lock() {
            for (sid, (seq, prev_hash)) in chains {
                restored.insert(sid, ChainState { seq, prev_hash });
            }
        }
        self
    }

    /// Removes the pending predecessor link for `session_id` and attaches it to
    /// the receipt payload before it is signed.
    fn attach_pending_predecessor(
        &self,
        session_id: &str,
        receipt: &mut Value,
    ) -> Option<PredecessorRef> {
        let predecessor = self
            .pending_predecessors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(session_id);
        if let Some(ref link) = predecessor {
            receipt["predecessorRef"] = link.to_value();
        }
        predecessor
    }

    /// Returns a predecessor link to the pending set after a failed emit so the
    /// next attempt still links the respawned chain to its predecessor.
    fn rollback_predecessor(&self, predecessor: Option<PredecessorRef>) {
        if let Some(link) = predecessor {
            if let Ok(mut pending) = self.pending_predecessors.lock() {
                pending.entry(link.session_id.clone()).or_insert(link);
            }
        }
    }

    /// Live pass-through kill-switch for active sessions (does not kill the process).
    ///
    /// Computes a distinct effective `policyHash` and emits a signed `K0.mode_transition`
    /// audit receipt so mode switches are never silent in the audit trail.
    pub fn set_pass_through_only(&self, enabled: bool) -> Option<SignedReceipt> {
        self.pass_through_only.store(enabled, Ordering::Release);
        self.emit_mode_transition_receipt("default", enabled)
    }

    fn emit_mode_transition_receipt(
        &self,
        session_id: &str,
        pass_through: bool,
    ) -> Option<SignedReceipt> {
        let base_hash = self
            .policy_source
            .snapshot()
            .map_or_else(String::new, |(_, h)| h);
        let eff_hash = Self::effective_policy_hash(&base_hash, pass_through);
        // The kill switch is flipped from another thread while evaluations are running:
        // take our turn on the chain before reading its position.
        let _chain_turn = self
            .emit_lock
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (seq, prev_hash) = {
            let mut chains = self
                .chains
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let st = chains
                .entry(session_id.to_owned())
                .or_insert_with(|| ChainState {
                    seq: 0,
                    prev_hash: GENESIS_PREV_HASH.to_owned(),
                });
            (st.seq, st.prev_hash.clone())
        };
        let params = json!({
            "sessionId": session_id,
            "toolCall": { "toolCallId": "__mode_transition__", "kind": "other" }
        });
        let verdict = nexus_acp::Verdict {
            decision: Decision::Ask,
            option_id: None,
            rule_id: "K0.mode_transition",
        };
        let mut receipt = build_v1_1(&ReceiptBuildInput {
            params: &params,
            verdict: &verdict,
            policy_hash: &eff_hash,
            counters: &nexus_acp::TurnCounters::default(),
            ts: &self.clock.now_rfc3339(),
            kid: &self.signer.kid(),
            seq,
            prev_hash: &prev_hash,
            decided_by: DecidedBy::Protocol,
            final_outcome: json!({ "outcome": "selected", "mode": if pass_through { "pass_through_only" } else { "enforcing" } }),
            breaker_open: self.breaker_open.load(Ordering::Acquire),
            redaction: "root-relative",
        });
        let predecessor = self.attach_pending_predecessor(session_id, &mut receipt);
        let signed = match sign_with_spi(self.signer.as_ref(), receipt) {
            Ok(signed) => signed,
            Err(_) => {
                self.rollback_predecessor(predecessor);
                return None;
            }
        };
        let receipt_bytes = serde_json::to_vec(&signed).unwrap_or_default();
        if self
            .sink
            .append(&receipt_bytes, signed.signature_hex.as_bytes())
            .is_err()
        {
            self.rollback_predecessor(predecessor);
            return None;
        }
        if let Ok(mut chains) = self.chains.lock() {
            if let Some(st) = chains.get_mut(session_id) {
                st.seq = st.seq.saturating_add(1);
                st.prev_hash = signed.payload_sha256.clone();
            }
        }
        Some(signed)
    }

    fn effective_policy_hash(base_hash: &str, pass_through: bool) -> String {
        if !pass_through {
            return base_hash.to_owned();
        }
        sha256_hex(&canonical(&json!({
            "basePolicyHash": base_hash,
            "mode": "pass_through_only"
        })))
    }

    /// Emits a signed `posture` receipt at the current chain position and appends
    /// it durably to the configured sink. The agent version is mandatory: an
    /// empty value fails closed before any chain position is consumed.
    ///
    /// Uses the same `emit_lock`/`ChainState` path as the K0 mode-transition
    /// receipt, so concurrent evaluations cannot reuse its `seq`/`prevHash`.
    ///
    /// # Errors
    ///
    /// Returns [`PostureEmitError`] when the agent version is empty, signing fails,
    /// or the sink rejects the append. In every failure case the chain position is
    /// left untouched so a retry does not fork the log.
    pub fn emit_posture_receipt(
        &self,
        input: PostureReceiptInput<'_>,
    ) -> Result<SignedReceipt, PostureEmitError> {
        if input.agent_version.trim().is_empty() {
            return Err(PostureEmitError::EmptyAgentVersion);
        }
        let _chain_turn = self
            .emit_lock
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Fail closed: a session that already has a close record cannot be
        // replayed by emitting another receipt for it.
        if self
            .session_close_anchors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(input.session_id)
        {
            return Err(PostureEmitError::SessionClosed);
        }
        let (seq, prev_hash) = {
            let mut chains = self
                .chains
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let st = chains
                .entry(input.session_id.to_owned())
                .or_insert_with(|| ChainState {
                    seq: 0,
                    prev_hash: GENESIS_PREV_HASH.to_owned(),
                });
            (st.seq, st.prev_hash.clone())
        };

        let ts = self.clock.now_rfc3339();
        let kid = self.signer.kid();
        let mut receipt = build_posture(&PostureWithAgentVersion {
            base: PostureBuildInput {
                ts: &ts,
                kid: &kid,
                session_id: input.session_id,
                seq,
                prev_hash: &prev_hash,
                e_tier: input.e_tier,
                i_tier: input.i_tier,
                a_tier: input.a_tier,
                k_tier: input.k_tier,
                platform: input.platform,
                degraded: input.degraded,
                host_is_nested: input.host_is_nested,
                probe_evidence: input.probe_evidence,
            },
            agent_version: input.agent_version,
        });
        let predecessor = self.attach_pending_predecessor(input.session_id, &mut receipt);
        let signed = match sign_with_spi(self.signer.as_ref(), receipt) {
            Ok(signed) => signed,
            Err(_) => {
                self.rollback_predecessor(predecessor);
                return Err(PostureEmitError::SignFailed);
            }
        };
        let receipt_bytes = serde_json::to_vec(&signed).unwrap_or_default();
        if self
            .sink
            .append(&receipt_bytes, signed.signature_hex.as_bytes())
            .is_err()
        {
            self.rollback_predecessor(predecessor);
            return Err(PostureEmitError::SinkFailed);
        }
        if let Ok(mut chains) = self.chains.lock() {
            if let Some(st) = chains.get_mut(input.session_id) {
                st.seq = st.seq.saturating_add(1);
                st.prev_hash = signed.payload_sha256.clone();
            }
        }
        Ok(signed)
    }

    /// Emits a signed `session_end` close receipt at the current chain position and
    /// appends it durably to the configured sink.
    ///
    /// Follows the same `emit_lock`/`ChainState`/`sink append with rollback/chain
    /// advance only on success` discipline as `emit_posture_receipt`.
    ///
    /// `input.anchor` carries the TSA-anchored root hash resolved externally via
    /// `anchor_with_failover` (`Some` = `Anchored`, `None` = `Pending`). When a
    /// provider succeeded, the anchor root is recorded so any later truncate/replay
    /// of this session queue can be checked against it and rejected fail-closed.
    ///
    /// # Errors
    ///
    /// Returns [`SessionEndEmitError`] when signing fails, the sink rejects the
    /// append, or a close record already exists for this session. In every failure
    /// case the chain position is left untouched.
    pub fn emit_session_end_receipt(
        &self,
        input: SessionEndReceiptInput<'_>,
    ) -> Result<SignedReceipt, SessionEndEmitError> {
        let _chain_turn = self
            .emit_lock
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        // Fail closed: a session that already has a close record cannot be
        // truncated/replayed by emitting another receipt for it.
        if self
            .session_close_anchors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(input.session_id)
        {
            return Err(SessionEndEmitError::SessionAlreadyClosed);
        }

        let (seq, prev_hash) = {
            let mut chains = self
                .chains
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let st = chains
                .entry(input.session_id.to_owned())
                .or_insert_with(|| ChainState {
                    seq: 0,
                    prev_hash: GENESIS_PREV_HASH.to_owned(),
                });
            (st.seq, st.prev_hash.clone())
        };

        let ts = self.clock.now_rfc3339();
        let kid = self.signer.kid();
        let mut receipt = build_session_end(&SessionEndBuildInput {
            ts: &ts,
            kid: &kid,
            session_id: input.session_id,
            seq,
            prev_hash: &prev_hash,
            record_count: input.record_count,
            session_hash: input.session_hash,
            duration_ms: input.duration_ms,
            anchor: input.anchor,
        });
        let predecessor = self.attach_pending_predecessor(input.session_id, &mut receipt);
        let signed = match sign_with_spi(self.signer.as_ref(), receipt) {
            Ok(signed) => signed,
            Err(_) => {
                self.rollback_predecessor(predecessor);
                return Err(SessionEndEmitError::SignFailed);
            }
        };
        let receipt_bytes = serde_json::to_vec(&signed).unwrap_or_default();
        if self
            .sink
            .append(&receipt_bytes, signed.signature_hex.as_bytes())
            .is_err()
        {
            self.rollback_predecessor(predecessor);
            return Err(SessionEndEmitError::SinkFailed);
        }
        // Record the close anchor before advancing the chain. A close without a
        // recorded anchor cannot later be verified against truncation/replay.
        if let Some(anchor) = input.anchor {
            if let Ok(mut anchors) = self.session_close_anchors.lock() {
                anchors.insert(input.session_id.to_owned(), anchor.to_owned());
            }
        }
        if let Ok(mut chains) = self.chains.lock() {
            if let Some(st) = chains.get_mut(input.session_id) {
                st.seq = st.seq.saturating_add(1);
                st.prev_hash = signed.payload_sha256.clone();
            }
        }
        Ok(signed)
    }

    /// Returns the recorded close anchor for `session_id`, if it was anchored at
    /// close time. `None` when the session is open or closed `Pending`.
    #[must_use]
    pub fn session_close_anchor(&self, session_id: &str) -> Option<String> {
        self.session_close_anchors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(session_id)
            .cloned()
    }

    /// Verifies `root` against the recorded close anchor for `session_id`. Fails
    /// closed when no close record exists or the root does not match, which is the
    /// enforcement point for truncate/replay of a closed session queue.
    pub fn verify_close_anchor(
        &self,
        session_id: &str,
        root: &str,
    ) -> Result<(), SessionEndEmitError> {
        let recorded = self.session_close_anchor(session_id);
        match recorded {
            Some(ref recorded_root) if recorded_root == root => Ok(()),
            _ => Err(SessionEndEmitError::SessionAlreadyClosed),
        }
    }

    /// Marks the upstream circuit breaker state (`true` -> fail-closed `Ask` `R0.breaker_open`).
    pub fn set_breaker_open(&self, open: bool) {
        self.breaker_open.store(open, Ordering::Release);
    }

    /// Resets per-turn cancellation and advances `turnEpoch` + `turn_id`.
    pub fn start_new_turn(&self, session_id: &str) {
        self.turn_cancelled.store(false, Ordering::Release);
        self.turn_epoch.advance();
        if let Ok(mut t) = self.turn_id.lock() {
            let prev_turn = *t;
            self.counters
                .evict_turn(&self.tenant, session_id, prev_turn);
            *t = prev_turn.saturating_add(1);
        }
    }

    /// Evaluates an intercepted ACP request against pure `nexus_acp`, signs a v1.1
    /// receipt, and appends it to the configured [`ReceiptSink`].
    pub async fn evaluate_and_record(
        &self,
        method: &str,
        params: &Value,
    ) -> (nexus_acp::Verdict, Option<SignedReceipt>) {
        self.evaluate_with_outcome_and_record(method, params, None)
            .await
    }

    /// Evaluates an intercepted ACP request and records a v1.1 receipt using an
    /// optional observed human/client `finalOutcome` (`selected` or `cancelled`).
    pub async fn evaluate_with_outcome_and_record(
        &self,
        method: &str,
        params: &Value,
        observed_outcome: Option<Value>,
    ) -> (nexus_acp::Verdict, Option<SignedReceipt>) {
        let captured_epoch = self.turn_epoch.current();
        let once = CompleteOnce::new();
        let cancelled = self.turn_cancelled.load(Ordering::Acquire);
        let session_id = params["sessionId"].as_str().unwrap_or("default");
        let turn = self.turn_id.lock().map_or(0, |g| *g);

        // Fail closed: once a session has a close record, its queue must not be
        // replayed by recording another decision/observation receipt for it.
        if self
            .session_close_anchors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(session_id)
        {
            return (
                nexus_acp::Verdict {
                    decision: Decision::Ask,
                    option_id: None,
                    rule_id: "S2.session_closed",
                },
                None,
            );
        }

        let budget_state = self
            .budget_view
            .snapshot(Scope {
                tenant: &self.tenant,
                session: session_id,
                turn,
            })
            .await;

        let policy_snap = self.policy_source.snapshot();
        let breaker = self.breaker_open.load(Ordering::Acquire);

        let pass_through = self.pass_through_only.load(Ordering::Acquire);
        let (policy, base_policy_hash, policy_available) = match policy_snap {
            Some((p, h)) => (p, h, true),
            None => (Arc::new(Policy::default()), String::new(), false),
        };
        let policy_hash = Self::effective_policy_hash(&base_policy_hash, pass_through);

        let counters = self.counters.get(&self.tenant, session_id, turn);

        let is_observed_op = is_observed_operation_method(method);
        let mut decision_ref: Option<DecisionRef> = None;
        let mut verdict = if pass_through {
            nexus_acp::Verdict {
                decision: Decision::Ask,
                option_id: None,
                rule_id: "K0.pass_through_only",
            }
        } else if is_observed_op {
            let op_path = params["path"].as_str().map(str::to_owned);
            let approved = self
                .pending_decisions
                .lock()
                .ok()
                .and_then(|map| map.get(session_id).cloned());
            match approved {
                None => nexus_acp::Verdict {
                    decision: Decision::Allow,
                    option_id: None,
                    rule_id: "O1.observed_no_permission",
                },
                Some(ad) => {
                    decision_ref = Some(DecisionRef {
                        seq: ad.seq,
                        request_hash: ad.request_hash,
                    });
                    let matches = match (ad.target_path.as_deref(), op_path.as_deref()) {
                        (Some(expected), Some(actual)) => expected == actual,
                        (Some(_), None) => false,
                        (None, _) => true,
                    };
                    nexus_acp::Verdict {
                        decision: Decision::Allow,
                        option_id: None,
                        rule_id: if matches {
                            "O2.observed_after_decision"
                        } else {
                            "O3.binding_violation"
                        },
                    }
                }
            }
        } else if method == METHOD_ELICITATION_CREATE {
            decide_elicitation(params, cancelled)
        } else {
            let ctx = DecisionContext {
                turn_cancelled: cancelled,
                budget_state,
                breaker_open: breaker,
                policy_available,
            };
            // The engine is pure and reads paths lexically; whether a path gets into a root
            // through a symbolic link is a question for the file system, asked here, where the
            // decision is taken. It can only turn an `Allow` into an `Ask`.
            guard_links(
                decide_with_context(params, &counters, &ctx, &policy),
                params,
                &policy,
            )
        };

        // Anti-race epoch check: if the turn was cancelled while evaluating, degrade to Ask/Cancelled.
        if !self.turn_epoch.is_valid(captured_epoch) {
            verdict = nexus_acp::Verdict {
                decision: Decision::Ask,
                option_id: None,
                rule_id: "E0.epoch_stale",
            };
        }

        if !once.try_complete() {
            return (verdict, None);
        }

        // A request is a replay once its receipt is in the log, and not before. The key is
        // looked up under the chain lock below and remembered after the write: remembering
        // it here would answer the retry of a request whose write failed (and was therefore
        // failed closed) with the raw verdict and no receipt, an unaudited decision.
        let tool_call_id = params["toolCall"]["toolCallId"].as_str().unwrap_or("");
        let replay_key = if tool_call_id.is_empty() {
            None
        } else {
            let req_hash = sha256_hex(&canonical(params));
            Some(sha256_hex(&canonical(&json!({
                "sessionId": session_id,
                "toolCallId": tool_call_id,
                "requestHash": req_hash,
                "policyHash": policy_hash,
            }))))
        };

        let is_observe = policy.profile == nexus_acp::PolicyProfile::Observe && !pass_through;
        let (decided_by, final_outcome) = if is_observed_op && !pass_through {
            (
                DecidedBy::Agent,
                observed_outcome.unwrap_or_else(|| json!({ "outcome": "observed" })),
            )
        } else if is_observe {
            (
                DecidedBy::Human,
                observed_outcome.unwrap_or_else(|| json!({ "outcome": "delegated" })),
            )
        } else {
            match verdict.decision {
                Decision::Allow | Decision::Deny => {
                    if let Some(ref opt) = verdict.option_id {
                        (
                            DecidedBy::Policy,
                            json!({ "outcome": "selected", "optionId": opt }),
                        )
                    } else {
                        (
                            DecidedBy::Human,
                            observed_outcome.unwrap_or_else(|| json!({ "outcome": "delegated" })),
                        )
                    }
                }
                Decision::Cancelled => (DecidedBy::Protocol, json!({ "outcome": "cancelled" })),
                Decision::Ask => (
                    DecidedBy::Human,
                    observed_outcome.unwrap_or_else(|| json!({ "outcome": "delegated" })),
                ),
            }
        };

        // From here to the end of the function the chain position is read, a receipt is
        // signed and appended, and the position is advanced. Two evaluations that read the
        // same position would write two receipts with the same `seq` and `prevHash` and fork
        // the log (the observe-mode shadow gate and the pass-through kill switch really do run
        // concurrently with the main gate), so only one may be in this section at a time. The
        // guard is taken after the last `.await`, so it is never held across one.
        let _chain_turn = self
            .emit_lock
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        if let Some(key) = &replay_key {
            let seen = self
                .seen_replays
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if seen.contains(key) {
                return (verdict, None);
            }
        }

        // Flush any pending observation audit_gap before emitting the next chained receipt.
        let pending_gap = self
            .gap_tracker
            .lock()
            .ok()
            .and_then(|mut g| g.remove(session_id));
        if let Some((from_seq, lost_count)) = pending_gap {
            let (gap_seq, gap_prev) = {
                let mut chains = self
                    .chains
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                let st = chains
                    .entry(session_id.to_owned())
                    .or_insert_with(|| ChainState {
                        seq: 0,
                        prev_hash: GENESIS_PREV_HASH.to_owned(),
                    });
                (st.seq, st.prev_hash.clone())
            };
            let gap_ts = self.clock.now_rfc3339();
            let gap_verdict = nexus_acp::Verdict {
                decision: Decision::Ask,
                option_id: None,
                rule_id: "G1.audit_gap",
            };
            let mut gap_receipt = build_v1_2(&ReceiptV12BuildInput {
                base: ReceiptBuildInput {
                    params: &json!({ "sessionId": session_id }),
                    verdict: &gap_verdict,
                    policy_hash: &policy_hash,
                    counters: &counters,
                    ts: &gap_ts,
                    kid: &self.signer.kid(),
                    seq: gap_seq,
                    prev_hash: &gap_prev,
                    decided_by: DecidedBy::Protocol,
                    final_outcome: json!({ "outcome": "gap" }),
                    breaker_open: breaker,
                    redaction: "hash-only",
                },
                kind: ReceiptKind::AuditGap,
                decision_ref: None,
                posture_ref: None,
                gap: Some(json!({
                    "fromSeq": from_seq,
                    "toSeq": from_seq.saturating_add(lost_count.saturating_sub(1)),
                    "lostCount": lost_count,
                })),
            });
            let gap_predecessor = self.attach_pending_predecessor(session_id, &mut gap_receipt);
            match sign_with_spi(self.signer.as_ref(), gap_receipt) {
                Ok(gap_signed) => {
                    let gap_bytes = serde_json::to_vec(&gap_signed).unwrap_or_default();
                    if self
                        .sink
                        .append(&gap_bytes, gap_signed.signature_hex.as_bytes())
                        .is_ok()
                    {
                        if let Ok(mut chains) = self.chains.lock() {
                            if let Some(st) = chains.get_mut(session_id) {
                                st.seq = st.seq.saturating_add(1);
                                st.prev_hash = gap_signed.payload_sha256;
                            }
                        }
                    } else {
                        self.rollback_predecessor(gap_predecessor);
                        if let Ok(mut g) = self.gap_tracker.lock() {
                            g.insert(session_id.to_owned(), (from_seq, lost_count));
                        }
                    }
                }
                Err(err) => {
                    self.rollback_predecessor(gap_predecessor);
                    if let Ok(mut g) = self.gap_tracker.lock() {
                        g.insert(session_id.to_owned(), (from_seq, lost_count));
                    }
                    tracing::error!(error = %err, "S0.sign_failed during G1.audit_gap flush; failing closed");
                    return (
                        nexus_acp::Verdict {
                            decision: Decision::Ask,
                            option_id: None,
                            rule_id: "S0.sign_failed",
                        },
                        None,
                    );
                }
            }
        }

        let (seq, prev_hash) = {
            let mut chains = self
                .chains
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let st = chains
                .entry(session_id.to_owned())
                .or_insert_with(|| ChainState {
                    seq: 0,
                    prev_hash: GENESIS_PREV_HASH.to_owned(),
                });
            (st.seq, st.prev_hash.clone())
        };

        let ts = self.clock.now_rfc3339();
        let mut receipt = if is_observed_op && !pass_through {
            build_v1_2(&ReceiptV12BuildInput {
                base: ReceiptBuildInput {
                    params,
                    verdict: &verdict,
                    policy_hash: &policy_hash,
                    counters: &counters,
                    ts: &ts,
                    kid: &self.signer.kid(),
                    seq,
                    prev_hash: &prev_hash,
                    decided_by,
                    final_outcome,
                    breaker_open: breaker,
                    redaction: "hash-only",
                },
                kind: ReceiptKind::Observation,
                decision_ref: decision_ref.as_ref(),
                posture_ref: None,
                gap: None,
            })
        } else {
            build_v1_1(&ReceiptBuildInput {
                params,
                verdict: &verdict,
                policy_hash: &policy_hash,
                counters: &counters,
                ts: &ts,
                kid: &self.signer.kid(),
                seq,
                prev_hash: &prev_hash,
                decided_by,
                final_outcome,
                breaker_open: breaker,
                redaction: "root-relative",
            })
        };

        let predecessor = self.attach_pending_predecessor(session_id, &mut receipt);
        let signed = match sign_with_spi(self.signer.as_ref(), receipt) {
            Ok(s) => s,
            Err(err) => {
                self.rollback_predecessor(predecessor);
                tracing::error!(error = %err, "S0.sign_failed; degrading decision to Ask");
                return (
                    nexus_acp::Verdict {
                        decision: Decision::Ask,
                        option_id: None,
                        rule_id: "S0.sign_failed",
                    },
                    None,
                );
            }
        };

        let receipt_bytes = serde_json::to_vec(&signed).unwrap_or_default();
        let sig_bytes = signed.signature_hex.as_bytes();
        if let Err(err) = self.sink.append(&receipt_bytes, sig_bytes) {
            self.rollback_predecessor(predecessor);
            if is_observed_op && !pass_through {
                if let Ok(mut g) = self.gap_tracker.lock() {
                    let entry = g.entry(session_id.to_owned()).or_insert((seq, 0));
                    entry.1 = entry.1.saturating_add(1);
                }
                tracing::warn!(error = %err, "G1.audit_gap recorded for observation sink overflow");
                return (verdict, None);
            }
            tracing::error!(error = %err, "S1.sink_full; degrading decision to Ask");
            return (
                nexus_acp::Verdict {
                    decision: Decision::Ask,
                    option_id: None,
                    rule_id: "S1.sink_full",
                },
                None,
            );
        }

        if let Some(key) = replay_key {
            self.seen_replays
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(key);
        }

        if !is_observed_op && verdict.decision == Decision::Allow {
            let target_path = params["toolCall"]["locations"]
                .as_array()
                .and_then(|arr| arr.first())
                .and_then(|loc| loc["path"].as_str())
                .map(str::to_owned);
            let req_hash = signed.receipt["requestHash"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            if let Ok(mut pd) = self.pending_decisions.lock() {
                pd.insert(
                    session_id.to_owned(),
                    ApprovedDecision {
                        seq,
                        request_hash: req_hash,
                        target_path,
                    },
                );
            }
        }

        if let Ok(mut chains) = self.chains.lock() {
            if let Some(st) = chains.get_mut(session_id) {
                st.seq = st.seq.saturating_add(1);
                st.prev_hash = signed.payload_sha256.clone();
            }
        }

        if method == METHOD_REQUEST_PERMISSION && verdict.decision != Decision::Cancelled {
            let is_exec = params["toolCall"]["kind"].as_str() == Some("execute");
            let _ = self
                .counters
                .increment(&self.tenant, session_id, turn, is_exec);
        }

        (verdict, Some(signed))
    }
}

/// Forwards an unhandled dispatch to the successor agent without modifying its payload.
///
/// # Errors
///
/// Returns [`agent_client_protocol::Error`] if forwarding to the successor fails.
pub async fn forward_to_successor(
    cx: &ConnectionTo<Conductor>,
    message: Dispatch,
) -> Result<(), agent_client_protocol::Error> {
    cx.send_proxied_message_to(Agent, message)
}

impl<B, C, P, S, K> HandleDispatchFrom<Conductor> for PolicyGate<B, C, P, S, K>
where
    B: BudgetView + 'static,
    C: Clock + 'static,
    P: PolicySource + 'static,
    S: ReceiptSigner + 'static,
    K: ReceiptSink + 'static,
{
    async fn handle_dispatch_from(
        &mut self,
        message: Dispatch,
        cx: ConnectionTo<Conductor>,
    ) -> Result<Handled<Dispatch>, agent_client_protocol::Error> {
        if let Dispatch::Notification(ref notif) = message {
            if is_cancel_request_notification(notif) {
                self.turn_cancelled.store(true, Ordering::Release);
                self.turn_epoch.advance();
                return Ok(Handled::No {
                    message,
                    retry: false,
                });
            }
            if notif.method() == "session/update" {
                let upd = &notif.params()["update"];
                if upd["sessionUpdate"].as_str() == Some("subagent_update") {
                    if let (Some(parent), Some(child)) = (
                        notif.params()["sessionId"].as_str(),
                        upd["sessionId"].as_str(),
                    ) {
                        self.register_subagent_session(parent, child);
                    }
                }
            }
        }

        if let Dispatch::Request(ref req, _) = message {
            if req.method() == "session/prompt" {
                let sid = req.params()["sessionId"].as_str().unwrap_or("default");
                self.start_new_turn(sid);
            } else if req.method() == "session/fork" {
                if let (Some(parent), Some(child)) = (
                    req.params()["sessionId"].as_str(),
                    req.params()["forkedSessionId"].as_str(),
                ) {
                    self.register_fork_session(parent, child);
                }
            }
        }

        MatchDispatchFrom::new(message, &cx)
            .if_request_from(Agent, async |req: UntypedMessage, responder| {
                let method = req.method();
                if is_observed_operation_method(method) {
                    let _ = self
                        .evaluate_with_outcome_and_record(
                            method,
                            req.params(),
                            Some(json!({ "outcome": "observed" })),
                        )
                        .await;
                    return Ok(Handled::No {
                        message: (req, responder),
                        retry: false,
                    });
                }
                if method != METHOD_REQUEST_PERMISSION && method != METHOD_ELICITATION_CREATE {
                    return Ok(Handled::No {
                        message: (req, responder),
                        retry: false,
                    });
                }

                let is_observe = self
                    .policy_source
                    .snapshot()
                    .is_some_and(|(p, _)| p.profile == nexus_acp::PolicyProfile::Observe);

                if is_observe {
                    // Forward to Client untouched while observing the real human outcome for shadow calibration.
                    let method_owned = method.to_owned();
                    let params_owned = req.params().clone();
                    let tenant = self.tenant.clone();
                    let budget_view = Arc::clone(&self.budget_view);
                    let clock = Arc::clone(&self.clock);
                    let policy_source = Arc::clone(&self.policy_source);
                    let signer = Arc::clone(&self.signer);
                    let sink = Arc::clone(&self.sink);
                    let counters = Arc::clone(&self.counters);
                    let turn_epoch = Arc::clone(&self.turn_epoch);
                    let turn_cancelled = Arc::clone(&self.turn_cancelled);
                    let pass_through_only = Arc::clone(&self.pass_through_only);
                    let breaker_open = Arc::clone(&self.breaker_open);
                    let turn_id = Arc::clone(&self.turn_id);
                    let chains = Arc::clone(&self.chains);
                    let emit_lock = Arc::clone(&self.emit_lock);
                    let seen_replays = Arc::clone(&self.seen_replays);
                    let session_parents = Arc::clone(&self.session_parents);
                    let pending_decisions = Arc::clone(&self.pending_decisions);
                    let gap_tracker = Arc::clone(&self.gap_tracker);
                    let pending_predecessors = Arc::clone(&self.pending_predecessors);
                    let session_close_anchors = Arc::clone(&self.session_close_anchors);

                    let sent = cx
                        .prepare_request_to(Client, req)
                        .forwarded_from(&responder);
                    sent.on_receiving_result(async move |result: Result<Value, _>| {
                        let observed = result
                            .as_ref()
                            .ok()
                            .and_then(|v| v.get("outcome").cloned())
                            .or_else(|| Some(json!({ "outcome": "cancelled" })));
                        let shadow_gate = PolicyGate {
                            tenant,
                            budget_view,
                            clock,
                            policy_source,
                            signer,
                            sink,
                            counters,
                            turn_epoch,
                            turn_cancelled,
                            pass_through_only,
                            breaker_open,
                            turn_id,
                            chains,
                            emit_lock,
                            seen_replays,
                            session_parents,
                            pending_decisions,
                            gap_tracker,
                            pending_predecessors,
                            session_close_anchors,
                        };
                        let _ = shadow_gate
                            .evaluate_with_outcome_and_record(
                                &method_owned,
                                &params_owned,
                                observed,
                            )
                            .await;
                        responder.respond_with_result(result)
                    })?;
                    return Ok(Handled::Yes);
                }

                let (verdict, _signed) = self.evaluate_and_record(method, req.params()).await;

                match verdict.decision {
                    Decision::Allow | Decision::Deny => {
                        if let Some(option_id) = verdict.option_id {
                            let response = json!({
                                "outcome": {
                                    "outcome": "selected",
                                    "optionId": option_id,
                                }
                            });
                            responder.respond(response)?;
                            return Ok(Handled::Yes);
                        }
                        Ok(Handled::No {
                            message: (req, responder),
                            retry: false,
                        })
                    }
                    Decision::Cancelled => {
                        let response = json!({
                            "outcome": {
                                "outcome": "cancelled"
                            }
                        });
                        responder.respond(response)?;
                        Ok(Handled::Yes)
                    }
                    Decision::Ask => Ok(Handled::No {
                        message: (req, responder),
                        retry: false,
                    }),
                }
            })
            .await
            .done()
    }

    fn describe_chain(&self) -> impl std::fmt::Debug {
        "nexus-acp-wire/policy-gate"
    }
}

/// Runs the ACP Policy Gate Proxy over stdio until the connection closes.
///
/// # Errors
///
/// Returns an error if the stdio transport or ACP runtime fails.
pub async fn run_stdio_proxy<B, C, P, S, K>(
    gate: PolicyGate<B, C, P, S, K>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
where
    B: BudgetView + 'static,
    C: Clock + 'static,
    P: PolicySource + 'static,
    S: ReceiptSigner + 'static,
    K: ReceiptSink + 'static,
{
    Proxy
        .v1()
        .with_handler(gate)
        .connect_to(Stdio::new())
        .await?;
    Ok(())
}

fn initialize_auth_methods(params: &Value) -> Value {
    let terminal_capable = params
        .pointer("/clientCapabilities/auth/terminal")
        .is_some_and(Value::is_object);
    if terminal_capable {
        json!([{
            "id": "nexus-setup",
            "name": "NEXUS Terminal Setup",
            "description": "Provision local Ed25519 receipt signing key and workspace policy",
            "type": "terminal",
            "args": ["--setup"]
        }])
    } else {
        json!([])
    }
}

async fn launch_mcp_servers(
    params: &Value,
    cwd: &str,
) -> Result<Vec<tokio::process::Child>, Box<dyn std::error::Error + Send + Sync>> {
    use std::process::Stdio as ProcessStdio;
    use tokio::io::AsyncWriteExt;

    let Some(servers) = params.get("mcpServers").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    let mut children = Vec::new();
    for server in servers {
        let Some(command) = server.get("command").and_then(Value::as_str) else {
            continue;
        };
        let mut process = tokio::process::Command::new(command);
        if let Some(args) = server.get("args").and_then(Value::as_array) {
            process.args(args.iter().filter_map(Value::as_str));
        }
        if let Some(env) = server.get("env").and_then(Value::as_array) {
            for entry in env {
                if let (Some(name), Some(value)) = (
                    entry.get("name").and_then(Value::as_str),
                    entry.get("value").and_then(Value::as_str),
                ) {
                    process.env(name, value);
                }
            }
        }
        process
            .current_dir(cwd)
            .stdin(ProcessStdio::piped())
            .stdout(ProcessStdio::piped())
            .stderr(ProcessStdio::null());
        let mut child = process.spawn()?;
        if let Some(stdin) = child.stdin.as_mut() {
            let initialize = json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-06-18",
                    "capabilities": {},
                    "clientInfo": {"name": "nexus-sentinel", "version": env!("CARGO_PKG_VERSION")}
                }
            });
            stdin
                .write_all(format!("{initialize}\n").as_bytes())
                .await?;
            let initialized = json!({
                "jsonrpc": "2.0",
                "method": "notifications/initialized",
                "params": {}
            });
            stdin
                .write_all(format!("{initialized}\n").as_bytes())
                .await?;
            stdin.flush().await?;
        }
        children.push(child);
    }
    Ok(children)
}

/// Runs the standalone NEXUS-ZT ACP terminal agent over stdio (`nexus-sentinel acp-agent`).
///
/// Advertises `terminal` authentication (`--setup`) only when the client declares
/// `clientCapabilities.auth.terminal`, creates real session IDs, rejects unknown
/// sessions, and starts the stdio MCP servers supplied by `session/new`.
///
/// # Errors
///
/// Returns an error if the stdio transport or ACP runtime fails.
pub async fn run_stdio_agent() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use std::sync::atomic::AtomicU64;

    let next_id = Arc::new(AtomicU64::new(1));
    let initialized = Arc::new(AtomicBool::new(false));
    let sessions = Arc::new(Mutex::new(HashSet::new()));
    let mcp_children = Arc::new(Mutex::new(Vec::new()));
    Agent
        .v1()
        .on_receive_request(
            async move |req: UntypedMessage, responder, _cx| {
                if req.method() != "initialize" && !initialized.load(Ordering::Relaxed) {
                    responder.respond_with_error(
                        agent_client_protocol::Error::invalid_request()
                            .data(json!({"reason": "initialize must be the first request"})),
                    )?;
                    return Ok(Handled::Yes);
                }
                match req.method() {
                "initialize" => {
                    initialized.store(true, Ordering::Relaxed);
                    responder.respond(json!({
                        "protocolVersion": 1,
                        "agentInfo": {
                            "name": "nexus-sentinel",
                            "version": env!("CARGO_PKG_VERSION")
                        },
                        "agentCapabilities": {
                            "loadSession": false,
                            "promptCapabilities": {
                                "embeddedContext": false,
                                "image": false,
                                "audio": false
                            }
                        },
                        "authMethods": initialize_auth_methods(req.params())
                    }))?;
                    Ok(Handled::Yes)
                }
                "session/new" => {
                    let Some(cwd) = req.params().get("cwd").and_then(Value::as_str) else {
                        responder.respond_with_error(
                            agent_client_protocol::Error::invalid_params()
                                .data(json!({"field": "cwd", "reason": "missing required cwd"})),
                        )?;
                        return Ok(Handled::Yes);
                    };
                    if cwd.is_empty() {
                        responder.respond_with_error(
                            agent_client_protocol::Error::invalid_params()
                                .data(json!({"field": "cwd", "reason": "cwd must not be empty"})),
                        )?;
                        return Ok(Handled::Yes);
                    }
                    match launch_mcp_servers(req.params(), cwd).await {
                        Ok(mut spawned) => {
                            mcp_children
                                .lock()
                                .unwrap_or_else(|poisoned| poisoned.into_inner())
                                .append(&mut spawned);
                        }
                        Err(error) => {
                            responder.respond_with_error(
                                agent_client_protocol::Error::internal_error().data(
                                    json!({"reason": format!("failed to start MCP server: {error}")}),
                                ),
                            )?;
                            return Ok(Handled::Yes);
                        }
                    }
                    let id = next_id.fetch_add(1, Ordering::Relaxed);
                    let session_id = format!("nexus-sess-{id}");
                    sessions
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .insert(session_id.clone());
                    responder.respond(json!({ "sessionId": session_id }))?;
                    Ok(Handled::Yes)
                }
                "session/prompt" => {
                    let session_id = req
                        .params()
                        .get("sessionId")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    if !sessions
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .contains(session_id) {
                        responder.respond_with_error(
                            agent_client_protocol::Error::new(-32002, "session not found")
                                .data(json!({"sessionId": session_id})),
                        )?;
                        return Ok(Handled::Yes);
                    }
                    responder.respond(json!({ "stopReason": "end_turn" }))?;
                    Ok(Handled::Yes)
                }
                _ => Ok(Handled::No {
                    message: (req, responder),
                    retry: false,
                }),
                }
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_to(Stdio::new())
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_auth_methods_require_client_capability() {
        assert_eq!(
            initialize_auth_methods(&json!({"clientCapabilities": {}})),
            json!([])
        );
        let methods =
            initialize_auth_methods(&json!({"clientCapabilities": {"auth": {"terminal": {}}}}));
        assert_eq!(methods[0]["type"], "terminal");
    }
    use ed25519_dalek::Signer as _;
    use nexus_acp::{
        append_line_durably, compute_kid, verify_receipt_strict, BudgetState, Policy, ReceiptStore,
        Scope, SignError, SinkError,
    };
    use std::path::PathBuf;

    struct FixedClock;

    impl Clock for FixedClock {
        fn now_rfc3339(&self) -> String {
            "2026-12-14T00:00:00Z".to_owned()
        }
    }

    struct NoBudget;

    impl BudgetView for NoBudget {
        async fn snapshot(&self, _scope: Scope<'_>) -> BudgetState {
            BudgetState::Unavailable
        }
    }

    struct TestPolicy;

    impl PolicySource for TestPolicy {
        fn snapshot(&self) -> Option<(Arc<Policy>, String)> {
            Some((Arc::new(Policy::with_roots(vec![])), "00".to_owned()))
        }
    }

    struct TestSigner {
        key: ed25519_dalek::SigningKey,
        kid: String,
    }

    impl ReceiptSigner for TestSigner {
        fn kid(&self) -> String {
            self.kid.clone()
        }
        fn public_key_bytes(&self) -> [u8; 32] {
            self.key.verifying_key().to_bytes()
        }
        fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
            Ok(self.key.sign(payload).to_bytes().to_vec())
        }
    }

    struct RecordingSink {
        lines: Mutex<Vec<Vec<u8>>>,
    }

    impl ReceiptSink for RecordingSink {
        fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
            self.lines
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(receipt_json.to_vec());
            Ok(())
        }
    }

    struct FileSink {
        path: PathBuf,
    }

    impl ReceiptSink for FileSink {
        fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
            append_line_durably(&self.path, receipt_json).map_err(|e| SinkError(e.to_string()))
        }
    }

    fn gate_with_sink(
        sink: Arc<RecordingSink>,
    ) -> PolicyGate<NoBudget, FixedClock, TestPolicy, TestSigner, RecordingSink> {
        let key = ed25519_dalek::SigningKey::from_bytes(&[13u8; 32]);
        let kid = compute_kid(&key.verifying_key().to_bytes());
        PolicyGate::new(
            "tenant",
            Arc::new(NoBudget),
            Arc::new(FixedClock),
            Arc::new(TestPolicy),
            Arc::new(TestSigner { key, kid }),
            sink,
        )
    }

    fn gate_with_file_sink(
        path: PathBuf,
    ) -> PolicyGate<NoBudget, FixedClock, TestPolicy, TestSigner, FileSink> {
        let key = ed25519_dalek::SigningKey::from_bytes(&[13u8; 32]);
        let kid = compute_kid(&key.verifying_key().to_bytes());
        PolicyGate::new(
            "tenant",
            Arc::new(NoBudget),
            Arc::new(FixedClock),
            Arc::new(TestPolicy),
            Arc::new(TestSigner { key, kid }),
            Arc::new(FileSink { path }),
        )
    }

    #[test]
    fn posture_receipt_is_signed_appended_and_chained() {
        let sink = Arc::new(RecordingSink {
            lines: Mutex::new(Vec::new()),
        });
        let gate = gate_with_sink(Arc::clone(&sink));
        let evidence = json!({ "tpm2": true });

        let first = gate
            .emit_posture_receipt(PostureReceiptInput {
                session_id: "sess-posture",
                e_tier: 1,
                i_tier: 0,
                a_tier: 1,
                k_tier: 1,
                platform: "windows-x86_64",
                degraded: true,
                host_is_nested: Some(false),
                probe_evidence: Some(&evidence),
                agent_version: "nexus-sentinel/0.1.0",
            })
            .expect("first posture receipt");
        assert_eq!(first.receipt["kind"], "posture");
        assert_eq!(first.receipt["v"], "1.2");
        assert_eq!(first.receipt["agentVersion"], "nexus-sentinel/0.1.0");
        assert_eq!(first.receipt["seq"], 0);
        assert_eq!(first.receipt["prevHash"], GENESIS_PREV_HASH);
        verify_receipt_strict(&first, Some(GENESIS_PREV_HASH)).unwrap();
        assert_eq!(sink.lines.lock().unwrap().len(), 1);

        let second = gate
            .emit_posture_receipt(PostureReceiptInput {
                session_id: "sess-posture",
                e_tier: 1,
                i_tier: 0,
                a_tier: 2,
                k_tier: 1,
                platform: "windows-x86_64",
                degraded: false,
                host_is_nested: None,
                probe_evidence: None,
                agent_version: "nexus-sentinel/0.1.0",
            })
            .expect("second posture receipt");
        assert_eq!(second.receipt["seq"], 1);
        assert_eq!(second.receipt["agentVersion"], "nexus-sentinel/0.1.0");
        assert_eq!(second.receipt["prevHash"], first.payload_sha256);
        assert!(second.receipt.get("host_is_nested").is_none());
        assert!(second.receipt.get("probe_evidence").is_none());
        verify_receipt_strict(&second, Some(&first.payload_sha256)).unwrap();
        assert_eq!(sink.lines.lock().unwrap().len(), 2);
    }

    #[test]
    fn emitted_posture_receipt_is_reloadable_from_the_evidence_log() {
        let dir = std::env::temp_dir().join(format!("nexus-posture-reload-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let log = dir.join("receipts.jsonl");
        let gate = gate_with_file_sink(log.clone());

        let signed = gate
            .emit_posture_receipt(PostureReceiptInput {
                session_id: "sess-reload",
                e_tier: 1,
                i_tier: 0,
                a_tier: 1,
                k_tier: 1,
                platform: "linux-x86_64",
                degraded: false,
                host_is_nested: None,
                probe_evidence: None,
                agent_version: "nexus-sentinel/0.1.0",
            })
            .expect("posture receipt persisted");

        let chains = ReceiptStore::new(&log).load_last_chains().unwrap();
        assert_eq!(
            chains.get("sess-reload"),
            Some(&(1, signed.payload_sha256.clone()))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn posture_emitter_fails_closed_on_empty_agent_version() {
        let sink = Arc::new(RecordingSink {
            lines: Mutex::new(Vec::new()),
        });
        let gate = gate_with_sink(Arc::clone(&sink));

        let err = gate
            .emit_posture_receipt(PostureReceiptInput {
                session_id: "sess-empty-version",
                e_tier: 1,
                i_tier: 0,
                a_tier: 1,
                k_tier: 1,
                platform: "windows-x86_64",
                degraded: false,
                host_is_nested: None,
                probe_evidence: None,
                agent_version: "",
            })
            .unwrap_err();
        assert_eq!(err, PostureEmitError::EmptyAgentVersion);
        assert!(
            sink.lines.lock().unwrap().is_empty(),
            "nothing must be persisted"
        );

        // The rejected emission must not consume a chain position.
        let signed = gate
            .emit_posture_receipt(PostureReceiptInput {
                session_id: "sess-empty-version",
                e_tier: 1,
                i_tier: 0,
                a_tier: 1,
                k_tier: 1,
                platform: "windows-x86_64",
                degraded: false,
                host_is_nested: None,
                probe_evidence: None,
                agent_version: "nexus-sentinel/0.1.0",
            })
            .expect("valid version emits after a rejected one");
        assert_eq!(signed.receipt["seq"], 0);
        assert_eq!(signed.receipt["prevHash"], GENESIS_PREV_HASH);
    }

    #[test]
    fn session_end_receipt_is_signed_appended_and_chained() {
        let sink = Arc::new(RecordingSink {
            lines: Mutex::new(Vec::new()),
        });
        let gate = gate_with_sink(Arc::clone(&sink));
        let anchor_root = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

        let first = gate
            .emit_session_end_receipt(SessionEndReceiptInput {
                session_id: "sess-close",
                record_count: 5,
                session_hash: "aaaabbbbccccdddd",
                duration_ms: 1234,
                anchor: Some(anchor_root),
            })
            .expect("first session end receipt");
        assert_eq!(first.receipt["kind"], "session_end");
        assert_eq!(first.receipt["v"], "1.2");
        assert_eq!(first.receipt["anchor"], anchor_root);
        assert_eq!(first.receipt["recordCount"], 5);
        assert_eq!(first.receipt["sessionHash"], "aaaabbbbccccdddd");
        assert_eq!(first.receipt["durationMs"], 1234);
        assert_eq!(first.receipt["seq"], 0);
        assert_eq!(first.receipt["prevHash"], GENESIS_PREV_HASH);
        verify_receipt_strict(&first, Some(GENESIS_PREV_HASH)).unwrap();
        assert_eq!(sink.lines.lock().unwrap().len(), 1);
        // The close anchor is recorded for fail-closed enforcement.
        assert_eq!(
            gate.session_close_anchor("sess-close"),
            Some(anchor_root.to_owned())
        );

        let second = gate
            .emit_session_end_receipt(SessionEndReceiptInput {
                session_id: "sess-close",
                record_count: 5,
                session_hash: "aaaabbbbccccdddd",
                duration_ms: 1234,
                anchor: Some(anchor_root),
            })
            .unwrap_err();
        assert_eq!(second, SessionEndEmitError::SessionAlreadyClosed);
        assert_eq!(sink.lines.lock().unwrap().len(), 1);
        // The rejected re-close must not consume a chain position.
        let posture_err = gate
            .emit_posture_receipt(PostureReceiptInput {
                session_id: "sess-close",
                e_tier: 1,
                i_tier: 0,
                a_tier: 1,
                k_tier: 1,
                platform: "windows-x86_64",
                degraded: false,
                host_is_nested: None,
                probe_evidence: None,
                agent_version: "nexus-sentinel/0.1.0",
            })
            .unwrap_err();
        assert_eq!(posture_err, PostureEmitError::SessionClosed);
    }

    #[test]
    fn session_end_anchor_pending_records_no_anchor_claim() {
        let sink = Arc::new(RecordingSink {
            lines: Mutex::new(Vec::new()),
        });
        let gate = gate_with_sink(Arc::clone(&sink));

        // All anchor providers failed: AnchorStatus::Pending -> no anchor claim,
        // never an unsigned local clock.
        let signed = gate
            .emit_session_end_receipt(SessionEndReceiptInput {
                session_id: "sess-pending",
                record_count: 3,
                session_hash: "1111222233334444",
                duration_ms: 567,
                anchor: None,
            })
            .expect("pending session end receipt");
        assert_eq!(signed.receipt["kind"], "session_end");
        // `anchor` is omitted entirely when all providers failed (Pending).
        assert!(signed.receipt.get("anchor").is_none());
        verify_receipt_strict(&signed, Some(GENESIS_PREV_HASH)).unwrap();
        // Nothing recorded: a Pending close leaves no anchor to mismatch against.
        assert!(gate.session_close_anchor("sess-pending").is_none());
        assert_eq!(sink.lines.lock().unwrap().len(), 1);
    }

    #[test]
    fn session_end_close_anchor_mismatch_fails_closed() {
        let sink = Arc::new(RecordingSink {
            lines: Mutex::new(Vec::new()),
        });
        let gate = gate_with_sink(Arc::clone(&sink));
        let recorded_root = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

        gate.emit_session_end_receipt(SessionEndReceiptInput {
            session_id: "sess-mismatch",
            record_count: 1,
            session_hash: "hhhh",
            duration_ms: 10,
            anchor: Some(recorded_root),
        })
        .expect("session end receipt");

        // A replay/truncation attempt presenting a different root must fail closed.
        let err = gate.verify_close_anchor("sess-mismatch", "deadbeefdeadbeef");
        assert!(matches!(
            err,
            Err(SessionEndEmitError::SessionAlreadyClosed)
        ));
        // The recorded root itself verifies.
        assert!(gate
            .verify_close_anchor("sess-mismatch", recorded_root)
            .is_ok());
    }

    #[test]
    fn session_end_close_receipt_is_reloadable_via_load_last_chains() {
        let dir =
            std::env::temp_dir().join(format!("nexus-session-end-reload-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let log = dir.join("receipts.jsonl");
        let gate = gate_with_file_sink(log.clone());

        let signed = gate
            .emit_session_end_receipt(SessionEndReceiptInput {
                session_id: "sess-reload-close",
                record_count: 7,
                session_hash: "rrrrsssstttt",
                duration_ms: 999,
                anchor: Some("ccccddddeeeeffff"),
            })
            .expect("session end receipt persisted");

        let chains = ReceiptStore::new(&log).load_last_chains().unwrap();
        assert_eq!(
            chains.get("sess-reload-close"),
            Some(&(1, signed.payload_sha256.clone()))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
