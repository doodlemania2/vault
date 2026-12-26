//! TDPVault: with `SSO_ONLY` on, a personal API key must not open the vault either.
//!
//! Upstream refuses password and passkey sign-in, but a personal API key skips the provider.
//! Someone switched off there could then keep reading the vault. See docs/tdp/adr/0003-sso-only.md.

use crate::auth::AuthMethod;

/// Whether a `client_credentials` sign-in is refused. Only an organization key is still allowed:
/// it is not a person's sign-in and only reaches the member import route. Any other scope is refused.
pub fn refuses_api_key(sso_only: bool, scope: Option<&str>) -> bool {
    sso_only && scope != Some(AuthMethod::OrgApiKey.scope().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_api_key_is_refused_with_sso_only() {
        assert!(refuses_api_key(true, Some(&AuthMethod::UserApiKey.scope())));
    }

    #[test]
    fn unknown_or_missing_scope_is_refused_with_sso_only() {
        for scope in [None, Some(""), Some("API"), Some("api offline_access"), Some("api.organization api")] {
            assert!(refuses_api_key(true, scope), "{scope:?}");
        }
    }

    #[test]
    fn organization_key_still_works_with_sso_only() {
        assert!(!refuses_api_key(true, Some(&AuthMethod::OrgApiKey.scope())));
    }

    #[test]
    fn nothing_changes_without_sso_only() {
        for scope in [None, Some("api"), Some("api.organization"), Some("other")] {
            assert!(!refuses_api_key(false, scope), "{scope:?}");
        }
    }
}
