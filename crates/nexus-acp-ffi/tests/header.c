/* Compiled in CI (cc -c -I include) to prove the hand-written header is usable.
 * It is not executed: linking would need the Rust staticlib. */
#include "nexus_acp.h"

int main(void) {
    uint8_t h[32] = {0};
    (void)nexus_acp_verify_inclusion(h, 0, 0, 1, h, 0, h);
    (void)nexus_acp_verify_consistency(0, 0, h, 0, h, h);
    (void)nexus_acp_verify_receipt(h, 0, NULL, 0);
    int32_t shadow = 0;
    (void)nexus_acp_verify_checkpoint(h, 0, h, 0, 0, &shadow);
    return 0;
}
