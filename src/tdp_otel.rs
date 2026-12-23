//! TDPVault telemetry: request spans, sync time and a sign-in count over OTLP/HTTP protobuf.
//!
//! Inert unless OTEL_EXPORTER_OTLP_ENDPOINT is set. Endpoint, headers, protocol,
//! OTEL_SERVICE_NAME and OTEL_RESOURCE_ATTRIBUTES are read from the standard OTEL_* env vars
//! by the exporter and the SDK. Spans carry the method, the matched route template (never the
//! real path, so no IDs or tokens) and the status. Nothing from bodies, headers or queries.
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime},
};

use opentelemetry::{
    KeyValue,
    metrics::MeterProvider as _,
    trace::{Span, SpanKind, Status, Tracer, TracerProvider as _},
};
use opentelemetry_otlp::{MetricExporter, Protocol, SpanExporter, WithExportConfig};
use opentelemetry_sdk::{
    Resource,
    metrics::{PeriodicReader, SdkMeterProvider},
    trace::{SdkTracer, SdkTracerProvider},
};
use rocket::{
    Data, Request, Response,
    fairing::{Fairing, Info, Kind},
};

pub struct Telemetry {
    tracer: SdkTracer,
    _provider: SdkTracerProvider,
    syncs: SyncTimes,
    _meters: Option<SdkMeterProvider>,
}

const SYNC_WINDOW: Duration = Duration::from_mins(5);
const SYNC_KEEP: usize = 4096;

/// How long recent syncs took. Durations only: nothing about who synced.
#[derive(Clone, Default)]
struct SyncTimes(Arc<Mutex<VecDeque<(Instant, f64)>>>);

impl SyncTimes {
    fn record(&self, now: Instant, seconds: f64) {
        let mut times = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if times.len() == SYNC_KEEP {
            times.pop_front();
        }
        times.push_back((now, seconds));
    }

    /// The 95th percentile (nearest rank) of the last five minutes; None when nobody synced.
    fn p95(&self, now: Instant) -> Option<f64> {
        let mut times = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        times.retain(|(at, _)| now.saturating_duration_since(*at) <= SYNC_WINDOW);
        let mut seconds: Vec<f64> = times.iter().map(|(_, s)| *s).collect();
        drop(times);
        seconds.sort_by(f64::total_cmp);
        let rank = (seconds.len() * 95).div_ceil(100);
        seconds.get(rank.checked_sub(1)?).copied()
    }

    /// Name and unit are the fleet's contract (K3s app-measures). No sync in the window reports nothing, not 0.
    fn report_to(&self, meters: &SdkMeterProvider) {
        let times = self.clone();
        meters
            .meter("tdpvault")
            .f64_observable_gauge("vault.sync.p95_seconds")
            .with_unit("s")
            .with_description("95th percentile of the time to answer a sync, last 5 minutes")
            .with_callback(move |gauge| {
                if let Some(seconds) = times.p95(Instant::now()) {
                    gauge.observe(seconds, &[]);
                }
            })
            .build();
    }
}

static SIGN_INS_OK: AtomicU64 = AtomicU64::new(0);
static SIGN_INS_ERROR: AtomicU64 = AtomicU64::new(0);

/// Answers that only ask for the second step. They are not failed sign-ins.
const SECOND_STEP_PROMPTS: [&str; 2] = ["2FA token not provided", "2FA Remember token not provided or expired"];

/// People signing in. Token refreshes, Send links and API keys are left out.
pub fn is_sign_in(grant_type: &str) -> bool {
    matches!(grant_type, "password" | "webauthn" | "authorization_code")
}

/// Counts a finished sign-in as ok or error. Never who, from where, or why.
pub fn count_sign_in<T>(result: &Result<T, crate::error::Error>) {
    if let Some(counter) = sign_in_counter(result.as_ref().err().map(crate::error::Error::message)) {
        counter.fetch_add(1, Ordering::Relaxed);
    }
}

