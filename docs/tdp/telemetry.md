# Telemetry and alerts

The server sends one span per HTTP request over OTLP (HTTP/protobuf) when `OTEL_EXPORTER_OTLP_ENDPOINT` is set. Without it nothing starts.
Code: `src/tdp_otel.rs` (a Rocket fairing, attached from `main.rs`). A span carries the method, the matched route template, the status and the
duration. It never carries the real path, query, headers or bodies, so no item IDs or tokens leave the server.

Configuration is the standard OTEL variables: `OTEL_EXPORTER_OTLP_ENDPOINT` (`https://otlp.thedoodleproject.net`), `OTEL_EXPORTER_OTLP_HEADERS`
(`Authorization=Bearer <key>`, from the `vault-otlp` Secret), `OTEL_SERVICE_NAME=vault`, `OTEL_RESOURCE_ATTRIBUTES=deployment.environment=staging|production`.
Every span and metric carries `service.version` (`VW_VERSION`, set by `image.yml` as `<upstream release>-<commit>`).

Two metrics, every 60 s. The names are the fleet's contract, so do not rename them:

- `vault.sync.p95_seconds` (gauge, seconds): the 95th percentile of the time to answer a sync over the last 5 minutes
  (answers with HTTP 200, per running copy, at most the last 4096). Nobody synced means nothing is reported.
- `vault.signins` (counter, `result` = `ok` or `error`): finished sign-ins by password, passkey or single sign-on. Never who, from where
  or why. A prompt for the second step is not counted, nor are token refreshes, Send links and API keys. It needs two small edits in
  `src/api/identity.rs`, a protected path; Derek agreed on 2026-12-23.
  `error` includes mistyped passwords, unknown names and bots, so watch for `ok` stopping, not for a high share of errors.
  Not counted: requests refused before a sign-in starts (blank fields, a password when only single sign-on is allowed) and
  failures at the sign-on provider. The server runs as one copy; a second would need its own `service.instance.id`.

Logs are not sent.

Alert rules live in `scripts/signoz/rules/` and go to SigNoz with `node scripts/signoz/apply.mjs --env staging --apply`
(`SIGNOZ_URL`, `SIGNOZ_API_KEY` from the environment; dry run by default). All three use the `ntfy-vault` channel on staging and `ntfy-vault-prod` in production:
`vault-error-rate` (more than 5 server errors in 10 minutes), `vault-latency-p95` (above 1 s for 10 minutes), `vault-no-requests`
(no spans for 15 minutes; Gatus probes `/alive` every minute). A backup heartbeat waits until backups run in the cluster.
