#!/usr/bin/env bash
# Secret scan over the commits a change adds (quality standard section 4). Fails on any finding; output is redacted.
# Usage: scan-secrets.sh [base-ref]      (default: scripts/tdp/quality/resolve-base.sh)
# Env:   GITLEAKS_CONFIG (default .gitleaks.toml in the repo root), GITLEAKS (binary, default gitleaks)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if "$here/is-sync-branch.sh"; then echo "sync branch: upstream's commits are not scanned (adr/0001)"; exit 0; fi

base="${1:-$("$here/resolve-base.sh")}"
config="${GITLEAKS_CONFIG:-.gitleaks.toml}"
gitleaks="${GITLEAKS:-gitleaks}"
command -v "$gitleaks" >/dev/null || { echo "scan-secrets.sh: $gitleaks not installed (scripts/tdp/quality/install-tool.sh gitleaks)" >&2; exit 2; }
[ -f "$config" ] || { echo "scan-secrets.sh: config $config missing" >&2; exit 2; }

n=$(git rev-list --count "${base}..HEAD")
echo "scanning $n commit(s) in ${base}..HEAD"
if [ "$n" = 0 ]; then echo "no commits to scan"; exit 0; fi

# --redact: a finding's secret is masked in the log. Exit code 1 on a finding, other non-zero on a tool error.
"$gitleaks" git --config "$config" --log-opts="${base}..HEAD" --redact --no-banner --exit-code 1
echo "no secrets found"
