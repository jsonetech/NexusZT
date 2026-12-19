#!/usr/bin/env bash
# Render every docs/diagrams/*.dot source to SVG and mirror it into the book.
#
# Usage:
#   bash scripts/docs/render-diagrams.sh          # regenerate SVGs + manifest
#   bash scripts/docs/render-diagrams.sh --check  # verify SVGs are in sync, no dot needed
#
# SVG is used instead of PNG: it is sharper at any zoom and several times
# smaller (the whole diagram set is a few hundred KB). The SVG bytes still
# depend on the Graphviz version, so --check does not re-render. Instead it
# verifies two things that are version independent:
#   1. the sha256 of every .dot matches docs/diagrams/render-manifest.txt, which
#      means the SVG was regenerated after the last source edit;
#   2. book/src/diagrams/images/<name>.svg is byte-identical to
#      docs/diagrams/<name>.svg.
# A stale SVG therefore fails the check without requiring Graphviz in CI.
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
        recorded="$(tr -d '\r' <"$manifest" | grep -E " $name\$" | cut -d' ' -f1 || true)"
        if [[ -z "$recorded" ]]; then
            fail "$name.dot is not in the manifest; regenerate the diagrams"
        elif [[ "$hash" != "$recorded" ]]; then
            fail "$name.dot changed since its SVG was rendered; run scripts/docs/render-diagrams.sh"
        fi
        svg="$diagrams/$name.svg"
        mirror="$book_images/$name.svg"
        if [[ ! -f "$svg" ]]; then
            fail "missing $svg"
        elif [[ ! -f "$mirror" ]]; then
            fail "missing $mirror"
        elif ! cmp -s "$svg" "$mirror"; then
            fail "$mirror differs from $svg; run scripts/docs/render-diagrams.sh"
        fi
    done
    # The checks above only walk existing .dot files, so a deleted source would
    # leave its SVG, book mirror and manifest line behind unnoticed. Verify the
    # other direction too: every manifest entry, SVG and mirror needs its .dot.
    while read -r recorded_hash name; do
        name="${name%$'\r'}"
        [[ "$recorded_hash" == \#* || -z "${name:-}" ]] && continue
        if [[ ! -f "$diagrams/$name.dot" ]]; then
            fail "manifest entry '$name' has no $name.dot; regenerate the diagrams"
        fi
    done <"$manifest"
    for svg in "$diagrams"/*.svg; do
        [[ -e "$svg" ]] || continue
        name="$(basename "$svg" .svg)"
        if [[ ! -f "$diagrams/$name.dot" ]]; then
            fail "$svg has no $name.dot source"
        fi
    done
    for mirror in "$book_images"/*.svg; do
        [[ -e "$mirror" ]] || continue
        name="$(basename "$mirror" .svg)"
        if [[ ! -f "$diagrams/$name.dot" ]]; then
            fail "$mirror has no $name.dot source"
        fi
    done
    if ((failures > 0 )); then
        exit 1
    fi
    echo "render-diagrams: all SVGs match their .dot sources and the book mirror"
    exit 0
fi

if ! command -v dot >/dev/null 2>&1; then
    echo "render-diagrams: Graphviz 'dot' is not on PATH" >&2
    exit 1
fi

: >"$manifest.tmp"
mkdir -p "$book_images"
# The header records the Graphviz version that produced these SVG bytes: the
# rendering depends on it, so a re-render after a Graphviz upgrade is expected
# to change the committed files. --check ignores comment lines.
echo "# rendered with $(dot -V 2>&1)" >>"$manifest.tmp"
for dotfile in "$diagrams"/*.dot; do
    name="$(basename "$dotfile" .dot)"
    dot -Tsvg "$dotfile" -o "$diagrams/$name.svg"
    cp "$diagrams/$name.svg" "$book_images/$name.svg"
    echo "$(sha256sum "$dotfile" | cut -d' ' -f1) $name" >>"$manifest.tmp"
done
mv "$manifest.tmp" "$manifest"
echo "render-diagrams: rendered $(ls "$diagrams"/*.dot | wc -l) diagrams and updated $manifest"
