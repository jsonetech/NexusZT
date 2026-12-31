#!/usr/bin/env sh
set -eu
echo "Running Harbor verification for go-failopen (2c4a8f9)"
if [ ! -d "verifier/go" ]; then
  echo "ERROR: verifier/go directory missing" >&2
  exit 2
fi
cd verifier/go && go test ./...
