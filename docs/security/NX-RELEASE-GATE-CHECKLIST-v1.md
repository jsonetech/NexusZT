# NEXUS-ZT / `nexus-acp` — Release Gate Checklist v1

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace --locked`
- [ ] `cargo tree -p nexus-acp` shows zero `nexus-*` and zero `agent-client-protocol` dependencies
- [ ] `uv run --with cryptography python scripts/verify_acp_vectors.py` passes (13 frozen `v1.1` vectors)
- [ ] `v1_2_dual_dispatch_and_cross_domain_rejection` passes
- [ ] `scripts/run-acp-tck.ps1` passes with all 4 pin fields matching across Lanes `A`/`B`/`C` (`conformant=True`, `B->C` 0 regressions, no `SKIPPED` increase)
- [ ] `nexus-gateway acp-agent` preflight returns `authMethods` with `type: "terminal"` or `"agent"`
- [ ] Pipeline `REG` validation passes (`build_registry.py` + `verify_agents.py --auth-check`) — **manual prerequisite**: these scripts are external registry tooling not shipped in this repository; run them from that tooling or verify `docs/acp-registry/agent.json` manually (the local `nexus-gateway acp-agent` `authMethods` preflight covers the handshake only)
- [ ] `NX-CONF-001`: 3-lane TCK re-run completed with a **real** ACP agent before production deployment
- [ ] All uploaded TCK reports redacted (no raw transcripts or `stderr` dumps)
