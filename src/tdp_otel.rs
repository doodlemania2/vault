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

/// The ignite fairing main.rs attaches: adds the telemetry fairing only when configured.
pub fn ignite() -> rocket::fairing::AdHoc {
    rocket::fairing::AdHoc::on_ignite("TDP telemetry", async |r| match init() {
        Some(t) => r.attach(t),
        None => r,
    })
}

/// Returns a fairing when telemetry is configured, otherwise None.
pub fn init() -> Option<Telemetry> {
    init_with(std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok(), std::env::var("OTEL_SERVICE_NAME").ok())
}

fn init_with(endpoint: Option<String>, service: Option<String>) -> Option<Telemetry> {
    let endpoint = endpoint.filter(|v| !v.trim().is_empty())?;
    let exporter = match SpanExporter::builder().with_http().with_protocol(Protocol::HttpBinary).build() {
        Ok(e) => e,
        Err(e) => {
            warn!("OTLP exporter disabled: {e}");
            return None;
        }
    };
    let service = service.unwrap_or_else(|| "vault".to_owned());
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

#[cfg(test)]
mod tests {
    use super::*;
    use opentelemetry_sdk::trace::InMemorySpanExporter;
    use rocket::{http::Status as HttpStatus, local::blocking::Client};

    #[rocket::get("/item/<id>")]
    fn item(id: u32) -> String {
        id.to_string()
    }

    #[rocket::get("/boom")]
    fn boom() -> HttpStatus {
        HttpStatus::InternalServerError
    }

    fn client(exporter: &InMemorySpanExporter) -> Client {
        let provider = SdkTracerProvider::builder().with_simple_exporter(exporter.clone()).build();
        let telemetry = Telemetry {
            tracer: provider.tracer("test"),
            _provider: provider,
        };
        Client::tracked(rocket::build().mount("/", rocket::routes![item, boom]).attach(telemetry)).unwrap()
    }

    #[test]
    fn not_configured_is_inert() {
        assert!(init_with(None, None).is_none());
        assert!(init_with(Some("   ".to_owned()), None).is_none());
    }

    #[test]
    fn configured_builds_a_fairing() {
        assert!(init_with(Some("http://127.0.0.1:9".to_owned()), Some("vault".to_owned())).is_some());
        assert!(init_with(Some("http://127.0.0.1:9".to_owned()), None).is_some());
    }

    #[test]
    fn ignite_fairing_is_named() {
        assert_eq!(ignite().info().name, "TDP telemetry");
        let client = Client::tracked(rocket::build().mount("/", rocket::routes![item]).attach(ignite())).unwrap();
        assert_eq!(client.get("/item/7").dispatch().status(), HttpStatus::Ok);
    }

    #[test]
    fn span_uses_route_template_not_the_real_path() {
        let exporter = InMemorySpanExporter::default();
        let client = client(&exporter);
        assert_eq!(client.get("/item/4242?secret=x").dispatch().status(), HttpStatus::Ok);
        let spans = exporter.get_finished_spans().unwrap();
        assert_eq!(spans.len(), 1);
        let span = &spans[0];
        assert_eq!(span.name, "GET /item/<id>");
        let dump = format!("{:?}", span.attributes);
        assert!(dump.contains("/item/<id>") && dump.contains("200"));
        assert!(!dump.contains("4242") && !dump.contains("secret"));
        assert!(!matches!(span.status, Status::Error { .. }));
    }

    #[test]
    fn server_errors_mark_the_span_as_error() {
        let exporter = InMemorySpanExporter::default();
        let client = client(&exporter);
        assert_eq!(client.get("/boom").dispatch().status(), HttpStatus::InternalServerError);
        let spans = exporter.get_finished_spans().unwrap();
        assert!(matches!(spans[0].status, Status::Error { .. }));
    }

    #[test]
    fn unmatched_routes_are_named_unmatched() {
        let exporter = InMemorySpanExporter::default();
        let client = client(&exporter);
        assert_eq!(client.get("/nope/123").dispatch().status(), HttpStatus::NotFound);
        let spans = exporter.get_finished_spans().unwrap();
        assert_eq!(spans[0].name, "GET unmatched");
    }
}
