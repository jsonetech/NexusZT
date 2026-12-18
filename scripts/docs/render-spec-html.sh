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
#   3. Copies the six rendered page HTML files back into book/docs/,
#      preserving their current paths.
#   4. Mirrors the rest of the temp build's output root into book/docs/
#      (css/, fonts/, mdBook JS/CSS bundles, favicons, toc.html, print.html,
#      index.html, searchindex-*.js, ...), preserving mdBook's asset layout.
#      The whole root is mirrored because references chain: the pages load
#      searcher-*.js, which loads searchindex-*.js, and fonts/*.css loads the
#      woff2 files next to it. Assets and pages come from the same build, so
#      the embedded toc/searchindex hashes always match the mirrored files.
#   5. Re-roots relative references (see below) and verifies the result.
#
# Page re-rooting
#   mdBook writes the six pages under docs/ in the output root (path_to_root
#   ../) and the ADR under docs/adr/ (path_to_root ../../), while the
#   committed mirrors live at the book/docs/ root (with adr/ one level down).
#   book/docs/ therefore plays the role of the output root, and every
#   root-relative reference is re-based one level:
#     - top-level pages: ../<asset>     -> <asset>
#     - adr/0001-...:    ../../<asset>  -> ../<asset>
#   Chapter links are kept unchanged: ../docs/<page> and ../../docs/<page>
#   already resolve to book/docs/<page>. The inline search hook
#   (window.path_to_searchindex_js) is re-based the same way as href/src.
#   The same re-rooting drops the docs/ prefix from links inside toc.html,
#   print.html and index.html so the mirrored navigation points at the pages
#   at their committed paths.
#
# Usage
#   bash scripts/docs/render-spec-html.sh          # regenerate + verify
#   bash scripts/docs/render-spec-html.sh --check  # verify only (needs no mdbook)
#
# Requirements
#   mdbook on PATH (the repo is currently built with mdBook 0.5.x), bash,
#   coreutils, GNU sed.
#
# Safety
#   - Writes only inside book/docs/ (never deletes anything there).
#   - All scratch work happens under `mktemp -d`, removed by a trap.
#   - No absolute paths are baked into the generated HTML.
#   - Idempotent: running it twice on unchanged sources yields identical files.
#
# Known limitations
#   - Assets are mirrored, never pruned. When mdBook changes a hashed
#     filename, the superseded file stays behind in book/docs/ (the script
#     does not delete inside the mirror on purpose).
#   - Only the six pages are verified. Auxiliary files are mirrored verbatim:
#     404.html keeps mdBook's site-root link (/), and toc.html/print.html/
#     index.html are re-rooted only for their docs/ chapter links.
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

CHECK_ONLY=0
if [ "${1:-}" = "--check" ]; then
  CHECK_ONLY=1
elif [ "$#" -gt 0 ]; then
  echo "error: unknown argument: $1 (expected --check)" >&2
  exit 2
fi

mkdir -p "$OUT_DOCS"
OUT_DOCS_ABS="$(cd "$OUT_DOCS" && pwd)"

# Normalize a relative reference against an absolute base directory.
# Pure bash so the script needs no realpath; prints an absolute path.
# Splits the path explicitly (word splitting would only split the expanded
# variables, leaving literal "/.." segments glued to the previous field).
normalize_path() {
  local path="$1/$2" part out=""
  while [ -n "$path" ]; do
    part="${path%%/*}"
    case "$path" in
      */*) path="${path#*/}" ;;
      *) path="" ;;
    esac
    case "$part" in
      '' | .) ;;
      ..) out="${out%/*}" ;;
      *) out="$out/$part" ;;
    esac
  done
  printf '%s\n' "${out:-/}"
}

# Re-root one page: strip one path_to_root level from every relative
# reference except chapter links into the mirrored docs/ page tree.
# $1 = HTML file, $2 = original path_to_root depth (1 for top level, 2 for adr/).
re_root_page() {
  local file="$1" depth="$2" prefix="" keep marker="@@MIRROR_ROOT@@" esc i
  for ((i = 0; i < depth; i++)); do
    prefix+="../"
  done
  keep="${prefix#../}"
  esc="${prefix//./\\.}"
  sed -E \
    -e "s#(href|src)=\"${esc}docs/#\\1=\"${marker}docs/#g" \
    -e "s#(href|src)=\"${esc}#\\1=\"${keep}#g" \
    -e "s#(path_to_searchindex_js = \")${esc}#\\1${keep}#g" \
    -e "s#${marker}#${prefix}#g" \
    "$file" > "$file.tmp"
  mv "$file.tmp" "$file"
}

