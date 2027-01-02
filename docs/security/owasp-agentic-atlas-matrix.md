# OWASP Agentic AI (`ASI01-ASI10`), OWASP LLM 2025 (`LLM01-LLM10`) & MITRE ATLAS Control Matrix

> **Provenance & verification cut:** 2027-01-01, verified against **NexusZT @ 80bb692** and **ZeroTrust @ 8835287**.
> All control claims below are scoped to controls actually implemented in this repository. References to
> `Verified Agent Skills`, `SkillSpector`, `Skill Cards`, `OpenSSF OMS`, `NeMo Guardrails` 4 rails, and
> `OpenShell`/`NemoClaw` are **conceptual industry alignment references only**, not implemented controls
> in NexusZT. Where NexusZT has an analogous native mechanism, it is named explicitly.
>
> **Permission-evaluation caveat:** `nx-perm/src/lib.rs:196` inserts `Action::Ask` rules into
> `bypass_rules`, and `nx-perm/src/lib.rs:225-226` documents that a stage-4 bypass rule may override a
> stage-1 `Deny`. Therefore `nx-perm` must NOT be described as having absolute "deny-priority";
> deny-first evaluation is not equivalent to unconditional deny precedence.

Maps industry threat taxonomies (`ASI01-ASI10`, `LLM01-LLM10:2025`, MITRE ATLAS) to **NexusZT**'s
native pure-Rust crates, distinguishing implemented controls from conceptual alignment.

## 1. OWASP Top 10 for Agentic Applications (`ASI01-ASI10`)

| ID | Risk | NexusZT Primary Control(s) |
|---|---|---|
| **ASI01** | Agent Goal Hijack | `nexus-skill-guard::scanner` (`SG-INJ-001`, `SG-INJ-002`), `nexus-artex-intercept::AcpPolicyAdapter`, `nx-perm` deny-first evaluation (bypass may override — see caveat above) |
| **ASI02** | Tool Misuse & Exploitation | `nx-tool::PermGatedToolExecutor`, `nexus-skill-guard` (`allowed-tools`), `nexus-acp-wire::PolicyGate` |
| **ASI03** | Identity & Privilege Abuse | `nexus-gateway::policy::guard` (deny-by-default), `nx-signer-service` (K2 custody, denies `LocalSystem`), ZeroTrust fail-closed MCP startup-only trusted keys |
| **ASI04** | Agentic Supply Chain Vulnerabilities | `nexus-skill-guard` (deterministic SHA-256 digest + `SkillSignatureVerifier` OMS SPI), `cargo deny` |
| **ASI05** | Unexpected Code Execution (RCE) | `nx-platform::e2` (Linux `prctl(PR_SET_NO_NEW_PRIVS)` + `/proc/self/status` seccomp probe; Windows `JobObject`; macOS Seatbelt — **no Landlock or AppContainer**), `nx-platform::pty` (fail-closed), `nexus-eval-runner` hardened Docker (`--network none --read-only --cap-drop ALL --user 65534:65534`) |
| **ASI06** | Memory & Context Poisoning | `nexus-acp` hash-chained receipts, `receipt_ledger.rs` fail-closed corruption scan, `nx-transcript::SpiTranscriptAnchor`, `nexus-artex-traffic::verify_chain` (`hash_prev`) |
| **ASI07** | Insecure Inter-Agent Communication | `nexus-a2a` tenant isolation + closed 3-skill set (no cryptographic peer authentication), `DoubleSigner` (Ed25519 + ML-DSA-65), `nexus-verify` D2/C2SP notes (2-of-3 distinct operators) |
| **ASI08** | Cascading Failures | `nexus-artex-budget::BudgetDispatchGate` (5% wrap-up reserve), `tower-resilience` (circuit breaker, timeout, retry), `nx-agent-core::CancelFlag` |
| **ASI09** | Human-Agent Trust Exploitation | UI review acknowledgement flow (`/admin/acp/review/ack` before recommendation reveal), Skill Card draft placeholder gate (`[VERIFY]`/`[SELECT]`) |
| **ASI10** | Rogue Agents | `nx-assurance` monotonic kill-switch (`L0-L3`: Operational=0, Throttled=1, PassThrough=2, Quarantined=3; Ed25519 `SignedOverride`), `nx-runtime` honest `probe() < declared()` degradation |

## 2. OWASP Top 10 for LLM Applications (`LLM01-LLM10:2025`)

| ID | Risk | NexusZT Control(s) |
|---|---|---|
| **LLM01:2025** | Prompt Injection | `nexus-skill-guard::scanner` (`SG-INJ-*`), `nexus-artex-intercept::CanaryScanner` (canary/secret detector — see LLM07 qualification) |
| **LLM02:2025** | Sensitive Information Disclosure | `nexus-skill-guard::scanner` (`SG-SEC-*`), `NvidiaSolverConfig` redacted `Debug`; **OPEN RISK:** `ResponseCache` is process-global, keyed only by `sha256(model || '\0' || normalized_prompt)` (`crates/nexus-gateway/src/response_cache.rs:45-50,69-81`), with a single `Mutex<Connection>` and one `Arc<ResponseCache>` in `AppState` — a potential cross-tenant cache isolation gap, **not** a tenant-scoped cache |
| **LLM03:2025** | Supply Chain Vulnerabilities | `deny.toml` permissive-only gate (Dependabot alert count **unverified offline** — no claim made), pinned `@sha256:` Harbor images, `nexus-skill-guard::signing` |
| **LLM04:2025** | Data & Model Poisoning | Deterministic ZeroTrust vectors (`-seed`), frozen ACP vectors, `nexus-eval-attest` lineage receipts |
| **LLM05:2025** | Improper Output Handling | Vanilla-JS UI widgets use `textContent` exclusively (zero `innerHTML`) across all **31** widgets (`ui/registry.json`, `AGENTS.md`) |
| **LLM06:2025** | Excessive Agency | `nx-perm` exhaustive truth table (`I3`), `PermGatedToolExecutor`, `nexus-artex-intercept` deny-priority (subject to `nx-perm` bypass caveat above) |
| **LLM07:2025** | System Prompt Leakage | `SG-SEC-*` rules; `CanaryScanner` is a **secret/canary detector** (`crates/nexus-artex-intercept/src/canary.rs:11-75`, Aho-Corasick over canary secret bytes returning only an opaque `reference_id` such as `canary-0`) — a canary-leak detection control, **not** a system-prompt-leakage control |
| **LLM08:2025** | Vector & Embedding Weaknesses | Tenant-isolated storage (`TenantScope::for_tenant`), hash-bound receipts |
| **LLM09:2025** | Misinformation | Honest posture degradation (`probe()` vs `declared()`), offline cryptographic verification (ZeroTrust) |
| **LLM10:2025** | Unbounded Consumption | `nexus-gateway::BudgetGuard` (`429 Retry-After`), `nexus-artex-budget::BudgetDispatchGate`, 10 MiB body limit |

