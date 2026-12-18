#!/usr/bin/env bash
# Deterministic documentation consistency check.
#
# Hard failures (exit 1):
#   - a relative Markdown link or image path that does not resolve
#   - a book/src/SUMMARY.md entry that points to a missing file
#
# Warnings (never fail):
#   - a justfile recipe or CI job that AGENTS.md does not mention
#   - generated book/book/ newer than its Markdown sources
#
# This does NOT regenerate AI context (no equivalent of IBM Bob /init): it only
# checks that the committed documentation is internally consistent and that
# AGENTS.md has not drifted from the executable sources of truth.
#
# Scope: by default only the official documentation surfaces (AGENTS.md,
# README.md, CONTRIBUTING.md, .opencode/**, book/**). Pass --all to also audit
# docs/** and odd/** (historical specifications may still carry moved-path links).
set -u

scope_all=0
[ "${1:-}" = "--all" ] && scope_all=1

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$repo_root" || exit 1

failures=0
warnings=0

fail() { echo "FAIL: $*"; failures=$((failures + 1)); }
warn() { echo "WARN: $*"; warnings=$((warnings + 1)); }

# Markdown sources that are documentation, not generated output.
if [ "$scope_all" -eq 1 ]; then
  md_scope='^(AGENTS\.md|README\.md|CONTRIBUTING\.md|book/|docs/|odd/|\.opencode/)'
else
  md_scope='^(AGENTS\.md|README\.md|CONTRIBUTING\.md|book/|\.opencode/)'
fi
mapfile -t md_files < <(
  git ls-files '*.md' 2>/dev/null \
    | grep -v -E '^(book/book/|target/|node_modules/|tmp/)' \
    | grep -E "$md_scope" || true
)

if [ "${#md_files[@]}" -eq 0 ]; then
  echo "no tracked Markdown files found"
  exit 1
fi

# 1. Relative links and images resolve.
for file in "${md_files[@]}"; do
  dir="$(dirname "$file")"
  # Fenced code blocks are skipped: they hold commands and examples, not links.
  # Inline links/images are ](target); reference-style definitions are only
  # recognized at the start of a line ([label]: target), so prose that happens
  # to contain "]: word" is not mistaken for a link.
  awk '
    /^[[:space:]]*(```|~~~)/ { fence = !fence; next }
    !fence
  ' "$file" 2>/dev/null \
    | grep -o -E '\]\([^)#]+\)|^\[[^]]+\]: *[^ ]+' \
    | sed -E 's/^\]\(//; s/\)$//; s/^\[[^]]*\]: *//; s/ "[^"]*"$//' \
    | while IFS= read -r target; do
        case "$target" in
          ''|'#'*|http://*|https://*|mailto:*|tel:*|data:*|\<*|\>* ) continue ;;
        esac
        target="${target%%#*}"
        [ -z "$target" ] && continue
        if [ ! -e "$dir/$target" ] && [ ! -e "$target" ]; then
          echo "FAIL: $file -> missing link target: $target"
          echo x >> "$repo_root/.docs-sync-failures"
        fi
      done
done
if [ -f "$repo_root/.docs-sync-failures" ]; then
  failures=$((failures + $(wc -l < "$repo_root/.docs-sync-failures")))
  rm -f "$repo_root/.docs-sync-failures"
fi

# 2. Every SUMMARY.md entry exists (mdBook source root comes from book.toml).
book_src="$(sed -n 's/^[[:space:]]*src[[:space:]]*=[[:space:]]*"\(.*\)"/\1/p' book/book.toml 2>/dev/null | head -n 1)"
book_src="${book_src:-src}"
if [ -f "book/$book_src/SUMMARY.md" ]; then
  while IFS= read -r entry; do
    [ -e "book/$book_src/$entry" ] || fail "book/$book_src/SUMMARY.md -> missing chapter: $entry"
  done < <(grep -o -E '\]\([^)]+\.md\)' "book/$book_src/SUMMARY.md" | sed -E 's/^\]\(//; s/\)$//')
else
  warn "book/$book_src/SUMMARY.md is absent"
fi

# 3. AGENTS.md drift against justfile recipes and CI job names (warn only).
if [ -f AGENTS.md ] && [ -f justfile ]; then
  while IFS= read -r recipe; do
    grep -q -- "$recipe" AGENTS.md || warn "justfile recipe '$recipe' is not mentioned in AGENTS.md"
  done < <(grep -E '^[a-zA-Z0-9_-]+[^:=]*:' justfile | sed -E 's/^([a-zA-Z0-9_-]+).*/\1/' | grep -v -E '^(set|default)$' | sort -u)
fi

if [ -f AGENTS.md ] && [ -f .github/workflows/ci.yml ]; then
  while IFS= read -r job; do
    grep -q -- "$job" AGENTS.md || warn "CI job '$job' is not mentioned in AGENTS.md"
  done < <(tr -d '\r' < .github/workflows/ci.yml | awk '/^jobs:/{in_jobs=1; next} in_jobs && /^  [a-zA-Z0-9_-]+:/{gsub(/^  /, "", $0); sub(/:$/, "", $0); print}' | sort -u)
fi

# 4. Generated HTML freshness (warn only).
if [ -d book/book ] && [ -d book/src ]; then
  newest_src="$(find book/src -newer book/book/index.html -type f 2>/dev/null | head -n 1 || true)"
  [ -n "$newest_src" ] && warn "book/book/ is older than $newest_src; rebuild with: cd book && mdbook build"
fi

echo "---"
echo "docs-sync: $failures failure(s), $warnings warning(s)"
[ "$failures" -eq 0 ]
