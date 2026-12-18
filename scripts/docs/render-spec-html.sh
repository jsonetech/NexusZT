#!/usr/bin/env bash
# render-spec-html.sh - regenerate the book/docs HTML mirrors from Markdown.
#
# Why this exists
#   book/docs/ holds generated HTML mirrors of six spec/ADR pages:
#     NEW-DEV-SPEC-00, OLD-DEV-SPEC-01/02/03, v3-discovery-script,
#     adr/0001-portability-and-tiers
#   Nothing in the repository links to them, but when the Markdown sources in
#   docs/ change they go stale (they previously still showed removed strings
#   such as `book/SUMMARY.md` and an outdated frozen-vector count).
#
# What it does
#   1. Builds a throwaway mdBook in a temp directory. Its src/ mirrors the
#      docs/ layout exactly (docs/<page>.md and docs/adr/<page>.md) so the
#      rendered pages keep the same path_to_root and relative links as the
#      committed mirrors.
#   2. Runs `mdbook build` on that temp book. The book title/description are
#      read from book/book.toml so the pages carry the current book identity.
#   3. Copies ONLY the six rendered page HTML files back into book/docs/,
#      preserving their current paths. Assets (css/js/fonts) are not copied;
#      the mirrors already rely on the main book output for those.
#
# Usage
#   bash scripts/docs/render-spec-html.sh
#
# Requirements
#   mdbook on PATH (the repo is currently built with mdBook 0.5.x), bash,
#   coreutils.
#
# Safety
#   - Writes only inside book/docs/ (never deletes anything there).
#   - All scratch work happens under `mktemp -d`, removed by a trap.
#   - No absolute paths are baked into the generated HTML.
#   - Idempotent: running it twice on unchanged sources yields identical files.
#
# Known limitations
#   - The temp book only contains the six pages, so the embedded search index
#     hash differs from the full book build. The mirrors are standalone
#     snapshots; nothing consumes them programmatically.
#   - book.toml parsing is a simple sed match for `title = "..."` and
#     `description = "..."`; values containing double quotes are not supported.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
SRC_DOCS="$REPO_ROOT/docs"
OUT_DOCS="$REPO_ROOT/book/docs"
BOOK_TOML="$REPO_ROOT/book/book.toml"

# Pages to mirror, as paths relative to docs/ (Markdown source and HTML target
# share the same relative path, only the extension differs).
PAGES=(
  NEW-DEV-SPEC-00.md
  OLD-DEV-SPEC-01.md
  OLD-DEV-SPEC-02.md
  OLD-DEV-SPEC-03.md
  v3-discovery-script.md
  adr/0001-portability-and-tiers.md
)

if ! command -v mdbook >/dev/null 2>&1; then
  echo "error: mdbook not found on PATH" >&2
  exit 1
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

BOOK_SRC="$TMP_DIR/book/src"

# 1. Stage the six sources at their original relative layout.
for page in "${PAGES[@]}"; do
  mkdir -p "$BOOK_SRC/docs/$(dirname "$page")"
  cp "$SRC_DOCS/$page" "$BOOK_SRC/docs/$page"
done

# 2. Matching SUMMARY.md so every page is a real chapter (mdBook rewrites .md
#    links only for chapters it knows about).
cat > "$BOOK_SRC/SUMMARY.md" <<'EOF'
# Summary

- [DEV-SPEC-00](docs/NEW-DEV-SPEC-00.md)
- [Obsolete: OLD-DEV-SPEC-01](docs/OLD-DEV-SPEC-01.md)
- [Obsolete: OLD-DEV-SPEC-02](docs/OLD-DEV-SPEC-02.md)
- [Obsolete: OLD-DEV-SPEC-03](docs/OLD-DEV-SPEC-03.md)
- [v3 Discovery Script](docs/v3-discovery-script.md)
- [ADR: Portability and Tiers](docs/adr/0001-portability-and-tiers.md)
EOF

# 3. Temp book.toml carrying the current book identity.
book_title="$(sed -n 's/^title[[:space:]]*=[[:space:]]*"\(.*\)"[[:space:]]*$/\1/p' "$BOOK_TOML" | head -n1)"
book_desc="$(sed -n 's/^description[[:space:]]*=[[:space:]]*"\(.*\)"[[:space:]]*$/\1/p' "$BOOK_TOML" | head -n1)"
: "${book_title:=NEXUS-ZT Documentation}"
: "${book_desc:=}"

cat > "$TMP_DIR/book/book.toml" <<EOF
[book]
title = "$book_title"
description = "$book_desc"
language = "en"
src = "src"
EOF

# 4. Build the temp book.
mdbook build "$TMP_DIR/book" >/dev/null

# 5. Sync only the six page HTML files, preserving their paths.
for page in "${PAGES[@]}"; do
  html="${page%.md}.html"
  mkdir -p "$OUT_DOCS/$(dirname "$html")"
  cp "$TMP_DIR/book/book/docs/$html" "$OUT_DOCS/$html"
done

echo "Synced ${#PAGES[@]} page(s) into book/docs/ (from docs/ Markdown sources):"
for page in "${PAGES[@]}"; do
  echo "  book/docs/${page%.md}.html"
done