## 3. MITRE ATLAS Key Technique Mapping

| Technique | Name | Detection / Defense in NexusZT |
|---|---|---|
| `AML.T0051` | LLM Prompt Injection | `nexus-skill-guard` (`SG-INJ-001/002`); `CanaryScanner` is a secret/canary detector, not a prompt-injection control |
| `AML.T0020` | Training Data Poisoning | Pinned evaluation datasets + deterministic seed vectors |
| `AML.T0024` | Exfiltration via ML Inference | `BudgetGuard`, `SG-SEC-*` redaction; **global (non-tenant-scoped) `ResponseCache` is an open cross-tenant isolation risk** |
| `AML.T0044` | Full ML Model Access | `<NAME>_FILE` secret mounts (seed-file precedence in `bootstrap.rs::load_seed_hex()`) and `nx-signer-service` K2 custody; **no credential proxy exists** in this repository |

## 4. Conceptual Alignment (Zero Python Runtime in Gateway)

- **NeMo Guardrails 4 rails (`input` / `output` / `tool` / `retrieval`) — conceptual reference only, not implemented as NeMo rails:**
  analogous native Rust surfaces are `nexus-gateway` middleware (`input`), XSS-safe UI / `CanaryScanner` (`output`),
  `nx-tool::PermGatedToolExecutor` + `nexus-artex-intercept` (`tool`), and `TenantScope` + `SafeFileResolver` (`retrieval`).
- **OpenShell / NemoClaw isolation — conceptual reference only, not implemented as OpenShell/NemoClaw:**
  analogous native mechanisms are `nx-platform::e2` (Linux `prctl(PR_SET_NO_NEW_PRIVS)` + `/proc/self/status`
  seccomp probe, Windows `JobObject`, macOS Seatbelt; **no Landlock, no AppContainer**) and
  `nexus-eval-runner` hardened Docker invocation (`--network none --read-only --cap-drop ALL
  --user 65534:65534`, `crates/nexus-eval-runner/src/sandbox.rs:65-89`).

## 5. Verified corrections (cut 2027-01-01)

| Original claim | Correction | Evidence |
|---|---|---|
| "all 26 widgets" | 31 widgets | `ui/registry.json`, `AGENTS.md` |
| `nx-platform::e2` has `seccomp`+`Landlock` / Windows `JobObject`+`AppContainer` | Linux `prctl(PR_SET_NO_NEW_PRIVS)` + `/proc/self/status` seccomp probe, Windows `JobObject` only, macOS Seatbelt; zero `AppContainer` / `Landlock` implementations | `crates/nx-platform/src/e2.rs:65-87`; `AppContainer` has 0 matches in `crates/**/*.rs` |
| "tenant-scoped `ResponseCache`" | Process-global cache keyed only by `sha256(model \|\| '\0' \|\| normalized_prompt)`, single `Mutex<Connection>`, one `Arc<ResponseCache>` in `AppState`; flagged as open cross-tenant isolation risk | `crates/nexus-gateway/src/response_cache.rs:45-50,69-81` |
| "0 Dependabot alerts" | Removed; offline-unverifiable | — |
| `CanaryScanner` mapped to `LLM07` System Prompt Leakage | Requalified as secret/canary detector returning opaque `reference_id`, not a prompt-leakage control; `AML.T0051` mapping likewise qualified | `crates/nexus-artex-intercept/src/canary.rs:11-75` |
| Harbor `network="none"` | Actual flags are `--network none --read-only --cap-drop ALL --user 65534:65534` | `crates/nexus-eval-runner/src/sandbox.rs:65-89` |
| `L0-L4` kill-switch | `L0-L3` (`Operational=0`, `Throttled=1`, `PassThrough=2`, `Quarantined=3`) | `crates/nx-assurance/src/kill.rs:9-15` |
| `nexus-a2a` "route policies" | Tenant isolation + closed 3-skill set; no cryptographic peer auth | `AGENTS.md`, `crates/nexus-a2a` |
| `AML.T0044` "Credential proxy separation" | `<NAME>_FILE` seed-file mount, no credential proxy | `bootstrap.rs::load_seed_hex()` |
| NeMo 4 rails, `Verified Agent Skills` presented as implemented | Conceptual references only | `AGENTS.md` |
| Implicit absolute "deny-priority" | `Action::Ask` added to `bypass_rules`; stage-4 bypass can override stage-1 `Deny` | `crates/nx-perm/src/lib.rs:196,225-226` |
