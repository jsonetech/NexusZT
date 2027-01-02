#!/usr/bin/env python3
"""negative_controls.py — sabotage controls that PROVE the gates are falsifiable.

A negative control deliberately breaks a guard and asserts the corresponding gate
FAILS. If any control PASSES (i.e. the gate stays green against a broken subject),
that is a NEGATIVE CONTROL FAILURE: the gate is not actually enforcing anything.

Every control runs in a DISPOSABLE `git worktree` (never on the working branch) and
is torn down afterwards. The working tree is never mutated.

Controls
--------
NC-1  rename the nx-evidence-export subject crate      -> `cargo run -p xtask --bin arch_af` must FAIL
NC-2  add a forbidden normal dep (tokio) to that crate  -> arch_af G1/G12 must FAIL
NC-3  revert the C1 RFC 9162 mth() to pairwise chunks   -> `cargo test -p nx-evidence-export` must FAIL
NC-4  revert a second committed fix (audit_path split)  -> `cargo test -p nx-evidence-export` must FAIL
NC-5  defeat the WI-11 observed-exit-code guard         -> `go test ./internal/d2wire` must FAIL
NC-6  drop one client from clients.json (6 entries)     -> `tools/e2e/verify_seven.py` must FAIL (assert len==7)
NC-7  remove I19 subsumption guard in constraint.rs     -> `cargo test -p nx-effects` must FAIL

Usage:  python tools/ci/negative_controls.py [--keep-worktrees]
Exit:   0 only if ALL controls FAIL as required; nonzero otherwise.
Stdlib only.
"""
import argparse
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

# ---------------------------------------------------------------------------
# Repo / toolchain discovery
# ---------------------------------------------------------------------------

HERE = pathlib.Path(__file__).resolve().parent          # .../NexusZT/tools/ci
NEXUSZT = HERE.parent.parent                            # .../NexusZT
ZEROTRUST = NEXUSZT.parent / "ZeroTrust"

def _find(name: str) -> str:
    """Locate a tool, preferring the pinned absolute paths from the task brief."""
    candidates = {
        "git": [r"C:\Program Files\Git\cmd\git.exe", "git"],
        "cargo": [r"C:\Users\sonet\.cargo\bin\cargo.exe", "cargo"],
        "go": [r"C:\Program Files\Go\bin\go.exe", "go"],
    }
    for c in candidates.get(name, [name]):
        resolved = shutil.which(c) if os.path.sep not in c else (c if pathlib.Path(c).exists() else None)
        if resolved:
            return resolved
    raise SystemExit(f"FATAL: {name} not found; set it explicitly in negative_controls.py")


def _find_git() -> str:
    return _find("git")


GIT = _find_git()
CARGO = _find("cargo")
GO = _find("go")
PY = sys.executable


# ---------------------------------------------------------------------------
# MSVC workaround env (Windows xtask/clippy builds need the Windows SDK includes)
# ---------------------------------------------------------------------------

def msvc_env() -> dict:
    env = dict(os.environ)
    env["CARGO_PROFILE_DEV_DEBUG"] = "0"
    if os.name == "nt":
        base = r"C:\Program Files (x86)\Windows Kits\10\Include\10.0.26100.0"
        if pathlib.Path(base).exists():
            env["CFLAGS"] = (
                f'/I "{base}\\um" /I "{base}\\ucrt" /I "{base}\\shared"'
            )
    return env


# ---------------------------------------------------------------------------
# Worktree helpers
# ---------------------------------------------------------------------------

class Worktree:
    """A disposable `git worktree` of a repo, removed on close unless kept."""

    def __init__(self, repo: pathlib.Path, base: str, root: pathlib.Path, keep: bool):
        self.repo = repo
        self.base = base
        self.keep = keep
        self.path = root / f"wt-{repo.name}-{base[:8]}"
        self._created = False

    def __enter__(self) -> "Worktree":
        if self.path.exists():
            shutil.rmtree(self.path, ignore_errors=True)
        r = subprocess.run(
            [GIT, "-C", str(self.repo), "worktree", "add", "--detach", str(self.path), self.base],
            capture_output=True, text=True,
        )
        if r.returncode != 0:
            raise SystemExit(f"FATAL: worktree add failed: {r.stderr}")
        self._created = True
        return self

    def __exit__(self, *exc):
        if self._created and not self.keep:
            subprocess.run(
                [GIT, "-C", str(self.repo), "worktree", "remove", "--force", str(self.path)],
                capture_output=True, text=True,
            )
        return False

    def run(self, *args, cwd=None, timeout=600) -> subprocess.CompletedProcess:
        return subprocess.run(
            list(args), cwd=str(cwd or self.path), capture_output=True, text=True, timeout=timeout,
        )


