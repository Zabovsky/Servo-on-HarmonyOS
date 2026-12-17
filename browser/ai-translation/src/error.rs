/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use std::fmt;
use std::io;
use std::path::PathBuf;

/// Errors from the offline translation stack.
#[derive(Debug)]
pub enum TranslationError {
    Io(io::Error),
    Sqlite(rusqlite::Error),
    Json(serde_json::Error),
    InvalidLanguage(String),
    PackNotInstalled {
        pair: String,
    },
    PackInvalid {
        path: PathBuf,
        reason: String,
    },
    PackAlreadyInstalled {
        pair: String,
    },
    BackendUnavailable {
        detail: String,
    },
    Backend(String),
}

impl fmt::Display for TranslationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "translation io: {err}"),
            Self::Sqlite(err) => write!(f, "translation cache: {err}"),
            Self::Json(err) => write!(f, "translation json: {err}"),
            Self::InvalidLanguage(code) => write!(f, "invalid language code: {code}"),
            Self::PackNotInstalled { pair } => {
                write!(f, "language pack not installed: {pair}")
            },
            Self::PackInvalid { path, reason } => {
                write!(f, "invalid language pack at {}: {reason}", path.display())
            },
            Self::PackAlreadyInstalled { pair } => {
                write!(f, "language pack already installed: {pair}")
            },
            Self::BackendUnavailable { detail } => {
                write!(f, "translation backend unavailable: {detail}")
            },
            Self::Backend(msg) => write!(f, "translation backend: {msg}"),
        }
    }
}

impl std::error::Error for TranslationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Sqlite(err) => Some(err),
            Self::Json(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for TranslationError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<rusqlite::Error> for TranslationError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

impl From<serde_json::Error> for TranslationError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}
