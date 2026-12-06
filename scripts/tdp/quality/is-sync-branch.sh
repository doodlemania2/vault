#!/usr/bin/env bash
# Exit 0 when the branch under test is an upstream sync branch (sync/<tag>, adr/0001). A sync merges upstream's
# commits, which are not ours to scan; the same exemption check-protected-paths.sh uses.
branch="${GITHUB_HEAD_REF:-$(git rev-parse --abbrev-ref HEAD)}"
case "$branch" in sync/*) exit 0 ;; *) exit 1 ;; esac
