#!/usr/bin/env bash
# Proves the secret gate can go red: builds a temp git repo, scans a clean commit (must pass), then a commit that
# adds a fake token (must fail and must not print the token). Needs gitleaks on PATH (or $GITLEAKS), no network.
set -euo pipefail
# The scan exempts sync/* branches (adr/0001). This self-test builds its own temporary repo, so it must not inherit the
# CI branch name: unset GITHUB_HEAD_REF when calling the scan, or a sync PR could never turn the gate red.
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
scan="$here/scan-secrets.sh"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
git init -q -b main .
git config user.email "selftest@test.invalid"
git config user.name "selftest"
cp "$root/.gitleaks.toml" .gitleaks.toml
printf 'hello\n' > a.txt
git add . && git commit -q -m base
base="$(git rev-parse HEAD)"

# Green: a clean change.
printf 'more clean text\n' >> a.txt
git commit -q -am clean
if out="$(env -u GITHUB_HEAD_REF "$scan" "$base" 2>&1)"; then echo "GREEN ok: clean input passes"; else echo "FAIL: clean input was rejected"; echo "$out"; exit 1; fi

# Red: a GitHub-token-shaped value (assembled here so this file never contains one).
prefix="gh"; prefix+="p_"
fake="${prefix}R4nd0mT0kenValu3ForSelfT3stOnly9Xk2Qm"
printf 'token = "%s"\n' "$fake" > leak.txt
git add leak.txt && git commit -q -m leak
if out="$(env -u GITHUB_HEAD_REF "$scan" "$base" 2>&1)"; then
  echo "FAIL: a fake token was not caught (the gate cannot go red)"; echo "$out"; exit 1
fi
if printf '%s' "$out" | grep -qF "$fake"; then echo "FAIL: the token was printed unredacted"; exit 1; fi
# A red from a tool error would be a false proof: require gitleaks' own finding report.
printf '%s' "$out" | grep -q "leaks found: 1" || { echo "FAIL: red for the wrong reason"; echo "$out"; exit 1; }
echo "RED ok: fake token rejected (1 finding) and redacted"
echo "selftest-secrets: ok"
