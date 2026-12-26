# TDPVault admin guide

For the person who looks after a TDPVault server: inviting people, single sign-on, closing sign-up, mail, backups and
updates. The technical side (images, config, alerts) is in [operator-readme.md](operator-readme.md). The admin panel is
upstream's; its screens may use slightly different words than this page.

Anything marked TODO(K3s) is set in the deploy repo, not here.

## Reach the admin panel

The panel is at `/admin` on the server address (staging: `https://pw-staging.thedoodleproject.com/admin`). It exists
only when `ADMIN_TOKEN` is set. TODO(K3s): who is allowed to reach `/admin`. Then enter the admin token.

Keep the token secret and store it in OpenBao, never in chat or in git. TODO(K3s): the rotation procedure.

**Settings are overridden by the panel.** Saving settings in the panel writes `/data/config.json`, which wins over the
environment. For anything the deploy repo sets (domain, SSO, sign-up, mail, limits), change the deploy repo, not the
panel, or the two will drift.

## Invite users

Two ways:

- **Admin panel, Users, Invite user**: enter an email address. The person gets an email (so mail must work) and can
  create an account with that address even when open sign-up is off.
- **An organization admin** invites members to an organization from the web vault. This works while sign-up is closed
  as long as `INVITATIONS_ALLOWED` is true (the default).

You can resend an invitation from the Users list. In the same list you can **disable** or **enable** a user, **deauthorize
sessions**, **remove two-step login** (for someone locked out; confirm who they are first), and **delete** a user.
Deleting removes their vault; it cannot be undone except from a backup.

We cannot recover a lost master password. A user who forgets it starts a new account; their old items stay encrypted
and unreadable.

## When someone leaves

1. Ban them in Claviger. With `SSO_ONLY` on, this closes every personal way in; a token already issued ends about
   5 minutes later (Claviger's token lifetime plus 30 seconds). Where `SSO_ONLY` is off, also **Disable** them in the Users list.
2. Remove them from each organization, or have an owner do it.
3. If they were an **owner** of an organization, another owner rotates its API key: web vault, organization
   **Settings**, **Organization info**, **Rotate API key**. A copied key can still add, remove and restore members
   until then, and a token made from it lasts up to an hour more. After that hour, check the member and group lists and
   the server's Users list for changes nobody made.
4. Change the shared passwords they could see. Nothing reaches a copy on an offline phone or laptop.

## Single sign-on (SSO)

TDPVault uses Vaultwarden's OpenID Connect sign-in with the family safety account provider (Claviger). K3s creates the
OIDC client at deploy. What you should know:

- `SSO_ENABLED=true` turns it on. `SSO_ONLY=true` refuses password, passkey and personal API key sign-in, so everyone
  must come through Claviger. That is the policy for the shared server ([ADR 0003](adr/0003-sso-only.md)).
  Keep `SSO_AUTH_ONLY_NOT_SESSION=false`, or a banned person's session keeps renewing.
- To shut someone out: ban them in Claviger. Where `SSO_ONLY` is off, also use **Disable** in the Users list;
  **Deauthorize sessions** alone lets them sign in again with their password.
- The master password still unlocks the vault, SSO or not. A new SSO user is asked to set one.
- `SSO_SIGNUPS_ALLOWED` controls whether SSO may create new accounts. `SSO_SIGNUPS_MATCH_EMAIL` (default true) links an SSO
  sign-in to an existing account with the same email. Decide it on purpose before open sign-up (audit M10). TODO(Derek).
- The redirect address and scopes for the OIDC client: TODO(K3s). Debugging: `SSO_DEBUG_TOKENS` exists upstream but
  logs tokens; do not leave it on.
- The upstream fix for an SSO account being claimed through registration is in our code since the 2026-12-13 sync
  ([security-regression-checks.md](security-regression-checks.md) has the manual check).

## Disable open sign-up

Set `SIGNUPS_ALLOWED=false` in the deploy repo and redeploy. Existing users keep working. People can still join by
invitation (above) or, if SSO is on and `SSO_SIGNUPS_ALLOWED` is true, by single sign-on; set that to false too if you
want invitation-only.

Before you open sign-up (production launch), mail must work and `SIGNUPS_VERIFY=true` ([operator-readme.md](operator-readme.md#launch-gate-open-sign-up)).
`SIGNUPS_DOMAINS_WHITELIST` is an override: when non-empty it opens sign-up for those domains even with `SIGNUPS_ALLOWED=false`,
and without `SIGNUPS_VERIFY` the address is unproven. Keep it empty until the launch gate is met.

## Email (SMTP)

Without SMTP the server cannot send invitations, email verification, email two-step codes, new-device notices or
the emails that finish some account recovery steps. Set `SMTP_HOST`, `SMTP_FROM`, `SMTP_USERNAME`/`SMTP_PASSWORD` and
`SMTP_SECURITY` (`starttls` by default) in the deploy repo, and make sure `DOMAIN` is right because mail links are built
from it. The admin panel has a "Send test email" button under Settings; use it after every change.

TODO(K3s): the mail provider and sender address for staging and production.

## Backups

Everything needed to restore is two things taken at the same moment: the Postgres database and the `/data` volume
(which holds the key that signs sessions, attachments and Send files). Details and open questions:
[operator-readme.md](operator-readme.md#backups-and-restore).

The panel's own "Backup database" button works only for SQLite; we run Postgres, so it does nothing useful here.
TODO(K3s): backup schedule, retention, who restores, and the restore drill.

## Updates

Updates are image deploys done by K3s: build, staging, check, production ([operator-readme.md](operator-readme.md#how-an-image-gets-to-staging)).
Upstream releases are merged on a `sync/` branch ([sync-runbook.md](sync-runbook.md)); the target for security releases is 24 hours.
After an update, check that you can sign in, sync, open an attachment and, if SSO is on, sign in through it. The panel's
**Diagnostics** page shows the server version and flags problems such as a wrong `DOMAIN` or missing HTTPS; read its warnings.

## Abuse and problems

A shared free service gets abuse. Disable or delete the account in the Users list, and tell Derek. TODO(Derek): abuse
policy and the contact users write to. Rate limits and storage caps are set by environment; see the
operator README.
