#!/usr/bin/env bash
# Validate PlantUML diagram sources under docs/diagrams/*.puml.
#
# Checks:
#   1. Every non-theme .puml file has balanced @startuml / @enduml directives
#      and a unique diagram name.
#   2. Every !include directive resolves relative to docs/diagrams/.
#   3. No stale Graphviz .dot or diagram .svg files remain under docs/diagrams/
#      or book/src/diagrams/images/.
#   4. When `plantuml` is installed on PATH, runs `plantuml -checkonly` on all
#      diagram sources.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
diagrams="$root/docs/diagrams"
book_images="$root/book/src/diagrams/images"

failures=0
fail() { echo "check-diagrams: $*" >&2; failures=$((failures + 1)); }

shopt -s nullglob

dot_files=("$diagrams"/*.dot)
if (( ${#dot_files[@]} > 0 )); then
    fail "stale .dot files remain in docs/diagrams/: ${dot_files[*]}"
fi

svg_files=("$diagrams"/*.svg)
if (( ${#svg_files[@]} > 0 )); then
    fail "stale .svg files remain in docs/diagrams/: ${svg_files[*]}"
fi

mirror_svgs=("$book_images"/*.svg)
if (( ${#mirror_svgs[@]} > 0 )); then
    fail "stale .svg files remain in book/src/diagrams/images/: ${mirror_svgs[*]}"
fi

puml_files=("$diagrams"/*.puml)
if (( ${#puml_files[@]} == 0 )); then
    fail "no .puml files found in $diagrams"
fi

declare -A seen_names=()
count=0
for file in "${puml_files[@]}"; do
    base="$(basename "$file")"
    [[ "$base" == _* ]] && continue
    count=$((count + 1))

    content="$(tr -d '\r' <"$file")"
    start_count="$(printf '%s\n' "$content" | grep -cE '^@startuml([[:space:]]|$)' || true)"
    end_count="$(printf '%s\n' "$content" | grep -cE '^@enduml[[:space:]]*$' || true)"

    if (( start_count != 1 || end_count != 1 )); then
        fail "$base must have exactly one @startuml and one @enduml (found start=$start_count end=$end_count)"
    fi

    name="$(printf '%s\n' "$content" | sed -nE 's/^@startuml[[:space:]]+([^[:space:]]+).*/\1/p' | head -n 1)"
    if [[ -z "$name" ]]; then
        fail "$base is missing a diagram name after @startuml"
    elif [[ -n "${seen_names[$name]:-}" ]]; then
        fail "duplicate diagram name '$name' in $base and ${seen_names[$name]}"
    else
        seen_names[$name]="$base"
    fi

    while IFS= read -r inc; do
        inc="${inc#\!include }"
        inc="${inc#"${inc%%[![:space:]]*}"}"
        inc="${inc%"${inc##*[![:space:]]}"}"
        [[ -z "$inc" ]] && continue
        if [[ ! -f "$diagrams/$inc" ]]; then
            fail "$base includes missing file: $inc"
        fi
    done < <(printf '%s\n' "$content" | grep -E '^!include[[:space:]]+' || true)
done

if (( count == 0 )); then
    fail "no diagram .puml files found (excluding _* helpers)"
fi

if command -v plantuml >/dev/null 2>&1; then
    for file in "${puml_files[@]}"; do
        base="$(basename "$file")"
        [[ "$base" == _* ]] && continue
        if ! plantuml -checkonly "$file"; then
            fail "plantuml -checkonly failed for $base"
        fi
    done
    echo "check-diagrams: validated $count PlantUML diagrams with plantuml -checkonly"
else
    echo "check-diagrams: validated $count PlantUML diagrams structurally (plantuml CLI not installed; syntax check skipped)"
fi

if (( failures > 0 )); then
    exit 1
fi
