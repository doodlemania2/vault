# Matching upstream advisories to our version

The crate reports version 1.0.0 (`Cargo.toml`), so scanners cannot tell whether a vaultwarden advisory applies to us
(`osv-scanner.toml` ignores seven GHSAs for that reason). Match by commit instead: our sync point is the upstream
commit recorded in [patches.md](patches.md#sync-point) (currently `d181d2a2`).

1. `git fetch upstream`. A fix applies to us when its commit is not an ancestor of `HEAD`:
   `git merge-base --is-ancestor <fix-sha> HEAD || echo "not in our tree"`.
2. For an advisory, take the fix commit from the advisory or the upstream release notes. If it is an ancestor, we have
   the fix. If not, it is open for us: merge upstream (fork-sync skill, [fork-runbook.md](fork-runbook.md)).
3. Weekly: `git log --oneline HEAD..upstream/main` and the advisories at
   `https://github.com/dani-garcia/vaultwarden/security/advisories`. Open an issue for anything security-related.
4. Re-check the ignored GHSAs in `osv-scanner.toml` by hand against the sync point, and when an ignore in
   `deny.toml` passes its expiry comment.
5. After each sync, update the sync point in `patches.md` and the **Current** line in `fork-runbook.md`.

Advisories fixed by the 2026-12-13 sync: `edcbb6a2` (SSO account takeover through registration, audit H1), `4f8e1a12`
and `b8b6bdcb` (permission fixes, audit M1 to M4).
