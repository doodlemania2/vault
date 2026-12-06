#!/usr/bin/env bash
# Semgrep OSS over the files a change adds or modifies (quality standard section 4, SAST).
# Packs p/rust and p/secrets plus .semgrep/; --metrics=off; ERROR blocks, lower severities are advisory.
# Usage: run-semgrep.sh [base-ref]      Env: SEMGREP (binary, default semgrep)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if "$here/is-sync-branch.sh"; then echo "sync branch: upstream's files are not scanned (adr/0001)"; exit 0; fi
base="${1:-$("$here/resolve-base.sh")}"
semgrep="${SEMGREP:-semgrep}"
command -v "$semgrep" >/dev/null || { echo "run-semgrep.sh: $semgrep not installed" >&2; exit 2; }

list="$(mktemp)"; report="$(mktemp)"
trap 'rm -f "$list" "$report"' EXIT
# Added or modified files that still exist, excluding our own rule files (they quote the patterns they look for).
git diff --name-only --diff-filter=AM "${base}...HEAD" | grep -v '^\.semgrep/' > "$list" || true
if [ ! -s "$list" ]; then echo "no changed files to scan"; exit 0; fi
echo "scanning $(wc -l < "$list") changed file(s) against ${base}"

# Rules are fetched from the registry; if that fails Semgrep exits non-zero and the job fails (fail closed).
xargs -d '\n' -a "$list" "$semgrep" scan --metrics=off --disable-version-check --quiet \
  --config p/rust --config p/secrets --config .semgrep \
  --json --output "$report"
python3 "$here/gate-semgrep.py" "$report" "$list"
