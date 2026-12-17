/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Optional local AI for the multi-engine browser.
//!
//! Talks to developer-run daemons (**Ollama**, **LM Studio**). In-process
//! llama.cpp lives in the sibling crate `ai-llama` (stub/prep until FFI).
//! Models are never shipped in the installer.
//!
//! Loaded lazily via [`AiCore`]; browsing works without this crate.
//!
//! See `docs/browser/AI_CORE.md`.

mod backend;
mod config;
mod error;
mod http;
mod lmstudio;
mod localhost;
mod ollama;
mod service;
mod settings;
mod types;

pub use backend::{AiBackend, EchoBackend};
pub use config::{AiConfig, DEFAULT_LMSTUDIO_BASE, DEFAULT_OLLAMA_BASE};
pub use error::AiError;
pub use lmstudio::LmStudioBackend;
pub use localhost::{assert_allowed_endpoint, is_loopback_host};
pub use ollama::OllamaBackend;
pub use service::AiCore;
pub use settings::ProductAiSettings;
pub use types::{
    BackendKind, ChatMessage, ChatRequest, ChatResponse, ChatRole, ModelInfo,
};
