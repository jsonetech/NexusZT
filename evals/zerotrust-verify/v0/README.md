# Harbor M3 — ZeroTrust Verify Suite (v0)

28 deterministic Harbor tasks covering **7 ZeroTrust verifier languages** (`python`, `go`, `typescript`, `c`, `csharp`, `java`, `swift`) × **4 defect families** (`logsig`, `quorum`, `failopen`, `format`), pinned to ZeroTrust commit `2c4a8f9`.

## Regenerating Tasks

```sh
python scripts/evals/gen_zerotrust_harbor.py --out evals/zerotrust-verify/v0
```

## Status (Completed)

1. **Immutable base image digests pinned (28/28):** every `Dockerfile` under `tasks/` is pinned with a real `@sha256:` manifest digest fetched via `docker buildx imagetools inspect`.
2. **Real unified-diff defect patches authored (28/28):** generated via `scripts/evals/gen_zerotrust_defects.py` at `defects/<lang>/<family>.patch` against ZeroTrust `2c4a8f9` (`git apply --check` 28/28 passed). `solution/solve.sh` reverses the patch (`git apply --reverse`) and fails closed (`exit 1`) if the patch is missing.
3. **WP2.3 live RFC 3161 TSA verification:** reproducible script at `scripts/evals/verify_tsa_wp23.sh` (verified live against `https://freetsa.org/tsr`).
4. **Python parity check:** `scripts/evals/diff_python.py` verified against `strands-agents-evals==1.14.0`.

## Live M4 Execution

Run offline verification (`network = "none"`, non-root `USER 65534:65534`) through `nexus-eval-runner`.
