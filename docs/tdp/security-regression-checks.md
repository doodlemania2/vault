# Security regression checks

Checks for fixed security findings that have no Rust test, because registration needs a database and the repo has no
integration harness for it (the unit tests in `src/api/core/accounts.rs` only parse request bodies). Upstream's fix
`edcbb6a2` shipped without a test.

## H1: registration must be refused for an email that has an SSO link

Code under test: `register` in `src/api/core/accounts.rs`. It looks the user up with `SsoUser::find_by_mail` and
returns "Registration not allowed or user already exists" when the user has a master password or an SSO link
(`sso_user.is_some()`), also for an SSO-created user whose hash is still empty.

Source guard (runs anywhere, also in CI): this must print one line.

```sh
grep -n 'sso_user.is_some()' src/api/core/accounts.rs | grep -c 'password_hash.is_empty()'
```

Manual check on a staging server with `SSO_ENABLED=true`, `SSO_ONLY=false`:

1. Sign in once through SSO as a new user and close the tab before choosing a master password. The server now holds
   a user with an empty password hash and an SSO link.
2. Request a registration token for that email (`POST /identity/accounts/register/send-verification-email`) and post
   `/identity/accounts/register/finish` with your own master password and keys.
3. Expected: HTTP 400 "Registration not allowed or user already exists". Logging in with the chosen password fails.
   Before the fix the registration succeeded and the attacker owned the account.

Playwright option: `playwright/tests/sso_login.spec.ts` already drives an SSO sign-in; a case that abandons the
master-password step and then registers the same address through the API belongs there. Not written (no stack to run
it against here).

## SSO_ONLY: no personal way in that skips Claviger

Code under test: the two refusing arms in `login` (`src/api/identity.rs`), `refresh_tokens` (`src/auth.rs`), the
`SSO_AUTH_ONLY_NOT_SESSION` check in `src/config.rs` and `src/tdp_sso_only.rs` ([ADR 0003](adr/0003-sso-only.md)). The
unit tests do not cover the arm in `login`. The `changed-lines` job runs this check on every change to Rust code; run it
by hand while working on those files:

```sh
m4-run cargo build --features sqlite
node scripts/tdp/sso-only-check.mjs <target folder>/debug/vaultwarden   # must end with "all passed"
```
