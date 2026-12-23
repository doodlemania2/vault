# Quality gates

We apply the fleet quality standard (`tdp-agent-skills` `standards/quality.md`) to the code **we** own or change,
not to upstream's. Every gate lives in a file upstream does not have, so syncs stay clean (adr/0001). Dependabot PRs
never run these jobs.

## The gates

| Gate | Where | What it does |
| --- | --- | --- |
| `secrets` | `.forgejo/workflows/quality.yml`, `scripts/tdp/quality/scan-secrets.sh`, `.gitleaks.toml` | gitleaks over the commits the change adds, `--redact`, fails on any finding |
| `pii` | `scan-committed-pii.py`, `docs/tdp/pii-scan-allowlist.json` | emails, phone numbers and private-key blocks on the lines the change adds |
| `semgrep` | `run-semgrep.sh`, `gate-semgrep.py`, `.semgrep/` | Semgrep OSS, `--metrics=off`, packs `p/rust` and `p/secrets` plus our rules, changed files only; ERROR blocks, lower severities are advisory |
| `deps` | `deny.toml`, `docs/tdp/osv-scanner.toml` | `cargo deny check advisories licenses bans sources` and OSV-Scanner on `Cargo.lock`; fail closed if a database cannot be fetched |
| `changed-lines` | `changed-line-coverage.py`, `coverage-floors.py`, `docs/tdp/coverage-exclude.txt`, `docs/tdp/coverage-floors.json` | 85% of changed Rust lines under `src/` and `macros/` covered; total-coverage floor with a ratchet |
| `lint-extra` | `quality.yml` | shellcheck over `scripts/tdp/*.sh` (warning and above), hadolint over `docker/Dockerfile.debian` with upstream's `.hadolint.yaml` |
| SBOM | `image.yml`, `sbom.sh` | CycloneDX SBOM of the built image via syft; fails on zero components; kept as `sbom.cdx.json`, published nowhere |
| `quality-ok` | `quality.yml` | needs every job above; fails unless each one is `success` (a dependabot skip is allowed). Branch protection is off today. If it is turned on, require both `quality-ok` and `quality-ok (sandbox)` (and both `ci-ok` checks): a skipped job counts as passed, and each PR runs only one of the two |

Third-party actions: only `actions/checkout`, pinned by SHA. Everything else runs from pinned downloads
(`scripts/tdp/quality/install-tool.sh` holds each version and SHA-256) or pinned installs (`semgrep==1.188.0`,
`cargo-deny 0.22.3`, `cargo-llvm-cov 0.9.3`). A sync branch (`sync/<tag>`) skips the scans, as it does for protected paths.

## Run the self-tests locally

They need only bash, python3 and (for the secret one) gitleaks. No cargo, no docker.

```sh
scripts/tdp/quality/selftest-secrets.sh                       # red on a fake token, green on clean input
python3 -I scripts/tdp/quality/scan-committed-pii.py --self-test
python3 -I scripts/tdp/quality/gate-semgrep.py --self-test
python3 -I scripts/tdp/quality/changed-line-coverage.py --self-test
python3 -I scripts/tdp/quality/coverage-floors.py --self-test
```

CI runs each of them before the gate it guards.

## Floors rule

`docs/tdp/coverage-floors.json` holds the total line-coverage floor. A floor is `floor(measured) - 2` and **only
rises**. It starts `null`: the first measured run prints the number to record (report-only). Record it with
`python3 scripts/tdp/quality/coverage-floors.py --write lcov.info` on the branch of the next real change, never in a
PR of its own. The script never lowers a floor. Lowering one needs Derek's explicit yes and a hand edit.
Changed-line coverage ignores the floor: 85% of the lines a change touches, whatever the total is.
Line coverage only: the lcov that `cargo llvm-cov` writes here has no branch data (the standard allows this where a
tool gives none). Test code (`tests/`, `*_test.rs`, `#[cfg(test)]` modules) is excluded; so are the globs in
`docs/tdp/coverage-exclude.txt` (each needs a reason).
The `macros/` crate is a proc-macro crate: it runs at compile time and `cargo llvm-cov` does not measure it, so a
change there fails closed ("absent from the lcov file") until it is listed in the exclude file with that reason.

## Allowlists

- `deny.toml` `advisories.ignore` and `docs/tdp/osv-scanner.toml` `IgnoredVulns`: a reason **and** an expiry, at most 90 days out.
- `docs/tdp/pii-scan-allowlist.json`: known-fake values only, with a reason.

## Not built yet

- **Weekly mutation run, Saturday 03:17 UTC** (this repo's slot). No workflow exists. Todo by **2027-01-31**:
  cargo-mutants on our own modules, with changed-line mutation on PRs, once we own any Rust code. Today we carry none.
- Weekly full Semgrep scan, CodeQL (by 2027-03-31), a `/security-review` record per new feature (a PR-body habit, not CI).
- Types, lint caps and format: `ci.yml` already runs `cargo fmt --check` and clippy with `-Dwarnings`.

## Milestones (standard section 9)

| Date | Required |
| --- | --- |
| Day one (first deploy-intent change after 2026-12-05) | zero-test guards, `quality-ok`, floors with ratchet, changed-line coverage, secret scan, PII scan, Semgrep, dependency audit, format, Dependabot guard, security review of every new feature |
| 2027-01-31 | mutation tiers and the weekly run on our modules |
| 2027-03-31 | SBOM on every release (the image build produces one now), CodeQL, high-risk files at 90 / 85 |
| 2027-04-30 | every coverage metric at 85, or a dated milestone list in the floors file |

## Honest current state

- We carry no Rust patches (`patches.md`), so changed-line coverage **passes vacuously** and says "nothing to measure". It
  becomes a real gate the first time a change touches `src/`.
- No floor is recorded yet. The first run on `main` (or a manual run) measures the whole crate, upstream code included,
  and prints the value to record.
- Not verified on a runner yet: this workflow was written without running cargo, semgrep, docker or the registry-backed
  gates locally. The first CI run is its first real test; expect to tune `deny.toml` licences.
- Tool pins are checked against checksums the projects publish, not against their signatures. pip's dependencies for
  Semgrep are not hash-pinned.
