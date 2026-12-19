#!/usr/bin/env bash
# Verify an anchor evidence bundle without the NexusZT repository.
#
# The bundle is self-contained (see make-bundle.sh): a checkpoint, one or more
# RFC 3161 token responses, the trusted roots, the signer certificate and the
# stamped data. Only openssl and sha256sum are needed.
#
# Usage: verify-bundle.sh <BUNDLE_DIR>
set -euo pipefail

bundle="${1:?usage: verify-bundle.sh <bundle-dir>}"
cd "$bundle"

root=$(sha256sum data.txt | cut -d' ' -f1)
expected=$(sed -n 's/.*"root":"\([0-9a-f]*\)".*/\1/p' checkpoint.json)
if [ "$root" != "$expected" ]; then
  echo "FAIL: data.txt hashes to $root but the checkpoint root is $expected" >&2
  exit 1
fi
echo "OK: data.txt hashes to the checkpoint root $root"

found=0
for token in token-*.tsr; do
  [ -e "$token" ] || continue
  openssl ts -verify -data data.txt -in "$token" -CAfile roots.pem -untrusted signer.pem >/dev/null 2>&1 || {
    echo "FAIL: $token does not verify against roots.pem" >&2
    exit 1
  }
  echo "OK: $token verifies against roots.pem"
  found=$((found + 1))
done
if [ "$found" -eq 0 ]; then
  echo "FAIL: the bundle carries no token-*.tsr" >&2
  exit 1
fi

echo "VERIFIED: the checkpoint is anchored and the data matches it"
