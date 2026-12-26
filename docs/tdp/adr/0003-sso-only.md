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

The server runs with `SSO_ENABLED=true` and `SSO_ONLY=true`.

| Way in | With `SSO_ONLY` | Where |
| --- | --- | --- |
| Password or passkey sign-in, every client | refused | upstream, `login` in `src/api/identity.rs` |
| Renewing a session that began that way | refused | upstream, `refresh_tokens` in `src/auth.rs` |
| Personal API key | refused | ours, `src/tdp_sso_only.rs` and one arm in `login` |
| Organization API key | allowed | not a person's sign-in; it only reaches the member import route (below) |

The master password still unlocks the vault.

## The organization API key

- Only an owner of that organization can read or rotate it, after giving their master password or a one-time code.
- It cannot read items. Through the import route it can add and remove members, restore revoked ones and, where groups
  are on, change who is in a group. It cannot touch owners.
- A banned owner who copied it can still do that until another owner rotates it. A token already made from the old key
  works until it ends, at most 1 hour later. So rotating it is part of offboarding an owner
  ([admin guide](../admin-guide.md#when-someone-leaves)).

## Consequences

- If Claviger is down nobody can sign in or renew. An outage does not sign people out.
- After a ban, a token already issued works until it ends: its lifetime plus 30 seconds.
- Tokens issued by password or API key before the switch last up to 2 hours. Deauthorize sessions to end them at once.
- An account that has a vault but no Claviger link cannot sign in while `SSO_SIGNUPS_MATCH_EMAIL=false`. Check for
  such accounts before the switch.
- The server cannot reach a copy on an offline device. Change the shared passwords that person could see.
- `SSO_ONLY` can also be changed on the vault's admin page. Turning it off there reopens every door above.
- Staging keeps `SSO_ONLY` off: the store reviewers' account signs in with a password.

## Not decided here

Claviger telling the vault about each ban and unban, which would also end issued tokens. It is a later step.
