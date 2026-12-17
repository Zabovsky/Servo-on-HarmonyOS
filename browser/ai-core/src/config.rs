/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::AiError;
use crate::localhost::assert_allowed_endpoint;
use crate::types::BackendKind;

/// Default Ollama base URL (loopback).
pub const DEFAULT_OLLAMA_BASE: &str = "http://127.0.0.1:11434";
/// Default LM Studio OpenAI-compatible base URL (loopback).
pub const DEFAULT_LMSTUDIO_BASE: &str = "http://127.0.0.1:1234";

/// Configuration for optional local AI. Models are never bundled; the user
/// points at a running daemon or a local GGUF path via `ai-llama`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AiConfig {
    /// Preferred backend when calling [`crate::AiCore::connect_preferred`].
    pub preferred_backend: BackendKind,
    /// Ollama HTTP base (no trailing path).
    pub ollama_base: String,
    /// LM Studio / OpenAI-compatible base.
    pub lmstudio_base: String,
    /// When false (default), only loopback hosts are accepted.
    pub allow_remote: bool,
    /// Optional default model id for UI prefill.
    pub default_model: Option<String>,
    /// Connect timeout for HTTP backends (milliseconds).
    pub connect_timeout_ms: u64,
    /// Read timeout for HTTP backends (milliseconds).
    pub read_timeout_ms: u64,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            preferred_backend: BackendKind::Ollama,
            ollama_base: DEFAULT_OLLAMA_BASE.to_string(),
            lmstudio_base: DEFAULT_LMSTUDIO_BASE.to_string(),
            allow_remote: false,
            default_model: None,
            connect_timeout_ms: 3_000,
            read_timeout_ms: 120_000,
        }
    }
}

impl AiConfig {
    pub fn with_preferred(mut self, kind: BackendKind) -> Self {
        self.preferred_backend = kind;
        self
    }

    pub fn with_allow_remote(mut self, allow: bool) -> Self {
        self.allow_remote = allow;
        self
    }

    pub fn with_default_model(mut self, model: impl Into<String>) -> Self {
        self.default_model = Some(model.into());
        self
    }

    /// Parse and validate the Ollama base URL under current remote policy.
    pub fn ollama_url(&self) -> Result<Url, AiError> {
        parse_base(&self.ollama_base, self.allow_remote)
    }

    /// Parse and validate the LM Studio base URL under current remote policy.
    pub fn lmstudio_url(&self) -> Result<Url, AiError> {
        parse_base(&self.lmstudio_base, self.allow_remote)
    }
}

fn parse_base(raw: &str, allow_remote: bool) -> Result<Url, AiError> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(AiError::InvalidEndpoint("empty base URL".into()));
    }
    let url = Url::parse(trimmed)?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err(AiError::InvalidEndpoint(format!(
            "unsupported scheme {}",
            url.scheme()
        )));
    }
    assert_allowed_endpoint(&url, allow_remote)?;
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_loopback() {
        let cfg = AiConfig::default();
        assert!(cfg.ollama_url().unwrap().host_str().unwrap().contains("127.0.0.1"));
        assert!(
            cfg.lmstudio_url()
                .unwrap()
                .host_str()
                .unwrap()
                .contains("127.0.0.1")
        );
        assert!(!cfg.allow_remote);
    }

    #[test]
    fn rejects_remote_when_disallowed() {
        let cfg = AiConfig {
            ollama_base: "http://example.com:11434".into(),
            ..AiConfig::default()
        };
        assert!(matches!(
            cfg.ollama_url(),
            Err(AiError::RemoteEndpointDenied { .. })
        ));
    }

    #[test]
    fn allows_remote_when_enabled() {
        let cfg = AiConfig {
            ollama_base: "https://example.com:443".into(),
            allow_remote: true,
            ..AiConfig::default()
        };
        assert!(cfg.ollama_url().is_ok());
    }
}
