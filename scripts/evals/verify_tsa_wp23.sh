#!/usr/bin/env sh
# SPDX-License-Identifier: Apache-2.0
# Reproducible RFC 3161 live TSA verification spike (WP2.3).
# Requests a SHA-256 timestamp token for a 32-byte digest and verifies the
# returned TSR offline against the configured CA and TSA leaf certificate.
set -eu

TSA_URL="${NEXUS_ZT_TSA_URL:-https://freetsa.org/tsr}"
CA_URL="${NEXUS_ZT_TSA_CA_URL:-https://freetsa.org/files/cacert.pem}"
TSA_CERT_URL="${NEXUS_ZT_TSA_CERT_URL:-https://freetsa.org/files/tsa.crt}"
WORK_DIR="${1:-target/tmp/wp23-spike}"

mkdir -p "$WORK_DIR"
trap 'rm -f "$WORK_DIR/root.bin" "$WORK_DIR/req.tsq"' EXIT

if [ ! -f "$WORK_DIR/root.bin" ]; then
  dd if=/dev/zero of="$WORK_DIR/root.bin" bs=32 count=1 status=none
fi

openssl ts -query -data "$WORK_DIR/root.bin" -no_nonce -sha256 -cert -out "$WORK_DIR/req.tsq"

curl -fsSL \
  -H "Content-Type: application/timestamp-query" \
  --data-binary "@$WORK_DIR/req.tsq" \
  "$TSA_URL" \
  -o "$WORK_DIR/resp.tsr"

curl -fsSL "$CA_URL" -o "$WORK_DIR/cacert.pem"
curl -fsSL "$TSA_CERT_URL" -o "$WORK_DIR/tsa.crt"

openssl ts -reply -in "$WORK_DIR/resp.tsr" -text | grep -E "Status:|Hash Algorithm:|Serial number:|Time stamp:"
openssl ts -verify \
  -in "$WORK_DIR/resp.tsr" \
  -queryfile "$WORK_DIR/req.tsq" \
  -CAfile "$WORK_DIR/cacert.pem" \
  -untrusted "$WORK_DIR/tsa.crt"
