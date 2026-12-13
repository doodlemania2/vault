//! TDPVault HSTS: sends `Strict-Transport-Security` on every response.
//!
//! The header is sent when the request reached the proxy over https (`X-Forwarded-Proto: https`),
//! or always when the environment variable `TDP_HSTS` is `true` (or `1`). Browsers ignore HSTS
//! received over plain http, so forcing it is harmless there and protects deployments whose proxy
//! does not forward the scheme. See docs/tdp/hsts.md.
use rocket::{
    Request, Response,
    fairing::{Fairing, Info, Kind},
};

pub const HSTS_VALUE: &str = "max-age=31536000; includeSubDomains";

pub struct HstsFairing {
    force: bool,
}

impl HstsFairing {
    pub fn from_env() -> Self {
        Self {
            force: parse_flag(std::env::var("TDP_HSTS").ok().as_deref()),
        }
    }
}

/// `TDP_HSTS` is on for `true` or `1` (case-insensitive, surrounding spaces ignored).
fn parse_flag(value: Option<&str>) -> bool {
    value.is_some_and(|v| {
        let v = v.trim();
        v.eq_ignore_ascii_case("true") || v == "1"
    })
}

/// Pure decision: the header value to send, or None. `forwarded_proto` is the raw
/// `X-Forwarded-Proto` value; with a chain of proxies (`https, http`) the first entry is the client's.
fn hsts_header(forwarded_proto: Option<&str>, force: bool) -> Option<&'static str> {
    let https = forwarded_proto
        .and_then(|v| v.split(',').next())
        .is_some_and(|p| p.trim().eq_ignore_ascii_case("https"));
    (force || https).then_some(HSTS_VALUE)
}

#[rocket::async_trait]
impl Fairing for HstsFairing {
    fn info(&self) -> Info {
        Info {
            name: "TDP HSTS",
            kind: Kind::Response,
        }
    }

    async fn on_response<'r>(&self, request: &'r Request<'_>, response: &mut Response<'r>) {
        if let Some(value) = hsts_header(request.headers().get_one("X-Forwarded-Proto"), self.force) {
            response.set_raw_header("Strict-Transport-Security", value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_forwarded_sends_header() {
        assert_eq!(hsts_header(Some("https"), false), Some(HSTS_VALUE));
        assert_eq!(hsts_header(Some(" HTTPS "), false), Some(HSTS_VALUE));
        assert_eq!(hsts_header(Some("https, http"), false), Some(HSTS_VALUE));
    }

    #[test]
    fn plain_http_or_missing_sends_nothing_unless_forced() {
        assert_eq!(hsts_header(None, false), None);
        assert_eq!(hsts_header(Some("http"), false), None);
        assert_eq!(hsts_header(Some("http, https"), false), None);
        assert_eq!(hsts_header(Some(""), false), None);
    }

    #[test]
    fn force_always_sends_header() {
        assert_eq!(hsts_header(None, true), Some(HSTS_VALUE));
        assert_eq!(hsts_header(Some("http"), true), Some(HSTS_VALUE));
    }

    #[test]
    fn flag_parsing() {
        assert!(parse_flag(Some("true")));
        assert!(parse_flag(Some(" TRUE ")));
        assert!(parse_flag(Some("1")));
        assert!(!parse_flag(Some("false")));
        assert!(!parse_flag(Some("")));
        assert!(!parse_flag(None));
    }

    #[test]
    fn value_is_one_year_with_subdomains() {
        assert_eq!(HSTS_VALUE, "max-age=31536000; includeSubDomains");
    }
}
