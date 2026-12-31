#!/usr/bin/env sh
set -eu
echo "Running Harbor verification for csharp-failopen (2c4a8f9)"
if [ ! -d "verifier/csharp" ]; then
  echo "ERROR: verifier/csharp directory missing" >&2
  exit 2
fi
dotnet test verifier/csharp --no-restore
