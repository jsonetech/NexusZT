#!/usr/bin/env bash
# Build a self-contained Merkle anchor evidence bundle from a REAL receipt.
#
# The bundle proves, without the NexusZT repository:
#   1. the receipt's Ed25519 signature over its canonical bytes;
#   2. the receipt is a leaf of the log's Merkle tree with a given root and size;
#   3. an RFC 3161 timestamp token covers that root (when one is present).
#
# The Merkle parts come from `nexus-bundle export` (the Rust exporter of
# crates/nexus-gateway): it reads the real receipt log, verifies the selected
# receipt and the log's chains, and only then builds the checkpoint and the
# inclusion proof. Without a configured TSA, a throwaway demo TSA stamps the
# root so the bundle still exercises the whole chain of evidence.
#
# Usage: make-bundle.sh [output-dir] [--allow-dev-self-signed-tsa]   (default: a fresh temporary directory)
#
# Environment:
#   NEXUS_BUNDLE_LOG        receipt log to read (default: the ACP receipt log)
#   NEXUS_BUNDLE_TENANT     read the log of this tenant instead of the installation log
#   NEXUS_BUNDLE_INDEX      leaf index to prove (default: the newest receipt)
#   NEXUS_BUNDLE_RECEIPT_ID prove this receipt id instead of an index
#   NEXUS_BUNDLE_STATE_DIR  ACP state directory (default: from the environment)
#   NEXUS_TSA_URL           anchor the checkpoint with this TSA
#   NEXUS_TSA_ROOTS         trusted TSA roots (PEM); required with NEXUS_TSA_URL
#   NEXUS_ALLOW_DEV_TSA=1   opt in to a throwaway local self-signed TSA when NEXUS_TSA_URL is unset
#   NEXUS_BUNDLE_BIN        prebuilt nexus-bundle binary (default: cargo build)
#
# Paths are read by the native exporter: on Windows (Git Bash) give it native
# paths for the environment variables; the output directory is converted here.
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
allow_dev_tsa="${NEXUS_ALLOW_DEV_TSA:-0}"
out=""
for arg in "$@"; do
    case "$arg" in
        --allow-dev-self-signed-tsa) allow_dev_tsa="1" ;;
        *)
            if [ -n "$out" ]; then
                echo "ERROR: unexpected argument '$arg'" >&2
                exit 2
            fi
            out="$arg"
            ;;
    esac
done
out="${out:-$(mktemp -d)}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
# The exporter is a native program: hand it a native path on Windows.
out_native="$out"
if command -v cygpath >/dev/null 2>&1; then out_native="$(cygpath -w "$out")"; fi

args=(export --out "$out_native")
[ -n "${NEXUS_BUNDLE_LOG:-}" ] && args+=(--log "$NEXUS_BUNDLE_LOG")
[ -n "${NEXUS_BUNDLE_TENANT:-}" ] && args+=(--tenant "$NEXUS_BUNDLE_TENANT")
[ -n "${NEXUS_BUNDLE_INDEX:-}" ] && args+=(--index "$NEXUS_BUNDLE_INDEX")
[ -n "${NEXUS_BUNDLE_RECEIPT_ID:-}" ] && args+=(--receipt-id "$NEXUS_BUNDLE_RECEIPT_ID")
[ -n "${NEXUS_BUNDLE_STATE_DIR:-}" ] && args+=(--state-dir "$NEXUS_BUNDLE_STATE_DIR")
[ -n "${NEXUS_TSA_URL:-}" ] && args+=(--tsa-url "$NEXUS_TSA_URL")
[ -n "${NEXUS_TSA_ROOTS:-}" ] && args+=(--tsa-roots "$NEXUS_TSA_ROOTS")

bin="${NEXUS_BUNDLE_BIN:-$repo_root/target/debug/nexus-bundle}"
if [ ! -x "$bin" ] && [ -x "$bin.exe" ]; then bin="$bin.exe"; fi
if [ ! -x "$bin" ]; then
    cargo build --quiet --manifest-path "$repo_root/Cargo.toml" -p nexus-gateway --bin nexus-bundle
fi

anchor_status=0
"$bin" "${args[@]}" || anchor_status=$?

# Fail closed unless a real TSA is configured or dev self-signed TSA is opted in.
if [ "$anchor_status" -eq 0 ] && [ -z "${NEXUS_TSA_URL:-}" ] && ! compgen -G "$out/token-*.tsr" >/dev/null; then
    if [ "$allow_dev_tsa" != "1" ]; then
        echo "ERROR: NEXUS_TSA_URL is unset; refusing to mint a self-signed TSA root. Set NEXUS_TSA_URL + NEXUS_TSA_ROOTS or pass --allow-dev-self-signed-tsa (NON-PRODUCTION)." >&2
        exit 1
    fi
    echo "WARNING: NON-PRODUCTION — generating a throwaway local self-signed TSA root" >&2
    work="$(mktemp -d)"
    trap 'rm -rf "$work"' EXIT
    # openssl is a native program: paths embedded in its config file are never
    # translated by the shell, so use the native form (C:/...) when we are under
    # Git Bash and keep the plain path elsewhere.
    work_native="$work"
    if command -v cygpath >/dev/null 2>&1; then work_native="$(cygpath -m "$work")"; fi
    cat > "$work/root.cnf" <<EOF
