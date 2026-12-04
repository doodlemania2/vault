# CLAUDE.md

Branded Vaultwarden fork. Read `docs/tdp/product-brief.md` first, then the open `epic` issues on Forgejo (`fj issue list`), which give
the build order. This repo is a fork of dani-garcia/vaultwarden; upstream's own docs still apply to upstream code. Our additions are documented under `docs/tdp/`.

## P0 rules

- Never commit secrets. They live in OpenBao, written by the K3s session.
- Never credit "Claude Code" in a PR or issue.
- Keep our changes rebase-friendly against upstream: small, isolated, documented in `docs/tdp/`. Sync with the K3s `fork-sync` skill.

## Workflow

- Repo is on Forgejo (`https://git.cluster.thedoodleproject.net/doodlemania2/vault`); use `fj` for issues and PRs
  (K3s `scripts/forgejo-client/README.md`).
- Worktrees only: `/Volumes/Data/repos/_tools/wt new vault <issue#>-<slug>`. The primary stays on `main` and clean.
  No `git stash`.
- One branch and one PR per work stream; push once. Merge commits only.
- Edge, DNS, runners, OpenBao, SigNoz and ntfy belong to the K3s session (fleet coordinator). Ask it.
- Paperclip project: Branded Vaultwarden fork. Comments start with `[vault]`.