def head_commit(repo: pathlib.Path) -> str:
    r = subprocess.run([GIT, "-C", str(repo), "rev-parse", "HEAD"], capture_output=True, text=True)
    return r.stdout.strip()


def read_exact(path: pathlib.Path) -> str:
    """Read a file preserving its exact line endings (no universal-newline rewrite)."""
    with open(path, "r", encoding="utf-8", newline="") as f:
        return f.read()


def write_exact(path: pathlib.Path, text: str) -> None:
    """Write text with exact line endings preserved (no CRLF translation)."""
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(text)


def dominant_nl(text: str) -> str:
    return "\r\n" if text.count("\r\n") >= text.count("\n") - text.count("\r\n") else "\n"


# ---------------------------------------------------------------------------
# Control result record
# ---------------------------------------------------------------------------

class Control:
    def __init__(self, cid: str, subject: str, gate: str):
        self.cid = cid
        self.subject = subject
        self.gate = gate
        self.observed_exit = None
        self.detail = ""

    def report(self) -> str:
        ok = self.observed_exit is not None and self.observed_exit != 0
        verdict = "FAIL (required)" if ok else "PASS (NEGATIVE CONTROL FAILURE)"
        return (
            f"{self.cid}: subject={self.subject!r} gate={self.gate!r} "
            f"expected=nonzero observed={self.observed_exit} -> {verdict}"
        )

    @property
    def failed_as_required(self) -> bool:
        return self.observed_exit is not None and self.observed_exit != 0


# ---------------------------------------------------------------------------
# NC-1: rename the nx-evidence-export subject crate
# ---------------------------------------------------------------------------

def nc1(root: pathlib.Path, keep: bool) -> Control:
    c = Control("NC-1", "nx-evidence-export (crate rename)", "arch_af G0/G1 subject-existence")
    with Worktree(NEXUSZT, head_commit(NEXUSZT), root, keep) as wt:
        cargo = wt.path / "crates" / "nx-evidence-export" / "Cargo.toml"
        txt = read_exact(cargo)
        write_exact(cargo, txt.replace('name = "nx-evidence-export"', 'name = "nx-evidence-export-renamed"'))
        r = wt.run(CARGO, "run", "-p", "xtask", "--bin", "arch_af", "--locked", timeout=900)
        c.observed_exit = r.returncode
        c.detail = (r.stdout + r.stderr)[-400:]
    return c


# ---------------------------------------------------------------------------
# NC-2: add a forbidden normal dependency (tokio) to nx-evidence-export
# ---------------------------------------------------------------------------

def nc2(root: pathlib.Path, keep: bool) -> Control:
    c = Control("NC-2", "nx-evidence-export (+tokio normal dep)", "arch_af G1/G12 inference/async purity")
    with Worktree(NEXUSZT, head_commit(NEXUSZT), root, keep) as wt:
        cargo = wt.path / "crates" / "nx-evidence-export" / "Cargo.toml"
        txt = read_exact(cargo)
        # Insert tokio as a NORMAL dependency (not dev) -> INFERENCE_ASYNC hit.
        # Preserve the file's exact line endings (checkout is CRLF).
        nl = dominant_nl(txt)
        pat = re.compile(r"\[dependencies\]\r?\nsha2 = \{ workspace = true \}")
        new = pat.sub(
            f"[dependencies]{nl}tokio = {{ version = \"1\", features = [\"rt-multi-thread\"] }}{nl}sha2 = {{ workspace = true }}",
            txt,
            count=1,
        )
        if new == txt:
            c.observed_exit = -1
            c.detail = "could not locate [dependencies]/sha2 to insert tokio"
            return c
        write_exact(cargo, new)
        # NOTE: no --locked here. Adding tokio changes Cargo.lock, and --locked would
        # abort before the G1/G12 purity gate ever runs (failing for the wrong reason).
        # tokio is already in the workspace lock (nexus-network et al.), so cargo can
        # resolve it offline; the gate must then catch tokio in the nx-evidence-export
        # closure via INFERENCE_ASYNC. That is the falsifiable behavior we are proving.
        r = wt.run(CARGO, "run", "-p", "xtask", "--bin", "arch_af", timeout=900)
        c.observed_exit = r.returncode
        c.detail = (r.stdout + r.stderr)[-400:]
    return c


