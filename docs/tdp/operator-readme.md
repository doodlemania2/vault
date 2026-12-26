# TDPVault operator README

For the person who runs the server. TDPVault is The Doodle Project's branded fork of Vaultwarden (Rust server). This
page says what runs where, what we configure, how an image gets from a commit to staging, and where to look when
something is wrong. It states only what the repo shows; everything else is marked `TODO(K3s)` or `TODO(Derek)`.
K3s (the fleet coordinator session) owns the cluster, the edge, DNS, runners, OpenBao, SigNoz and ntfy; ask it for those.

Start with [product-brief.md](product-brief.md) for what the product is and what is decided.

## What runs where

| Piece | Repo | Where |
| --- | --- | --- |
| Server (Rust, Postgres) | this repo, `doodlemania2/vault` on Forgejo | image `git.cluster.thedoodleproject.net/fleet/vault` |
| Web vault | `vault-clients` (fork of `bitwarden/clients`, GPL-3.0 parts) | image `git.cluster.thedoodleproject.net/fleet/vault-web`, copied into the server image at build time |
| Browser extension | `vault-clients` | store listing draft: [extension-listing.md](extension-listing.md) |
| Marketing site | `vault-site` | `https://tdpvault.app` |
| Production app | | `https://app.tdpvault.app` (not yet live; TODO(K3s): date) |
| Staging app | | `https://pw-staging.thedoodleproject.com` |
| Database | Postgres on the fleet's CNPG ([adr/0001](adr/0001-stack-and-fork-method.md)) | TODO(K3s): cluster and database name |
| `/data` volume | | attachments, Send files, icon cache and `rsa_key.pem` (the key that signs sessions); a persistent volume. TODO(K3s): size and storage class |
| Deploy values | K3s repo, `services/vault-staging` | not in this repo |

One shared server for every user, families as Organizations ([adr/0002](adr/0002-one-shared-server.md)). Sign-up is meant
to be open and the service is free.

## What we change from upstream

Two Rust patches ([patches.md](patches.md)): OTLP request spans ([telemetry.md](telemetry.md)) and an HSTS fairing
([hsts.md](hsts.md)). Everything else is added files: CI gates ([quality.md](quality.md)), alert rules
(`scripts/signoz/`), docs. Paths we do not change outside an upstream sync: `protected-paths.txt`. Never change the
server's crypto or the client protocol.

## Configuration

The server reads upstream's environment variables; the full list with comments is `.env.template`. Variables below are the
ones this product depends on. "Deployed value" is what K3s sets and is not in this repo.

