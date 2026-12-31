#!/usr/bin/env sh
set -eu
echo "Running Harbor verification for python-failopen (2c4a8f9)"
if [ ! -d "verifier/python" ]; then
  echo "ERROR: verifier/python directory missing" >&2
  exit 2
fi
python3 -m unittest discover -s verifier/python/tests -v