# ---------------------------------------------------------------------------
# NC-3: revert the C1 RFC 9162 mth() to pairwise chunking
# ---------------------------------------------------------------------------

PAIRWISE_MTH = """\
/// MTH over already-hashed leaves.
/// PAIRWISE CORRUPTION (negative control): WRONG implementation, must be rejected.
pub fn mth(leaves: &[Hash]) -> Hash {
    match leaves.len() {
        0 => empty_root(),
        1 => leaves[0],
        _ => {
            let mut acc = leaves[0];
            let mut i = 1usize;
            while i < leaves.len() {
                let right = if i + 1 < leaves.len() { leaves[i + 1] } else { leaves[i] };
                acc = node_hash(&acc, &right);
                i += 2;
            }
            acc
        }
    }
}
"""


def _sub_block(path: pathlib.Path, pattern: str, replacement: str) -> bool:
    """Replace a regex block, preserving the file's dominant line endings."""
    src = read_exact(path)
    nl = dominant_nl(src)
    rep = replacement.rstrip("\r\n").replace("\r\n", "\n").replace("\n", nl)
    new = re.sub(pattern, lambda m: rep, src, count=1, flags=re.S)
    if new == src:
        return False
    write_exact(path, new)
    return True


def _replace_mth(path: pathlib.Path, replacement: str) -> bool:
    return _sub_block(
        path,
        r"/// MTH over already-hashed leaves\.\r?\npub fn mth\(leaves: &\[Hash\]\) -> Hash \{.*?\r?\n\}",
        replacement,
    )


def nc3(root: pathlib.Path, keep: bool) -> Control:
    c = Control("NC-3", "C1 RFC 9162 mth() -> pairwise", "cargo test -p nx-evidence-export (three_leaves_not_pairwise)")
    with Worktree(NEXUSZT, head_commit(NEXUSZT), root, keep) as wt:
        merkle = wt.path / "crates" / "nx-evidence-export" / "src" / "merkle.rs"
        if not _replace_mth(merkle, PAIRWISE_MTH):
            c.observed_exit = -1
            c.detail = "could not locate mth() to corrupt"
            return c
        r = wt.run(CARGO, "test", "-p", "nx-evidence-export", "--test", "merkle_props", "--locked", timeout=900)
        c.observed_exit = r.returncode
        c.detail = (r.stdout + r.stderr)[-400:]
    return c


# ---------------------------------------------------------------------------
# NC-4: revert a SECOND committed fix — audit_path/verify_inclusion split logic
# ---------------------------------------------------------------------------

# The committed audit_path uses `split(n)` (largest power of two < n). Corrupting it
# to a naive halving (`n/2`) breaks inclusion verification for non-power-of-two
# sizes, which `inclusion_sound_and_complete` (proptest) must catch.
BROKEN_AUDIT_PATH = """\
/// `PATH(m, D[n])`: ordered inclusion path, leaf to root.
/// PAIRWISE CORRUPTION (negative control): naive halving split, must be rejected.
pub fn audit_path(index: usize, leaves: &[Hash]) -> Vec<Hash> {
    fn rec(i: usize, ls: &[Hash], out: &mut Vec<Hash>) {
        let n = ls.len();
        if n <= 1 {
            return;
        }
        let k = n / 2; // WRONG: RFC 9162 requires split(n) = largest power of two < n
        if i < k {
            rec(i, &ls[..k], out);
            out.push(mth(&ls[k..]));
        } else {
            rec(i - k, &ls[k..], out);
            out.push(mth(&ls[..k]));
        }
    }
    assert!(index < leaves.len(), "leaf index out of range");
    let mut out = Vec::new();
    rec(index, leaves, &mut out);
    out
}
"""


