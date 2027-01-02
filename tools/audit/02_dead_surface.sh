#!/usr/bin/env bash
# Dead surface audit: unused deps, duplicate dep versions, orphan crates.
set -euo pipefail
mkdir -p audit

if command -v cargo-machete >/dev/null; then
  cargo machete --with-metadata > audit/deps_unused.txt || true
else
  echo "cargo-machete not installed" > audit/deps_unused.txt
fi

cargo tree --workspace --duplicates --edges normal > audit/dep_duplicates.txt || true

for BIN in nexus-gateway nexus-sentinel; do
  cargo tree -p "$BIN" --edges normal --prefix none --no-dedupe \
    | grep -E '^(nexus|nx)-' | sort -u > "audit/reach_${BIN}.txt" || true
done

python3 - <<'PY'
import pathlib, re

members = re.findall(r'"((?:crates|libs)/[^"]+)"', pathlib.Path("Cargo.toml").read_text(encoding="utf-8"))
names = {m.split("/")[-1] for m in members}
reach = set()
for f in pathlib.Path("audit").glob("reach_*.txt"):
    reach |= {line.split()[0] for line in f.read_text(encoding="utf-8").splitlines() if line.strip()}
orphans = sorted(names - reach)
print(f"Unreachable from shipped binaries: {len(orphans)}/{len(names)}")
pathlib.Path("audit/orphan_crates.txt").write_text("\n".join(orphans), encoding="utf-8")
PY
