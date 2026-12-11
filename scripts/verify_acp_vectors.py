#!/usr/bin/env python3
"""Independent cross-language verifier for nexus-acp v1.1 Ed25519 receipts."""

import hashlib
import json
import pathlib
import sys

DOMAIN = b"nexus-acp/receipt/v1.1\x00"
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


def canonical_from_obj(obj) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def main() -> int:
    assert len(DOMAIN) == 23, f"expected 23-byte domain prefix, got {len(DOMAIN)}"
    fixture_path = pathlib.Path(__file__).resolve().parent.parent / "crates" / "nexus-acp" / "tests" / "fixtures" / "golden_v1_1.json"
    if not fixture_path.exists():
        print(f"Missing fixture: {fixture_path}", file=sys.stderr)
        return 1

    data = json.loads(fixture_path.read_text(encoding="utf-8"))
    try:
        from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
    except ImportError:
        Ed25519PublicKey = None

    prev_hash = GENESIS_PREV_HASH
    for idx, item in enumerate(data["vectors"]):
        canon_bytes = canonical_strict_bytes(json.dumps(item["receipt"], ensure_ascii=False))
        assert canon_bytes.decode("utf-8") == item["canonical"], f"canonical mismatch at idx {idx}"

        digest = hashlib.sha256(canon_bytes).hexdigest()
        assert digest == item["payloadSha256"], f"sha256 mismatch at idx {idx}"
        assert item["receipt"]["prevHash"] == prev_hash, f"prevHash chain break at idx {idx}"
        assert item["receipt"]["seq"] == idx, f"seq mismatch at idx {idx}"

        pk_bytes = bytes.fromhex(item["publicKeyHex"])
        expected_kid = hashlib.sha256(pk_bytes).hexdigest()[:16]
        assert item["kid"] == expected_kid, f"kid mismatch at idx {idx}"

        if Ed25519PublicKey is not None:
            pk = Ed25519PublicKey.from_public_bytes(pk_bytes)
            pk.verify(bytes.fromhex(item["signatureHex"]), DOMAIN + canon_bytes)

        prev_hash = digest

    mode = "with Ed25519 cryptography" if Ed25519PublicKey is not None else "canonical + sha256 + chain (cryptography pkg not installed)"
    print(f"Verified {len(data['vectors'])} frozen v1.1 vectors ({mode}).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
