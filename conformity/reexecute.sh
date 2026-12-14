#!/usr/bin/env bash
set -euo pipefail

cargo run -p xtask -- arch
cargo test -p nx-receipt-format -p nx-assurance -p nx-crypto-ct -p nx-platform -p nx-runtime -p nexus-acp
cargo test -p nexus-acp-nexus --lib lease
cargo test -p nexus-acp-nexus --lib anchor
