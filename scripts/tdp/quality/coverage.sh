#!/usr/bin/env bash
# Coverage of the server as lcov.info: the unit tests plus the end-to-end SSO_ONLY check on the real binary.
# The end-to-end part covers lines a unit test cannot reach, such as the sign-in arms in `login`.
# Usage: coverage.sh   (in the repository root, with cargo-llvm-cov and node on PATH)
set -euo pipefail
features=postgresql,sqlite
env_lines="$(cargo llvm-cov show-env --sh)"
eval "$env_lines"
cargo llvm-cov clean --workspace

cargo test --features "$features" 2>&1 | tee cov.log
passed=$(grep -E '^test result: ok\.' cov.log | sed -E 's/.* ([0-9]+) passed.*/\1/' | awk '{s+=$1} END {print s+0}')
echo "tests passed: ${passed:-0}"
[ "${passed:-0}" -gt 0 ]

cargo build --features "$features"
node scripts/tdp/sso-only-check.mjs "${CARGO_TARGET_DIR:-target}/debug/vaultwarden"

cargo llvm-cov report --lcov --output-path lcov.info
