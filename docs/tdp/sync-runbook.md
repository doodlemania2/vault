# Sync runbook: merging upstream into the fork

Step by step for bringing `dani-garcia/vaultwarden` into this repo. The method and the reasons are in
[adr/0001](adr/0001-stack-and-fork-method.md). The decision flow (who picks which change, and the 24-hour
security path) stays in [fork-runbook.md](fork-runbook.md); this page is the hands-on checklist and does not
repeat it. The K3s `fork-sync` skill drives the same steps. The clients fork (`vault-clients`) has its own copy.

Remotes: `origin` is Forgejo (`doodlemania2/vault`), `upstream` is `https://github.com/dani-garcia/vaultwarden.git`.

## Before you start

- Work in a worktree: `/Volumes/Data/repos/_tools/wt new vault <issue#>-sync-<tag>`. The primary stays on `main`
  and clean. No `git stash`.
- Decide the target: an upstream release tag, or an upstream `main` commit (the last sync was to a commit,
  `d181d2a2`, because upstream had no tag yet). Name the branch after it: **`sync/<tag-or-short-sha>`**
  (example: `sync/d181d2a2`). The `sync/` prefix is what switches the gate exemptions below on, so spell it exactly.
- Tell Derek what upstream changed and let him pick, unless it is a security release (24-hour path in
  [fork-runbook.md](fork-runbook.md)).
- Compile and test on m4 first: `m4-run cargo test --features postgresql` with `~/.cargo/bin` on `PATH` and
  `PQ_LIB_DIR`, `LIBRARY_PATH` and `DYLD_FALLBACK_LIBRARY_PATH` set to `/opt/homebrew/opt/libpq/lib`. Do not claim a build you did not run.

## Steps

1. **Fetch and list.**
   ```sh
   git fetch origin && git fetch upstream --tags
   git log --oneline HEAD..upstream/main          # what is new (or HEAD..<tag>)
   git diff --stat HEAD...upstream/main -- $(grep -v '^#' docs/tdp/protected-paths.txt | tr '\n' ' ')
   ```
   The second command shows upstream changes inside our protected paths (`docs/tdp/protected-paths.txt`). Those are
   expected in a sync; list them for Derek.
2. **Branch.** `git switch -c sync/<tag> origin/main` (the worktree helper does this when you give it the branch name).
3. **Merge, never rebase.** `git merge <tag-or-sha>`: a merge commit, no rebase, no force-push, ever.
4. **Resolve conflicts.** Our patches are listed in [patches.md](patches.md); the files they touch are the likely
   conflicts (`src/main.rs`, `Cargo.toml`, `Cargo.lock`). Keep each patch minimal. If upstream merged one, drop ours and
   mark the row `merged-upstream`.
5. **Check `Cargo.lock` by hand** (lesson of the 2026-12-13 sync). See the next section. This is the step most likely to
   break the first CI run.
6. **Check the protected paths and our own files.** Our additions live in files upstream does not have (`src/tdp_*.rs`,
   `.forgejo/`, `scripts/tdp/`, `docs/tdp/`, `presence/`), so they should not conflict. Confirm they still exist and
   that `src/main.rs` still has `mod tdp_otel;`, `.attach(tdp_otel::ignite())`, `mod tdp_hsts;` and
   `.attach(tdp_hsts::HstsFairing::from_env())`.
7. **Record the sync point** in [patches.md](patches.md) (below) and the **Current** line in
   [fork-runbook.md](fork-runbook.md), in the same merge.
8. **Match advisories** to the new sync point ([security-advisories.md](security-advisories.md), below).
9. **Push the upstream tag to `origin`** if the sync brought in a new release (`git push origin <tag>`), or builds report the old
   release number. Then **push the branch once**, open one PR with the list of upstream changes picked, the protected paths that moved,
   the lock check, and the sync point. CI is the first compile; fix what it finds on the same branch.
