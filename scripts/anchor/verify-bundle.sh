#!/usr/bin/env bash
# Verify a Merkle anchor evidence bundle without the NexusZT repository.
#
# Needs only openssl, sha256sum, xxd and cmp. Checks, in order:
#   1. the receipt is signed: Ed25519 over `nexus-acp/receipt/v1.2\0` plus the
#      canonical receipt, against the key the receipt carries, with the key id
#      being that key's digest and the receipt hash being the declared one;
#   2. the canonical signed receipt rebuilt from the envelope and the receipt
#      is one leaf, and the inclusion proof walks it to the checkpoint root at
#      the checkpoint tree size (no other receipt needed);
#   3. root.bin carries that checkpoint root;
#   4. every TSA token covers root.bin and verifies against roots.pem.
#
# What it does NOT prove: who owns the signing key (the bundle carries no
# trusted key to compare it with), that the attested fact is true, or - when
# no token is present - when the checkpoint existed.
#
# Usage: verify-bundle.sh <bundle-dir>
set -euo pipefail

bundle="${1:?usage: verify-bundle.sh <bundle-dir>}"
cd "$bundle"

fail() { echo "FAIL: $*" >&2; exit 1; }

hash_node() { # left_hex right_hex -> hex
    { printf '\x01'; printf '%s%s' "$1" "$2" | xxd -r -p; } | sha256sum | cut -d' ' -f1
}

hex_only() { # value -> 0 when it is non-empty lowercase hex
    case "$1" in ''|*[!0-9a-f]*) return 1 ;; *) return 0 ;; esac
}

root=$(sed -n 's/.*"root":"\([0-9a-f]*\)".*/\1/p' checkpoint.json)
tree_size=$(sed -n 's/.*"tree_size":\([0-9]*\).*/\1/p' checkpoint.json)
index=$(sed -n 's/.*"leaf_index":\([0-9]*\).*/\1/p' checkpoint.json)
if [ -z "$root" ] || [ -z "$tree_size" ] || [ -z "$index" ]; then
    fail "checkpoint.json is incomplete"
