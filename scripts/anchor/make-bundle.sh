#!/usr/bin/env bash
# Build a self-contained Merkle anchor evidence bundle.
#
# The bundle proves, without the NexusZT repository:
#   1. one receipt is a leaf of a Merkle tree with a given root and size,
#      checked from that receipt and its inclusion proof alone;
#   2. an RFC 3161 timestamp token covers that root;
#   3. the token verifies against the trusted roots in the bundle.
#
# Usage: make-bundle.sh [output-dir]   (default: a fresh temporary directory)
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
out="${1:-$(mktemp -d)}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

hash_node() { # left_hex right_hex -> hex
    { printf '\x01'; printf '%s%s' "$1" "$2" | xxd -r -p; } | sha256sum | cut -d' ' -f1
}

largest_pow2_lt() { # n -> largest power of two strictly less than n
    local n=$1 p=1
    while [ $((p * 2)) -lt "$n" ]; do p=$((p * 2)); done
    echo "$p"
}

# Eight demo receipts: canonical JSON lines, one per leaf.
receipts=()
for i in 1 2 3 4 5 6 7 8; do
    receipts+=("$(printf '{"kind":"decision","payload":"receipt-%d","seq":%d,"sessionId":"bundle"}' "$i" "$i")")
done

leaves=()
for receipt in "${receipts[@]}"; do
    leaves+=("$({ printf '\x00'; printf '%s\n' "$receipt"; } | sha256sum | cut -d' ' -f1)")
done

mth_range() { # start count -> hex
    local start=$1 count=$2
    if [ "$count" -eq 1 ]; then echo "${leaves[$start]}"; return; fi
    local k
    k=$(largest_pow2_lt "$count")
    hash_node "$(mth_range "$start" "$k")" "$(mth_range $((start + k)) $((count - k)))"
}

path_range() { # index start count -> one sibling hash per line, bottom-up
    local index=$1 start=$2 count=$3
    [ "$count" -eq 1 ] && return
    local k
    k=$(largest_pow2_lt "$count")
    if [ "$index" -lt "$k" ]; then
        path_range "$index" "$start" "$k"
        mth_range $((start + k)) $((count - k))
    else
        path_range $((index - k)) $((start + k)) $((count - k))
        mth_range "$start" "$k"
    fi
}

tree_size=8
index=4
root=$(mth_range 0 "$tree_size")
path_range "$index" 0 "$tree_size" > "$out/inclusion-proof.txt"
printf '%s\n' "${receipts[$index]}" > "$out/receipt.canonical.json"
printf '{"tree_size":%d,"root":"%s","leaf_index":%d}\n' "$tree_size" "$root" "$index" > "$out/checkpoint.json"

# The TSA stamps the root bytes themselves.
printf '%s' "$root" | xxd -r -p > "$out/root.bin"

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

cp "$repo_root/scripts/anchor/verify-bundle.sh" "$out/verify-bundle.sh"
cat > "$out/VERIFY.md" <<'EOF'
# Merkle anchor evidence bundle

Self-contained evidence that a receipt is included in an anchored Merkle
checkpoint. Nothing here needs the NexusZT repository or any private key.

Contents:
- checkpoint.json - tree size, Merkle root (hex) and the leaf index the
  receipt occupies.
- receipt.canonical.json - the receipt's canonical bytes (one leaf).
- inclusion-proof.txt - the RFC 9162 inclusion proof, one sibling hash per
  line, bottom-up.
- root.bin - the checkpoint root bytes; the TSA token covers exactly these.
- token-1.tsr - the TSA's RFC 3161 TimeStampResp over root.bin.
- roots.pem - the trusted TSA root.
- signer.pem - the TSA signer certificate (untrusted intermediate for openssl).
- verify-bundle.sh - the verifier.

Run:

    ./verify-bundle.sh .

It checks that SHA-256(0x00 || receipt) walks the proof to the checkpoint root,
that root.bin carries that root, and that the token covers root.bin and
verifies against roots.pem. By hand, the token check is:

    openssl ts -verify -data root.bin -in token-1.tsr -CAfile roots.pem -untrusted signer.pem

The demo TSA is generated per bundle; a deployed bundle uses the operator's
real TSA. A rewritten log is caught by rebuilding the root from the log and
comparing it with checkpoint.json - the same divergence recover_chains_anchored
reports as ChainFork.
EOF

echo "wrote bundle $out"