| Variable | What it does | Upstream default | Deployed value |
| --- | --- | --- | --- |
| `DOMAIN` | the public URL; mail links and WebAuthn use it | none (set it) | staging `https://pw-staging.thedoodleproject.com`; production `https://app.tdpvault.app` (TODO(K3s): confirm) |
| `DATABASE_URL` | Postgres connection (secret) | SQLite | TODO(K3s) |
| `ADMIN_TOKEN` | enables `/admin`; an Argon2 PHC string (secret) | unset: admin panel off | TODO(K3s) |
| `SIGNUPS_ALLOWED` | whether anyone can register | `true` | TODO(K3s) |
| `SIGNUPS_VERIFY` | registration requires a verified email | `false` | TODO(K3s) |
| `SMTP_HOST`, `SMTP_FROM`, `SMTP_FROM_NAME`, `SMTP_USERNAME`, `SMTP_PASSWORD`, `SMTP_SECURITY` | outgoing mail | unset: no mail | TODO(K3s): staging mail catcher or relay; production provider |
| `INVITATIONS_ALLOWED` | org admins can invite even when sign-up is closed | `true` | TODO(K3s) |
| `SSO_ENABLED`, `SSO_ONLY` | sign-in through OpenID Connect (Claviger); `SSO_ONLY` refuses password, passkey and personal API key sign-in ([ADR 0003](adr/0003-sso-only.md)) | `false`, `false` | TODO(K3s) |
| `SSO_AUTH_ONLY_NOT_SESSION` | must stay `false`: when on, SSO sessions renew without asking Claviger, so a ban there does not end them; the server refuses to start with it and `SSO_ONLY` both on | `false` | leave unset |
| `SSO_AUTHORITY`, `SSO_CLIENT_ID`, `SSO_CLIENT_SECRET` | the OIDC provider and the client K3s creates at deploy (the secret is a secret) | unset | TODO(K3s) |
| `SSO_SIGNUPS_ALLOWED`, `SSO_SIGNUPS_MATCH_EMAIL`, `SSO_ALLOW_UNKNOWN_EMAIL_VERIFICATION` | whether SSO creates accounts and links them to an existing account by email | `true`, `true`, `false` | TODO(Derek): decide `SSO_SIGNUPS_MATCH_EMAIL` (audit M10) |
| `TDP_HSTS` | force `Strict-Transport-Security` even when no `X-Forwarded-Proto: https` arrives | unset | `true` wanted in every deployment; TODO(K3s): add it ([hsts.md](hsts.md)) |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | turns request spans on; unset means nothing starts | unset | `https://otlp.thedoodleproject.net` ([telemetry.md](telemetry.md)) |
| `OTEL_EXPORTER_OTLP_HEADERS` | `Authorization=Bearer <key>` (secret, from the `vault-otlp` Secret) | unset | set by K3s |
| `OTEL_EXPORTER_OTLP_PROTOCOL` | OTLP transport | | `http/protobuf` |
| `OTEL_SERVICE_NAME` | service name in SigNoz | | `vault` |
| `OTEL_RESOURCE_ATTRIBUTES` | `deployment.environment=staging` or `production` | | set by K3s |
| `USER_ATTACHMENT_LIMIT`, `ORG_ATTACHMENT_LIMIT`, `USER_SEND_LIMIT` | storage caps per user and org | none | TODO(K3s): set all three (audit M5) |
| `IP_HEADER`, `IP_HEADER_TRUSTED_PROXIES` | where the client IP comes from, and which proxies to trust | `X-Real-IP`, `local` | staging sets `CF-Connecting-IP` (K3s `services/vault-staging`); confirm for production (audit M8) |

Settings changed in the admin panel are written to `/data/config.json` and override the environment. Prefer environment
values for everything above so the deploy repo stays the source of truth.

### Launch gate: open sign-up

**Do not open sign-up on production until mail works** (2026-12-13 audit, M10). Before production `SIGNUPS_ALLOWED=true`:

1. SMTP is configured and a test mail arrives (`SMTP_*`, `DOMAIN` correct).
2. `SIGNUPS_VERIFY=true`.
3. `SSO_SIGNUPS_MATCH_EMAIL` is decided and set on purpose (TODO(Derek)).
4. Attachment and Send limits are set (above).
5. `SIGNUPS_DOMAINS_WHITELIST` is empty, or you mean it to open sign-up. When non-empty it overrides
   `SIGNUPS_ALLOWED=false` and opens sign-up for those domains; without `SIGNUPS_VERIFY` the address is unproven.

Until then, keep `SIGNUPS_ALLOWED=false` and add people by invitation ([admin-guide.md](admin-guide.md)).

## Health checks

| Check | How |
| --- | --- |
| Liveness | `GET /alive` returns 200. The CI smoke test waits for it, and the outside watcher (Gatus) probes it every minute |
| Config | `GET /api/config` returns JSON that contains `"server"` (also in the CI smoke test) |
| Container | the image's `HEALTHCHECK` runs `/healthcheck.sh` every 60 s |
| Telemetry | an alert fires if no request spans arrive for 15 minutes (`vault-no-requests`) |

## Backups and restore

Facts from the repo: ADR 0002 says K3s provides backups including the attachments volume, and that restoring or deleting
one family is a data operation. Where and how backups are stored is K3s's to document; this repo does not prove it.

A restore needs **both** the database and `/data` from the same point in time: the database holds users, password
hashes, 2FA secrets and encrypted vault items; `/data` holds `rsa_key.pem` (signs user and admin sessions), attachments
and Send files. If `rsa_key.pem` is lost, every session is invalid and users sign in again.

TODO(K3s): schedule, retention, encryption, and the tested restore procedure (audit D2). TODO(K3s): the backup heartbeat
alert ([telemetry.md](telemetry.md) says it waits until backups run in the cluster). No restore drill has been recorded.

## How an image gets to staging

