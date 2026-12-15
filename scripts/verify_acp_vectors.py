#!/usr/bin/env python3
"""Independent cross-language verifier for nexus-acp v1.1 and v1.2 Ed25519 receipts."""

import hashlib
import json
import pathlib
import sys

DOMAIN_V1_1 = b"nexus-acp/receipt/v1.1\x00"
DOMAIN_V1_2 = b"nexus-acp/receipt/v1.2\x00"
GENESIS_PREV_HASH = "0" * 64


def _reject_float(val: str):
    raise ValueError(f"float forbidden in canonical receipt: {val}")


def _no_duplicate_keys(pairs):
    seen = set()
    out = {}
    for k, v in pairs:
        if k in seen:
            raise ValueError(f"duplicate JSON key: {k}")
        seen.add(k)
        out[k] = v
    return out


def canonical_strict_bytes(raw_text: str) -> bytes:
    obj = json.loads(
        raw_text,
        parse_float=_reject_float,
        object_pairs_hook=_no_duplicate_keys,
    )
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def domain_for_version(version: str) -> bytes:
    if version == "1.1":
        return DOMAIN_V1_1
    if version == "1.2":
        return DOMAIN_V1_2
    raise ValueError(f"unsupported receipt version: {version!r}")


def verify_fixture(fixture_path: pathlib.Path, expected_version: str, expected_count: int, Ed25519PublicKey) -> list:
    data = json.loads(fixture_path.read_text(encoding="utf-8"))
    vectors = data["vectors"]
    assert len(vectors) == expected_count, (
        f"{fixture_path.name}: expected {expected_count} vectors, got {len(vectors)}"
    )

    prev_hash = GENESIS_PREV_HASH
    for idx, item in enumerate(vectors):
        receipt = item["receipt"]
        assert receipt["v"] == expected_version, f"version mismatch at idx {idx}: {receipt['v']}"
        domain = domain_for_version(receipt["v"])

        canon_bytes = canonical_strict_bytes(json.dumps(receipt, ensure_ascii=False))
        assert canon_bytes.decode("utf-8") == item["canonical"], f"canonical mismatch at idx {idx}"

        # Nested decisionRef key-order invariance check.
        if isinstance(receipt.get("decisionRef"), dict):
            dr = receipt["decisionRef"]
            swapped = dict(receipt)
            swapped["decisionRef"] = {"requestHash": dr["requestHash"], "seq": dr["seq"]}
            assert canonical_strict_bytes(json.dumps(swapped, ensure_ascii=False)) == canon_bytes

        digest = hashlib.sha256(canon_bytes).hexdigest()
        assert digest == item["payloadSha256"], f"sha256 mismatch at idx {idx}"
        assert receipt["prevHash"] == prev_hash, f"prevHash chain break at idx {idx}"
        assert receipt["seq"] == idx, f"seq mismatch at idx {idx}"

        if expected_version == "1.2":
            kind = receipt.get("kind")
            assert kind in ("decision", "observation", "audit_gap", "posture"), f"invalid v1.2 kind: {kind}"
            if kind == "observation":
                assert receipt.get("decidedBy") == "agent", "observation must have decidedBy=agent"
                assert receipt.get("finalOutcome", {}).get("outcome") == "observed"
            if kind == "audit_gap":
                assert receipt.get("gap", {}).get("lostCount", 0) > 0, "audit_gap lostCount must be > 0"
            if kind == "posture":
                for tier_field in ("e_tier", "i_tier", "a_tier", "k_tier"):
                    tier = receipt.get(tier_field)
                    assert isinstance(tier, int) and 0 <= tier <= 3, f"invalid posture {tier_field}: {tier}"
                assert isinstance(receipt.get("platform"), str) and receipt["platform"], "posture needs platform"
                assert isinstance(receipt.get("degraded"), bool), "posture needs boolean degraded"
                if "probe_evidence" in receipt:
                    assert isinstance(receipt["probe_evidence"], dict), "probe_evidence must be an object"

        pk_bytes = bytes.fromhex(item["publicKeyHex"])
        expected_kid = hashlib.sha256(pk_bytes).hexdigest()[:16]
        assert item["kid"] == expected_kid, f"kid mismatch at idx {idx}"

        if Ed25519PublicKey is not None:
            pk = Ed25519PublicKey.from_public_bytes(pk_bytes)
            pk.verify(bytes.fromhex(item["signatureHex"]), domain + canon_bytes)

        prev_hash = digest
    return vectors


def main() -> int:
    assert len(DOMAIN_V1_1) == 23, f"expected 23-byte v1.1 domain, got {len(DOMAIN_V1_1)}"
    assert len(DOMAIN_V1_2) == 23, f"expected 23-byte v1.2 domain, got {len(DOMAIN_V1_2)}"

    fixtures_dir = pathlib.Path(__file__).resolve().parent.parent / "crates" / "nexus-acp" / "tests" / "fixtures"
    v1_1_path = fixtures_dir / "golden_v1_1.json"
    v1_2_path = fixtures_dir / "golden_v1_2.json"

    try:
        from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
    except ImportError:
        Ed25519PublicKey = None

    v1_1_vecs = verify_fixture(v1_1_path, "1.1", 13, Ed25519PublicKey)
    mode = "with Ed25519 cryptography" if Ed25519PublicKey is not None else "canonical + sha256 + chain"
    print(f"Verified {len(v1_1_vecs)} frozen v1.1 vectors ({mode}).")

    if v1_2_path.exists():
        v1_2_vecs = verify_fixture(v1_2_path, "1.2", 5, Ed25519PublicKey)
        # Negative cross-domain check: v1.2 signature MUST fail under v1.1 domain.
        if Ed25519PublicKey is not None:
            sample = v1_2_vecs[0]
            pk = Ed25519PublicKey.from_public_bytes(bytes.fromhex(sample["publicKeyHex"]))
            canon = canonical_strict_bytes(json.dumps(sample["receipt"], ensure_ascii=False))
            try:
                pk.verify(bytes.fromhex(sample["signatureHex"]), DOMAIN_V1_1 + canon)
                raise AssertionError("cross-domain verification unexpectedly succeeded")
            except Exception as exc:
                if isinstance(exc, AssertionError):
                    raise
        print(f"Verified {len(v1_2_vecs)} frozen v1.2 vectors + cross-domain rejection ({mode}).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