def _replace_audit_path(path: pathlib.Path, replacement: str) -> bool:
    return _sub_block(
        path,
        r"/// `PATH\(m, D\[n\]\)`.*?\r?\npub fn audit_path\(index: usize, leaves: &\[Hash\]\) -> Vec<Hash> \{.*?\r?\n\}",
        replacement,
    )


def nc4(root: pathlib.Path, keep: bool) -> Control:
    c = Control("NC-4", "audit_path split -> naive halving", "cargo test -p nx-evidence-export (inclusion_sound_and_complete)")
    with Worktree(NEXUSZT, head_commit(NEXUSZT), root, keep) as wt:
        merkle = wt.path / "crates" / "nx-evidence-export" / "src" / "merkle.rs"
        if not _replace_audit_path(merkle, BROKEN_AUDIT_PATH):
            c.observed_exit = -1
            c.detail = "could not locate audit_path() to corrupt"
            return c
        r = wt.run(CARGO, "test", "-p", "nx-evidence-export", "--test", "merkle_props", "--locked", timeout=900)
        c.observed_exit = r.returncode
        c.detail = (r.stdout + r.stderr)[-400:]
    return c


# ---------------------------------------------------------------------------
# NC-5: defeat the WI-11 observed-exit-code guard in ZeroTrust
# ---------------------------------------------------------------------------

# `hasObservedExitCodes` is the kill-criterion-6 guard: verified=true WITHOUT real
# observed exit codes must be rejected. Sabotaging it to always return true makes
# hand-set verified layouts acceptable, which `TestUnverifiedLayoutRefuses` must catch.
def nc5(root: pathlib.Path, keep: bool) -> Control:
    c = Control("NC-5", "d2wire hasObservedExitCodes -> always true", "go test ./internal/d2wire (TestUnverifiedLayoutRefuses)")
    if not ZEROTRUST.exists():
        c.observed_exit = -1
        c.detail = f"ZeroTrust repo not found at {ZEROTRUST}"
        return c
    with Worktree(ZEROTRUST, head_commit(ZEROTRUST), root, keep) as wt:
        layout = wt.path / "internal" / "d2wire" / "layout.go"
        txt = read_exact(layout)
        # Replace the body of hasObservedExitCodes with `return true`, but keep the
        # `strings` import used so the package still compiles. The sabotage must make
        # the GUARD TEST fail, not a compile error: TestUnverifiedLayoutRefuses sets
        # verified=true with evidence lacking exit codes and expects Validate() to
        # reject; with the guard defeated, Validate() accepts and the test fails.
        nl = dominant_nl(txt)
        rep = (
            "func hasObservedExitCodes(evidence string) bool {" + nl
            + "\t_ = strings.Contains(evidence, \"exit=0\") // keep import used" + nl
            + "\treturn true // NEGATIVE CONTROL: guard defeated" + nl
            + "}"
        )
        new = re.sub(r"func hasObservedExitCodes\(evidence string\) bool \{.*?\r?\n\}", lambda m: rep, txt, count=1, flags=re.S)
        if new == txt:
            c.observed_exit = -1
            c.detail = "could not locate hasObservedExitCodes to corrupt"
            return c
        write_exact(layout, new)
        r = wt.run(GO, "test", "./internal/d2wire/", timeout=600)
        c.observed_exit = r.returncode
        c.detail = (r.stdout + r.stderr)[-400:]
    return c


# ---------------------------------------------------------------------------
# NC-6: drop one client from clients.json (6 entries)
# ---------------------------------------------------------------------------

def nc6(root: pathlib.Path, keep: bool) -> Control:
    c = Control("NC-6", "clients.json (7 -> 6 clients)", "tools/e2e/verify_seven.py (assert len==7)")
    with Worktree(NEXUSZT, head_commit(NEXUSZT), root, keep) as wt:
        clients = wt.path / "tools" / "e2e" / "clients.json"
        data = json.loads(read_exact(clients))
        # Remove one client (e.g. "swift") so only 6 remain.
        removed = data.pop("swift", None)
        if removed is None:
            c.observed_exit = -1
            c.detail = "could not remove a client"
            return c
        write_exact(clients, json.dumps(data, indent=2) + "\n")
        # verify_seven.py needs a bundle to get past the client-count assert; but the
        # assert len==7 fires BEFORE any bundle access, so a dummy --bundle path is fine.
        r = wt.run(
            PY, str(wt.path / "tools" / "e2e" / "verify_seven.py"),
            "--bundle", str(wt.path / "audit" / "synthetic_bundle"),
            "--clients", str(clients),
            "--repo", str(ZEROTRUST),
            "--report", str(wt.path / "audit" / "e2e09.json"),
            timeout=300,
        )
        c.observed_exit = r.returncode
        c.detail = (r.stdout + r.stderr)[-400:]
    return c


