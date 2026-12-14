# ADR 0002: One shared server for every user

- Status: accepted
- Date: 2026-12-04
- Decided by: Derek (issue #16: "One shared server - pw.thedoodleproject.com").

- Update 2026-12-13: the hostname was `pw.thedoodleproject.com` when this was decided (the quote above is the issue title as
  written). Production is now `https://app.tdpvault.app`; staging is `https://pw-staging.thedoodleproject.com`. The
  cookie-scope consequence below was written for the old `thedoodleproject.com` host and no longer applies to production.

## Context

The spike asked for a choice between (a) one shared server where each family is an Organization, (b) a server and
database per family, or (c) tenancy added inside the server.

## Decision

**(a) One shared Vaultwarden instance at `https://app.tdpvault.app`**, families as Organizations within it. Every
client (our extensions, the web app, later the iOS provider) uses that one address.

- No server patch is needed for tenancy, which keeps the fork rebase-friendly. Option (c) is ruled out for that reason.
  Option (b) is not needed.
- Separation between families is what upstream gives: client-side encryption, per-account authorization and
  organization membership. One database, one admin page and one backup are shared. Restoring or deleting one family is
  therefore a data operation, not a deployment operation; the runbook for that is part of E7 (#59).
- Sign-up is open to anyone and the service is free (#34, #73). There is no plan, entitlement or provisioning step.
  Sign-in with a family safety account is offered through Claviger (#45); it is a convenience, not a requirement.
- **K3s provides**: Postgres on the CNPG (its own database and role, or a dedicated cluster; K3s chooses at deploy), the
  hostname, TLS, backups including the attachments volume, and monitoring.

## Consequences

- `pw.` sits under `thedoodleproject.com`, so it shares that zone's cookie and security scope. If the product later gets
  its own domain, plan a redirect. Cookie scoping and CSP get a review in E6.
- A free, open service needs rate limits and abuse controls from day one (#61). With no billing there is no plan limit
  to lean on.
- One shared admin page and database raise the stakes of the cross-family suite (#58) and of what operators can do (#57).
- Push uses one push-relay installation, registered by Derek (#17, #18).

## Not decided here

Hosting of the family safety plan (its own ADR in `doodlemania2/familysafe`). The vault no longer follows it: K3s hosts
the vault on its own infrastructure, so the `adr/0003` placeholder in the brief is dropped.
