#!/usr/bin/env bash
# Inventory LOC by crate and class (src / test / generated). Read-only baseline.
set -euo pipefail
mkdir -p audit

command -v tokei >/dev/null || { echo "tokei not installed; run: cargo install tokei --locked"; exit 2; }
tokei --output json . > audit/tokei_raw.json

python3 - <<'PY'
import csv, json, re

raw = json.load(open("audit/tokei_raw.json", encoding="utf-8"))
GEN = re.compile(r"(^|/)(book|target|dist|build|node_modules|vendor|third_party|generated|__generated__)/")
TEST = re.compile(r"(^|/)(tests?|testdata|fixtures|benches|fuzz|examples)/|_test\.(rs|go|py|ts|java|cs|swift|c)$|Test\.(java|cs)$")

rows = []
for lang, data in raw.items():
    if lang == "Total" or not isinstance(data, dict):
        continue
    for report in data.get("reports", []):
        p = str(report.get("name", "")).replace("\\", "/")
        stats = report.get("stats", {})
        cls = "generated" if GEN.search(p) else "test" if TEST.search(p) else "src"
        rows.append(
            {
                "path": p,
                "lang": lang,
                "cls": cls,
                "code": stats.get("code", 0),
                "comments": stats.get("comments", 0),
                "blanks": stats.get("blanks", 0),
            }
        )

with open("audit/inventory.csv", "w", newline="", encoding="utf-8") as f:
    w = csv.DictWriter(f, fieldnames=["path", "lang", "cls", "code", "comments", "blanks"])
    w.writeheader()
    w.writerows(rows)

tot = sum(r["code"] for r in rows)
print(f"Total LOC (code): {tot:,}")
for c in ("src", "test", "generated"):
    v = sum(r["code"] for r in rows if r["cls"] == c)
    pct = (v / tot * 100) if tot else 0.0
    print(f"  {c:<10} {v:>9,}  {pct:5.1f}%")
PY
