#!/usr/bin/env python3
"""deadman.py — healthchecks.io-style dead-man's switch ping.

Ping a healthchecks.io-style URL when the pipeline entrypoint
(`tools/e2e/run_e2e.sh` or the `just` recipe) completes successfully. If the
pipeline stops pinging (crash, hang, kill), the monitoring service alerts after
its configured grace period.

The URL is read from the environment, never hardcoded:

    DEADMAN_PING_URL   full ping URL, e.g.
                       https://hc-ping.com/your-uuid
                       (healthchecks.io) or any compatible endpoint.

Optionally append a status path segment for start/fail/crash semantics:

    DEADMAN_PING_URL_START   URL pings at pipeline start (optional)
    DEADMAN_PING_URL_FAIL    URL pings on failure (optional; defaults to
                             appending /fail to DEADMAN_PING_URL)

Usage:
    # As a wrapper around the pipeline:
    python tools/ci/deadman.py -- ./tools/e2e/run_e2e.sh
    # Or directly after a successful run:
    python tools/ci/deadman.py --ping

Stdlib only. No secrets are logged; the URL is never printed in full.
"""
from __future__ import annotations

import argparse
import os
import subprocess
import sys
import urllib.error
import urllib.request

TIMEOUT_SECS = 15


def _mask(url: str) -> str:
    """Return a URL with the secret UUID path segment masked for logging."""
    if not url:
        return "(unset)"
    # healthchecks.io: https://hc-ping.com/<uuid>[/segment]
    parts = url.rstrip("/").split("/")
    if len(parts) >= 2:
        parts[-2] = "***"
        return "/".join(parts)
    return url


def ping(url: str, timeout: int = TIMEOUT_SECS) -> int:
    """Send a GET ping; return the process exit code (0 on HTTP 2xx)."""
    if not url:
        print("deadman: DEADMAN_PING_URL is not set; skipping ping", file=sys.stderr)
        return 0
    req = urllib.request.Request(url, method="GET")
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            code = resp.getcode()
            print(f"deadman: pinged {_mask(url)} -> HTTP {code}")
            return 0 if 200 <= code < 300 else 1
    except urllib.error.HTTPError as e:
        print(f"deadman: ping to {_mask(url)} returned HTTP {e.code}", file=sys.stderr)
        return 1
    except (urllib.error.URLError, OSError) as e:
        print(f"deadman: ping to {_mask(url)} failed: {e}", file=sys.stderr)
        return 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--ping", action="store_true", help="only send the success ping and exit")
    ap.add_argument("--", dest="cmd", nargs=argparse.REMAINDER, help="command to run, then ping on success")
    a = ap.parse_args()

    url = os.environ.get("DEADMAN_PING_URL", "")
    url_start = os.environ.get("DEADMAN_PING_URL_START", "")
    url_fail = os.environ.get("DEADMAN_PING_URL_FAIL", "") or (url.rstrip("/") + "/fail" if url else "")

    if a.ping:
        return ping(url)

    cmd = a.cmd
    if not cmd:
        ap.error("provide either --ping or a command after --")

    if url_start:
        ping(url_start)

    proc = subprocess.run(cmd)
    if proc.returncode == 0:
        return ping(url)
    print(f"deadman: command failed with exit {proc.returncode}; pinging fail URL", file=sys.stderr)
    ping(url_fail)
    return proc.returncode


if __name__ == "__main__":
    raise SystemExit(main())