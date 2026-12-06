#!/usr/bin/env bash
# Installs one pinned release binary into $TOOL_BIN (default ~/.local/bin) after checking its SHA-256.
# Usage: install-tool.sh gitleaks|osv-scanner|syft|hadolint
# Every version and hash lives in this file, so a bump is one reviewable diff. The hashes were taken from the
# checksums file each project publishes with the release (fetched over TLS from the release page); the
# release signatures (sigstore / SLSA provenance) were NOT verified.
set -euo pipefail

tool="${1:?usage: install-tool.sh <tool>}"
bin_dir="${TOOL_BIN:-$HOME/.local/bin}"

[ "$(uname -s)-$(uname -m)" = "Linux-x86_64" ] || { echo "install-tool.sh: only Linux x86_64 is pinned (got $(uname -s)-$(uname -m))" >&2; exit 1; }

GITLEAKS_VERSION=8.30.1
GITLEAKS_SHA256=551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb
OSV_VERSION=2.7.1
OSV_SHA256=fb7dab19a8bd9bbe5c3189f09d4b7ee1820c9553a23bac202648a56efd2f6ee8
SYFT_VERSION=1.57.2
SYFT_SHA256=ad92bd3ec1b94a3df01d4d0aec199afa9c42b72e86da436ff5f837914d32706b
HADOLINT_VERSION=2.15.1
HADOLINT_SHA256=c7187db94eeeeca956519a6af171adc31453941a1e777961f6e680f697c8c507

case "$tool" in
  gitleaks)
    url="https://github.com/gitleaks/gitleaks/releases/download/v${GITLEAKS_VERSION}/gitleaks_${GITLEAKS_VERSION}_linux_x64.tar.gz"
    sha="$GITLEAKS_SHA256"; kind=tar; member=gitleaks ;;
  osv-scanner)
    url="https://github.com/google/osv-scanner/releases/download/v${OSV_VERSION}/osv-scanner_linux_amd64"
    sha="$OSV_SHA256"; kind=bin; member=osv-scanner ;;
  syft)
    url="https://github.com/anchore/syft/releases/download/v${SYFT_VERSION}/syft_${SYFT_VERSION}_linux_amd64.tar.gz"
    sha="$SYFT_SHA256"; kind=tar; member=syft ;;
  hadolint)
    url="https://github.com/hadolint/hadolint/releases/download/v${HADOLINT_VERSION}/hadolint-linux-x86_64"
    sha="$HADOLINT_SHA256"; kind=bin; member=hadolint ;;
  *) echo "install-tool.sh: unknown tool '$tool'" >&2; exit 2 ;;
esac

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
curl -fsSL --retry 3 -o "$work/download" "$url"
echo "${sha}  ${work}/download" | sha256sum -c - >/dev/null || { echo "install-tool.sh: SHA-256 mismatch for $tool; refusing to install" >&2; exit 1; }

mkdir -p "$bin_dir"
if [ "$kind" = tar ]; then
  tar -xzf "$work/download" -C "$work" "$member"
  install -m 0755 "$work/$member" "$bin_dir/$member"
else
  install -m 0755 "$work/download" "$bin_dir/$member"
fi
[ -z "${GITHUB_PATH:-}" ] || echo "$bin_dir" >> "$GITHUB_PATH"
echo "installed $tool (SHA-256 verified) into $bin_dir"
