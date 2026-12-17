/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Pluggable local AI backends (Ollama, LM Studio, future llama.cpp).

use crate::error::AiError;
use crate::types::{BackendKind, ChatRequest, ChatResponse, ModelInfo};

/// Local LLM backend. Implementations must not require cloud by default.
pub trait AiBackend: Send + Sync {
    fn kind(&self) -> BackendKind;

    fn name(&self) -> &str;

    /// Probe whether the backend can accept work (daemon up, model linked, …).
    fn probe(&self) -> Result<(), AiError>;

    fn list_models(&self) -> Result<Vec<ModelInfo>, AiError>;

    fn chat(&self, request: &ChatRequest) -> Result<ChatResponse, AiError>;
}

/// Deterministic in-memory backend for unit tests (no network).
pub struct EchoBackend {
    model: String,
}

impl EchoBackend {
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
        }
    }
}

impl AiBackend for EchoBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::Ollama
    }

    fn name(&self) -> &str {
        "echo"
    }

    fn probe(&self) -> Result<(), AiError> {
        Ok(())
    }

    fn list_models(&self) -> Result<Vec<ModelInfo>, AiError> {
        Ok(vec![ModelInfo {
            id: self.model.clone(),
            detail: Some("echo test backend".into()),
        }])
    }

    fn chat(&self, request: &ChatRequest) -> Result<ChatResponse, AiError> {
        let last = request
            .messages
            .last()
            .map(|m| m.content.as_str())
            .unwrap_or("");
        Ok(ChatResponse {
            model: request.model.clone(),
            message: crate::types::ChatMessage::assistant(format!("echo: {last}")),
        })
    }
}
