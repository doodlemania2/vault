//! TDPVault telemetry: request spans over OTLP/HTTP protobuf.
//!
//! Inert unless OTEL_EXPORTER_OTLP_ENDPOINT is set. Endpoint, headers, protocol,
//! OTEL_SERVICE_NAME and OTEL_RESOURCE_ATTRIBUTES are read from the standard OTEL_* env vars
//! by the exporter and the SDK. Spans carry the method, the matched route template (never the
//! real path, so no IDs or tokens) and the status. Nothing from bodies, headers or queries.
use std::time::{Instant, SystemTime};

use opentelemetry::{
    KeyValue,
    trace::{Span, SpanKind, Status, Tracer, TracerProvider as _},
};
use opentelemetry_otlp::{Protocol, SpanExporter, WithExportConfig};
use opentelemetry_sdk::{Resource, trace::SdkTracer, trace::SdkTracerProvider};
use rocket::{
    Data, Request, Response,
    fairing::{Fairing, Info, Kind},
};

pub struct Telemetry {
    tracer: SdkTracer,
    _provider: SdkTracerProvider,
}

struct Started(Instant, SystemTime);

/// Returns a fairing when telemetry is configured, otherwise None.
pub fn init() -> Option<Telemetry> {
    let endpoint = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok().filter(|v| !v.trim().is_empty())?;
    let exporter = match SpanExporter::builder().with_http().with_protocol(Protocol::HttpBinary).build() {
        Ok(e) => e,
        Err(e) => {
            warn!("OTLP exporter disabled: {e}");
            return None;
        }
    };
    let service = std::env::var("OTEL_SERVICE_NAME").unwrap_or_else(|_| "vault".to_owned());
    let provider = SdkTracerProvider::builder()
        .with_batch_exporter(exporter)
        .with_resource(Resource::builder().with_service_name(service).build())
        .build();
    let tracer = provider.tracer("tdpvault");
    info!("OTLP tracing enabled, endpoint host {}", endpoint.split('/').nth(2).unwrap_or("?"));
    Some(Telemetry {
        tracer,
        _provider: provider,
    })
}

#[rocket::async_trait]
impl Fairing for Telemetry {
    fn info(&self) -> Info {
        Info {
            name: "TDP telemetry",
            kind: Kind::Request | Kind::Response,
        }
    }

    async fn on_request(&self, request: &mut Request<'_>, _data: &mut Data<'_>) {
        request.local_cache(|| Started(Instant::now(), SystemTime::now()));
    }

    async fn on_response<'r>(&self, request: &'r Request<'_>, response: &mut Response<'r>) {
        let started = request.local_cache(|| Started(Instant::now(), SystemTime::now()));
        let route = request.route().map_or_else(|| "unmatched".to_owned(), |r| r.uri.to_string());
        let method = request.method().as_str();
        let status = response.status().code;
        let mut span = self
            .tracer
            .span_builder(format!("{method} {route}"))
            .with_kind(SpanKind::Server)
            .with_start_time(started.1)
            .with_attributes(vec![
                KeyValue::new("http.request.method", method.to_owned()),
                KeyValue::new("http.route", route),
                KeyValue::new("http.response.status_code", i64::from(status)),
                KeyValue::new("duration_ms", i64::try_from(started.0.elapsed().as_millis()).unwrap_or(i64::MAX)),
            ])
            .start(&self.tracer);
        if status >= 500 {
            span.set_status(Status::error(format!("HTTP {status}")));
        }
        span.end();
    }
}
