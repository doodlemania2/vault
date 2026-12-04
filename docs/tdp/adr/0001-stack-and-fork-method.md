# ADR 0001: Stack and fork method

- Status: accepted
- Date: 2026-12-04
- Decided by: Derek asked K3s to decide (issue #2); written here by the vault session.

## Context

The vault is a free hosted password manager (see `../product-brief.md`). It is a fork of Vaultwarden (the server) plus
forks of Bitwarden's GPL-3.0 web vault and browser extension (ADR-adjacent decision: `../legal/0001-client-reuse.md`).
What needs deciding is the stack we build and test, and how we carry our changes so that upstream stays easy to merge.

## Decision

**Server**

- Our fork of `dani-garcia/vaultwarden`, Rust, upstream's stack unchanged (Rocket, Diesel). Remote `upstream` points at
  upstream.
- `main` tracks upstream's latest release tag. Our changes are small, separate commits on top.
- **Database: Postgres on the fleet's CNPG**, not SQLite. One shared server (ADR 0002) and backups the fleet already
  handles. We build and test the `postgresql` feature. SQLite and MySQL stay compiling where upstream keeps them
  compiling, and we do not test them.

**Clients**

- A fork of `bitwarden/clients`, GPL-3.0 parts only, for the web vault and the browser extension, in a **separate repo**
  under the Vault project. `/bitwarden_license/` is excluded (issue #75; CI guard described in the legal note).
- Built the way Vaultwarden's own `bw_web_builds` patches the web vault: a pinned upstream tag plus a small, documented
  patch set. The same sync shape as the server (below).

**Sync method**

- Merge upstream releases into our branch with a **merge commit. Never rebase, never force-push `main`** (fleet house
  rule: merge commits only).
- Each release goes through a `sync/<tag>` branch: merge the tag, resolve, test, deploy to a staging tenant, then merge
  to `main`. The changelog of each release is reviewed.
- Our patches stay minimal and are listed in `docs/tdp/patches.md`, one row each, with files, reason, tests and status
  (`upstream-candidate`, `ours-only`, `sent`). Anything general is sent upstream.
- Paths we do not change outside a sync (`docs/tdp/protected-paths.txt`): `src/crypto.rs`, key and token handling under
  `src/auth*`, the client-protocol routes under `src/api/core` and `src/api/identity.rs`. Changing the list needs
  Derek's yes. Brand through configuration and assets first.

**Two speeds**

- Ordinary releases follow the fleet `fork-sync` rule: Derek picks each change.
- **Security releases are adopted at once.** Merge, build and deploy within **24 hours**; then post what changed and why
  on the Vault project so Derek is told afterwards. This answers open question 1 of the plan (#89).

**Public source**

- Develop on Forgejo. A public, read-only push mirror to GitHub (Derek, #32). The mirror's CI stays on GitHub-hosted
  runners, never ours.

## Consequences

- Merge commits make history noisier than a rebase; in exchange, `main` is never rewritten, the mirror stays a plain
  fast-forward, and each sync is one reviewable merge.
- A 24-hour clock on security releases needs the runbook rehearsed (`../fork-runbook.md`) and the staging tenant ready.
- Postgres-only testing means SQLite-only upstream fixes get merged but not exercised by us.
- The clients fork carries its own ledger and runbook with the same shape.
