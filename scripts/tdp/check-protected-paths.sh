#!/usr/bin/env bash
# Fails if a change touches a protected path (docs/tdp/protected-paths.txt) outside an upstream sync.
# Usage: check-protected-paths.sh <base-ref>   (a branch named sync/* is exempt: adr/0001)
set -euo pipefail
base="${1:-origin/main}"
branch="${GITHUB_HEAD_REF:-$(git rev-parse --abbrev-ref HEAD)}"
case "$branch" in sync/*) echo "sync branch: protected paths may change"; exit 0;; esac
hit=0
while IFS= read -r pat; do
  case "$pat" in ''|'#'*) continue;; esac
  # patterns are git pathspecs: a trailing slash or * is fine
  changed=$(git diff --name-only "$base"...HEAD -- ":(glob)${pat%/}" ":(glob)${pat%/}/**" 2>/dev/null || true)
  if [ -n "$changed" ]; then echo "protected path changed ($pat):"; echo "$changed" | sed 's/^/  /'; hit=1; fi
done < docs/tdp/protected-paths.txt
[ "$hit" = 0 ] && echo "no protected path changed" || { echo "Changing these needs Derek's yes (adr/0001); upstream syncs go on a sync/<tag> branch."; exit 1; }
