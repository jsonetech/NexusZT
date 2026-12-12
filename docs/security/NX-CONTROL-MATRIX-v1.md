# NEXUS-ZT / `nexus-acp` — Control Matrix v1

| ID | Control | Blocks Release | Current Evidence |
|---|---|---|---|
| `NX-CORE-001` | `breaker_open` never yields `allow` | Yes | `golden_vectors.rs` |
| `NX-CORE-002` | `budget/policy unavailable`, `sign_failed`, `sink_full` → `ask` | Yes | `golden_vectors.rs`, `wire_lanes.rs` |
| `NX-CORE-003` | Every known `ToolKind` maps to an explicit rule | Yes | `f1_all_spec_tool_kinds_never_fall_through_to_d1_unknown_kind` |
| `NX-RCPT-001` | Zero-float canonicalization, duplicate keys rejected | Yes | `canonical_strict_str` + `golden_vectors.rs` |
| `NX-RCPT-004` | 13 frozen `v1.1` vectors verify in Rust and Python | Yes | `golden_v1_1.json`, `verify_acp_vectors.py` |
| `NX-RCPT-006` | Failed boot KAT prevents gate creation | Yes | `PolicyGate::try_new` |
| `NX-RCPT-007` | Hash-chain continuity & torn-tail recovery | Yes | `wire_lanes.rs` |
| `NX-RCPT-008` | Dual `v1.1`/`v1.2` dispatch with cross-domain rejection | Yes | `v1_2_dual_dispatch_and_cross_domain_rejection` |
| `NX-WIRE-001` | Pass-through preserves `_meta` and unknown fields | Yes | `wire_lanes.rs` |
| `NX-WIRE-004` | Zero non-protocol writes to `stdout` | Yes | `acp_preflight.rs`, 3-lane TCK |
| `NX-AUDIT-001` | Unpermissioned `fs/*`/`terminal/*` emit `observation` (`decidedBy: "agent"`) | Yes | `wire_lanes.rs` |
| `NX-AUDIT-002` | `elicitation/create` gated as permission | Yes | `golden_vectors.rs` |
| `NX-AUDIT-003` | Shadow `Observe` records real `policyVerdict` + human `finalOutcome` | Yes | `wire_lanes.rs` |
| `NX-AUDIT-004` | Live mode transition updates `policyHash` + emits `K0.mode_transition` | Yes | `wire_lanes.rs` |
| `NX-AUDIT-005` | Fork/subagent chain isolation + replay dedup (`requestHash` + `policyHash`) | Yes | `wire_lanes.rs` |
| `NX-AUDIT-007` | Dynamic binding violation detected (`O3.binding_violation` + `decisionRef`) | Yes | `binding_violation_detected_when_executed_target_differs_from_approved` |
| `NX-AUDIT-008` | Sink overflow emits signed `G1.audit_gap` on recovery | Yes | `observation_sink_overflow_emits_signed_audit_gap_on_recovery` |
| `NX-PUB-001` | `authMethods` declared in `initialize` (`type: "terminal"`) | Yes (listing) | `acp_preflight.rs` |
| `NX-CONF-001` | 3-lane TCK against **real** agent before production | Yes (deploy) | Pending real-agent run |
