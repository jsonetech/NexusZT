# OWASP Agentic AI (`ASI01–ASI10`), OWASP LLM 2025 (`LLM01–LLM10`) & MITRE ATLAS Control Matrix

Maps the industry threat taxonomies and NVIDIA governance/runtime concepts (`Verified Agent Skills`, `SkillSpector`, `Skill Cards`, `OpenSSF OMS`, `NeMo Guardrails` 4 rails, `OpenShell`/`NemoClaw`) directly to **NexusZT**'s native pure-Rust crates.

## 1. OWASP Top 10 for Agentic Applications (`ASI01–ASI10`)

| ID | Risk | NexusZT Primary Control(s) |
|---|---|---|
| **ASI01** | Agent Goal Hijack | `nexus-skill-guard::scanner` (`SG-INJ-001`, `SG-INJ-002`), `nexus-artex-intercept::AcpPolicyAdapter`, `nx-perm` deny-priority |
| **ASI02** | Tool Misuse & Exploitation | `nx-tool::PermGatedToolExecutor`, `nexus-skill-guard` (`allowed-tools`), `nexus-acp-wire::PolicyGate` |
| **ASI03** | Identity & Privilege Abuse | `nexus-gateway::policy::guard` (deny-by-default), `nx-signer-service` (K2 custody, denies `LocalSystem`), `ZeroTrust` fail-closed MCP trusted keys |
| **ASI04** | Agentic Supply Chain Vulnerabilities | `nexus-skill-guard` (`agentskills.io` + Skill Card gate + deterministic SHA-256 digest + `SkillSignatureVerifier` OMS SPI), `cargo deny` |
| **ASI05** | Unexpected Code Execution (RCE) | `nx-platform::e2` (`seccomp`+`Landlock` / Windows `JobObject` / Seatbelt), `nx-platform::pty` (fail-closed), Harbor `network="none"` non-root Docker |
| **ASI06** | Memory & Context Poisoning | `nexus-acp` hash-chained receipts, `receipt_ledger.rs` fail-closed corruption scan, `nx-transcript::SpiTranscriptAnchor`, `nexus-artex-traffic::verify_chain` (`hash_prev`) |
| **ASI07** | Insecure Inter-Agent Communication | `nexus-a2a` route policies, `DoubleSigner` (Ed25519 + ML-DSA-65), `nexus-verify` D2/C2SP notes (2-of-3 distinct operators) |
| **ASI08** | Cascading Failures | `nexus-artex-budget::BudgetDispatchGate` (5% wrap-up reserve), `tower-resilience` (circuit breaker, timeout, retry), `nx-agent-core::CancelFlag` |
| **ASI09** | Human-Agent Trust Exploitation | UI review acknowledgement flow (`/admin/acp/review/ack` before recommendation reveal), Skill Card draft placeholder gate (`[VERIFY]`/`[SELECT]`) |
| **ASI10** | Rogue Agents | `nx-assurance` monotonic kill-switch (`L0–L4`, Ed25519 `SignedOverride`), `nx-runtime` honest `probe() < declared()` degradation |

## 2. OWASP Top 10 for LLM Applications (`LLM01–LLM10:2025`)

| ID | Risk | NexusZT Control(s) |
|---|---|---|
| **LLM01:2025** | Prompt Injection | `nexus-skill-guard::scanner` (`SG-INJ-*`), `nexus-artex-intercept::CanaryScanner` (Aho-Corasick) |
| **LLM02:2025** | Sensitive Information Disclosure | `nexus-skill-guard::scanner` (`SG-SEC-*`), `NvidiaSolverConfig` redacted `Debug`, tenant-scoped `ResponseCache` |
| **LLM03:2025** | Supply Chain Vulnerabilities | `deny.toml` permissive-only gate, `0` Dependabot alerts, pinned `@sha256:` Harbor images, `nexus-skill-guard::signing` |
| **LLM04:2025** | Data & Model Poisoning | Deterministic `ZeroTrust` vectors (`-seed`), frozen ACP vectors, `nexus-eval-attest` lineage receipts |
| **LLM05:2025** | Improper Output Handling | Vanilla-JS UI widgets use `textContent` exclusively (zero `innerHTML`) across all 26 widgets |
| **LLM06:2025** | Excessive Agency | `nx-perm` exhaustive truth table (`I3`), `PermGatedToolExecutor`, `nexus-artex-intercept` deny-priority |
| **LLM07:2025** | System Prompt Leakage | `CanaryScanner` (~143,400×) + `SG-SEC-*` rules |
| **LLM08:2025** | Vector & Embedding Weaknesses | Tenant-isolated storage (`TenantScope::for_tenant`), hash-bound receipts |
| **LLM09:2025** | Misinformation | Honest posture degradation (`probe()` vs `declared()`), offline cryptographic verification (`ZeroTrust`) |
| **LLM10:2025** | Unbounded Consumption | `nexus-gateway::BudgetGuard` (`429 Retry-After`), `nexus-artex-budget::BudgetDispatchGate`, 10 MiB body limit |

## 3. MITRE ATLAS Key Technique Mapping

| Technique | Name | Detection / Defense in NexusZT |
|---|---|---|
| `AML.T0051` | LLM Prompt Injection | `nexus-skill-guard` (`SG-INJ-001/002`), `CanaryScanner` |
| `AML.T0020` | Training Data Poisoning | Pinned evaluation datasets + deterministic seed vectors |
| `AML.T0024` | Exfiltration via ML Inference | `BudgetGuard`, tenant-scoped caches, `SG-SEC-*` redaction |
| `AML.T0044` | Full ML Model Access | Credential proxy separation (`<NAME>_FILE` secret mounts, `nx-signer-service`) |

## 4. Conceptual Alignment (Zero Python Runtime in Gateway)

- **NeMo Guardrails 4 rails (`input` / `output` / `tool` / `retrieval`):** implemented natively in Rust via `nexus-gateway` middleware (`input`), XSS-safe UI / `CanaryScanner` (`output`), `nx-tool::PermGatedToolExecutor` + `nexus-artex-intercept` (`tool`), and `TenantScope` + `SafeFileResolver` (`retrieval`).
- **OpenShell / NemoClaw isolation:** aligned with `nx-platform::e2` native probes (`seccomp`+`Landlock`, Windows `JobObject`+`AppContainer`, macOS Seatbelt) and `nexus-eval-runner` hardened Docker flags (`--network=none`, `--read-only`, `--cap-drop=ALL`).
