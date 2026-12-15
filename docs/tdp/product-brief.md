# Vault: product brief

The hosted password vault in the family safety plan. A fork of Vaultwarden (the server) and its web vault, plus a
browser extension of our own.

The charter source is [charter/product-ideas-excerpt.md](charter/product-ideas-excerpt.md), copied from Derek's
Product Ideas doc. This page records the decisions made since, and wins where the two differ. The build order is
the open `epic` issues on Forgejo; the overview is issue #89.

## Decisions (Derek, 2026-12-04)

| Question | Decision |
| --- | --- |
| What it is | A **free, open-source hosted password manager** from The Doodle Project, offered to anyone. Family safety users get a convenient sign-in; it is not bundled with, or dependent on, family safety |
| What it is not | Not a home for the fleet's own secrets. OpenBao stays as it is, and no existing Vaultwarden instance moves onto the fork |
| Price | **Completely free**, a loss leader. No plans, no billing, no lapse behaviour (#34, #73) |
| Server | Soft fork of dani-garcia/vaultwarden on **Postgres (CNPG)**, merged from upstream by merge commit, never rebased. [adr/0001](adr/0001-stack-and-fork-method.md) |
| Hosting | **One shared server** at `app.tdpvault.app` (staging: `pw-staging.thedoodleproject.com`), families as Organizations. [adr/0002](adr/0002-one-shared-server.md) |
| Clients | **Fork of `bitwarden/clients`** (GPL-3.0 parts only; `/bitwarden_license/` excluded) for the web vault and the browser extension, in a separate repo, fully rebranded, GPL-3.0. [legal/0001-client-reuse.md](legal/0001-client-reuse.md) |
| iOS | No native app at launch (App Store versus GPL). The web app (PWA) instead; later a from-scratch iOS AutoFill provider |
| Sign-in | With the family safety account through **Claviger (OpenID Connect)**, using Vaultwarden's SSO. K3s creates the OIDC client at deploy. The master password (or passkey/PIN) still unlocks the vault |
| Launch | **Server, extensions, web app and the product website ship together**, and launch waits for the extension store approvals |
| Source | Everything is open source: developed on Forgejo, published as a read-only GitHub mirror |
| Audit | Outreach drafted: Cure53 and Radically Open Security, and OSTIF. [research/audit-outreach.md](research/audit-outreach.md) |
| Security releases | Upstream security releases merged and deployed within 24 hours; Derek told afterwards. Everything else waits for his pick |

Earlier the same day the plan said "our own implementation, not a fork" for the extension, and tenants were families on
a paid plan with billing shared with family safety. The table above replaces both.

## Decisions (Derek, 2026-12-03)

| Question | Decision |
| --- | --- |
| Slug | `vault` (repo, Paperclip project, herdr session, ntfy topic, `service.name`) |
| Property | Its own property, a fork |
| Domain and brand | None of its own. The vault takes its name, look and hostname from the family safety brand once that exists; a working name until then |
| Visibility | Private on Forgejo now; source published when it first serves anyone (the server is AGPL-3.0). Keep CI portable to GitHub-hosted runners |

## Rules that follow

- Never change the server's crypto or the client protocol.
- Nothing is taken from a Bitwarden store build or from `bitwarden_license`, ever. A CI guard fails on its header.
- No "Bitwarden" in our name, logo or product strings. Credit Vaultwarden and Bitwarden as upstream.
- Upstream security releases are adopted within 24 hours.
- Everything we publish stays AGPL (server) or GPL-3.0 (clients).

## Not decided yet

Each has an issue; the overview (#89) lists them.

- The vault's name within the family safety brand, and the product website's address (#36, #71).
- Children's accounts (#45): whether a child has a vault, and from what age.
- Phone and desktop clients beyond the web app: order and shape in #82.
- The lawyer's review of the decisions above (#66).
