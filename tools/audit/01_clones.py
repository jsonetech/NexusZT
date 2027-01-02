#!/usr/bin/env python3
"""Token-normalized Rust clone detector (Type-1/2/3). Read-only baseline."""
from __future__ import annotations

import argparse
import collections
import hashlib
import itertools
import json
import pathlib
import re

COMMENT = re.compile(r"//[^\n]*|/\*.*?\*/", re.S)
STRING = re.compile(r'r#*"[\s\S]*?"#*|"(\\.|[^"\\])*"|\'(\\.|[^\'\\])*\'')
IDENT = re.compile(r"\b[A-Za-z_][A-Za-z0-9_]*\b")
KEEP = {
    "fn", "let", "mut", "if", "else", "match", "for", "while", "loop", "return",
    "struct", "enum", "impl", "pub", "use", "self", "Some", "None", "Ok", "Err",
    "async", "await", "move", "as", "in", "where", "trait", "const", "static",
    "ref", "dyn", "unsafe", "crate", "super", "try",
}


def normalize(src: str) -> list[str]:
    s = COMMENT.sub(" ", src)
    s = STRING.sub(' "S" ', s)
    toks = re.findall(r"[A-Za-z_][A-Za-z0-9_]*|\d+|[{}()\[\];,.:=<>+\-*/&|!?%]+", s)
    return [t if t in KEEP or not IDENT.fullmatch(t) else "ID" for t in toks]


def blocks(src: str):
    for m in re.finditer(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)", src):
        i = src.find("{", m.end())
        if i < 0:
            continue
        depth, j = 0, i
        while j < len(src):
            if src[j] == "{":
                depth += 1
            elif src[j] == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        if depth == 0:
            yield m.group(1), src[i : j + 1], src[: m.start()].count("\n") + 1


def shingles(toks: list[str], k: int) -> set[str]:
    return {
        hashlib.blake2b(" ".join(toks[i : i + k]).encode(), digest_size=8).hexdigest()
        for i in range(len(toks) - k + 1)
    }


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--min-tokens", type=int, default=60)
    ap.add_argument("--jaccard", type=float, default=0.75)
    ap.add_argument("-k", type=int, default=12)
    ap.add_argument("--roots", nargs="*", default=["crates", "libs"])
    ap.add_argument("--out", default="audit/clones.json")
    a = ap.parse_args()

    units = []
    for root in a.roots:
        for p in pathlib.Path(root).rglob("*.rs"):
            if any(x in p.parts for x in ("target", "tests", "testdata", "benches", "fuzz")):
                continue
            src = p.read_text(encoding="utf-8", errors="replace")
            for name, body, line in blocks(src):
                toks = normalize(body)
                if len(toks) < a.min_tokens:
                    continue
                units.append(
                    {
                        "file": str(p),
                        "fn": name,
                        "line": line,
                        "ntok": len(toks),
                        "loc": body.count("\n") + 1,
                        "sh": shingles(toks, a.k),
                    }
                )
    print(f"units analyzed: {len(units)}")

    inv: dict[str, list[int]] = collections.defaultdict(list)
    for i, u in enumerate(units):
        for sh in u["sh"]:
            inv[sh].append(i)
    cand: set[tuple[int, int]] = set()
    for ids in inv.values():
        if len(ids) > 400:
            continue
        for x, y in itertools.combinations(sorted(set(ids)), 2):
            cand.add((x, y))

    parent: dict[int, int] = {}

    def find(i: int) -> int:
        parent.setdefault(i, i)
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    def union(i: int, j: int) -> None:
        ri, rj = find(i), find(j)
        if ri != rj:
            parent[ri] = rj

    touched: set[int] = set()
    for x, y in cand:
        a_sh, b_sh = units[x]["sh"], units[y]["sh"]
        j = len(a_sh & b_sh) / len(a_sh | b_sh)
        if j >= a.jaccard:
            union(x, y)
            touched.add(x)
            touched.add(y)

    fam: dict[int, list[dict]] = collections.defaultdict(list)
    for i in touched:
        fam[find(i)].append(units[i])

    out = []
    for members in fam.values():
        if len(members) < 2:
            continue
        locs = sorted(m["loc"] for m in members)
        out.append(
            {
                "size": len(members),
                "savable_loc": sum(locs[:-1]),
                "members": [{k: m[k] for k in ("file", "fn", "line", "loc")} for m in members],
            }
        )
    out.sort(key=lambda c: -c["savable_loc"])
    pathlib.Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    pathlib.Path(a.out).write_text(json.dumps(out, indent=2), encoding="utf-8")
    print(f"clone families: {len(out)}  savable LOC est: {sum(c['savable_loc'] for c in out):,}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