1. **Web vault.** A push to `vault-clients` builds the web vault image (`fleet/vault-web`). Note its **digest**.
2. **Repo variable.** Set the `WEB_VAULT_IMAGE` repo variable on this repo to that image reference, by digest.
   (TODO(K3s): who sets it and whether it is automated.) A manual run of the `image` workflow can override it with the
   `web_vault_image` input. If neither is set, the build uses upstream's web vault, which is not branded.
3. **Server image.** A push to `main` runs `.forgejo/workflows/image.yml`: it builds on Postgres with our web vault swapped
   in (the Dockerfile is untouched, so upstream syncs stay clean), smoke-tests `/alive` and `/api/config` against a real
   Postgres, makes an SBOM, then pushes `fleet/vault:sha-<commit>-r<run>` and `fleet/vault:main`. Pull requests build and
   test but never push and never get the registry write token ([ci-secrets.md](ci-secrets.md)).
4. **Deploy by digest.** The tag `sha-...` is unique and never rewritten, because rewriting a tag deletes the old
   manifest, which is the rollback target. The job prints the digest; deploy that, not `:main`.
5. **K3s rolls staging** (`services/vault-staging` in the K3s repo). TODO(K3s): the exact steps, and the production path
   (audit D3: only staging is documented).
6. **Check staging**: `/alive`, sign in, sync, open an attachment, SSO sign-in, and spans arriving in SigNoz. Then
   production. Postgres migrations from upstream run on a copy first.

A failed image build on `main` posts to ntfy topic `vault` (needs the `NTFY_URL` secret).

## Rollback

Redeploy the previous image **digest** (any earlier `sha-...` tag still exists because tags are never rewritten).
Database migrations only move forward, so a rollback across a migration needs the database restored too, from the same
point as `/data`. After an upstream sync, that is the case to plan for. TODO(K3s): the tested rollback procedure.

## Where secrets live (names only)

Values never go in this repo. Names the repo uses:

| Name | What | Where |
| --- | --- | --- |
| `FLEET_REGISTRY_USERNAME`, `FLEET_REGISTRY_TOKEN` | registry write, `push` to `main` and dispatch only | repo secrets on Forgejo |
| `FLEET_REGISTRY_READ_USERNAME`, `FLEET_REGISTRY_READ_TOKEN` | registry read, pull-request builds | repo secrets; TODO(K3s): created? ([ci-secrets.md](ci-secrets.md)) |
| `NTFY_URL` | failure notice | repo secret |
| `SIGNOZ_URL`, `SIGNOZ_API_KEY` | applying alert rules (`scripts/signoz/apply.mjs`) | environment of the run |
| `vault-otlp` | the OTLP bearer key | Kubernetes Secret, written by K3s |
| `ADMIN_TOKEN`, `SSO_CLIENT_SECRET`, `SMTP_PASSWORD`, `DATABASE_URL` | server secrets | OpenBao, written by K3s. TODO(K3s): paths |

## Telemetry and alerts

One OTLP span per request, no paths or bodies ([telemetry.md](telemetry.md)). Three alert rules in
`scripts/signoz/rules/` (`vault-error-rate`, `vault-latency-p95`, `vault-no-requests`), channel `ntfy-vault`, applied with
`node scripts/signoz/apply.mjs --env staging --apply`. Production: TODO(K3s) confirm the production environment and
channel exist.

## Security

- Report a vulnerability: TODO(Derek): a security contact and policy for TDPVault. `SECURITY.md` in the repo root is
  upstream's and says Vaultwarden has no hosted service; it is not ours.
- The target for adopting upstream security releases is 24 hours ([fork-runbook.md](fork-runbook.md)).
- Open audit findings and what has been fixed: the 2026-12-13 audit (kept outside the repo) and
  [security-regression-checks.md](security-regression-checks.md).

## Other docs

| Topic | Page |
| --- | --- |
| Upstream sync | [sync-runbook.md](sync-runbook.md), [fork-runbook.md](fork-runbook.md), [security-advisories.md](security-advisories.md) |
| Patches and sync point | [patches.md](patches.md) |
| CI gates | [quality.md](quality.md), [ci-secrets.md](ci-secrets.md) |
| HSTS and the edge | [hsts.md](hsts.md) |
| Decisions | [product-brief.md](product-brief.md), [adr/](adr/) |
| For users and admins | [user-guide.md](user-guide.md), [admin-guide.md](admin-guide.md) |
