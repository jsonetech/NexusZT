# Receipt log: on-disk layout and corruption runbook

Scope: the ACP receipt log of the NexusZT gateway (`nexus-gateway`). It is an
append-only JSONL chain, one line per signed receipt.

## On-disk layout

Isolation is by log **and** key: each tenant has its own log, its own Ed25519
receipt key and its own payload data key. A receipt carries no tenant field -
the file it lives in identifies the tenant.

```text
<state_dir>/                          # NEXUS_ACP_STATE_DIR, else ~/.nexus-zt
  acp-receipts.jsonl                  # legacy/default scope: the pre-tenant log
  acp-receipts.jsonl.seals.sqlite3     # serialized-writer ledger of that log
  acp-signing-key.hex                 # legacy/default Ed25519 receipt key
  acp-data-key.hex                    # legacy/default payload data key
  acp-payloads.sqlite3                # legacy/default encrypted payload sidecar
  tenants/
    <tenant-id>/
      acp-receipts.jsonl              # this tenant's receipt log
      acp-receipts.jsonl.seals.sqlite3
      acp-signing-key.hex             # this tenant's receipt key
      acp-data-key.hex                # this tenant's payload data key
      acp-payloads.sqlite3            # this tenant's encrypted payload sidecar
```

- **Legacy data is not moved.** Installation-level files written before
  tenants existed cannot be attributed to a tenant (their receipts carry no
  tenant), so they stay in place as the legacy/default scope. The static
  operator token, the admin read routes (`/admin/acp/*`) and the ACP proxy
  keep using that scope.
- `NEXUS_ACP_RECEIPT_LOG`, when set, overrides only the legacy log path.
- A receipt with `redaction: "hash-only"` never holds its payload: it holds
  `attestationCommitment = HMAC-SHA-256(salt, canonical payload)`. The payload
  and its salt live, encrypted with the tenant data key
  (ChaCha20-Poly1305), in the tenant's `acp-payloads.sqlite3`. Erasing the
  sidecar row (`PayloadStore::erase`) destroys ciphertext and salt together,
  so the commitment can no longer be matched against a guess.

## Runbook: a corrupt receipt log

A corrupt log is one whose lines no longer form a valid chain
(`ReceiptStore::recover_chains` reports skipped lines or a `ChainFork`).
**Never edit the old segment.** It is evidence; editing it is what the chain
exists to detect. Archive it and start a new log that declares the gap.

1. **Stop the writers** for that tenant (the gateway; the proxy only writes
   the legacy log). Copy the whole tenant directory to a safe place first.
2. **Find the last valid receipt.** Run `recover_chains` on the log: the
   error names the first line that breaks the chain; the last receipt before
   it is the last valid one, and its `payloadSha256` is the last valid hash.
3. **Archive the segment.** Move (do not modify) `acp-receipts.jsonl` to
   `acp-receipts.corrupt-<UTC timestamp>.jsonl` in the same directory, keeping
   its bytes exact. Also archive (or delete - it is rebuilt from the log) the
   `.seals.sqlite3` ledger, whose next sequence no longer matches a fresh log.
4. **Open a new log** at the same path (an empty `acp-receipts.jsonl`) and seal
   an `AuditGap` receipt that cites the last valid hash, the archived segment
   and the reason. As the tenant owner or operator:

   ```http
   POST /v1/acp/receipt
   Authorization: Bearer <tenant session>
   Content-Type: application/json

   {"kind_code": 3,
    "payload": {"lastValidHash": "<payloadSha256 of the last valid receipt>",
                "lastValidSeq": 41,
                "archivedSegment": "acp-receipts.corrupt-2026-12-22T10:00:00Z.jsonl",
                "reason": "<what was found: torn line, fork, ...>"}}
   ```

   The new chain starts at sequence 0 with `prevHash` = the genesis hash; the
   gap receipt is what records that the chain is discontinuous and where it
   stopped being trustworthy. Like every payload, the citation is not written
   in clear: the receipt carries its HMAC commitment and the declaration is
   kept in the tenant's encrypted sidecar (`PayloadStore::read(receipt_id)`
   with the tenant data key). Record the same citation in the incident ticket:
   the sidecar can be erased.
5. **Verify.** `recover_chains` on the new log must be clean; the archived
   segment is kept for forensics, never re-appended.
6. **Investigate separately.** A fork means two writers saw the same head
   (a bug in the serialized writer or a copied log); a torn line means a crash
   or a full disk. The archive is the input to that investigation.

The same rule applies to a tenant's sidecar: a damaged `acp-payloads.sqlite3`
is archived, never patched; the receipts stay valid (their commitments are in
the log), only the ability to open the retained payloads is lost.