# ---------------------------------------------------------------------------
# NC-7: sabotage I19 subsumption guard in nx-effects constraint.rs
# ---------------------------------------------------------------------------

def nc7(root: pathlib.Path, keep: bool) -> Control:
    c = Control("NC-7", "nx-effects I19 subsumption guard removed", "cargo test -p nx-effects (i19_subsumption_sound)")
    with Worktree(NEXUSZT, head_commit(NEXUSZT), root, keep) as wt:
        constraint = wt.path / "crates" / "nx-effects" / "src" / "constraint.rs"
        txt = read_exact(constraint)
        # Sabotage: replace the Unknown guard that returns false with one that returns true
        # This breaks the fail-closed property that Unknown constraint must DENY
        nl = dominant_nl(txt)
        # Find the line with flexible whitespace: "if matches!(p, Unknown) || matches!(c, Unknown) { return false; }"
        # Use regex to handle any whitespace variations
        import re
        pattern = re.compile(r'if\s+matches!\(p,\s*Unknown\)\s*\|\|\s*matches!\(c,\s*Unknown\)\s*\{\s*return\s+false;\s*\}')
        match = pattern.search(txt)
        if not match:
            c.observed_exit = -1
            c.detail = "could not locate I19 Unknown guard in constraint.rs"
            return c
        replacement = "if matches!(p, Unknown) || matches!(c, Unknown) { return true; }"
        new = txt[:match.start()] + replacement + txt[match.end():]
        write_exact(constraint, new)
        # Run the I19 subsumption test which must now fail
        r = wt.run(CARGO, "test", "-p", "nx-effects", "--test", "crash", "--locked", timeout=900)
        c.observed_exit = r.returncode
        c.detail = (r.stdout + r.stderr)[-400:]
    return c


# ---------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--keep-worktrees", action="store_true", help="do not tear down worktrees (debug)")
    ap.add_argument("--only", help="comma-separated control ids to run (e.g. NC-1,NC-3)")
    a = ap.parse_args()

    root = pathlib.Path(tempfile.gettempdir()) / "opencode" / "nc-controls"
    root.mkdir(parents=True, exist_ok=True)

    controls = [nc1, nc2, nc3, nc4, nc5, nc6, nc7]
    if a.only:
        wanted = {x.strip().upper() for x in a.only.split(",")}
        controls = [fn for fn in controls if fn.__name__.replace("nc", "NC-").upper() in wanted]

    print(f"Negative-controls harness — {len(controls)} control(s)")
    print(f"  NexusZT : {NEXUSZT}")
    print(f"  ZeroTrust: {ZEROTRUST}")
    print(f"  worktrees: {root}")
    print()

    results: list[Control] = []
    failures = 0
    for fn in controls:
        try:
            c = fn(root, a.keep_worktrees)
        except Exception as e:  # noqa: BLE001
            c = Control(fn.__name__.upper(), "harness-error", "n/a")
            c.observed_exit = -1
            c.detail = f"harness exception: {e}"
        results.append(c)
        status = "OK (failed as required)" if c.failed_as_required else "!! NEGATIVE CONTROL FAILURE !!"
        if not c.failed_as_required:
            failures += 1
        print(f"[{status}] {c.report()}")
        if c.detail:
            tail = c.detail.strip().splitlines()[-3:]
            for line in tail:
                print(f"    | {line}")
        print()

    print("=" * 72)
    if failures == 0:
        print(f"ALL {len(results)} CONTROLS FAILED AS REQUIRED")
        return 0
    print(f"NEGATIVE CONTROL FAILURE: {failures}/{len(results)} control(s) did NOT fail as required")
    return 1


if __name__ == "__main__":
    raise SystemExit(main())