fi
[ ${#root} -eq 64 ] || fail "the checkpoint root is not 32 bytes of hex"
[ "$tree_size" -ge 1 ] || fail "tree_size must be at least 1"
[ "$index" -lt "$tree_size" ] || fail "leaf_index must be inside the tree"

# ---------------------------------------------------------------- envelope
[ -f receipt.envelope.json ] || fail "the bundle has no receipt.envelope.json"
[ -f receipt.canonical.json ] || fail "the bundle has no receipt.canonical.json"
envelope=$(cat receipt.envelope.json)
field() { printf '%s' "$envelope" | sed -n "s/.*\"$1\":\"\([^\"]*\)\".*/\1/p"; }
alg=$(field alg)
kid=$(field kid)
payload_sha256=$(field payloadSha256)
public_key=$(field publicKeyHex)
signature=$(field signatureHex)
[ "$alg" = "Ed25519" ] || fail "the envelope's alg is not Ed25519: '$alg'"
[ ${#kid} -eq 16 ] || fail "kid must be 16 hex characters"
[ ${#payload_sha256} -eq 64 ] || fail "payloadSha256 must be 64 hex characters"
[ ${#public_key} -eq 64 ] || fail "publicKeyHex must be 64 hex characters"
[ ${#signature} -eq 128 ] || fail "signatureHex must be 128 hex characters"
for value in "$kid" "$payload_sha256" "$public_key" "$signature"; do
    hex_only "$value" || fail "an envelope field is not lowercase hex: '$value'"
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# ---------------------------------------------------------------- signature
# The receipt hash the envelope declares is the SHA-256 of the canonical receipt.
actual=$(sha256sum receipt.canonical.json | cut -d' ' -f1)
[ "$actual" = "$payload_sha256" ] \
    || fail "receipt.canonical.json hashes to $actual, the envelope declares $payload_sha256"

# The key id is SHA-256(public key)[0..8], the same 16-char id the receipt carries.
printf '%s' "$public_key" | xxd -r -p > "$work/key.bin"
expected_kid=$(sha256sum "$work/key.bin" | cut -d' ' -f1 | cut -c1-16)
[ "$expected_kid" = "$kid" ] || fail "kid $kid is not the digest of the embedded key ($expected_kid)"

# Ed25519 verification: the SubjectPublicKeyInfo DER of an Ed25519 key is
# 302a300506032b6570032100 || key, and `pkeyutl -rawin` hashes nothing.
# `pkey` and `-rawin` need OpenSSL 3.
{ printf '\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00'; cat "$work/key.bin"; } > "$work/key.der"
openssl pkey -pubin -inform DER -in "$work/key.der" -out "$work/key.pem" 2>/dev/null \
    || fail "openssl cannot read the receipt key (needs OpenSSL 3)"
{ printf 'nexus-acp/receipt/v1.2\0'; cat receipt.canonical.json; } > "$work/message.bin"
printf '%s' "$signature" | xxd -r -p > "$work/signature.bin"
openssl pkeyutl -verify -pubin -inkey "$work/key.pem" -rawin \
    -in "$work/message.bin" -sigfile "$work/signature.bin" >/dev/null 2>&1 \
    || fail "the receipt's Ed25519 signature does not verify against the key it carries"
echo "OK: the receipt is signed by the key it carries (kid $kid)"

# ---------------------------------------------------------------- inclusion
# Rebuild the canonical signed receipt: canonical_strict sorts the object keys,
# so the envelope's fields sit in a fixed order around the canonical receipt.
printf '{"alg":"%s","kid":"%s","payloadSha256":"%s","publicKeyHex":"%s","receipt":' \
    "$alg" "$kid" "$payload_sha256" "$public_key" > "$work/leaf.json"
cat receipt.canonical.json >> "$work/leaf.json"
printf ',"signatureHex":"%s"}' "$signature" >> "$work/leaf.json"
if [ -f receipt.leaf.canonical.json ]; then
    cmp -s "$work/leaf.json" receipt.leaf.canonical.json \
        || fail "the rebuilt canonical receipt differs from receipt.leaf.canonical.json"
fi

# RFC 9162 §2.1.3.2 inclusion verification, from the leaf and proof alone.
current=$({ printf '\x00'; cat "$work/leaf.json"; } | sha256sum | cut -d' ' -f1)
fn="$index"
sn=$((tree_size - 1))
while read -r sibling; do
    [ -n "$sibling" ] || continue
    hex_only "$sibling" || fail "the inclusion proof holds a non-hex sibling: '$sibling'"
    [ "$sn" -ne 0 ] || fail "the proof is longer than the tree"
    if [ $((fn % 2)) -eq 1 ] || [ "$fn" -eq "$sn" ]; then
        current=$(hash_node "$sibling" "$current")
        if [ $((fn % 2)) -eq 0 ]; then
            while [ $((fn % 2)) -eq 0 ] && [ "$fn" -ne 0 ]; do
                fn=$((fn / 2))
                sn=$((sn / 2))
            done
        fi
    else
        current=$(hash_node "$current" "$sibling")
    fi
    fn=$((fn / 2))
    sn=$((sn / 2))
done < inclusion-proof.txt

[ "$sn" -eq 0 ] || fail "the proof does not reach the tree size"
[ "$current" = "$root" ] \
    || fail "the receipt and proof rebuild $current, not the checkpoint root $root"
echo "OK: the receipt is leaf $index of a tree of $tree_size leaves with root $root"

# ---------------------------------------------------------------- checkpoint
printf '%s' "$root" | xxd -r -p > "$work/root.check.bin"
cmp -s "$work/root.check.bin" root.bin || fail "root.bin does not carry the checkpoint root"

# ---------------------------------------------------------------- timestamp
tokens=0
for token in token-*.tsr; do
    [ -f "$token" ] || continue
    tokens=$((tokens + 1))
    [ -f roots.pem ] || { echo "WARNING: $token is present but the bundle has no roots.pem"; continue; }
    untrusted=()
    [ -f signer.pem ] && untrusted=(-untrusted signer.pem)
    openssl ts -verify -data root.bin -in "$token" -CAfile roots.pem "${untrusted[@]}" >/dev/null 2>&1 \
        || fail "$token does not cover the root or does not verify against roots.pem"
    echo "OK: $token covers the root and verifies against roots.pem"
done
if [ "$tokens" -eq 0 ]; then
    echo "WARNING: no TSA token: inclusion is proven, the checkpoint's existence in time is not"
fi

# ------------------------------------------------------------ witness quorum (F5)
# Optional C2SP tlog-checkpoint note with Ed25519 witness cosignatures. When
# present, the note's tree_size and root must equal checkpoint.json/root.bin,
# and at least 2 distinct witness cosignatures must be attached. If
# witness-keys/<name>.hex (64 hex chars) is provided, every cosignature is
# verified offline with openssl against the canonical 3-line note body.
if [ -f checkpoint.note ]; then
    note_origin=$(sed -n '1p' checkpoint.note)
    note_size=$(sed -n '2p' checkpoint.note)
    note_root=$(sed -n '3p' checkpoint.note)
    expected_root_b64=$(openssl enc -base64 -A -in root.bin)
    case "$note_origin" in
        nexus-zt.tlog/v1/?*|nexus-zt.log/?*) ;;
        *) fail "checkpoint.note has an invalid origin: '$note_origin'" ;;
    esac
    [ "$note_size" = "$tree_size" ] \
        || fail "checkpoint.note tree_size $note_size differs from checkpoint.json $tree_size"
    [ "$note_root" = "$expected_root_b64" ] \
        || fail "checkpoint.note root differs from root.bin"
    head -n 3 checkpoint.note > "$work/note.body"

    cosignatures=0
    verified=0
    log_signatures=0
    seen_witnesses=" "
    while IFS= read -r line; do
        [ -n "$line" ] || continue
        # Strip the signature-line prefix: "-- " (legacy) or "— " (D2 em-dash).
        # Either way the first token is the id and the rest is the base64 payload.
        case "$line" in
            *' '*) ;;
            *) fail "checkpoint.note has an invalid cosignature line: '$line'" ;;
        esac
        rest=${line#* }
        id=${rest%% *}
        payload_b64=${rest#* }
        [ -n "$id" ] && [ "$payload_b64" != "$rest" ] \
            || fail "checkpoint.note cosignature lacks a name or payload"
        printf '%s' "$payload_b64" | openssl enc -d -base64 -A -out "$work/sigpayload.bin" 2>/dev/null \
            || fail "checkpoint.note cosignature payload of $id is not valid base64"
        payload_len=$(wc -c < "$work/sigpayload.bin" | tr -d ' ')
        case "$payload_len" in
            68)
                # D2 log signature (type 0x01): key_id[4] ‖ signature[64];
                # the line must name the note origin. Never counted as a witness.
                [ "$id" = "$note_origin" ] \
                    || fail "checkpoint.note log signature must name the note origin"
                log_signatures=$((log_signatures + 1))
                ;;
            64)
                # Legacy Ed25519 witness cosignature: raw 64-byte signature
                # over the canonical note body.
                case "$seen_witnesses" in
                    *" $id "*) continue ;;
                esac
                seen_witnesses="${seen_witnesses}${id} "
                cosignatures=$((cosignatures + 1))
                cp "$work/sigpayload.bin" "$work/cosig.bin"
                keyfile="witness-keys/$id.hex"
                if [ -f "$keyfile" ]; then
                    key_hex=$(tr -d '\r\n' < "$keyfile")
                    [ ${#key_hex} -eq 64 ] || fail "witness-keys/$id.hex is not 32 bytes of hex"
                    { printf '\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00'; printf '%s' "$key_hex" | xxd -r -p; } > "$work/witness.der"
                    openssl pkey -pubin -inform DER -in "$work/witness.der" -out "$work/witness.pem" 2>/dev/null \
                        || fail "witness-keys/$id.hex is not an Ed25519 public key"
                    openssl pkeyutl -verify -pubin -inkey "$work/witness.pem" -rawin \
                        -in "$work/note.body" -sigfile "$work/cosig.bin" >/dev/null 2>&1 \
                        || fail "cosignature of $id does not verify over the checkpoint note"
                    verified=$((verified + 1))
                fi
                ;;
            76)
                # D2 Ed25519 witness cosignature (type 0x04): key_id[4] ‖
                # timestamp[8] BE ‖ signature[64]. Reconstruct the exact C2SP
                # cosignature message from the embedded timestamp and check key_id.
                case "$seen_witnesses" in
                    *" $id "*) continue ;;
                esac
                seen_witnesses="${seen_witnesses}${id} "
                cosignatures=$((cosignatures + 1))
                got_kid=$(dd if="$work/sigpayload.bin" bs=1 count=4 2>/dev/null | xxd -p | tr -d ' \r\n')
                ts_hex=$(dd if="$work/sigpayload.bin" bs=1 skip=4 count=8 2>/dev/null | xxd -p | tr -d ' \r\n')
                [ ${#got_kid} -eq 8 ] && [ ${#ts_hex} -eq 16 ] \
                    || fail "checkpoint.note cosignature of $id is truncated"
                ts_dec=$((16#$ts_hex))
                printf 'cosignature/v1\ntime %s\n%s\n%s\n%s\n' "$ts_dec" "$note_origin" "$note_size" "$note_root" > "$work/cosig_message.bin"
                tail -c 64 "$work/sigpayload.bin" > "$work/cosig.bin"
                keyfile="witness-keys/$id.hex"
                if [ -f "$keyfile" ]; then
                    key_hex=$(tr -d '\r\n' < "$keyfile")
                    [ ${#key_hex} -eq 64 ] || fail "witness-keys/$id.hex is not 32 bytes of hex"
                    expected_kid=$( { printf '%s\n\004' "$id"; printf '%s' "$key_hex" | xxd -r -p; } | openssl dgst -sha256 -binary | head -c 4 | xxd -p | tr -d ' \r\n' )
                    [ "$got_kid" = "$expected_kid" ] \
                        || fail "cosignature key_id of $id does not match witness-keys/$id.hex"
                    { printf '\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00'; printf '%s' "$key_hex" | xxd -r -p; } > "$work/witness.der"
                    openssl pkey -pubin -inform DER -in "$work/witness.der" -out "$work/witness.pem" 2>/dev/null \
                        || fail "witness-keys/$id.hex is not an Ed25519 public key"
                    openssl pkeyutl -verify -pubin -inkey "$work/witness.pem" -rawin \
                        -in "$work/cosig_message.bin" -sigfile "$work/cosig.bin" >/dev/null 2>&1 \
                        || fail "cosignature of $id does not verify over the checkpoint note"
                    verified=$((verified + 1))
                fi
                ;;
            2432)
                # D2 ML-DSA-44 cosignature (type 0x06): key_id[4] ‖ timestamp[8] ‖ sig[2420].
                # OpenSSL CLI EdDSA verifier cannot verify FIPS 204 ML-DSA-44 here;
                # record presence only (use ZeroTrust verify-d2 for cryptographic verification).
                case "$seen_witnesses" in
                    *" $id "*) continue ;;
                esac
                seen_witnesses="${seen_witnesses}${id} "
                echo "INFO: ML-DSA-44 cosignature present for $id (2432 bytes; verify mathematically with ZeroTrust verify-d2)"
                ;;
            *)
                fail "checkpoint.note cosignature of $id has an unsupported payload length $payload_len"
                ;;
        esac
    done < <(tail -n +4 checkpoint.note)
    [ "$cosignatures" -ge 2 ] \
        || fail "checkpoint.note needs at least 2 witness cosignatures, found $cosignatures"
    if [ "$verified" -gt 0 ] && [ "$verified" -lt 2 ]; then
        fail "at least 2 witness cosignatures must verify with witness-keys, verified $verified"
    fi
    if [ "$verified" -eq 0 ]; then
        echo "WARNING: witness-keys/ absent: $cosignatures cosignatures present, none verified"
    else
        echo "OK: checkpoint.note binds tree_size $tree_size and root $root ($verified cosignatures verified offline)"
    fi
fi

echo "VERIFIED: the receipt is signed and included in the checkpoint"