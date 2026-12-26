# ADR 0003: Sign-in through Claviger only

- Status: accepted; not live anywhere yet
- Date: 2026-12-25
- Decided by: Derek, 2026-12-25 19:42 CT: "Yes to all", through K3s. What Derek had read:
  - 19:27 CT: "Before the first real person uses it: sign-in only through Claviger. The vault then refuses sign-ins with
    email and master password, and with personal API keys, so blocking someone in Claviger works on every path. If
    Claviger is ever down, nobody new can sign in. ... The master password is still needed to unlock the vault."
  - 19:38 CT: "TDPVault: build sign-in through Claviger only. Nothing goes live yet."
- Changes [ADR 0002](0002-one-shared-server.md): signing in through Claviger is no longer "a convenience, not a
  requirement". The rest of 0002 stands.

## Context

Measured on staging on 2026-12-26 (UTC): banning someone in Claviger ended their SSO session within seconds, but e-mail plus
master password still signed them in (6 of 6 tries), and a client signed in that way kept syncing. Only "Disable user"
in the vault's admin page stopped it.

## Decision

The server runs with `SSO_ENABLED=true` and `SSO_ONLY=true`. `SSO_AUTH_ONLY_NOT_SESSION` must stay `false`, its default:
when it is on, the vault renews SSO sessions itself, without end while the client is in use, and never asks Claviger
again. The server refuses to start with both on, and the admin page refuses to save or delete settings if that would
turn both on.

| Way in | With `SSO_ONLY` | Where |
| --- | --- | --- |
| Password or passkey sign-in, every client | refused | upstream, `login` in `src/api/identity.rs` |
| Renewing a session that began that way | refused | upstream, `refresh_tokens` in `src/auth.rs` |
| Personal API key | refused | ours, `src/tdp_sso_only.rs` and one arm in `login` |
| Organization API key | allowed | not a person's sign-in; it only reaches the member import route (below) |

The master password still unlocks the vault.

## The organization API key

- Only an owner of that organization can read or rotate it, after giving their master password or a one-time code.
- It cannot read items. Through the import route it can add, revoke, restore and remove members and, where groups are on,
  create and rename groups and change who is in them. It cannot revoke, restore or remove an owner.
- Adding an address nobody uses yet also invites it to the server, even with sign-up closed. That person still needs a
  Claviger account with that address, and an owner or admin must confirm them before they can read anything.
- A banned owner who copied it can still do that until another owner rotates it. A token already made from the old key
  works until it ends, at most 1 hour later. So rotating it is part of offboarding an owner
  ([admin guide](../admin-guide.md#when-someone-leaves)).

## Consequences

- If Claviger is down nobody can sign in or renew. An outage does not sign people out.
- After a ban, the next renewal is refused at once, but a token already issued works until it ends: Claviger's token
  lifetime (5 minutes when measured) plus 30 seconds.
- Tokens issued by password or API key before the switch last up to 2 hours. Deauthorize sessions to end them at once.
- An account that has a vault but no Claviger link cannot sign in while `SSO_SIGNUPS_MATCH_EMAIL=false`. With `true` it
  can, but only if Claviger has the same address and has verified it. Check for such accounts before the switch.
- A live-update connection opened before a ban can keep getting change notices (ids and dates, no contents).
- The server cannot reach a copy on an offline device. Change the shared passwords that person could see.
- Registering with a password is refused too. Otherwise an invited person, or anyone who knows the invited address, could
  use up the invitation that way. Claviger sign-in would then refuse that account (`SSO_SIGNUPS_MATCH_EMAIL=false`), or
  link the real person to a vault whose master password someone else chose (`true`).
- An emergency access invitation for a new person still shows "Create account", which now ends in "SSO sign-in is
  required". They sign in through Claviger first, then open the link again.
- `/api/config` tells our clients (`settings.tdpSsoOnly`), so the sign-in page only offers single sign-on.
  `DOMAIN` must be exactly the address people use; otherwise clients ignore the setting and a password fails later.
- Both settings can also be changed on the vault's admin page. Turning `SSO_ONLY` off there reopens every door above;
  clients keep the settings for up to an hour, and an open sign-in page until it is reloaded.
- Staging keeps `SSO_ONLY` off: the store reviewers' account signs in with a password.

## Not decided here

Claviger telling the vault about each ban and unban, which would also end issued tokens. It is a later step.
