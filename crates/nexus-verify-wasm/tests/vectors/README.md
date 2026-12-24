# Expected Verdict JSON

`expected-verdicts.json` holds the compact Verdict JSON string produced by the
`nexus-verify` Rust library for each of the 38 vectors in
`crates/nexus-verify/tests/vectors/conformance.json` (empty string for raw inputs
that are not valid bundles). It is regenerated from the library with:

```sh
cargo test -p nexus-verify-wasm --test conformance -- --ignored
```

`tests/conformance.rs` checks that the WASM C-ABI binding matches it byte for
byte, and `tests/ui/verify-wasm-conformance.test.mjs` checks the compiled
`.wasm` module against the same file in Node.
