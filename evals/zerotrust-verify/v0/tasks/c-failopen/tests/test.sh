#!/usr/bin/env sh
set -eu
echo "Running Harbor verification for c-failopen (2c4a8f9)"
if [ ! -d "verifier/c" ]; then
  echo "ERROR: verifier/c directory missing" >&2
  exit 2
fi
make -C verifier/c test
