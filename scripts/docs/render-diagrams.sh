#!/usr/bin/env bash
# Render every docs/diagrams/*.dot source to PNG and mirror it into the book.
#
# Usage:
#   bash scripts/docs/render-diagrams.sh          # regenerate PNGs + manifest
#   bash scripts/docs/render-diagrams.sh --check  # verify PNGs are in sync, no dot needed
#
# The PNG bytes depend on the Graphviz version, so --check does not re-render.
# Instead it verifies two things that are version independent:
#   1. the sha256 of every .dot matches docs/diagrams/render-manifest.txt, which
#      means the PNG was regenerated after the last source edit;
#   2. book/src/diagrams/images/<name>.png is byte-identical to
#      docs/diagrams/<name>.png.
# A stale PNG therefore fails the check without requiring Graphviz in CI.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
diagrams="$root/docs/diagrams"
book_images="$root/book/src/diagrams/images"
manifest="$diagrams/render-manifest.txt"

check=false
[[ "${1:-}" == "--check" ]] && check=true

failures=0
fail() { echo "render-diagrams: $*" >&2; failures=$((failures + 1)); }

if $check; then
    if [[ ! -f "$manifest" ]]; then
        fail "missing $manifest; run scripts/docs/render-diagrams.sh once"
    fi
    for dotfile in "$diagrams"/*.dot; do
        name="$(basename "$dotfile" .dot)"
        hash="$(sha256sum "$dotfile" | cut -d' ' -f1)"
        recorded="$(grep -E " $name\$" "$manifest" 2>/dev/null | cut -d' ' -f1 || true)"
        if [[ -z "$recorded" ]]; then
            fail "$name.dot is not in the manifest; regenerate the diagrams"
        elif [[ "$hash" != "$recorded" ]]; then
            fail "$name.dot changed since its PNG was rendered; run scripts/docs/render-diagrams.sh"
        fi
        png="$diagrams/$name.png"
        mirror="$book_images/$name.png"
        if [[ ! -f "$png" ]]; then
            fail "missing $png"
        elif [[ ! -f "$mirror" ]]; then
            fail "missing $mirror"
        elif ! cmp -s "$png" "$mirror"; then
            fail "$mirror differs from $png; run scripts/docs/render-diagrams.sh"
        fi
    done
    if ((failures > 0)); then
        exit 1
    fi
    echo "render-diagrams: all PNGs match their .dot sources and the book mirror"
    exit 0
fi

if ! command -v dot >/dev/null 2>&1; then
    echo "render-diagrams: Graphviz 'dot' is not on PATH" >&2
    exit 1
fi

: >"$manifest.tmp"
for dotfile in "$diagrams"/*.dot; do
    name="$(basename "$dotfile" .dot)"
    dot -Tpng "$dotfile" -o "$diagrams/$name.png"
    cp "$diagrams/$name.png" "$book_images/$name.png"
    echo "$(sha256sum "$dotfile" | cut -d' ' -f1) $name" >>"$manifest.tmp"
done
mv "$manifest.tmp" "$manifest"
echo "render-diagrams: rendered $(ls "$diagrams"/*.dot | wc -l) diagrams and updated $manifest"