# Re-root a mirror-root HTML file (toc.html, print.html, index.html): its
# chapter links point at docs/<page>.html in the temp build, but the pages
# live at the book/docs/ root in the mirror.
re_root_chapter_links() {
  local file="$1"
  sed -E 's#(href|src)="docs/#\1="#g' "$file" > "$file.tmp"
  mv "$file.tmp" "$file"
}

# Verify that every relative href/src of the six mirrored pages resolves to an
# existing file inside book/docs/. The searchindex JS hook (set in the page as
# window.path_to_searchindex_js) is checked the same way because searcher-*.js
# loads that file dynamically. http(s), fragments, mailto and data URIs are
# ignored. Fails (returns 1) on missing targets or targets escaping book/docs/.
verify_mirror() {
  local failures=0 checked=0 page html ref clean target
  for page in "${PAGES[@]}"; do
    html="$OUT_DOCS/${page%.md}.html"
    if [ ! -f "$html" ]; then
      echo "  missing page: book/docs/${page%.md}.html"
      failures=$((failures + 1))
      continue
    fi
    while IFS= read -r ref; do
      case "$ref" in
        http://* | https://* | '#'* | mailto:* | data:*) continue ;;
      esac
      clean="${ref%%#*}"
      clean="${clean%%\?*}"
      [ -n "$clean" ] || continue
      checked=$((checked + 1))
      target="$(normalize_path "$OUT_DOCS_ABS/$(dirname "${page%.md}.html")" "$clean")"
      case "$target" in
        "$OUT_DOCS_ABS"/*) ;;
        *)
          echo "  escape:  book/docs/${page%.md}.html -> $ref"
          failures=$((failures + 1))
          continue
          ;;
      esac
      if [ ! -e "$target" ]; then
        echo "  missing: book/docs/${page%.md}.html -> $ref"
        failures=$((failures + 1))
      fi
    done < <(grep -oE '(href|src)="[^"]*"|path_to_searchindex_js = "[^"]*"' "$html" |
      sed -E 's/^(href|src)="//; s/^path_to_searchindex_js = "//; s/"$//' || true)
  done
  if [ "$failures" -ne 0 ]; then
    echo "FAILED: $failures unresolved reference(s) in the book/docs mirror" >&2
    return 1
  fi
  echo "OK: $checked relative reference(s) across ${#PAGES[@]} page(s) resolve inside book/docs/"
}

if [ "$CHECK_ONLY" -eq 0 ]; then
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
  TMP_BUILD="$TMP_DIR/book/book"

  # 5. Sync the six page HTML files, preserving their paths.
  for page in "${PAGES[@]}"; do
    html="${page%.md}.html"
    mkdir -p "$OUT_DOCS/$(dirname "$html")"
    cp "$TMP_BUILD/docs/$html" "$OUT_DOCS/$html"
  done

  # 6. Mirror the rest of the output root (assets and auxiliary pages such as
  #    toc.html/print.html). The docs/ page tree is handled by step 5.
  assets=0
  while IFS= read -r -d '' rel; do
    rel="${rel#./}"
    mkdir -p "$OUT_DOCS/$(dirname "$rel")"
    cp "$TMP_BUILD/$rel" "$OUT_DOCS/$rel"
    assets=$((assets + 1))
  done < <(cd "$TMP_BUILD" && find . -type f ! -path './docs/*' -print0)

  # 7. Re-root references: pages first (their original depth), then the
  #    mirror-root auxiliary HTML files.
  for page in "${PAGES[@]}"; do
    html="${page%.md}.html"
    depth=1
    rest="$(dirname "$html")"
    while [ "$rest" != "." ]; do
      depth=$((depth + 1))
      rest="$(dirname "$rest")"
    done
    re_root_page "$OUT_DOCS/$html" "$depth"
  done
  for aux in toc.html print.html index.html; do
    if [ -f "$OUT_DOCS/$aux" ]; then
      re_root_chapter_links "$OUT_DOCS/$aux"
    fi
  done

  echo "Synced ${#PAGES[@]} page(s) and $assets asset file(s) into book/docs/ (from docs/ Markdown sources):"
  for page in "${PAGES[@]}"; do
    echo "  book/docs/${page%.md}.html"
  done
fi

# 8. Verify the mirror is self-consistent.
verify_mirror
