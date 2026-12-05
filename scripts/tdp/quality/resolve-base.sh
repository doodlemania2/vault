#!/usr/bin/env bash
# Prints the git ref a change is measured against, for the quality gates.
#   pull_request            -> origin/<base branch>
#   push (not first push)   -> the commit before the push ($QUALITY_BEFORE)
#   anything else           -> HEAD~1
# Needs a checkout with fetch-depth: 0. Fails (non-zero) rather than guessing when no base exists.
set -euo pipefail
event="${GITHUB_EVENT_NAME:-}"
if [ "$event" = "pull_request" ] && [ -n "${GITHUB_BASE_REF:-}" ]; then
  ref="origin/${GITHUB_BASE_REF}"
elif [ "$event" = "push" ] && [ -n "${QUALITY_BEFORE:-}" ] && [ "${QUALITY_BEFORE//0/}" != "" ] \
     && git cat-file -e "${QUALITY_BEFORE}^{commit}" 2>/dev/null; then
  ref="$QUALITY_BEFORE"
else
  ref="HEAD~1"
fi
git rev-parse --verify --quiet "${ref}^{commit}" >/dev/null || { echo "resolve-base.sh: cannot resolve base '$ref' (shallow clone?)" >&2; exit 1; }
echo "$ref"
