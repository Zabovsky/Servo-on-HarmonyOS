/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Loopback-only endpoint policy for local AI backends.

use url::Url;

use crate::error::AiError;

/// Returns true when the URL host is a loopback name or IPv4/IPv6 loopback.
pub fn is_loopback_host(url: &Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(name)) => {
            let lower = name.to_ascii_lowercase();
            lower == "localhost" || lower.ends_with(".localhost")
        },
        Some(url::Host::Ipv4(addr)) => addr.is_loopback(),
        Some(url::Host::Ipv6(addr)) => addr.is_loopback(),
        None => false,
    }
}

/// Enforce localhost-only policy unless `allow_remote` is set.
pub fn assert_allowed_endpoint(url: &Url, allow_remote: bool) -> Result<(), AiError> {
    if allow_remote || is_loopback_host(url) {
        return Ok(());
    }
    Err(AiError::RemoteEndpointDenied {
        url: url.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_hosts() {
        for raw in [
            "http://127.0.0.1:11434",
            "http://localhost:1234",
            "http://[::1]:8080",
        ] {
            let url = Url::parse(raw).unwrap();
            assert!(is_loopback_host(&url), "{raw}");
            assert_allowed_endpoint(&url, false).unwrap();
        }
    }

    #[test]
    fn rejects_lan_and_public() {
        for raw in ["http://192.168.1.10:11434", "http://10.0.0.2/", "https://api.openai.com/"] {
            let url = Url::parse(raw).unwrap();
            assert!(!is_loopback_host(&url), "{raw}");
            assert!(matches!(
                assert_allowed_endpoint(&url, false),
                Err(AiError::RemoteEndpointDenied { .. })
            ));
        }
    }
}