fn sign_in_counter(error: Option<&str>) -> Option<&'static AtomicU64> {
    match error {
        None => Some(&SIGN_INS_OK),
        Some(message) if SECOND_STEP_PROMPTS.contains(&message) => None,
        Some(_) => Some(&SIGN_INS_ERROR),
    }
}

/// Both results are reported from the start, so "no failures" differs from "not reported".
fn report_sign_ins_to(meters: &SdkMeterProvider) {
    meters
        .meter("tdpvault")
        .u64_observable_counter("vault.signins")
        .with_description("Finished sign-ins")
        .with_callback(|counter| {
            counter.observe(SIGN_INS_OK.load(Ordering::Relaxed), &[KeyValue::new("result", "ok")]);
            counter.observe(SIGN_INS_ERROR.load(Ordering::Relaxed), &[KeyValue::new("result", "error")]);
        })
        .build();
}

/// The host of an endpoint URL for the log. Leaves out any user:password@ part and any query.
fn endpoint_host(endpoint: &str) -> &str {
    endpoint.split(['/', '?', '#']).nth(2).and_then(|authority| authority.rsplit('@').next()).unwrap_or("?")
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
    // Error texts can quote the whole endpoint, credentials included, so they are not logged.
    let Ok(exporter) = SpanExporter::builder().with_http().with_protocol(Protocol::HttpBinary).build() else {
        warn!("OTLP exporter disabled: invalid OTEL_EXPORTER_OTLP_* settings");
        return None;
    };
    let service = service.unwrap_or_else(|| "vault".to_owned());
    let mut resource = Resource::builder().with_service_name(service);
    if let Some(version) = crate::VERSION {
        resource = resource.with_attribute(KeyValue::new("service.version", version));
    }
    let resource = resource.build();
    let provider = SdkTracerProvider::builder().with_batch_exporter(exporter).with_resource(resource.clone()).build();
    let syncs = SyncTimes::default();
    let meters = if let Ok(e) = MetricExporter::builder().with_http().with_protocol(Protocol::HttpBinary).build() {
        let reader = PeriodicReader::builder(e).with_interval(Duration::from_mins(1)).build();
        let meters = SdkMeterProvider::builder().with_reader(reader).with_resource(resource).build();
        syncs.report_to(&meters);
        report_sign_ins_to(&meters);
        Some(meters)
    } else {
        warn!("OTLP metrics disabled: invalid OTEL_EXPORTER_OTLP_* settings");
        None
    };
    let tracer = provider.tracer("tdpvault");
    info!("OTLP tracing enabled, endpoint host {}", endpoint_host(&endpoint));
    Some(Telemetry {
        tracer,
        _provider: provider,
        syncs,
        _meters: meters,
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
        if status == 200 && request.route().is_some_and(|r| r.uri.path().ends_with("/api/sync")) {
            self.syncs.record(Instant::now(), started.0.elapsed().as_secs_f64());
        }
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
    use opentelemetry_sdk::{metrics::InMemoryMetricExporter, trace::InMemorySpanExporter};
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
            syncs: SyncTimes::default(),
            _meters: None,
        };
        Client::tracked(rocket::build().mount("/", rocket::routes![item, boom]).attach(telemetry)).unwrap()
    }

    #[rocket::get("/sync?<fail>")]
    fn sync(fail: Option<bool>) -> HttpStatus {
        if fail == Some(true) {
            HttpStatus::Unauthorized
        } else {
            HttpStatus::Ok
        }
    }

    #[test]
    fn p95_covers_the_last_five_minutes_only() {
        let times = SyncTimes::default();
        let start = Instant::now();
        assert_eq!(times.p95(start), None);
        times.record(start, 99.0);
        let later = start + SYNC_WINDOW + Duration::from_secs(1);
        for n in 1..=20 {
            times.record(later, f64::from(n));
        }
        assert_eq!(times.p95(later), Some(19.0));
        assert_eq!(times.p95(later + SYNC_WINDOW + Duration::from_secs(1)), None);
    }

    #[test]
    fn kept_sync_times_are_bounded() {
        let times = SyncTimes::default();
        let now = Instant::now();
        for _ in 0..SYNC_KEEP + 10 {
            times.record(now, 1.0);
        }
        assert_eq!(times.0.lock().unwrap().len(), SYNC_KEEP);
    }

    #[test]
    fn only_successful_syncs_reach_the_gauge() {
        let provider = SdkTracerProvider::builder().build();
        let exporter = InMemoryMetricExporter::default();
        let meters = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
        let syncs = SyncTimes::default();
        syncs.report_to(&meters);
        let telemetry = Telemetry {
            tracer: provider.tracer("test"),
            _provider: provider,
            syncs: syncs.clone(),
            _meters: None,
        };
        let app = rocket::build()
            .mount("/api", rocket::routes![sync])
            .mount("/", rocket::routes![sync, item])
            .attach(telemetry);
        let client = Client::tracked(app).unwrap();
        for other in ["/item/1", "/sync", "/api/sync?fail=true"] {
            client.get(other).dispatch();
        }
        meters.force_flush().unwrap();
        assert!(!format!("{:?}", exporter.get_finished_metrics().unwrap()).contains("vault.sync.p95_seconds"));

        client.get("/api/sync").dispatch();
        assert_eq!(syncs.0.lock().unwrap().len(), 1);
        meters.force_flush().unwrap();
        assert!(format!("{:?}", exporter.get_finished_metrics().unwrap()).contains("vault.sync.p95_seconds"));
    }

    #[test]
    fn only_people_signing_in_are_counted() {
        for grant in ["password", "webauthn", "authorization_code"] {
            assert!(is_sign_in(grant), "{grant}");
        }
        for grant in ["refresh_token", "client_credentials", "send_access", ""] {
            assert!(!is_sign_in(grant), "{grant}");
        }
    }

    #[test]
    fn a_second_step_prompt_is_not_a_failed_sign_in() {
        for prompt in SECOND_STEP_PROMPTS {
            assert!(sign_in_counter(Some(prompt)).is_none(), "{prompt}");
        }
        // The prompts are matched by text: this fails if an upstream sync rewords or adds one.
        let source = include_str!("api/identity.rs");
        for prompt in SECOND_STEP_PROMPTS {
            assert_eq!(source.matches(&format!("\"{prompt}\"")).count(), 1, "{prompt}");
        }
        // The third such answer, "Invalid two factor provider", counts as an error.
        assert_eq!(source.matches("json_err_twofactor(&twofactor_ids").count(), SECOND_STEP_PROMPTS.len() + 1);
    }

    #[test]
    fn sign_ins_are_reported_as_ok_and_error_only() {
        let exporter = InMemoryMetricExporter::default();
        let meters = SdkMeterProvider::builder().with_periodic_exporter(exporter.clone()).build();
        report_sign_ins_to(&meters);
        let (ok, error) = (SIGN_INS_OK.load(Ordering::Relaxed), SIGN_INS_ERROR.load(Ordering::Relaxed));
        count_sign_in(&Ok(()));
        count_sign_in::<()>(&Err(crate::error::Error::new("Try again", "Username: someone@example.com")));
        count_sign_in::<()>(&Err(crate::error::Error::new_msg("2FA token not provided")));
        assert_eq!(SIGN_INS_OK.load(Ordering::Relaxed), ok + 1);
        assert_eq!(SIGN_INS_ERROR.load(Ordering::Relaxed), error + 1);
        meters.force_flush().unwrap();
        let sent = format!("{:?}", exporter.get_finished_metrics().unwrap());
        assert!(sent.contains("vault.signins") && sent.contains("\"ok\"") && sent.contains("\"error\""), "{sent}");
        assert!(!sent.contains("someone") && !sent.contains("Try again"));
    }

    #[test]
    fn the_logged_host_never_carries_credentials() {
        assert_eq!(endpoint_host("https://user:secret@otlp.example.com:4318/v1"), "otlp.example.com:4318");
        assert_eq!(endpoint_host("https://otlp.example.com"), "otlp.example.com");
        assert_eq!(endpoint_host("https://otlp.example.com?key=secret"), "otlp.example.com");
        assert_eq!(endpoint_host("nonsense"), "?");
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
