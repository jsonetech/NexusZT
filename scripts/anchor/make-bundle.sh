#!/usr/bin/env bash
# Build a self-contained anchor evidence bundle from the TSA test fixtures.
#
# The bundle is what an external auditor receives: the checkpoint, the RFC 3161
# token responses that anchor it, the trusted roots, the signer certificate and
# the stamped data. It carries its own verifier, so the auditor needs neither
# this repository nor any private key.
#
# Usage: make-bundle.sh [OUTPUT_DIR]   (default: a fresh temporary directory)
set -euo pipefail

repo_root=$(cd "$(dirname "$0")/../.." && pwd)
fixtures="$repo_root/crates/nexus-gateway/tests/fixtures/tsa"
out="${1:-$(mktemp -d)}"
mkdir -p "$out"

cp "$fixtures/data.txt" "$out/data.txt"
cp "$fixtures/resp.tsr" "$out/token-1.tsr"
cp "$fixtures/ca.crt" "$out/roots.pem"
cp "$fixtures/tsa.crt" "$out/signer.pem"
root=$(sha256sum "$out/data.txt" | cut -d' ' -f1)
printf '{"tree_size":1,"root":"%s"}\n' "$root" > "$out/checkpoint.json"
cp "$repo_root/scripts/anchor/verify-bundle.sh" "$out/verify-bundle.sh"

cat > "$out/VERIFY.md" <<'EOF'
# Anchor evidence bundle

Evidence that a checkpoint was anchored by an RFC 3161 TSA. Nothing here needs
the NexusZT repository, its keys, or network access.

Contents:
- `checkpoint.json` - the anchored checkpoint: tree size and Merkle root (hex).
- `token-1.tsr` - the TSA's RFC 3161 TimeStampResp over the checkpoint root.
- `roots.pem` - the trusted TSA root.
- `signer.pem` - the TSA signer certificate (untrusted intermediate for openssl).
- `data.txt` - the stamped data; its SHA-256 must equal the checkpoint root.
- `verify-bundle.sh` - the verifier.

Verify:

    ./verify-bundle.sh .

or by hand:

    sha256sum data.txt
    openssl ts -verify -data data.txt -in token-1.tsr -CAfile roots.pem -untrusted signer.pem

A rewritten log is caught by recomputing the Merkle root over the log and
comparing it with `checkpoint.json`: a mismatch is the fork that
`recover_chains_anchored` reports as `ChainFork`, so the external verifier and
the in-repo recovery reach the same verdict.
EOF

echo "wrote bundle $out"
