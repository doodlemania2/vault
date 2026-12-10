# Telemetry and alerts

The server sends one span per HTTP request over OTLP (HTTP/protobuf) when `OTEL_EXPORTER_OTLP_ENDPOINT` is set. Without it nothing starts.
Code: `src/tdp_otel.rs` (a Rocket fairing, attached from `main.rs`). A span carries the method, the matched route template, the status and the
duration. It never carries the real path, query, headers or bodies, so no item IDs or tokens leave the server.

Configuration is the standard OTEL variables: `OTEL_EXPORTER_OTLP_ENDPOINT` (`https://otlp.thedoodleproject.net`), `OTEL_EXPORTER_OTLP_HEADERS`
(`Authorization=Bearer <key>`, from the `vault-otlp` Secret), `OTEL_SERVICE_NAME=vault`, `OTEL_RESOURCE_ATTRIBUTES=deployment.environment=staging|production`.
Not yet: metrics and logs (the relay takes them, the server does not send them; file a card when needed).

Alert rules live in `scripts/signoz/rules/` and go to SigNoz with `node scripts/signoz/apply.mjs --env staging --apply`
(`SIGNOZ_URL`, `SIGNOZ_API_KEY` from the environment; dry run by default). All three use the `ntfy-vault` channel:
`vault-error-rate` (more than 5 server errors in 10 minutes), `vault-latency-p95` (above 1 s for 10 minutes), `vault-no-requests`
(no spans for 15 minutes; Gatus probes `/alive` every minute). A backup heartbeat waits until backups run in the cluster.
