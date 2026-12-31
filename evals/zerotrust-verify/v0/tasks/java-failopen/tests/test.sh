#!/usr/bin/env sh
set -eu
echo "Running Harbor verification for java-failopen (2c4a8f9)"
if [ ! -d "verifier/java" ]; then
  echo "ERROR: verifier/java directory missing" >&2
  exit 2
fi
cd verifier/java && ./gradlew test --offline
