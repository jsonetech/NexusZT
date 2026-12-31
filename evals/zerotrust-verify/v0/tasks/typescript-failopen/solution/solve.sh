#!/usr/bin/env sh
set -eu
PATCH_PATH="defects/typescript/failopen.patch"
if [ ! -f "$PATCH_PATH" ]; then
  echo "ERROR: oracle patch not found at $PATCH_PATH" >&2
  exit 1
fi
git apply --reverse --check "$PATCH_PATH"
git apply --reverse "$PATCH_PATH"