[ req ]
distinguished_name = dn
prompt = no
x509_extensions = v3_ca
[ dn ]
CN = Bundle TSA Root
[ v3_ca ]
basicConstraints = critical,CA:TRUE
keyUsage = critical,keyCertSign,cRLSign
EOF
    openssl req -x509 -newkey rsa:2048 -nodes -keyout "$work/root.key" -out "$work/root.crt" -days 3650 -config "$work/root.cnf" >/dev/null 2>&1
    cat > "$work/tsa.cnf.dn" <<EOF
[ req ]
distinguished_name = dn
prompt = no
[ dn ]
CN = Bundle TSA Signer
EOF
    openssl req -newkey rsa:2048 -nodes -keyout "$work/tsa.key" -out "$work/tsa.csr" -config "$work/tsa.cnf.dn" >/dev/null 2>&1
    printf 'basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=critical,timeStamping\n' > "$work/tsa.ext"
    openssl x509 -req -in "$work/tsa.csr" -CA "$work/root.crt" -CAkey "$work/root.key" -CAcreateserial -out "$work/tsa.crt" -days 3650 -extfile "$work/tsa.ext" >/dev/null 2>&1
    cat > "$work/tsa.cnf" <<EOF
[ tsa ]
default_tsa = tsa_config1
[ tsa_config1 ]
dir = $work_native
serial = $work_native/serial
crypto_device = builtin
signer_cert = $work_native/tsa.crt
certs = $work_native/root.crt
signer_key = $work_native/tsa.key
signer_digest = sha256
default_policy = 1.2.3.4.1
digests = sha256
accuracy = secs:1
ordering = yes
tsa_name = yes
ess_cert_id_chain = no
EOF
    echo 01 > "$work/serial"
    openssl ts -query -data "$out/root.bin" -sha256 -cert -out "$work/root.tsq" >/dev/null 2>&1
    openssl ts -reply -config "$work/tsa.cnf" -queryfile "$work/root.tsq" -out "$out/token-1.tsr" 2>/dev/null
    cp "$work/root.crt" "$out/roots.pem"
    cp "$work/tsa.crt" "$out/signer.pem"
fi

cp "$repo_root/scripts/anchor/verify-bundle.sh" "$out/verify-bundle.sh"
cat > "$out/VERIFY.md" <<'EOF'
# Merkle anchor evidence bundle

Self-contained evidence that one REAL receipt of the receipt log is signed
and included in a Merkle checkpoint. Nothing here needs the NexusZT
repository or any private key.

Contents:
- checkpoint.json - tree size, Merkle root (hex) and the leaf index the
  receipt occupies.
- receipt.canonical.json - the receipt's canonical bytes, exactly what the
  signature covers (after the domain prefix).
- receipt.envelope.json - the signed envelope's fields: alg, kid,
  payloadSha256, publicKeyHex, signatureHex.
- receipt.leaf.canonical.json - the canonical signed receipt: the Merkle leaf.
- inclusion-proof.txt - the RFC 9162 inclusion proof, one sibling hash per
  line, bottom-up.
- root.bin - the checkpoint root bytes; a TSA token covers exactly these.
- token-*.tsr - the TSA's RFC 3161 TimeStampResp over root.bin, when the
  checkpoint was timestamped.
- roots.pem / signer.pem - the trusted TSA root and the TSA signer
  certificate, when a token is present.
- checkpoint.note - optional C2SP tlog-checkpoint note with Ed25519 witness
  cosignatures over tree_size, root and origin (F5).
- witness-keys/<name>.hex - optional 32-byte hex Ed25519 witness public keys
  used by verify-bundle.sh to check cosignatures offline.
- verify-bundle.sh - the verifier.

Run:

    ./verify-bundle.sh .

It checks that the receipt's Ed25519 signature verifies against the key it
carries (and that the kid is that key's digest), that SHA-256(0x00 || the
canonical signed receipt) walks the proof to the checkpoint root, that
root.bin carries that root, and that every token covers root.bin and verifies
against roots.pem. By hand, the signature check needs OpenSSL 3:

    openssl pkeyutl -verify -pubin -inkey key.pem -rawin -in message.bin -sigfile signature.bin

If checkpoint.note is present, verify-bundle.sh also checks that the note's
tree_size and root match checkpoint.json/root.bin and that at least 2 distinct
witness cosignatures are attached; with witness-keys/<name>.hex it verifies the
cosignatures offline over the canonical 3-line note body. Real third-party
quorum additionally requires distinct witness operators and separate-account
WORM retention, which a local bundle cannot establish by itself.

It does NOT prove who owns the signing key, that the attested fact is true, or
- without a token - when the checkpoint existed.

A rewritten log is caught by rebuilding the root from the log and comparing it
with checkpoint.json - the same divergence recover_chains_anchored reports as
ChainFork.
EOF

echo "wrote bundle $out"
[ "$anchor_status" -eq 0 ] || exit "$anchor_status"