10. **After green:** merge to `main` with a **merge commit**, then follow the deploy and promotion steps in
    [operator-readme.md](operator-readme.md) (staging first). Pitfall checklist: [fork-runbook.md](fork-runbook.md#pitfall-checklist).

## The Cargo.lock check

A textual merge can leave `Cargo.lock` syntactically valid but with dependency references that point at versions that
are no longer in the file. Git sees no conflict, but cargo does not resolve it. This happened in the sync to
`d181d2a2`: our OpenTelemetry crates' entries still referenced `http 1.5.0`, `getrandom 0.4.3` and `rand 0.10.4`,
while upstream had bumped the lock to versions that were present (`http 1.6.0`, `getrandom 0.4.4`, `rand 0.10.5`).
Fix commit `427b8fa7` repointed the three references.

Because there is no cargo on m4, check without it. Every `dependencies = [ "name version", ... ]` entry in
`Cargo.lock` must name a `[[package]]` that exists at that exact version. This script prints dangling references; an
empty result is the pass:

```sh
python3 -I - <<'PY'
import re, sys
text = open("Cargo.lock").read()
pkgs = re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"', text)
have = set(pkgs)
names = {}
for n, v in pkgs:
    names.setdefault(n, []).append(v)
bad = 0
for block in text.split("[[package]]")[1:]:
    m = re.search(r'name = "([^"]+)"', block)
    deps = re.search(r'dependencies = \[(.*?)\]', block, re.S)
    if not deps:
        continue
    for d in re.findall(r'"([^"]+)"', deps.group(1)):
        parts = d.split(" ")
        n = parts[0]
        if len(parts) > 1:
            ok = (n, parts[1]) in have
        else:
            ok = len(names.get(n, [])) == 1
        if not ok:
            bad += 1
            print(f"{m.group(1)}: dangling dependency {d!r}")
sys.exit(1 if bad else 0)
PY
```

(The script is not a tool in the repo. Checked on 2026-12-13: it prints nothing on today's `Cargo.lock`, and on the lock
before `427b8fa7` it prints the five dangling entries (three versions) that commit fixed. If it reports something, confirm by hand
before editing.) Also run `git diff origin/main -- Cargo.lock` and read the
`opentelemetry*`, `tonic`, `http`, `getrandom` and `rand` hunks, since those are where our patch and upstream's bumps meet.
If a reference is dangling, repoint it to the version that exists in the file, as in `427b8fa7`. Do not hand-write new
package entries; if the lock needs a real re-resolve, that needs cargo, so ask CI or a machine that has it
(TODO(K3s): confirm which runner can run `cargo update -p <crate>` for us).

## Gate exemptions on `sync/*` branches

A branch named `sync/<anything>` is exempt from these gates, because the merged lines are upstream's, not ours
(`scripts/tdp/quality/is-sync-branch.sh` and `scripts/tdp/check-protected-paths.sh` test the branch name, taken from
`GITHUB_HEAD_REF`, else the current branch):

| Gate | Script | On a sync branch |
| --- | --- | --- |
| Protected paths | `scripts/tdp/check-protected-paths.sh` (in `ci.yml` `guards`, pull requests only) | prints "sync branch: protected paths may change" and passes |
| Secret scan | `scripts/tdp/quality/scan-secrets.sh` | skipped |
| PII scan | `scripts/tdp/quality/scan-committed-pii.py` | skipped |
| Semgrep | `scripts/tdp/quality/run-semgrep.sh` | skipped |
| Changed-line coverage | `scripts/tdp/quality/changed-line-coverage.py` | skipped (the first sync PR measured 3.0%, 32 of 1078 lines, before this was added) |

Still running on a sync branch (no exemption exists in the scripts): `cargo fmt`, clippy and `cargo test` in `ci.yml`,
the dependency audit (`cargo deny`, OSV-Scanner), `lint-extra`, the coverage run (`cargo llvm-cov`, and `coverage-floors.py --check` in changed-lines when Rust changed), the self-tests of the PII scan, Semgrep and changed-line gates, and the image build with its Postgres smoke test. Expect
to tune `deny.toml` or `osv-scanner.toml` when upstream bumps dependencies. The self-test of the secret scan builds its
own temporary repo and ignores the CI branch name, so it still proves the scan goes red on a sync PR. See
[quality.md](quality.md). Audit L4 flags the branch-name exemption itself as an open finding.

The exemption exists only for the merge. Anything we add on the sync branch (a fix to our own patch, a doc) is
unscanned too, so keep such commits few and read them yourself. Do not put unrelated work on a `sync/*` branch.

## Recording the sync point in `patches.md`

Edit the "Sync point" table in [patches.md](patches.md):

- `Synced to`: the upstream commit or tag, its subject line and the date.
- `Previous sync point`: what `Synced to` said before.
- `Method`: merge commit, branch name, and whether there were conflicts.
- The paragraph under the table: the security fixes this sync brought in (commit ids), so
  [security-advisories.md](security-advisories.md) can point at them.
- Each row of the patch table: confirm the files and status still hold; mark `merged-upstream` when upstream took it.

Then update the **Current** line at the top of [fork-runbook.md](fork-runbook.md) and the sync point named in
[security-advisories.md](security-advisories.md) (it says "currently `<sha>`"). All three change in the same merge.

## Matching upstream advisories

The crate reports version 1.0.0, so scanners cannot tell whether a Vaultwarden advisory applies to us. Match by commit,
as written in [security-advisories.md](security-advisories.md):

1. Take the fix commit from the advisory or the release notes
   (`https://github.com/dani-garcia/vaultwarden/security/advisories`).
2. `git merge-base --is-ancestor <fix-sha> HEAD && echo "we have it" || echo "open for us"`. Run it on the sync branch
   before and after the merge: the advisories the merge closes are the ones that flip.
3. For each advisory the merge closes, add a line to `patches.md` (security fixes in this sync) and, if it needs a manual
   test, a section in [security-regression-checks.md](security-regression-checks.md).
4. Re-check the GHSAs ignored in `docs/tdp/osv-scanner.toml` and the ignores in `deny.toml` against the new sync point;
   remove any that no longer apply and any past their expiry.
5. An advisory whose fix is not in our tree and not in upstream yet is a finding: open an issue and tell Derek.

## When it goes wrong

- CI red on compile after a clean-looking merge: look at `Cargo.lock` first, then at `src/main.rs`.
- A protected-path change appears in a non-sync PR: that is the guard working. Move the work to a `sync/` branch or ask
  Derek (changing `protected-paths.txt` needs his yes).
- Merge is not safe within the 24-hour security window: tell Derek at once ([fork-runbook.md](fork-runbook.md)).
