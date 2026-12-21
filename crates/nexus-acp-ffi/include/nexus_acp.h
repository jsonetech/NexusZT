/* nexus_acp.h - C ABI for verifying ACP receipts, checkpoints and Merkle proofs.
 *
 * Written by hand and audited; tests/header.c is compiled in CI so this header
 * cannot become unusable, and tests/ffi.rs asserts it declares exactly the
 * exported functions. Error codes are the stable contract: never renumber them
 * (see src/codes.rs).
 */
#ifndef NEXUS_ACP_H
#define NEXUS_ACP_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define NEXUS_ACP_OK 0
#define NEXUS_ACP_ERR_VERIFICATION (-1)
#define NEXUS_ACP_ERR_CHAIN (-2)
#define NEXUS_ACP_ERR_PROOF (-3)
#define NEXUS_ACP_ERR_UNKNOWN_ALG (-4)
#define NEXUS_ACP_ERR_POLICY (-5)
#define NEXUS_ACP_ERR_MALFORMED (-6)
#define NEXUS_ACP_ERR_NULL_PTR (-7)
#define NEXUS_ACP_ERR_INTERNAL (-8)

/* Verify that `record` is leaf `index` of a tree of `tree_size` leaves whose
 * root is `root`, given `proof` (sibling hashes, 32 bytes each, bottom-up). */
int32_t nexus_acp_verify_inclusion(const uint8_t *record, size_t record_len,
                                   uint64_t index, uint64_t tree_size,
                                   const uint8_t *proof, size_t proof_len,
                                   const uint8_t *root);

/* Verify that the tree of `new_size` leaves with `new_root` extends the tree of
 * `old_size` leaves with `old_root`, given a `proof` of 32-byte chunks. */
int32_t nexus_acp_verify_consistency(uint64_t old_size, uint64_t new_size,
                                     const uint8_t *proof, size_t proof_len,
                                     const uint8_t *old_root,
                                     const uint8_t *new_root);

/* Verify one signed receipt (JSON) against the public key it embeds, optionally
 * against the expected previous hash (UTF-8; empty or NULL means unchecked). */
int32_t nexus_acp_verify_receipt(const uint8_t *json, size_t len,
                                 const uint8_t *expected_prev,
                                 size_t expected_prev_len);

/* Verify a CheckpointV2 (JSON) against a VerifyPolicy (JSON).
 * `mode`: 0 = Enforce, 1 = Observe (returns OK).
 * `shadow_code` may be NULL; when non-NULL it receives the code Enforce would
 * have returned on EVERY path (early errors included), so a native canary can
 * measure Observe. */
int32_t nexus_acp_verify_checkpoint(const uint8_t *checkpoint_json,
                                    size_t checkpoint_len,
                                    const uint8_t *policy_json,
                                    size_t policy_len, uint32_t mode,
                                    int32_t *shadow_code);

#ifdef __cplusplus
}
#endif

#endif /* NEXUS_ACP_H */
