# Harbor M3 — ZeroTrust Verify Suite (v0)

28 deterministic Harbor tasks covering **7 ZeroTrust verifier languages** (`python`, `go`, `typescript`, `c`, `csharp`, `java`, `swift`) × **4 defect families** (`logsig`, `quorum`, `failopen`, `format`), pinned to ZeroTrust commit `2c4a8f9`.

## Regenerating Tasks

```sh
python scripts/evals/gen_zerotrust_harbor.py --out evals/zerotrust-verify/v0
```

## Live M4 Prerequisites

1. **Pin immutable base image digests** before live container execution:
   ```sh
   docker buildx imagetools inspect python:3.12-slim --format '{{.Manifest.Digest}}'
   ```
   Pass via `--build-arg BASE_IMAGE_DIGEST=sha256:...` when building each task image.
2. **Author defect patches** at `defects/<lang>/<family>.patch`:
   - Applying the patch introduces the target defect into the pinned `2c4a8f9` verifier.
   - `solution/solve.sh` reverses the patch (`git apply --reverse`) and fails closed (`exit 1`) if the patch is missing.
3. **Run offline verification** (`network = "none"`, non-root `USER 65534:65534`) through `nexus-eval-runner`.
