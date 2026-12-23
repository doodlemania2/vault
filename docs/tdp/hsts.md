# HSTS (audit H2)

Code: `src/tdp_hsts.rs`, a small Rocket fairing attached from `src/main.rs` next to the telemetry fairing. It adds
`Strict-Transport-Security: max-age=31536000; includeSubDomains` to a response when:

- the request carries `X-Forwarded-Proto: https` (the first entry wins when a chain of proxies is listed), or
- the environment variable `TDP_HSTS` is `true` or `1`.

WebSocket upgrade responses get no header, matching `AppHeaders` in `src/util.rs`.

Deployment values: set `TDP_HSTS=true` in every TDPVault deployment (staging and production). Browsers ignore the
header on plain http, so forcing it is safe and covers a proxy that does not forward the scheme. The deploy values
live in K3s (`services/vault-staging`); TODO for K3s: add `TDP_HSTS=true` there.

This does not replace the edge fix. "Always Use HTTPS" and zone HSTS in Cloudflare for `thedoodleproject.com` and
`tdpvault.app`, plus preload for `tdpvault.app`, are still K3s work: HSTS only protects a browser after its first
https visit, and the first plain-http request still reaches the origin.

Tests: unit tests of the decision function in `src/tdp_hsts.rs` (no network). They run on m4 (see sync-runbook.md) and in CI.
