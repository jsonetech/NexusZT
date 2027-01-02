"""Declarative pipeline phases for NexusZT / ZeroTrust.

Single source of truth for the 14 declared phases and the L0-L4 claim ladder.
`MISSING`, `SKIP`, `BLOCKED`, and `DEFERRED` never count as PASS.
"""
from __future__ import annotations

from dataclasses import dataclass, field

PASS, FAIL, SKIP, MISSING, BLOCKED, DEFERRED = (
    "PASS",
    "FAIL",
    "SKIP",
    "MISSING",
    "BLOCKED",
    "DEFERRED",
)

CLAIMS = {
    0: (
        "AF-1 structure verified",
        "A0 does not reach inference; boundaries and dependency closures verified.",
        ["arch-af"],
    ),
    1: (
        "Invariants proven against models",
        "Core, mandate, RFC 9162 Merkle, and adapter invariants verified.",
        ["invariants-core", "invariants-mandate", "export-merkle", "adapters"],
    ),
    2: (
        "Full O->A0 cycle with doubles",
        "Custody chain, monotonicity, idempotency, and structural export verified.",
        ["e2e-doubles"],
    ),
    3: (
        "E2E-09 SYNTHETIC: verified by 7 real clients",
        "Synthetic PKI + journal -> checkpoint -> bundle. verify-d2 exit 0 x7. "
        "Proves FORMAT and PIPELINE, not production wiring.",
        ["oracle", "d2wire", "synthetic", "verify-seven"],
    ),
    4: (
        "E2E-09 PRODUCTION: real agent evidence",
        "Requires WIRE-1..11 + real quorum ceremony + real WebAuthn mint.",
        ["real-wiring"],
    ),
}


@dataclass
class Phase:
    id: str
    title: str
    cmd: list[str]
    cwd: str = "{root}"
    needs: list[str] = field(default_factory=list)
    requires_files: list[str] = field(default_factory=list)
    requires_tools: list[str] = field(default_factory=list)
    optional: bool = False
    deferred: bool = False
    timeout: int = 900
    demonstrates: str = ""


