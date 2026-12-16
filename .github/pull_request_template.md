## Summary

<!-- What changed and why. One paragraph. -->

## Verification

<!-- Exact commands and their observed results. -->
- `cargo test -p <crate>`: 
- `cargo clippy -p <crate> --all-targets --locked -- -D warnings`: 

## Documentation Checklist

- [ ] `AGENTS.md` still matches the repository (commands, gates, generated artifacts, boundaries)
- [ ] `README.md` updated for user-facing changes
- [ ] Book chapters under `book/src/` updated and `book/src/SUMMARY.md` kept consistent
- [ ] `just docs-build` run when the book changed (generated `book/book/` committed, not hand-edited)
- [ ] `just docs-check` passes
- [ ] API docs updated when endpoints or interfaces changed
- [ ] Code examples verified against the current implementation

## Architecture & Generated Code

- [ ] `cargo run -p xtask -- arch` run if dependencies, features, platform abstractions, or ACP behavior changed
- [ ] `ui/wasm/nexus_context_wasm.wasm` rebuilt and committed if `nexus-context` changed
- [ ] No architecture gate weakened to resolve a dependency error

## Risk & Rollback

<!-- Blast radius and how to revert this change safely. -->
