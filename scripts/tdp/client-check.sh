#!/usr/bin/env bash
# shellcheck disable=SC2016  # the bash -c bodies are single-quoted on purpose; their $0/$1 are the arguments that follow

# Official-client compatibility check (#12): drive the official Bitwarden CLI against a server of ours.
# Needs a SYNTHETIC account that already exists on that server (register it once in the web vault):
#   VAULT_URL=https://pw-staging.thedoodleproject.com VAULT_CHECK_EMAIL=... VAULT_CHECK_PASSWORD=... scripts/tdp/client-check.sh
# The CLI is downloaded into its own scratch directory (untrusted download, never run from the repo).
set -euo pipefail
: "${VAULT_URL:?set VAULT_URL}"; : "${VAULT_CHECK_EMAIL:?}"; : "${VAULT_CHECK_PASSWORD:?}"
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
cd "$work"
npm init -y >/dev/null 2>&1
npm install --silent --no-audit --no-fund @bitwarden/cli >/dev/null
export BITWARDENCLI_APPDATA_DIR="$work/appdata" NODE_NO_WARNINGS=1
bw=("$work/node_modules/.bin/bw" --nointeraction)
pass=0; fail=0
step() { local name=$1; shift; if "$@" >"$work/out" 2>&1; then echo "ok   $name"; pass=$((pass+1)); else echo "FAIL $name"; sed 's/^/     /' "$work/out" | tail -5; fail=$((fail+1)); fi; }
"${bw[@]}" config server "$VAULT_URL" >/dev/null
export BW_PASSWORD="$VAULT_CHECK_PASSWORD"
step "login" bash -c '"$0" login "$1" --passwordenv BW_PASSWORD --raw > "$2/session"' "${bw[0]}" "$VAULT_CHECK_EMAIL" "$work"
session=$(cat "$work/session" 2>/dev/null || true); export BW_SESSION="$session"
step "sync" "${bw[@]}" sync
name="check-$(date +%s)"
step "create item" bash -c 'printf "%s" "{\"type\":1,\"name\":\"$1\",\"login\":{\"username\":\"u\",\"password\":\"p\"}}" | "$0" encode | "$0" create item' "${bw[0]}" "$name"
step "list shows it" bash -c '"$0" list items --search "$1" | grep -q "$1"' "${bw[0]}" "$name"
step "delete check items" bash -c '{ "$0" list items --search check-; "$0" list items --search "Example mail"; } | jq -r ".[].id" | while read -r id; do "$0" delete item "$id" --permanent >/dev/null; done; ! "$0" list items --search "$1" | grep -q "$1"' "${bw[0]}" "$name"
step "logout" "${bw[@]}" logout
echo "passed=$pass failed=$fail"
[ "$pass" -gt 0 ] && [ "$fail" -eq 0 ]
