#!/usr/bin/env bash
# CycloneDX SBOM of the built image (quality standard section 4, SBOM). Kept as a file in the workspace, not
# published anywhere. Fails when the SBOM lists zero components (a green that could not have been red).
# Usage: sbom.sh <image> [output-file]   (default sbom.cdx.json)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
image="${1:?usage: sbom.sh <image> [output]}"
out="${2:-sbom.cdx.json}"
"$here/install-tool.sh" syft
export PATH="${TOOL_BIN:-$HOME/.local/bin}:$PATH"
SYFT_CHECK_FOR_APP_UPDATE=false syft scan "docker:${image}" -o "cyclonedx-json=${out}"
python3 - "$out" <<'PY'
import json, sys
sbom = json.load(open(sys.argv[1], encoding="utf-8"))
comps = sbom.get("components", [])
kinds = {}
for c in comps:
    kinds[c.get("type", "?")] = kinds.get(c.get("type", "?"), 0) + 1
print(f"SBOM {sbom.get('bomFormat')} {sbom.get('specVersion')}: {len(comps)} components {dict(sorted(kinds.items()))}")
if not comps:
    sys.exit("SBOM has zero components: failing")
PY
