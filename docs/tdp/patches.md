# Patch ledger

One row per change we carry on top of upstream. Status: `upstream-candidate`, `ours-only`, `sent` (with the upstream PR
link) or `merged-upstream`. Method: [adr/0001](adr/0001-stack-and-fork-method.md).

| Patch | Files touched | Why | Tests | Status |
| --- | --- | --- | --- | --- |
| OTLP request spans, sync time and sign-in metrics | `src/tdp_otel.rs` (new), `src/api/identity.rs` (protected: `is_sign_in` and `count_sign_in` in `login`; Derek's yes 2026-12-23), `src/main.rs` (`mod tdp_otel;` and `.attach(tdp_otel::ignite())`), `Cargo.toml` (opentelemetry, opentelemetry_sdk, opentelemetry-otlp, plus the dev-dependency `opentelemetry_sdk` with `testing`), `Cargo.lock` | Request spans, `vault.sync.p95_seconds` and `vault.signins` to SigNoz; inert without `OTEL_EXPORTER_OTLP_ENDPOINT` ([telemetry.md](telemetry.md)) | unit tests in `src/tdp_otel.rs` | ours-only |
| HSTS fairing | `src/tdp_hsts.rs` (new), `src/main.rs` (`mod tdp_hsts;` and `.attach(tdp_hsts::HstsFairing::from_env())`) | Send `Strict-Transport-Security` from the app (audit H2); env `TDP_HSTS=true` forces it, otherwise only behind `X-Forwarded-Proto: https` ([hsts.md](hsts.md)) | unit tests in `src/tdp_hsts.rs` | ours-only |
| Personal API keys refused with `SSO_ONLY` | `src/tdp_sso_only.rs` (new), `src/api/identity.rs` (protected: one arm in `login`; Derek's yes 2026-12-25: "Yes to all", point 2, through K3s), `src/config.rs` (one check in `validate_config`: `SSO_ONLY` with `SSO_AUTH_ONLY_NOT_SESSION` is refused; `delete_user_config` validates first), `src/main.rs` (`mod tdp_sso_only;`) | Upstream refuses password and passkey sign-in but not a personal API key, so someone banned in Claviger could still get in ([ADR 0003](adr/0003-sso-only.md)) | unit tests in `src/tdp_sso_only.rs`; end to end on a real server: `scripts/tdp/sso-only-check.mjs` | upstream-candidate |
| Registering with a password refused with `SSO_ONLY`; clients told about it | `src/api/core/accounts.rs` (first lines of `register`), `src/api/core/mod.rs` (`settings.tdpSsoOnly` in `/api/config`) | An invited person who registered with a password used up the invitation, and Claviger sign-in then refused that account (with `SSO_SIGNUPS_MATCH_EMAIL=false`, as in production). Our clients read the setting and offer single sign-on only ([ADR 0003](adr/0003-sso-only.md)) | `scripts/tdp/sso-only-check.mjs` | first part upstream-candidate, setting ours-only |
| CI trust clause | `.github/workflows/release-dryrun.yml` (one more condition in the job `if`) | Keeps the fleet's CI trust check (TDP-1066) clean; the job only ever runs in upstream's own repository | `tdp-1066-trust-check` | ours-only |

## Sync point

| | |
| --- | --- |
| Upstream | `https://github.com/dani-garcia/vaultwarden.git`, branch `main` |
| Synced to | `d181d2a2` ("Update web vault to v2026.11.2, dependencies and fixes (#8090)"), 2026-12-13 |
| Previous sync point | `e8ad85f7` (release 1.37.5 plus 46 commits, 2026-12-02) |
| Method | merge commit on the `sync/<tag>` branch (`sync/d181d2a2`, merged as PR #100), no conflicts |

Security fixes in this sync: `edcbb6a2` (anonymous registration could claim an SSO account that has no master
password), `4f8e1a12` and `b8b6bdcb` (collection, group and custom-role permission fixes), plus `ed009ca3` (atomic
member, group and collection updates). How to match advisories to this point: [security-advisories.md](security-advisories.md). How to record the next one: [sync-runbook.md](sync-runbook.md).
