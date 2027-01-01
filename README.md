# NEXUS-ZT — Drop-In Trust Layer & Verifiable Receipts for AI Agents

[![NexusZT production attestations](https://nexus-zt-attestation-counter.sonet-bcn.workers.dev/v1/counter/badge.svg)](docs/attestation-counter.md)

> **Plug-and-play fail-closed guardrails and tamper-evident proof for autonomous AI agents — without migrating your infrastructure.**
> Point your existing agents at `nexus-gateway` as an HTTP sidecar; every action gets policy-gated and cryptographically receipted so any auditor can verify it offline with [ZeroTrust](https://github.com/jsonetech/ZeroTrust).

## Why Not Just Kong, Cloudflare, or Observability Logs?

| Capability | Classic API Gateways (Kong / Apigee / Cloudflare) | LLM Observability (Logs / Traces) | **NexusZT + ZeroTrust** |
|---|---|---|---|
| Rate limits, routing, WAF | ✅ Yes | ❌ No | Complementary (sit behind or next to them) |
| Fail-closed gate for agent tool calls (`MCP` / `A2A`) | ⚠️ Generic HTTP rules | ❌ Post-hoc only | ✅ Signed policy gate (`nexus-sentinel` + ACP) |
| SSRF / DNS-rebinding & egress pinning | ⚠️ Partial | ❌ No | ✅ `PinnedResolver` at socket boundary |
| Tamper-evident, append-only receipts (`RFC 9162`) | ❌ Mutable logs | ❌ Mutable DB | ✅ Merkle log + Ed25519 / optional ML-DSA-65 |
| **Offline verification without trusting the server** | ❌ No | ❌ No | ✅ 7 independent `ZeroTrust` clients (fail-closed exit codes) |
| **Infrastructure migration required** | Often yes | SDK inside app | **No — drop-in HTTP sidecar / CLI** |

## Connect in 5 Minutes (Keep Your Current Infra)

Pick **one switch** — you do not need to deploy the whole platform or touch the UI to start:

### 1. Drop-in HTTP Sidecar (recommended for existing agent fleets)
Run `nexus-gateway` next to your current backend using a minimal sidecar config (see [`config/nexus-zt.sazn-sidecar.toml`](config/nexus-zt.sazn-sidecar.toml) — 27 lines, HTTP-only, registration disabled):

```sh
export NEXUS_ZT_TOKEN="replace-with-shared-bearer-token"
export NEXUS_ZT_CONFIG="config/nexus-zt.sazn-sidecar.toml"
cargo run --locked -p nexus-gateway --bin nexus-gateway

# Verify liveness & readiness (public)
curl -sf http://127.0.0.1:3002/health
curl -sf http://127.0.0.1:3002/readyz
```

Keep your existing LLM providers, orchestrators, and databases; route sensitive calls through the sidecar with `Authorization: Bearer $NEXUS_ZT_TOKEN`.

### 2. Local Single-Node Evaluation (UI + API)
```sh
git clone https://github.com/jsonetech/NexusZT.git
cd NexusZT
export NEXUS_ZT_TOKEN="dev-operator-token-change-me"
cargo run --locked -p nexus-gateway --bin nexus-gateway   # default port 8080
curl -sf http://127.0.0.1:8080/health
```

### 3. Independent Offline Verification (Auditors & CI)
Export an Evidence Pack (`checkpoint.note`/`json`, `root.bin`, `witness-keys`) and verify it **offline** with any of the 7 [ZeroTrust](https://github.com/jsonetech/ZeroTrust) clients (Go, TypeScript, Python, C#, Java, C, Swift). Every verifier fails closed with explicit exit codes (`0` = verified, nonzero = reject).

> **Optional enterprise modules** (only when you need them): `--features postgres,a2a` for Active-Passive PostgreSQL HA + A2A v1 `AgentExecutor`, `-p nx-signer-service --features vault` for Vault/OpenBao Transit custody, and S3 Object Lock `COMPLIANCE` WORM archival.

## Who It's For

- **Engineering teams running agents 24/7** who want fail-closed policy gates, SSRF protection, and `BudgetGuard` limits without rewriting their stack.
- **Regulated teams & compliance leads** preparing for EU AI Act obligations (**Annex III high-risk: 2 Dec 2027**; **Annex I: 2 Aug 2028**; **Art. 50 transparency: 2 Aug 2026**).
- **Independent auditors** who need mathematically verifiable Evidence Packs they can check offline without trusting the operator's database.

## What's Done vs. What's Not (Honest Status)

| Capability | Status | Notes |
|---|---|---|
| RFC 9162 Merkle receipts + canonical v1.2 bytes | ✅ Done | `nexus-acp` (dependency-free, `forbid(unsafe_code)`) |
| Ed25519 + ML-DSA-65 `DoubleSigner` + `SaltedCommitment` | ✅ Done | `*_FILE` secret mounts, encrypted salts at rest |
| RFC 3161 TSA anchoring (nonce, CRL sig, OCSP) | ✅ Done | `POST /v1/anchor`, `GET /v1/anchor/status` |
| D2/C2SP checkpoints (76B `0x04`, 2432B `0x06`, `cosignature/v1`) | ✅ Done | Cross-repo verified against all 7 `ZeroTrust` clients |
| Evidence Plane (`ReceiptKind 8..=13`, 16 `/v1/evidence/*` routes, 4 UI widgets) | ✅ Done | Zero-float basis points, Art. 14 anti-anchoring, retention ratchet |
| Full tenant-isolated `nexus-a2a` `AgentExecutor` (`--features a2a`) | ✅ Done | `/.well-known/agent-card.json`, `POST /a2a/jsonrpc`, `ANY /a2a/rest/{*path}` |
| Custody (`nx-signer-service`: `NXKEY1:` + Vault/OpenBao Transit) & OS E2 sandbox | ✅ Done | Framed IPC, Win32 Job Object, Linux `no_new_privs` |
| Active-Passive PostgreSQL HA (`--features postgres`, migrations `0001..0007`) | ✅ Done | Advisory lock, `fencing_epoch`, RLS, 0% SQLite on HTTP auth/layout routes, `--migrate-sqlite-to-postgres` |
| Zero-dep S3 Object Lock `COMPLIANCE` archival & off-site backups | ✅ Done | Verified live against `rustfs/rustfs:latest` (`worm_bucket_uri` + `POST /admin/backup`) |
| Anonymous global attestation counter (`services/attestation-counter/`) | ✅ Done | Deployed live on Cloudflare Worker + SQLite DO; opt-in `[telemetry]` reporter in `nexus-gateway` (starts at `0`) |
| Pure WASM verifier verifying ML-DSA-65/ML-DSA-44 math | ⚠️ Partial | Strictly verifies Ed25519; reports `NotChecked` / `MlDsaUnavailable` for PQ slots |
| Independent external crypto audit / pentest / SOC 2 / ISO 27001 | ❌ Not yet | Required before claiming commercial enterprise compliance certification |
| Published GitHub Releases & signed multi-OS installers | ❌ Not yet | Release workflow targets Windows x64 only; no tag published yet |
| `AppState::new()` skipping local `tenants.sqlite3` init in HA mode | ❌ Not yet | HTTP auth/layout routes use Postgres; startup still initializes fallback handle |
| FIPS 140-3 validated runtime (`fips_enabled`) | ❌ Not yet | Defaults to `false` in shipped configs |

"v5.0" names the product generation (the `nexus-zt-v5` service and `config/nexus-zt-v5.toml`). `nexus-gateway` is version 0.1.0 (the workspace version), which is what `GET /health` reports; several newer crates (`nx-*`, `xtask`) are still 0.0.0.

---

## Architecture Overview

```mermaid
flowchart LR
    Client["Client / Agent"] -->|"Bearer Auth + Timeout + 10 MiB Limit"| GW["nexus-gateway (Axum + tower-resilience)"]
    GW -->|"/v1/chat/completions"| CTX["nexus-context (FormatArbiter + PromptPreprocessor)"]
    GW -->|"TOON / JSON / YAML prompt"| AG["nexus-agent (Strands + BudgetGuard)"]
    GW -->|"Upstream LLM"| PRV["nexus-providers (NvidiaKimiClient)"]
    GW -->|"Durable Step"| DUR["nexus-durable (SQLite agentscope-durable)"]
    GW --> SEC["nexus-secrets (SecretProvider + Basil broker client)"]
    GW --> AUTH["nexus-auth (rusqlite + ChaCha20-Poly1305)"]
    GW --> NET["nexus-network (WireGuard gotatun + Shadowsocks, validation only)"]
    GW --> CRY["nexus-crypto (aws-lc-rs TLS/PQC + ECDSA + Ed25519)"]
    GW -->|"/admin/acp*, acp, acp-agent"| ACP["nexus-acp, nexus-acp-wire, nexus-acp-nexus (permission gate, signed receipts, hub)"]
    GW -->|"acp, acp-agent, posture, verify (delegates)"| SENT["nexus-sentinel (separate ACP / enforcement binary)"]
    GW -->|"/admin/acp/posture"| RT["nx-runtime (honest posture probe + signed receipts)"]
    SENT --> ACP
    SENT --> RT
    RT --> PLAT["nx-platform (OS adapters)"]
    DESK["apps/nexus-desktop (Tauri shell, separate workspace)"] -->|"starts / stops the gateway process"| GW
    GW -->|"/ui (embedded)"| UI["Control Center (ui/ + nexus-context-wasm module)"]
```

## Architecture Diagrams (16 Native Mermaid Diagrams)

> **Why Mermaid in `README.md`?** GitHub renders `mermaid` blocks **natively** (zero committed SVGs, zero external CDNs). GitHub does **not** render PlantUML (`.puml`) natively. The lightweight PlantUML source files stay in [`docs/diagrams/`](docs/diagrams/) (`26.4 KB` total, replacing `1.24 MB` of unreadable Graphviz SVGs) for local IDE/CLI UML rendering and are validated by `bash scripts/docs/check-diagrams.sh`.

### 1. Complete Architecture

Source: [`docs/diagrams/complete-architecture.puml`](docs/diagrams/complete-architecture.puml)

```mermaid
flowchart TB
    subgraph Root["Workspace Root & Desktop"]
        XTASK["xtask (arch gate + ACP TCK)"]
        DESK["apps/nexus-desktop (Tauri 2, separate workspace)"]
    end

    subgraph Inv["Invariant Layer (Portable / Pure)"]
        ACP["nexus-acp (dependency-free, Apache-2.0): policy, Merkle RFC 9162, Anchor SPI, VerifyPolicy, MTC, SaltedCommitment"]
        ASS["nx-assurance (no_std): E/I/A/K tiers, kill switch, quorum, CUSUM/EWMA"]
        CT["nx-crypto-ct (no_std, forbid unsafe): ct_eq, SecretKeyBytes"]
        FMT["libs/nx-receipt-format (isolated): v1.1 / v1.2 schema"]
    end

    subgraph Mech["Mechanism & Custody"]
        PLAT["nx-platform (single OS adapter crate)"]
        RT["nx-runtime (probe vs declared posture)"]
        K2["nx-signer-service (K2 IPC + ACL, denies LocalSystem)"]
    end

    subgraph AcpWasm["ACP, Verification & WASM"]
        WIRE["nexus-acp-wire (PolicyGate + proxy)"]
        NEXUS["nexus-acp-nexus (FileReceiptSink, lease/fencing)"]
        FFI["nexus-acp-ffi (C ABI, bounded unsafe)"]
        VER["nexus-verify (D2 C2SP 2432B, pq_signature)"]
        VWASM["nexus-verify-wasm (browser WASM)"]
        CTX["nexus-context (TOON 53-pattern engine)"]
        CWASM["nexus-context-wasm (browser WASM)"]
    end

    subgraph Svc["Shared Gateway Services"]
        CORE["nexus-core (Config, tsa, transparency)"]
        CRY["nexus-crypto (aws-lc-rs, Ed25519, ML-DSA-65)"]
        AUTH["nexus-auth (SQLite ChaCha20-Poly1305)"]
        DUR["nexus-durable (SQLite DurableBackend)"]
        AG["nexus-agent (Strands + BudgetGuard)"]
        PRV["nexus-providers (NvidiaKimiClient)"]
        SEC["nexus-secrets (SecretProvider + Basil gRPC)"]
        NET["nexus-network (WireGuard/Shadowsocks validation)"]
        BRW["nexus-browser (library, unwired)"]
        MCP["nexus-mcp (read-only MCP server)"]
    end

    subgraph Bin["Binaries & Embedded UI"]
        SENT["nexus-sentinel (P2-09: no net/secrets/browser)"]
        GW["nexus-gateway (Axum, TSA, DoubleSigner, LandmarkScheduler, UI script-src self)"]
    end

    subgraph Ext["External Trust & Verifiers"]
        TSA["RFC 3161 TSA"]
        TRANS["Transparency Repos (GitHub / CT / S3-R2)"]
        ZT["ZeroTrust Go 1.27 (crypto/mldsa ML-DSA-44 2420B)"]
    end

    DESK -.->|"manages process"| GW
    WIRE --> ACP
    NEXUS --> ACP
    NEXUS --> WIRE
    FFI --> ACP
    VER --> ACP
    VWASM --> VER
    CWASM --> CTX
    PLAT --> ASS
    RT --> ASS
    RT --> PLAT
    RT --> ACP
    RT --> WIRE
    K2 --> ASS
    K2 --> CT
    AG --> CORE
    AG --> ACP
    AG --> SEC
    AUTH --> CORE
    DUR --> CORE
    NET --> CORE
    SEC --> CORE
    BRW --> CORE
    SENT --> ACP
    SENT --> WIRE
    SENT --> NEXUS
    SENT --> RT
    SENT --> FMT
    GW --> SENT
    GW --> CORE
    GW --> CRY
    GW --> AUTH
    GW --> DUR
    GW --> AG
    GW --> PRV
    GW --> SEC
    GW --> NET
    GW --> CTX
    GW --> MCP
    GW --> VER
    GW --> ACP
    GW --> WIRE
    GW --> NEXUS
    GW --> RT
    GW --> TSA
    GW --> TRANS
    GW -.->|"D2/C2SP checkpoint.note"| ZT
    XTASK -.->|"arch gates"| ACP
    XTASK -.->|"arch gates"| ASS
    XTASK -.->|"arch gates"| CT
    XTASK -.->|"arch gates"| FMT
    XTASK -.->|"P2-09"| SENT
```

### 2. Crate Dependency Graph

Source: [`docs/diagrams/crate-dependencies.puml`](docs/diagrams/crate-dependencies.puml)

```mermaid
flowchart LR
    subgraph Roots["No Internal Deps"]
        ACP["nexus-acp"]
        ASS["nx-assurance"]
        CT["nx-crypto-ct"]
        FMT["nx-receipt-format"]
        CORE["nexus-core"]
        CRY["nexus-crypto"]
        CTX["nexus-context"]
        PRV["nexus-providers"]
        MCP["nexus-mcp"]
    end

    subgraph Mid["Adapters & Mechanisms"]
        WIRE["nexus-acp-wire"]
        NEXUS["nexus-acp-nexus"]
        FFI["nexus-acp-ffi"]
        VER["nexus-verify"]
        VWASM["nexus-verify-wasm"]
        CWASM["nexus-context-wasm"]
        PLAT["nx-platform"]
        RT["nx-runtime"]
        K2["nx-signer-service"]
        AUTH["nexus-auth"]
        DUR["nexus-durable"]
        SEC["nexus-secrets"]
        NET["nexus-network"]
        BRW["nexus-browser"]
        AG["nexus-agent"]
    end

    subgraph Top["Binaries & Gates"]
        SENT["nexus-sentinel (no net/sec/browser)"]
        GW["nexus-gateway"]
        XTASK["xtask"]
    end

    WIRE --> ACP
    NEXUS --> ACP
    NEXUS --> WIRE
    NEXUS --> CRY
    FFI --> ACP
    VER --> ACP
    VWASM --> VER
    CWASM --> CTX
    PLAT --> ASS
    RT --> ASS
    RT --> PLAT
    RT --> ACP
    RT --> WIRE
    K2 --> ASS
    K2 --> CT
    AUTH --> CORE
    DUR --> CORE
    SEC --> CORE
    NET --> CORE
    BRW --> CORE
    AG --> CORE
    AG --> ACP
    AG --> SEC
    SENT --> ACP
    SENT --> WIRE
    SENT --> NEXUS
    SENT --> RT
    SENT --> FMT
    GW --> SENT
    GW --> ACP
    GW --> WIRE
    GW --> NEXUS
    GW --> AG
    GW --> AUTH
    GW --> CTX
    GW --> CORE
    GW --> CRY
    GW --> DUR
    GW --> NET
    GW --> PRV
    GW --> SEC
    GW --> MCP
    GW --> VER
    GW --> RT
    GW --> ASS
```

<details>
<summary><strong>3. Workspace Architecture (Layers &amp; Boundaries)</strong></summary>

Source: [`docs/diagrams/workspace-architecture.puml`](docs/diagrams/workspace-architecture.puml)

```mermaid
flowchart LR
    subgraph Inv["Invariant Layer"]
        ACP["nexus-acp (dependency-free)"]
        ASS["nx-assurance (no_std)"]
        CT["nx-crypto-ct (no_std)"]
        FMT["libs/nx-receipt-format (isolated)"]
    end
    subgraph Mech["Mechanism Layer"]
        PLAT["nx-platform (OS adapters)"]
        RT["nx-runtime (probe vs declared)"]
    end
    subgraph Cust["Custody (K2)"]
        K2["nx-signer-service (IPC + ACL)"]
    end
    subgraph Bin["Binaries & Browser WASM"]
        SENT["nexus-sentinel (P2-09 clean)"]
        GW["nexus-gateway (Axum, TSA, DoubleSigner, UI)"]
        VWASM["nexus-verify-wasm (2420B ML-DSA-44, pq_signature)"]
    end
    SENT --> FMT
    SENT --> RT
    RT --> ACP
    RT --> PLAT
    PLAT --> ASS
    RT --> ASS
    K2 --> ASS
    K2 --> CT
    GW --> RT
    GW --> SENT
    GW --> VWASM
```

</details>

<details>
<summary><strong>4. Type Hierarchy (Receipts, Crypto Agility, Anchor &amp; Assurance)</strong></summary>

Source: [`docs/diagrams/type-hierarchy.puml`](docs/diagrams/type-hierarchy.puml)

```mermaid
classDiagram
    class SignedReceipt {
        +Value receipt
        +String payload_sha256
        +String signature_hex
        +String public_key_hex
        +String kid
        +String alg
        +Option_Vec_SignatureSlot signature_slots
    }
    class SignatureSlot {
        +u32 alg
        +bytes32 key_id
        +u64 signed_at
        +Vec~u8~ bytes
    }
    class AlgorithmId {
        <<enumeration>>
        Ed25519
        MlDsa44
        MlDsa65
        MlDsa87
    }
    class CheckpointV2 {
        +u64 tree_size
        +bytes32 root
        +Vec~SignatureSlot~ signatures
    }
    class SaltedCommitment {
        +bytes32 salt
        +bytes32 commitment
        +verify(secret) bool
    }
    class DoubleSigner {
        +sign(checkpoint, ts) CheckpointV2
        +sign_digest(digest, ts) Vec~SignatureSlot~
        +ml_dsa_key_id() bytes32
        +signing_algorithms() Vec~str~
    }
    class AnchorStatusSnapshot {
        +bool ok
        +u64 anchored_at
        +Option~u64~ tree_size
        +Option~String~ root_hex
        +Option~String~ tsa_token_hex
        +Option~String~ error
    }
    class LandmarkStatus {
        +Option~u64~ last_published_at
        +Option~u64~ last_tree_size
        +Option~u64~ interval_secs
        +Vec~TransparencyTargetStatus~ targets
    }
    class CheckResult {
        +str id
        +CheckStatus status
        +Option~VerifyCode~ code
        +String detail
    }
    SignedReceipt *-- SignatureSlot
    CheckpointV2 *-- SignatureSlot
    SignatureSlot --> AlgorithmId
    DoubleSigner ..> CheckpointV2
    DoubleSigner ..> SignatureSlot
```

</details>

<details>
<summary><strong>5. Receipt Evidence Chain (Hash Chain, Merkle, TSA, D2/C2SP &amp; Landmarks)</strong></summary>

Source: [`docs/diagrams/receipt-evidence-chain.puml`](docs/diagrams/receipt-evidence-chain.puml)

```mermaid
flowchart LR
    subgraph Chain["Hash-Chained Receipts (Ed25519 + ML-DSA-65)"]
        R0["Receipt seq=0 (GENESIS)"]
        R1["Receipt seq=1 (prev=H0)"]
        RK["Receipt seq=k (prev=H{k-1})"]
        SEND["SessionEnd Receipt"]
    end
    subgraph Merkle["RFC 9162 Merkle Log"]
        L["Leaves: SHA-256(0x00 || canonical)"]
        N["Nodes: SHA-256(0x01 || l || r)"]
        CP["Checkpoint (tree_size, root)"]
    end
    subgraph Anchor["External Trust (nexus-gateway)"]
        TSA["TsaAnchor RFC 3161 (POST /v1/anchor)"]
        D2["D2/C2SP Note (0x04 64B / 0x06 2432B)"]
        SCHED["LandmarkScheduler (GET /v1/landmarks/status)"]
        FILE["FileCheckpointAnchor (JSONL)"]
    end
    subgraph Verifiers["Offline Verifiers"]
        WASM["nexus-verify / WASM (pq_signature)"]
        ZT["ZeroTrust Go 1.27 (crypto/mldsa)"]
    end
    R0 --> R1 --> RK --> SEND
    RK --> L --> N --> CP
    CP --> TSA
    CP --> D2
    CP --> SCHED
    CP --> FILE
    D2 --> ZT
    CP --> WASM
```

</details>

<details>
<summary><strong>6. Receipt Sealing Pipeline</strong></summary>

Source: [`docs/diagrams/receipt-pipeline.puml`](docs/diagrams/receipt-pipeline.puml)

```mermaid
sequenceDiagram
    actor C as Tenant / API Key
    participant GW as nexus-gateway
    participant ACP as nexus-acp
    participant DS as DoubleSigner
    participant DB as PayloadStore (SQLite)
    participant LOG as JSONL Ledger
    C->>GW: POST /v1/acp/receipt or /v1/records
    GW->>ACP: canonical_strict(payload)
    alt non-canonical
        ACP-->>GW: 400 PayloadNotCanonical
        GW-->>C: HTTP 400 (fail-closed)
    else valid
        GW->>ACP: HMAC / SaltedCommitment
        GW->>LOG: seal_serialized (mutex + idempotency)
        GW->>GW: sign_with_spi (Ed25519)
        opt DoubleSigner active
            GW->>DS: sign_digest(payload_sha256, now)
            DS-->>GW: signature_slots (Ed25519 + ML-DSA-65)
        end
        GW->>DB: store encrypted payload + salt
        GW->>LOG: append_line_durably(SignedReceipt)
        GW-->>C: 200 receiptId + signingAlgorithms
    end
```

</details>

<details>
<summary><strong>7. ACP Communication</strong></summary>

Source: [`docs/diagrams/acp-communication.puml`](docs/diagrams/acp-communication.puml)

```mermaid
sequenceDiagram
    participant Cond as ACP Conductor / Editor
    participant Proxy as PolicyGate Proxy
    participant Agent as Terminal Agent (nexus-sentinel)
    participant Store as ReceiptStore + Lease
    participant Anchor as Anchor Port (TSA / D2)
    Cond->>Proxy: JSON-RPC 2.0 frame (stdin)
    Proxy->>Proxy: validate policy, roots, limits
    Proxy->>Agent: forward allowed call
    Agent-->>Proxy: tool result
    Proxy->>Store: claim_lease(session_id)
    Store-->>Proxy: generation g
    Proxy->>Store: fenced_append(g, signed_receipt)
    Store-->>Proxy: persisted
    Proxy->>Anchor: publish Checkpoint
    alt verified
        Anchor-->>Proxy: AnchorReceipt
    else failed
        Anchor-->>Proxy: error (fail-closed, anchor_pending_total++)
    end
    Proxy-->>Cond: JSON-RPC 2.0 response (stdout)
```

</details>

<details>
<summary><strong>8. Fencing &amp; Lease (Ghost-Writer Prevention)</strong></summary>

Source: [`docs/diagrams/fencing-lease.puml`](docs/diagrams/fencing-lease.puml)

```mermaid
sequenceDiagram
    participant A as Proxy-A (stale)
    participant B as Proxy-B (new owner)
    participant L as Lease Table
    participant S as FileReceiptSink
    A->>L: claim_lease(session, A)
    L-->>A: gen = 1
    Note over A,B: TTL expires; Proxy-B takes over
    B->>L: claim_lease(session, B)
    L-->>B: gen = 2
    A->>L: fenced_append(gen=1, bytes)
    L-->>A: Err(StaleGeneration) - rejected before write
    B->>L: fenced_append(gen=2, bytes)
    L->>S: append_line_durably(bytes)
    S-->>B: persisted
```

</details>

<details>
<summary><strong>9. Packaging Split (P2-09 Boundary)</strong></summary>

Source: [`docs/diagrams/packaging-split.puml`](docs/diagrams/packaging-split.puml)

```mermaid
flowchart TB
    subgraph GW["nexus-gateway (Network / Dashboard)"]
        GWM["main.rs / service.rs + scheduler"]
        NET["nexus-network (validation only)"]
        SEC["nexus-secrets (Static / Basil gRPC)"]
        UI["ui/ (script-src self) + WASM"]
    end
    subgraph SENT["nexus-sentinel (ACP / Enforcement)"]
        SM["--setup | acp | acp-agent | posture | verify"]
        WIRE["nexus-acp-wire (PolicyGate)"]
        NEX["nexus-acp-nexus (sink + lease)"]
    end
    subgraph DESK["apps/nexus-desktop (Separate Workspace)"]
        TAURI["Tauri 2 shell (serves ../../ui)"]
    end
    subgraph GATE["xtask arch (P2-09)"]
        CHK["Closure excludes browser, network, secrets"]
    end
    TAURI -.->|"manages"| GWM
    GWM --> SM
    GWM --> NET
    GWM --> SEC
    GWM --> UI
    SM --> WIRE
    SM --> NEX
    CHK -.->|"enforces"| SM
```

</details>

<details>
<summary><strong>10. Process &amp; External Communication</strong></summary>

Source: [`docs/diagrams/process-communication.puml`](docs/diagrams/process-communication.puml)

```mermaid
flowchart LR
    DESK["apps/nexus-desktop (Tauri)"] -->|"control + logs"| GW["nexus-gateway"]
    GW -->|"delegates run_*"| SENT["nexus-sentinel"]
    SENT <-->|"JSON-RPC stdio"| GW
    SENT -.->|"K2 IPC + ACL"| K2["nx-signer-service"]
    GW --> FILES["~/.nexus-zt/ (SQLite + JSONL)"]
    SENT --> FILES
    GW --> TSA["RFC 3161 TSA"]
    GW --> TRANS["GitHub / CT Log / S3-R2"]
```

</details>

<details>
<summary><strong>11. Assurance Tiers Model (E / I / A / K)</strong></summary>

Source: [`docs/diagrams/tiers-model.puml`](docs/diagrams/tiers-model.puml)

```mermaid
flowchart LR
    subgraph E["E - Enforcement"]
        E0["E0 none"] --> E1["E1 protocol (base)"] --> E2["E2 native OS"] --> E3["E3 kernel"]
    end
    subgraph I["I - Isolation"]
        I0["I0 none (base)"] --> I1["I1 process"] --> I2["I2 VM"] --> I3["I3 hardware"]
    end
    subgraph A["A - Attestation"]
        A1["A1 single (base)"] --> A2["A2 quorum"] --> A3["A3 threshold"]
    end
    subgraph K["K - Key Custody"]
        K1["K1 software (base)"] --> K2["K2 service IPC"] --> K3["K3 HSM/SE"]
    end
```

</details>

<details>
<summary><strong>12. Posture Pipeline</strong></summary>

Source: [`docs/diagrams/posture-pipeline.puml`](docs/diagrams/posture-pipeline.puml)

```mermaid
flowchart LR
    CLI["nexus-sentinel posture"] --> DECL["declared_base_posture (E1/I0/A1/K1)"]
    DECL --> PROBE["ProtocolEnforcer::probe()"]
    PROBE --> REC["reconcile_posture (min, degraded flag)"]
    REC --> EMIT["emit_posture_receipt (signed)"]
    EMIT --> LOG["acp-receipts.jsonl"]
    LOG --> VER["verify_receipt_strict"]
    API["GET /admin/acp/posture (read-only)"] -.->|"no receipt emitted"| REC
```

</details>

<details>
<summary><strong>13. Kill Switch Pipeline</strong></summary>

Source: [`docs/diagrams/kill-switch-pipeline.puml`](docs/diagrams/kill-switch-pipeline.puml)

```mermaid
stateDiagram-v2
    [*] --> L0_Operational
    L0_Operational --> L1_Throttled: escalate
    L1_Throttled --> L2_PassThrough: escalate / arbiter toggle
    L2_PassThrough --> L3_Quarantined: escalate
    L3_Quarantined --> L4_Freeze: escalate
    L1_Throttled --> L0_Operational: SignedOverride (Ed25519)
    L2_PassThrough --> L0_Operational: SignedOverride (Ed25519)
    L3_Quarantined --> L0_Operational: SignedOverride (Ed25519)
    L4_Freeze --> L0_Operational: SignedOverride (Ed25519)
```

</details>

<details>
<summary><strong>14. Verification Pipeline</strong></summary>

Source: [`docs/diagrams/verification-pipeline.puml`](docs/diagrams/verification-pipeline.puml)

```mermaid
flowchart LR
    S1["fmt + clippy -D warnings"] --> S2["xtask arch (P2-09, no_std)"]
    S2 --> S3["Kani proofs + Proptest"]
    S3 --> S4["ACP vectors (18/18) + xtask tck"]
    S4 --> S5["WASM ABI + 479 UI tests + 59 vectors"]
    S5 --> S6["check-diagrams + check-docs-sync + cargo-deny"]
```

</details>

<details>
<summary><strong>15. CI Pipeline (.github/workflows/)</strong></summary>

Source: [`docs/diagrams/ci-pipeline.puml`](docs/diagrams/ci-pipeline.puml)

```mermaid
flowchart TB
    TR["push main / pull_request"] --> FMT["fmt (root + desktop)"]
    TR --> CLIP["clippy (Linux + Windows)"]
    TR --> TEST["test (workspace --locked)"]
    TR --> UI["ui (479 tests + WASM ABI)"]
    TR --> WASM["wasm (fresh build compare)"]
    TR --> DENY["deny (bans/sources/licenses)"]
    TR --> SMOKE["smoke-boot"]
    TR --> BOOK["mdbook build"]
    TR --> SYNC["docs-sync (links + check-diagrams + FFI)"]
    SCHED["Daily schedules"] --> AUD["audit.yml (RustSec)"]
    SCHED --> NACP["nightly-acp.yml"]
    TAG["tag vX.Y.Z"] --> REL["release.yml (zip + SHA-256 + packslip)"]
```

</details>

<details>
<summary><strong>16. ODD Workflow (Organic Driven Development)</strong></summary>

Source: [`docs/diagrams/odd-workflow.puml`](docs/diagrams/odd-workflow.puml)

```mermaid
flowchart LR
    A["1. Authorize"] --> B["2. Explore"] --> C["3. Resolve uncertainty"]
    C --> D["4. Classify"] --> E["5. Track (odd/tasks + engram)"]
    E --> F["6. Implement (inline / delegated / SDD)"]
    F --> G["Checks + TDD + RDD"]
    G --> H["Conventional Commit + 7. Close"]
```

</details>


---

## Workspace Crates

The root workspace has **58 members** (`56` crates under `crates/`, plus `libs/nx-receipt-format` and `xtask`, `Cargo.toml`). `apps/nexus-desktop/` is a separate Tauri 2 workspace with its own `Cargo.lock`. Each responsibility below comes from the crate's own manifest, docs or public API.

### Gateway, agent, A2A and ACP crates (20)

| Crate | Responsibility |
| --- | --- |
| [`nexus-core`](crates/nexus-core) | TOML configuration (`Config::load`) with recursive `${ENV_VAR}` / `${ENV_VAR:-default}` expansion and cycle detection. A key it does not know stops the load. |
| [`nexus-gateway`](crates/nexus-gateway) | Axum HTTP server, bearer auth middleware, `tower-resilience` (retry, circuit breaker, time limiter), Windows Service support, the ACP Hub and receipt endpoints, the embedded Control Center (`ui/`), operational routes, and the `--setup`, `acp`, `acp-agent`, `posture` and `verify` subcommands (the ACP ones delegate to `nexus-sentinel`). |
| [`nexus-context`](crates/nexus-context) | Zero-copy iterative FSM `Document` parser, `ToonBuilder`, `FormatArbiter` (JSON/YAML/TOON), `PromptPreprocessor` (fenced JSON & YAML), `TokenSavingsEstimator`, and `toon-lab` 53-pattern benchmark harness. |
| [`nexus-context-wasm`](crates/nexus-context-wasm) | C-ABI (`wasm_*`) around `FormatArbiter`, compiled to `ui/wasm/nexus_context_wasm.wasm` so the dashboard converts JSON/YAML to TOON in the browser. The module is committed; `scripts/build-wasm.sh` rebuilds it. |
| [`nexus-verify`](crates/nexus-verify) | Pure offline verifier of self-contained anchor evidence bundles: receipt signature, chain link, RFC 9162 inclusion, checkpoint root, TSA message imprint, key directory and selective redaction, with a stable structured Verdict JSON shared by the library and CLI. Also implements the pure I/O-free D2 C2SP checkpoint note module (`nexus_verify::checkpoint_note`): opaque log origin `nexus-zt.log/<hex>`, em-dash U+2014 signature lines with blank separator, `key_id = SHA-256(name||0x0A||type||pubkey)[:4]`, signature types 0x01 (log) / 0x04 (Ed25519 cosignature) / 0x06 (ML-DSA-44 cosignature), per-log checkpoint key (`LogVkey`) distinct from the receipt key, legacy `nexus-zt.tlog/v1/` reader (parses, not witnessed), and 2-of-3 distinct-operator witness quorum with split-view detection that fails closed. |
| [`nexus-verify-wasm`](crates/nexus-verify-wasm) | Zero-import C-ABI (`wasm_*`) around `nexus-verify`, compiled to `ui/wasm/nexus_verify_wasm.wasm` so S8 verifies bundles locally in the browser without sending them to the gateway. |
| [`nexus-agent`](crates/nexus-agent) | Strands 0.1.0 agent loop, context strategies (`summarize`, `offload`, `emergency-truncate`), `SessionInjector`, `SessionTools`, and per-user `BudgetGuard`. |
| [`nexus-auth`](crates/nexus-auth) | Encrypted SQLite session store (`rusqlite` bundled + `ChaCha20-Poly1305`) with OS keyring or file master-key resolution and lazy TTL eviction. |
| [`nexus-browser`](crates/nexus-browser) | Native `ChromiumPool` (CDP via `chromiumoxide`), `FirefoxSidecarClient` (WebDriver BiDi), `StealthProfile` (`stygian-browser`), `BrowserRouter`, and per-user `ContextManager`. A library only: no other crate depends on it, so the gateway's `[browser]` section is read but not used and `GET /admin/browsers` reports a fixed answer. |
| [`nexus-network`](crates/nexus-network) | `NetworkManager`: validates WireGuard (`gotatun`) and Shadowsocks (`shadowsocks-rust`) settings. It does not route traffic yet, so the gateway refuses to start with a `[network.*]` section. |
| [`nexus-secrets`](crates/nexus-secrets) | `SecretProvider` (session cookies, provider token, audit signing key): an in-memory provider for local runs and a gRPC client for a local Basil broker (`basil-proto`). |
| [`nexus-crypto`](crates/nexus-crypto) | `aws-lc-rs` rustls provider (optional FIPS 140-3, X25519MLKEM768 PQC), ECDSA P-256 `AuditSigner`, and `Ed25519ReceiptSigner` (`ed25519-dalek`). |
| [`nexus-durable`](crates/nexus-durable) | Self-hosted SQLite `DurableBackend` (`agentscope-durable-sqlite`) recording completed steps. |
| [`nexus-providers`](crates/nexus-providers) | Upstream Kimi/NVIDIA API client (`NvidiaKimiClient`), and a cookie-replay `WebSessionClient` that the gateway does not use. |
| [`nexus-acp`](crates/nexus-acp) | The ACP permission gate without any SDK or NEXUS dependency: the policy engine (profiles, workspace roots, sensitive paths, per-turn limits), the ports the host implements, Ed25519 hash-chained receipts, the RFC 9162 Merkle log with inclusion and consistency proofs, the `Anchor` port with TSA anchoring, and the ACP Hub catalog and files. |
| [`nexus-acp-wire`](crates/nexus-acp-wire) | ACP v5 wire adapter: `PolicyGate`, the proxy between an editor and an agent, and a stdio-to-HTTP shim for MCP. |
| [`nexus-acp-nexus`](crates/nexus-acp-nexus) | The NEXUS side of the ACP ports (budget view, receipt signer and file sink, the persisted signing key, the SQLite correlation store) and the `nexus-acp-proxy` binary. |
| [`nexus-acp-ffi`](crates/nexus-acp-ffi) | C ABI so a native app can verify attestations locally: inclusion/consistency proofs, receipt verification and checkpoint policy checks, with a stable error-code table and a hand-written header compiled in CI. `nexus-acp` keeps `forbid(unsafe_code)`; the bounded `unsafe` lives only here. |
| [`nexus-mcp`](crates/nexus-mcp) | Native MCP server integration for the gateway. |
| [`nexus-a2a`](crates/nexus-a2a) | Agent-to-Agent (A2A) protocol support for gateway routes (`/a2a/*`). |

### SENTINEL, invariant, mechanism and custody crates

| Crate | Responsibility |
| --- | --- |
| [`nexus-sentinel`](crates/nexus-sentinel) | The ACP/enforcement binary (`--setup`, `acp`, `acp-agent`, `posture [--interactive]`, `verify`) and the command path shared with `nexus-gateway`. It is deliberately separate from the gateway so its dependency closure cannot link capture, network or secrets crates; the architecture gate enforces that boundary. |
| [`nx-assurance`](crates/nx-assurance) | Gate-enforced `no_std` assurance SPI (posture tiers, ports, typed errors) plus posture reconciliation, quorum verification, signed kill-level overrides, measurement manifests, CUSUM/EWMA anomaly detectors and two-stage review views. |
| [`nx-crypto-ct`](crates/nx-crypto-ct) | Gate-enforced `no_std` constant-time helpers: `ct_eq` and a zeroizing 32-byte `SecretKeyBytes`, with RFC 8032 KAT vectors behind the `kat` feature. |
| [`nx-platform`](crates/nx-platform) | The single platform crate: OS adapters for the assurance SPI (time, entropy, fail-closed enforcement probes) and filesystem attestation. |
| [`nx-runtime`](crates/nx-runtime) | Runtime posture: the declared baseline, an honest probe and reconciliation against it, and emitting signed posture receipts through the ACP wire gate. |
| [`nx-signer-service`](crates/nx-signer-service) | K2 custody seam: an isolated signer principal (never `LocalSystem`), validated IPC channel names with per-peer rate limiting, ACL setup, and honest platform capability findings. |
| [`nx-receipt-format`](libs/nx-receipt-format) | Canonical receipt format and posture schema for NEXUS-SENTINEL: receipt versions 1.1/1.2, receipt kinds, posture payloads and canonical encoding. |
| [`xtask`](xtask) | Workspace tasks: the architecture gate (`arch`: acyclicity, Sentinel linkage, crate isolation, `no_std`, BINSEC eligibility) and the ACP TCK runner (`tck`). |

### Layer 1 — Agent Core (`nx-*`, 6 crates)

| Crate | Responsibility |
| --- | --- |
| [`nx-agent-core`](crates/nx-agent-core) | Core agent execution loop (`Loop::execute_tool`) and trait abstractions (`LlmProvider`, tool executors). |
| [`nx-llm`](crates/nx-llm) | LLM provider adapter implementing `nx-agent-core::LlmProvider`. |
| [`nx-tool`](crates/nx-tool) | Tool execution runtime, including fail-closed `PermGatedToolExecutor` bridging `nx-perm` and `nx-agent-core`. Replaces the removed orphaned `crates/nexus-tool` crate. |
| [`nx-perm`](crates/nx-perm) | Permission engine with exhaustively verified deny-monotonicity truth table (`I3`). |
| [`nx-transcript`](crates/nx-transcript) | Hash-chained transcript store with `SpiTranscriptAnchor` wired to the `nexus-acp` Merkle log. |
| [`nx-compact`](crates/nx-compact) | Context compaction, deterministic digest tracking, and `noa` overflow recovery (`prune_dead_ranges`, UTF-8-safe `compress_tool_output`, fail-closed `recover_from_overflow`). |

### Skill Governance, Harness Core, AI Infra Guard & Scope Orchestration (4 crates)

| Crate | Responsibility |
| --- | --- |
| [`nexus-skill-guard`](crates/nexus-skill-guard) | Clean-room `agentskills.io` frontmatter validator, NVIDIA Skill Card gate, Aho-Corasick static scanner with OWASP ASI/LLM & MITRE ATLAS tags, and OpenSSF OMS verification SPI. |
| [`nexus-harness-core`](crates/nexus-harness-core) | Pure-Rust (`#![forbid(unsafe_code)]`, optional `sqlite` feature) clean-room port of all **73/73** `deepseek-ai/deepseek-harness` (`MIT`, `@c66d0951`) subsystem specs across **82 `.rs` files** (plugin tree, hash-chained `SessionLog`, `ConversationAssembler`, `SlotCore`, `DockEngine`, SQLite store, schedules, approvals, jobs, permissions, projections, client modules, and Wave 20–22 specs). Exposed via **79 `/api/harness/*` routes** in `nexus-gateway` (including 6 live external I/O adapter routes in `crates/nexus-gateway/src/harness_adapters.rs`: SSH, LSP stdio, OTel HTTP/JSON, TTS/STT, SSRF-hardened web fetch) and the `harness.inspector` UI widget. |
| [`nexus-ai-infra-guard`](crates/nexus-ai-infra-guard) | Pure-Rust AI infrastructure fingerprinter and vulnerability matcher backed by 271 MIT-licensed YAML rules (`29` fingerprints + `242` vulns, hardened `serde-saphyr`), served via `/api/ai-guard/*` and `ui/widgets/aiguard.scan/`. |
| [`nexus-scope-scan`](crates/nexus-scope-scan) | Clean-room ScopeSentry orchestrator: fail-closed `TargetScope`, bounded priority `ScanScheduler`, and opt-in shell-free CLI adapter preview (`nuclei`/`subfinder`/`httpx`/`fingerprintx`), served via `/api/scope/*` and `ui/widgets/scope.scans/`. |

### Layer 2 — ARTEX Autonomous Pentesting (`nexus-artex-*`, 14 crates)

`nexus-artex-*` is a clean-room Rust rewrite of the ARTEX autonomous penetration-testing platform (original AGPL-3.0 Go codebase at `github.com/Autumn-27/artex`). Because `deny.toml` bans AGPL, ARTEX was **reimplemented from scratch in Rust** — no Go source was copied, linked, or vendored. Only concepts (goal/intent/fact/finding/hint/digest node kinds, `spawns`/`derived_from`/`yields`/`proves`/`covers` edge relations, hierarchical budgets, allow/deny/ask intercept, capability ledger, MITM traffic recording) were reimagined in Rust.

| Crate | Responsibility |
| --- | --- |
| [`nexus-artex-core`](crates/nexus-artex-core) | Domain types: `NodeKind` (goal/intent/fact/finding/hint/digest), `EdgeRel`, `FactSubtype`, `Budget` (hierarchical tokens/turns/cost with wrap-up reserve), `CapabilityPayload` (held/required/closed), `ExplorationNode`, `ExplorationEdge`, `CoreError`. `forbid(unsafe_code)`. |
| [`nexus-artex-store`](crates/nexus-artex-store) | Persistence layer: `MemoryStore` (tests/dev) and real `SqliteStore` (WAL + schema v3, 19/19 trait parity with `rusqlite 0.31`). |
| [`nexus-artex-graph`](crates/nexus-artex-graph) | Exploration DAG (`nexus_artex_graph::ExplorationGraph` with cycle detection, frontier, diff compaction into `DigestNode`, Merkle root hash), asset graphs (`AssetGraph` with control-path BFS), and `GraphAnchor` port for Merkle-log anchoring. |
| [`nexus-artex-traffic`](crates/nexus-artex-traffic) | Recording proxy (MITM), hash-chained `Exchange` records, `CaptureCA`/`CaptureToken` plumbing, `TrafficRecorder` with `verify_chain()` tamper-evidence (reconstructed by `hash_prev`), and `TrafficRef` evidence linking. |
| [`nexus-artex-budget`](crates/nexus-artex-budget) | Hierarchical budgets (planner → task → intent), micro-unit accounting (tokens/turns/cost), 5% wrap-up reserve, fail-closed exhaustion gating, and `HierarchicalBudgetManager` with cost propagation upward. |
| [`nexus-artex-intercept`](crates/nexus-artex-intercept) | Allow/deny/ask tool-call rules with deny-priority, `AcpPolicyAdapter` delegating to `nexus_acp::spi::PolicySource`, and Aho-Corasick `CanaryScanner` (~143,400× faster than naive scanning in Criterion release benchmarks). |
| [`nexus-artex-capability`](crates/nexus-artex-capability) | Capability ledger (held/required/closed status), proving references, traffic refs, `satisfies_goal()` gate, and `CapabilityManager`. |
| [`nexus-artex-finding`](crates/nexus-artex-finding) | `FindingRecorder` → canonical `nx-receipt-format` v1.2 `Observation` receipts, `SpiFindingAnchor` wired to RFC 9162 Merkle roots (fail-closed), and finding↔traffic binding. |
| [`nexus-artex-worker`](crates/nexus-artex-worker) | Worker execution layer migrated onto `nx-tool`. `forbid(unsafe_code)`. |
| [`nexus-artex-planner`](crates/nexus-artex-planner) | Exploration planning primitives and strategy coordination. `forbid(unsafe_code)`. |
| [`nexus-artex-agent`](crates/nexus-artex-agent) | ARTEX agent orchestration crate. `forbid(unsafe_code)`. |
| [`nexus-artex-sandbox`](crates/nexus-artex-sandbox) | Execution isolation boundary types and contracts. `forbid(unsafe_code)`. |
| [`nexus-artex-wire`](crates/nexus-artex-wire) | Wire-level DTOs and framing for ARTEX API/agent communication. `forbid(unsafe_code)`. |
| [`nexus-artex-api`](crates/nexus-artex-api) | `ArtexApiService` backing the gateway's tenant-scoped `/api/artex/tasks` HTTP routes. `forbid(unsafe_code)`. |

### Evals & Parity (`strands-evals`, `nexus-eval-*`, 6 crates)

| Crate | Responsibility |
| --- | --- |
| [`strands-evals`](crates/strands-evals) | Pure-Rust Strands evaluations library and CLI (`validate`, `report`, `run`; exit codes `0/1/2/3`). Verified parity against `strands-agents-evals==1.14.0` via `scripts/evals/diff_python.py`. |
| [`nexus-eval-core`](crates/nexus-eval-core) | Core evaluation types, metrics, and Criterion Merkle batch benchmarks (`merkle_root_parallel`: -32.1% at 16k leaves). |
| [`nexus-eval-attest`](crates/nexus-eval-attest) | Receipt attestation helpers for evaluation runs. |
| [`nexus-eval-runner`](crates/nexus-eval-runner) | Offline evaluation runner executing Harbor task suites. |
| [`nexus-eval-cli`](crates/nexus-eval-cli) | Command-line interface for running and inspecting evaluation suites. |
| [`nexus-eval-factory`](crates/nexus-eval-factory) | Task/suite generation and factory utilities. |

Harbor M3 (`evals/zerotrust-verify/v0/`): **28 deterministic tasks** across all 7 ZeroTrust verifier languages (`c`, `csharp`, `go`, `java`, `python`, `swift`, `typescript`) × 4 defect families (`logsig`, `quorum`, `failopen`, `format`), with **28/28 real `@sha256:` pinned base image digests** and **28/28 unified-diff defect patches** against ZeroTrust `2c4a8f9`. WP2.3 live RFC 3161 TSA verification is scripted in `scripts/evals/verify_tsa_wp23.sh`.

---

## Verified Engineering Highlights

- **Fail-closed receipt sealing:** `receipt_ledger.rs` rejects sealing onto any log containing a corrupt complete line (naming the 1-based line number), preserves/truncates only an interrupted trailing write (`<log>.torn`), and tracks a live shared `leafIndex` across sessions.
- **Zero open Dependabot alerts:** optional `raft` prototype (`raft_storage.rs`) and `protobuf 2.28.0` removed from `Cargo.lock`.
- **Performance:** `CanaryScanner` (Aho-Corasick) `34.675 ms → 241.78 ns` (~143,400×); `merkle_root_parallel` (16k leaves) `2.0472 ms → 1.2387 ms` (-32.1%); `proofs_large_scale` (100k leaves) passes in `0.13s` (`--release`); lock-free `ArcSwapOption` config cache in `acp_hub.rs`.
- **UI & tests:** **19 embedded Control Center widgets** (including `artex.tasks`), `node --test tests/ui/*.test.mjs` **498/498**, `nexus-gateway` integration `tests/gateway.rs` **33/33**, `xtask arch` **9/9**.

### Desktop shell (separate workspace)

[`apps/nexus-desktop`](apps/nexus-desktop) is a Tauri 2 desktop shell (Windows WebView2) for the gateway, with its own Cargo workspace and `Cargo.lock`; root `--workspace` commands do not touch it. It serves the Control Center (`ui/`) and exposes commands to start, stop and inspect the `nexus-gateway` process.

---

## HTTP Endpoints

Every route is traced, subject to the configured timeout and limited to a 10 MiB body. Only the routes of the first table are public; everything else needs `Authorization: Bearer <gateway.token>`.

**Public (no token):**

| Method & Path | Description |
| --- | --- |
| `GET /health` | Liveness check: `200` with `{"status":"ok","version":"<build version>"}`. |
| `GET /`, `GET /ui`, `GET /ui/*`, `GET /fonts/*`, `GET /brand/*`, `GET /assets/*` | The Control Center (`ui/`, embedded in the binary) and its static files, including the WebAssembly module. |

**Protected (bearer token):**

| Method & Path | Description |
| --- | --- |
| `GET /ready` | Subsystem readiness (`crypto`, `durable`, `secrets`, `agent`). |
| `GET /metrics` | Prometheus text exposition (`toon_cache_hits_total`, `toon_cache_misses_total`, `toon_cache_entries`, `toon_tokens_saved_total`). |
| `GET /v1/models` | OpenAI-style list of the models `/v1/chat/completions` can serve (the configured provider and the agent engine). |
| `GET /v1/landmarks/status`, `GET /v1/landmarks/latest`, `GET /v1/landmarks/{tree_size}`, `GET /v1/landmarks/standalone` | MTC landmark scheduler status (last publication + transparency targets), newest signed tree head (honoring client freshness class), historic landmark by tree size, and two-signature standalone tree head. |
| `POST /v1/anchor`, `GET /v1/anchor/status` | Force RFC 3161 TSA checkpoint anchoring (fail-closed) and inspect TSA configuration state, `anchor_pending_total`, and the latest anchor attempt snapshot. |
| `POST /v1/records/salted-commitment`, `POST /v1/records/verify-commitment`, `GET /v1/records/salted-commitments` | Create, verify in constant time, and list persisted salted evidence commitments (`SHA-256(salt \|\| secret)`) in the tenant's SQLite sidecar. |
| `GET /v1/tenant/keys` | Tenant Ed25519 signing public key plus `doubleSignerActive`, `signingAlgorithms`, and `mlDsa65` (`keyId`, `publicKey`) when `DoubleSigner` is active. |
| `POST /v1/chat/completions` | Chat completion with opt-in `x-preprocess-structured: true` (`PromptPreprocessor`) or `x-format-arbiter: true` (persistent `FormatArbiter`), per-user `BudgetGuard` (`429`, with `Retry-After` when the window resets, once a user's token allowance is used up; see `[budget]`), the concurrency limit, circuit breaker and time limiter (`[resilience]`), provider retries, and durable step recording. |
| `POST /v1/mcp` | JSON-RPC 2.0 MCP tool server (`initialize`, `tools/list`, `tools/call`). |
| `GET /admin/errors` | Bounded O(1) `RecentErrorsRing` snapshot and observed `rate_per_second`. |
| `GET /admin/arbiter`, `POST /admin/arbiter/preview`, `POST /admin/arbiter/toggle` | Live `FormatArbiter` state (`toon_disabled`, `cache_size`, `cache_hit_ratio`, `network_healthy`, `auth_store_ready`), a dry-run conversion that calls no model, and the `toon_disabled` kill switch. |
| `GET /admin/overview`, `GET /admin/network`, `GET /admin/browsers` | Sanitized status of every subsystem; the outbound transports (`healthy`, `unrouted`); a fixed `chromium_pool_ready: false` (the gateway does not use `nexus-browser`). |
| `GET /admin/acp/receipts`, `GET /admin/acp/violations`, `POST /admin/acp/receipts/verify`, `GET /admin/acp/correlation` | Signed ACP receipts and whether each is valid, governance violations, receipt verification, and trace correlation rows. |
| `GET /admin/acp/posture`, `GET /admin/acp/review/queue`, `POST /admin/acp/review/ack`, `POST /admin/acp/review/decide` | The verified `(E, I, A, K)` posture (read-only: it emits no receipt), the pending review evidence without agent recommendations, the reviewer's acknowledgement before the recommendation is revealed, and the forced-choice decision. |
| `GET /admin/acp-hub/agents`, `POST /admin/acp-hub/agents/{id}/toggle`, `POST /admin/acp-hub/agents/{id}/mode`, `POST /admin/acp-hub/agents/{id}/install` | The ACP Hub catalog of coding agents, and enabling, switching mode of or installing one. |
| `POST /v1/acp/receipt` | Seal one attestation receipt into the ACP log: body `{kind_code, payload}` (kind 1 `Decision`, 3 `AuditGap`, 6 `VerifiedCook` or 7 `DomainAttestation`; the payload must be canonical - integers and strings only). Returns the receipt id, leaf index, tree size, signature, `signingAlgorithms` and previous hash. `400` for an unknown or non-attestable kind or a non-canonical payload, `503` when the log cannot be written (never an unsealed success). |
| `GET /admin/acp-hub/config`, `PUT /admin/acp-hub/config`, `POST /admin/acp-hub/presets`, `POST /admin/acp-hub/sync` | Read or replace `acp.json` (served through a lock-free `ArcSwapOption` cache keyed by path and mtime), apply a policy preset, and refresh the registry. |
| `GET /api/artex/tasks`, `POST /api/artex/tasks` | List and create tenant-scoped ARTEX tasks backed by `artex.sqlite3` via `ArtexApiService`. |

The ACP endpoints read and write the ACP state directory; see [docs/deployment/self-hosted.md](docs/deployment/self-hosted.md) sections 9 to 11.

---

## Configuration

Load configuration from TOML (e.g. `config/nexus-zt.toml`). Environment variables are expanded via `${VAR_NAME}`, or `${VAR_NAME:-default}` to fall back to a default when the variable is unset or empty:

```toml
[gateway]
host = "127.0.0.1"
port = 3002
token = "${NEXUS_ZT_TOKEN}" # the one required variable; the gateway will not start without it
max_concurrent_requests = 100 # chat requests at once; the next gets 503 + Retry-After
request_timeout_secs = 120
allow_registration = false # closed by default: only the first Owner and invited users register
cors_allowed_origins = [] # exact origins; empty = no cross-origin access
trusted_proxies = [] # peers whose X-Forwarded-For is trusted; empty = header ignored

[browser]
ephemeral = true
max_contexts_per_user = 5

[[browser.chromium_instances]]
port = 9222
providers = ["deepseek-web", "kimi-web"]

[browser.firefox_sidecar]
endpoint = "ws://127.0.0.1:9224/bidi"
providers = ["gemini-web", "grok-web"]

[auth]
db_path = "~/.nexus-zt/sessions.db"
master_key_source = "Keyring"

# Optional: token allowances (these are the defaults).
[budget]
max_tokens_per_user = 1000000 # prompt + reply tokens per user and window
max_tokens_total = 0          # all users together; 0 = no limit (a `user` is only a label)
window_secs = 86400           # 0 = never reset (until restart)
max_tracked_users = 10000

# Optional: overload protection for POST /v1/chat/completions (these are the
# defaults). /health, /ready, /metrics, /admin/* and /ui are never held back.
[resilience]
circuit_breaker_enabled = true
failure_rate_percent = 50 # pause the model when this share of the recent calls failed ...
sliding_window_size = 10  # ... once the window holds this many calls ...
window_secs = 60          # ... where "recent" means the last this many seconds
timeout_secs = 120        # a call that takes longer is cut off (504) and counts as failed
retry_max_attempts = 3    # provider calls: network errors and upstream 408/425/429/5xx only
```

---

## TOON Context Optimization & `toon-lab` (53 Patterns)

`nexus-context` implements 53 audited patterns across 4 layers, all toggleable and measurable via `toon-lab`:

- **Block A (`A1..A14`) — Zero-Copy Parser & Builder:** `Document<'a>` with byte `Span`s, iterative 8-state FSM (`FrameState`), generational `NodeHandle`, canonical SHA-256 `content_hash`, `ToonBuilder` FSM with `LengthMismatch` & LIFO arena, `NumberNode` exact integer parsing (`as_i128_exact`), `ToonLimits::{agent, desk, batch}`, granular `ArbiterError` with `line_column`, `ToonFragment`, `const assert!`, strict UTF-8, and duplicate-key rejection.
- **Block B (`B1..B12`) — Cache, Envelope & Observability:** `TtlCache` with lazy eviction, `get_or_set`, `touch`, composite `(block_id, format)` keys, `format_of`, `ToonEnvelope`, `CacheMetrics` (Prometheus), startup `self_test` with safe degradation, lazy `OnceCell` buckets, validated `BlockId`, `to_flat_frame`, and ephemeral `persist() -> Ok(false)`.
- **Block C (`C1..C12`) — Operational Layer:** Multiplicative `ArbiterDecision::compose`, `sanitize_factor`, exposed `ArbiterFactors`, 60s deduplicating `AuditLog`, exhaustive `RecoveryAction`, `RecentErrorsRing`, `RotatingAuditLog`, `AuditSinks` bitflags, `toon_err!` origin macro, `ChangeDetector` (SHA-256), multi-stage `detect_format`, and `Document::reparse` invalidation.
- **Block D (`D1..D15`) — Quality & Verification Layer:** `run_parity_corpus`, anti-ridge `StrictPolicy`, fixed-count `GoldenHarness`, `black_box` sink + control, `BenchmarkResult` instrument-cost subtraction, `BatchedBench`, isolated `probe_corpus`, `run_refutation_suite`, `Provenance`, `check_monotonicity`, `check_scale_invariance`, independent recursive `reference_decode`, `EmptyBlock` rejection, one-shot dedup verification, and multi-tenant instance isolation.

### Measured `toon-lab` Highlights

Re-running `toon-lab` (release build) in this checkout:

- **Mixed structured corpus (`default_corpus`):** with all 53 patterns on, `53/53` checks (`100.0%` effectiveness), **`55.16%` token savings** (`25,497 -> 11,432` tokens, the same as the all-off baseline), `cache_hit = 1.000`, and `4` round-trip failures recorded by the report. Latency deltas are hardware- and run-dependent, so no fixed percentages are claimed here.
- **Large real-world JSON corpus (`5.70 MB`, 1,390,734 tokens across 4 heterogeneous files):** previously measured as `53/53`, with `FormatArbiter` detecting `unif = 0.000` and preserving the original JSON with `0` token regressions, and cutting multi-turn `p50` latency by `-58.7%` and `p99` by `-59.5%` at `+472 B` cache overhead. The corpus files are not part of this repository, so these numbers cannot be re-run from the checkout.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for full technical details.

---

## Build, Test & Benchmark

```bash
# Check formatting and lints across the whole workspace and the desktop shell
# (what CI runs); `--all` does not reach apps/nexus-desktop, a workspace of its own.
cargo fmt --all -- --check
cargo fmt --manifest-path apps/nexus-desktop/Cargo.toml -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings

# Run the full workspace test suite
cargo test --workspace --locked

# Run the Control Center (ui/) tests: plain Node, nothing to install
node --test tests/ui/*.test.mjs

# Rebuild the committed WebAssembly module (ui/wasm/) after changing nexus-context
# or nexus-context-wasm (rustup target add wasm32-unknown-unknown); --check only compares
scripts/build-wasm.sh

# Dependency rules and known vulnerabilities (cargo install cargo-deny --locked);
# what is ignored and why: docs/security/dependencies.md
cargo deny check bans sources
cargo deny check advisories

# Boot the real binary against every shipped config and check /health + auth
cargo build --locked -p nexus-gateway --bin nexus-gateway
scripts/ci/smoke-boot.sh target/debug/nexus-gateway

# Run TOON experimental benchmark on default corpus
cargo run --release -p nexus-context --bin toon-lab -- --out ./lab-out

# Run TOON benchmark on custom JSON/YAML/TOON files
cargo run --release -p nexus-context --bin toon-lab -- --out ./lab-out \
  --file path/to/data1.json --file path/to/data2.json

# Architecture gate: acyclicity, Sentinel linkage, crate isolation, no_std, BINSEC eligibility
cargo run -p xtask -- arch

# Documentation consistency (links, book chapters, AGENTS.md drift) and the mdBook build
just docs-check
just docs-build
```

### Continuous integration

- `.github/workflows/ci.yml` runs on every pull request and every push to `main`, and is reused by the release workflow. Formatting (`cargo fmt --check` for the root workspace and the desktop shell) runs on Linux only; clippy with `-D warnings` and the test suite run on Linux and Windows. The remaining Linux jobs run the Control Center tests and the shape check of the committed WebAssembly module, a rebuild of the module from source (the dashboard tests run against the fresh build, and a warning says when the committed `ui/wasm` module is not what the source builds), the dependency rules (`cargo deny check bans sources`), a smoke boot of the shipped configs, the mdBook build, documentation consistency (`scripts/docs/check-docs-sync.sh`), and the `cross-check` (best-effort) and `mbx-cache` jobs. macOS is not in the matrix. Two more jobs run only on tags: `packslip-publish` and `communique-release-notes`.
- `.github/workflows/audit.yml` checks the dependencies against the RustSec advisory database every day and whenever a `Cargo.toml`, `Cargo.lock` or `deny.toml` changes, for the root workspace and, separately, the desktop shell. It is separate from `ci.yml` so that a newly published advisory does not block a release; `.github/dependabot.yml` opens the weekly update pull requests (both Cargo workspaces and the Actions).
- `.github/workflows/release.yml` runs on `vX.Y.Z` tags. `verify-tag` compares the tag with the workspace version (`scripts/ci/check_release_tag.py`) and `ci.yml` must pass; the Windows release job then builds `nexus-gateway.exe`, packages a zip with its SHA-256 and publishes the GitHub Release. Only the release job has write access.
- `.github/workflows/nightly-acp.yml` runs daily on Windows: the pinned ACP conformance gate and a non-blocking upstream drift tripwire.
- The Rust toolchain is pinned in `rust-toolchain.toml`; bump it deliberately rather than tracking `stable`. Third-party actions are pinned to commit SHAs.

---

## D2 C2SP Checkpoints

NexusZT implements D2 (C2SP-compatible checkpoints) per BLUEPRINT v3.0 sections 2 and 8. A checkpoint note is a text file with an opaque log origin, canonical body lines, a blank separator, and em-dash U+2014 signature lines:

```
nexus-zt.log/<opaque_hex>
<tree_size>
<root_b64>

— <origin> <base64(68 bytes)>
— <witness_id> <base64(76 bytes)>
```

- **Origin:** `nexus-zt.log/` followed by opaque lowercase hex (`16..=64` chars; `opaque_log_id()` emits 32 hex chars). Distinct from the receipt signing key (`LogVkey`).
- **Body:** three canonical lines — origin, tree_size (decimal u64), root base64 (RFC 4648 with padding, 32 bytes).
- **Separator:** one blank line before any signature lines.
- **Signature lines:** `— <witness_id> <base64_payload>` starting with em-dash U+2014. Payload decoded and classified by length:
  - **68 bytes** (type `0x01`, log signature): `key_id[0:4] || signature[4:68]` over `canonical_text` (`key_id` hashed over the log's public key). Never counts as a witness cosignature.
  - **76 bytes** (type `0x04`, Ed25519 cosignature): `key_id[0:4] || timestamp_be[8] || signature[64]` over `cosignature/v1\ntime <ts>\n<body>`.
  - **2432 bytes** (type `0x06`, ML-DSA-44 cosignature, FIPS 204): `key_id[0:4] || timestamp_be[8] || signature[2420]` over `cosignature/v1\ntime <ts>\n<body>`.
- **key_id:** `SHA-256(name || 0x0A || type || public_key)[0:4]`.
- **Quorum:** 2-of-3 distinct operators. At least 2 cosignatures present (`cosignatures >= 2`) and at least 2 verified (`verified >= 2`) from distinct operators **after** cryptographic verification passes. Split-view detection fails closed (persisted in `ops_store` / `PostgresOpsStore`).
- **Legacy:** `nexus-zt.tlog/v1/` parses in `nexus-verify` (capped at `COHERENT`); `ZeroTrust` rejects legacy with exit code `17`.

The pure module lives in `crates/nexus-verify/src/checkpoint_note.rs` (27 lib tests + 8 quorum tests). The gateway adapter lives in `crates/nexus-gateway/src/anchor/checkpoint_note.rs` and re-exports `nexus_verify::checkpoint_note` types rather than duplicating them. The offline bundle verifier is `scripts/anchor/verify-bundle.sh`, updated for D2. Integration tests are in `crates/nexus-gateway/tests/f5_trust_anchoring.rs`.

## Production Wiring & UI Status (PR #95–#119)

- **PR #95–#104:** Real RFC 3161 TSA verification (128-bit anti-replay nonce, CRL signature verification, OCSP), `DoubleSigner` (Ed25519 + ML-DSA-65) with `*_FILE` secret mounts, encrypted `SaltedCommitment` storage, periodic landmark scheduler, SigV4 transparency publishers, `ops_store.rs` durability, and Control Center UI (`script-src 'self'` CSP, offline technical atlas at [docs/atlas-tecnico-interactivo.html](docs/atlas-tecnico-interactivo.html)).
- **PR #109–#111 (Evidence Plane EP-0..EP-4):** Additive `ReceiptKind` `8..=13`, 16 `/v1/evidence/*` routes, 4 CSP-safe UI widgets, `nexus-mcp` correlation tool, cross-repo `ZeroTrust` `verify-evidence-pack` (Go + Python).
- **PR #112 (Track A — A2A):** Full tenant-isolated `nexus-a2a` `AgentExecutor` (`POST /a2a/jsonrpc`, `ANY /a2a/rest/{*path}`, `403 tenant_mismatch`).
- **PR #113 (Track C — Custody & E2):** `nx-signer-service` (`LocalEnvelopeBackend` `NXKEY1:`, opt-in `--features vault` Vault/OpenBao Transit, framed IPC) and `nx-platform/src/e2.rs` real OS sandboxing.
- **PR #114–#118 (Track B — Active-Passive PostgreSQL HA):** Migrations `0001..0007`, advisory lock leader loop, monotonic `fencing_epoch`, `GET /readyz`, RLS-backed `PostgresEvidenceStore`/`PostgresOpsStore`/`PostgresPayloadStore`/`PostgresAuthStore` (0% SQLite on HTTP auth/layout routes in HA mode), and `--migrate-sqlite-to-postgres` CLI — verified live against `postgres:16-alpine`.
- **PR #119 (S3 Object Lock WORM & Off-Site Backups):** Zero-new-dependency `put_worm_object()` (`COMPLIANCE`, `If-None-Match: *`, `x-amz-checksum-sha256`), `worm_bucket_uri` upload on `POST /v1/evidence/export/{system_id}` (fail-closed `502`), and `backup::upload_backup_s3()` on `POST /admin/backup` — verified live against `rustfs/rustfs:latest`.

The untracked commercial Spanish specification `docs/commercial/NexusZT-especificación-descentralizar-confianza.md` is excluded from commits.

## License

The entire workspace — including `apps/nexus-desktop/` — is licensed under the **Apache License, Version 2.0** (`LICENSE-APACHE`), copyright `jsonetech`. See [`NOTICE`](NOTICE) and [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) for attribution and third-party dependency details, and [`TRADEMARK.md`](TRADEMARK.md) for name and logo usage rules (not granted under Apache-2.0 Section 6). `cargo deny check licenses` enforces the allow-list in `deny.toml` (no `AGPL`, `LicenseRef-Commercial`, or `WTFPL`).
