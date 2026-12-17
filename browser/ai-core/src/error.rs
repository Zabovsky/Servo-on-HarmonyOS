/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use std::fmt;
use std::io;
use std::path::PathBuf;

/// Errors from the optional local AI stack.
#[derive(Debug)]
pub enum AiError {
    Io(io::Error),
    Json(serde_json::Error),
    /// No backend selected / lazy core not connected yet.
    NotInitialized,
    /// Backend exists but cannot serve requests (stub, unlinked FFI, etc.).
    BackendUnavailable {
        detail: String,
    },
    Backend(String),
    /// Non-loopback (or otherwise disallowed) endpoint with remote off.
    RemoteEndpointDenied {
        url: String,
    },
    InvalidEndpoint(String),
    Http {
        status: u16,
        body: String,
    },
    ModelNotFound {
        path: PathBuf,
    },
}

impl fmt::Display for AiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "ai io: {err}"),
            Self::Json(err) => write!(f, "ai json: {err}"),
            Self::NotInitialized => write!(f, "ai core not initialized"),
            Self::BackendUnavailable { detail } => {
                write!(f, "ai backend unavailable: {detail}")
            },
            Self::Backend(msg) => write!(f, "ai backend: {msg}"),
            Self::RemoteEndpointDenied { url } => {
                write!(
                    f,
                    "remote AI endpoint denied (localhost-only by default): {url}"
                )
            },
            Self::InvalidEndpoint(msg) => write!(f, "invalid AI endpoint: {msg}"),
            Self::Http { status, body } => {
                write!(f, "ai http {status}: {body}")
            },
            Self::ModelNotFound { path } => {
                write!(f, "model file not found: {}", path.display())
            },
        }
    }
}

impl std::error::Error for AiError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Json(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for AiError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for AiError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

impl From<url::ParseError> for AiError {
    fn from(value: url::ParseError) -> Self {
        Self::InvalidEndpoint(value.to_string())
    }
}
