#!/usr/bin/env bash
# Rust toolchain from rust-toolchain.toml plus the system packages the server needs to compile
# (same steps as ci.yml's `rust` job). Optional extra components as arguments, e.g. llvm-tools-preview.
set -euo pipefail
SUDO=""; [ "$(id -u)" -ne 0 ] && SUDO="sudo"
$SUDO apt-get update
$SUDO apt-get install -y --no-install-recommends ca-certificates curl build-essential libpq-dev libssl-dev pkg-config
if ! command -v rustup >/dev/null; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
  [ -z "${GITHUB_PATH:-}" ] || echo "$HOME/.cargo/bin" >> "$GITHUB_PATH"
  export PATH="$HOME/.cargo/bin:$PATH"
fi
rustup show active-toolchain || rustup toolchain install --profile minimal --component rustfmt,clippy
for c in "$@"; do rustup component add "$c"; done
rustc --version
