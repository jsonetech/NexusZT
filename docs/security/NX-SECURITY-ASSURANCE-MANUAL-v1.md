# NEXUS-ZT / `nexus-acp` — Security & Assurance Operating Manual v1

## 1. Product Identity & Scope

NEXUS-ZT + `nexus-acp` is a **permission control plane and cryptographically signed audit trail for coding agents**.

Removed non-applicable controls (no surface in this product): SEC 15c3-5, FINRA algo-trading, FIX protocol fuzzing, pre-trade financial risk math, SR 11-7 backtests, cTrader C# analyzers, broker credentials, and Kubernetes chaos-mesh.

## 2. Pipeline & Lane Naming (No Namespace Collision)

| Identifier | Meaning |
|---|---|
| **Pipeline `REL`** | `.github/workflows/release.yml` — tagged binary build, `authMethods` preflight, `.zip` + `.sha256` |
| **Pipeline `REG`** | `docs/acp-registry/agent.json` — ACP Registry manifest, validated with external registry tooling (`verify_agents.py --auth-check`, `build_registry.py`); manual prerequisite, see the note below |
| **Pipeline `DRIFT`** | `.github/workflows/nightly-acp.yml` — pinned gate + upstream `main` spec-drift tripwire |
| **TCK Lane `A`** | Baseline `fixture_agent` solo |
| **TCK Lane `B`** | `agent-client-protocol-conductor` + `fixture_agent` |
| **TCK Lane `C`** | `agent-client-protocol-conductor` + `nexus-acp-proxy` + `fixture_agent` |

> **Manual prerequisite — Pipeline `REG`:** `build_registry.py` and `verify_agents.py` belong to external registry tooling and are NOT shipped in this repository. Run them from that external tooling (or verify the manifest manually); the local check reproducible from this checkout is the `authMethods` preflight of `nexus-gateway acp-agent`.

## 3. Three-Pin Version Discipline

Every gate run asserts all four fields of the three-way version pin:

1. `tck_version` (`0.5.0`)
2. `tck_schema_revision` (`3ea94133bb4e7cfdb1105df75660ff83e66acf62`)
3. `agent-client-protocol` SDK (`5.9.0`)
4. `agent-client-protocol-schema` (`1.25.0`)

## 4. Known Fixture Boundary (`ACP-SESSION-004`)

`test_session.py::test_agent_connects_to_the_stdio_mcp_server` (`ADVISORY`) fails at the `--timeout 90` deadline across **all three lanes** (`A: 90.06s`, `B: 90.09s`, `C: 90.09s`) because `fixture_agent` does not connect to stdio MCP servers supplied in `session/new`. All three lanes remain `conformant=True` (`39/39 MANDATORY PASS`).

## 5. Cadence

- **PR gate:** `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`, `verify_acp_vectors.py`, clean `cargo tree -p nexus-acp`.
- **Nightly (`DRIFT`):** pinned 3-lane gate + non-blocking upstream `main` tripwire.
- **Pre-release:** SBOM, signed artifacts, redacted TCK reports, real-agent TCK re-run (`NX-CONF-001`).
