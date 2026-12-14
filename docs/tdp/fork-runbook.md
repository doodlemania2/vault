# Fork runbook: syncing upstream

Method and reasons: [adr/0001](adr/0001-stack-and-fork-method.md). Patch ledger: [patches.md](patches.md). The K3s
`fork-sync` skill drives the same steps. The clients fork (separate repo) uses the same shape with `bitwarden/clients`
and its own copy of this file.

Hands-on checklist (Cargo.lock check, gate exemptions on `sync/*`, recording the sync point, matching advisories): [sync-runbook.md](sync-runbook.md).

**Current:** synced to upstream **`d181d2a2`** (2026-12-13, server; no release tag yet, release 1.37.5 plus commits). Detail in [patches.md](patches.md#sync-point).

## Ordinary release (Derek picks the change)

1. Watch `dani-garcia/vaultwarden` releases. `git fetch upstream --tags`.
2. Read the release's changelog and list what touches `docs/tdp/protected-paths.txt` or a row of `patches.md`. Show
   Derek the list; he picks.
3. Branch `sync/<tag>` from `main`. `git merge <tag>`: a **merge commit, never a rebase, never a force-push**.
4. Resolve conflicts. Keep each of our patches minimal; update its row in `patches.md`. If a patch was merged upstream,
   drop it and mark the row `merged-upstream`.
5. Build and test on Postgres (the CI matrix). Run the conformance suite against the official clients and our
   extension (#91).
6. Deploy `sync/<tag>` to a staging tenant and check sign-in (OIDC), a sync, an attachment and an email.
7. Merge to `main` (merge commit) and deploy to production.
8. Update the **Current** line, add a changelog note, and let the read-only GitHub mirror follow.

## Security release (adopt at once, tell Derek after)

Same steps, with these changes. The whole path runs within **24 hours** of the upstream release.

1. Merge the fixed tag on a `sync/<tag>` branch, build, test (steps 3 to 5; steps 2 and 6 shrink to a smoke test).
2. Deploy to production. Do not wait for Derek.
3. **Then** post what changed and why on the Vault project (Paperclip task comment) so Derek is told afterwards.
4. If the fix touches a protected path, that is expected in a sync; note it in the post.
5. If the merge cannot be made safely within 24 hours, tell Derek at once instead of waiting for the deadline.

## Pitfall checklist

- [ ] The result is a merge commit; `git log --first-parent main` shows one entry per sync.
- [ ] `main` was not force-pushed; the GitHub mirror is still a fast-forward.
- [ ] Protected paths changed only by the sync itself.
- [ ] No "Bitwarden" string slipped into our product strings (the trademark check passes, #40).
- [ ] No file with a `bitwarden_license` header entered (clients fork; the CI guard passes).
- [ ] Postgres migrations from upstream ran on a copy of production before the real deploy.
- [ ] Upstream's web vault version we ship is the one our extension is tested against.
- [ ] The **Current** line and `patches.md` were updated in the same merge.