PHASES: list[Phase] = [
    Phase(
        "arch-af",
        "AF structural gates (G0..G19)",
        ["cargo", "run", "--locked", "-p", "xtask", "--bin", "arch_af"],
        requires_files=["xtask/src/bin/arch_af.rs"],
        requires_tools=["cargo"],
        timeout=600,
        demonstrates="A0 without inference; sentinel isolated; no protobuf2; der pinned",
    ),
    Phase(
        "contracts",
        "OpenAPI + config contracts",
        ["{py}", "tools/audit/validate_contract.py", "."],
        requires_files=["tools/audit/validate_contract.py"],
        requires_tools=["python"],
        timeout=120,
        demonstrates="Parseable schemas, resolved $refs, unique operationIds",
    ),
    Phase(
        "invariants-core",
        "A0: 24 invariants + crash-consistency",
        ["cargo", "test", "--locked", "-p", "nx-effects"],
        needs=["arch-af"],
        requires_files=["crates/nx-effects/Cargo.toml"],
        requires_tools=["cargo"],
        timeout=900,
        demonstrates="I1..I24 on models; exactly-once across 3 failure modes",
    ),
    Phase(
        "invariants-mandate",
        "Mandates: WebAuthn binding + attestation + policy",
        ["cargo", "test", "--locked", "-p", "nx-mandate"],
        needs=["arch-af"],
        requires_files=["crates/nx-mandate/Cargo.toml"],
        requires_tools=["cargo"],
        timeout=600,
        demonstrates="M1..M16 + WIRE-10 attestation verification",
    ),
    Phase(
        "export-merkle",
        "RFC 9162 Merkle (C1 regression)",
        ["cargo", "test", "--locked", "-p", "nx-evidence-export"],
        requires_files=["crates/nx-evidence-export/Cargo.toml"],
        requires_tools=["cargo"],
        timeout=600,
        demonstrates="MTH split k=largest pow2 < n; sound inclusion proofs",
    ),
    Phase(
        "adapters",
        "Adapters under hostile upstreams",
        ["cargo", "test", "--locked", "-p", "nx-effects-adapters"],
        needs=["invariants-core"],
        requires_files=["crates/nx-effects-adapters/Cargo.toml"],
        requires_tools=["cargo"],
        timeout=600,
        demonstrates="Poison latch, monotonicity, DoubleSigner all-or-nothing, panic->false",
    ),
    Phase(
        "e2e-doubles",
        "Full O->mint->A0->export cycle (doubles)",
        ["cargo", "test", "--locked", "-p", "nx-e2e", "--test", "e2e_mandate"],
        needs=["invariants-core", "invariants-mandate", "export-merkle", "adapters"],
        requires_files=["crates/nx-e2e/tests/e2e_mandate.rs"],
        requires_tools=["cargo"],
        timeout=900,
        demonstrates="E2E-01..08; does not claim verify-d2 exit 0",
    ),
    Phase(
        "kani",
        "Exhaustive proofs (Kani)",
        ["cargo", "kani", "-p", "nx-effects"],
        needs=["invariants-core"],
        requires_files=["crates/nx-effects/tests/kani_proofs.rs"],
        requires_tools=["cargo-kani"],
        optional=True,
        timeout=3600,
        demonstrates="I19 soundness over exhaustive bounded domain",
    ),
    Phase(
        "loom",
        "Memory interleavings (loom)",
        ["cargo", "test", "--locked", "-p", "nx-effects", "--test", "loom_fencing", "--release"],
        needs=["invariants-core"],
        requires_files=["crates/nx-effects/tests/loom_fencing.rs"],
        requires_tools=["cargo"],
        optional=True,
        timeout=1800,
        demonstrates="I13 fencing under loom memory model",
    ),
    Phase(
        "oracle",
        "WI-11: empirical D2 layout oracle",
        ["go", "run", "./tools/wi11", "--seed", "{seed}", "--out", "{root}/audit/d2_layout.json"],
        cwd="{zt}",
        requires_files=["{zt}/tools/wi11/layout_oracle.go"],
        requires_tools=["go"],
        timeout=600,
        demonstrates="key_hash and preimage confirmed by real signature verification",
    ),
    Phase(
        "d2wire",
        "Byte-exact D2 wire codec 68/76/2432",
        ["go", "test", "./internal/d2wire/...", "-v"],
        cwd="{zt}",
        needs=["oracle"],
        requires_files=["{zt}/internal/d2wire/layout.go"],
        requires_tools=["go"],
        timeout=300,
        demonstrates="WI-11a,b,c,e: fail-closed without probe, byte-exact round-trip",
    ),
    Phase(
        "synthetic",
        "Synthetic PKI -> bundle (SY-01..05)",
        [
            "go",
            "run",
            "./tools/wi11/synthetic",
            "--layout",
            "{root}/audit/d2_layout.json",
            "--seed",
            "{seed}",
            "--journal",
            "{root}/audit/journal.jsonl",
            "--out",
            "{root}/audit/synthetic_bundle",
            "--repo",
            "{zt}",
        ],
        cwd="{zt}",
        needs=["oracle", "d2wire"],
        requires_files=["{zt}/tools/wi11/synthetic/main.go", "{root}/audit/journal.jsonl"],
        requires_tools=["go"],
        timeout=900,
        demonstrates="B1/B2/A3 end-to-end: OK=0, rootflip=10, no-origin=18, quorum=17",
    ),
    Phase(
        "verify-seven",
        "E2E-09: verify-d2 exit 0 in 7 languages",
        [
            "{py}",
            "tools/e2e/verify_seven.py",
            "--bundle",
            "audit/synthetic_bundle",
            "--clients",
            "tools/e2e/clients.json",
            "--repo",
            "{zt}",
            "--report",
            "audit/e2e09.json",
        ],
        needs=["synthetic"],
        requires_files=["tools/e2e/verify_seven.py", "tools/e2e/clients.json"],
        requires_tools=["python"],
        timeout=1800,
        demonstrates="Format and pipeline verified by 7 independent real clients",
    ),
    Phase(
        "real-wiring",
        "E2E-09 PRODUCTION (WIRE-1..11)",
        [
            "cargo",
            "test",
            "--locked",
            "-p",
            "nx-e2e",
            "--features",
            "real-wiring",
            "--test",
            "e2e_real",
            "--",
            "--ignored",
        ],
        needs=["e2e-doubles", "verify-seven"],
        requires_files=["crates/nx-e2e/tests/e2e_real.rs"],
        requires_tools=["cargo"],
        deferred=True,
        timeout=1800,
        demonstrates="Real agent evidence with production cryptography and ceremony",
    ),
]

BY_ID = {p.id: p for p in PHASES}
