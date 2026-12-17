/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Ollama HTTP backend (`/api/tags`, `/api/chat`).

use serde::{Deserialize, Serialize};
use url::Url;

use crate::backend::AiBackend;
use crate::config::AiConfig;
use crate::error::AiError;
use crate::http::{HttpTimeouts, http_get, http_post_json};
use crate::types::{BackendKind, ChatMessage, ChatRequest, ChatResponse, ChatRole, ModelInfo};

/// Talks to a local Ollama daemon.
pub struct OllamaBackend {
    base: Url,
    timeouts: HttpTimeouts,
}

impl OllamaBackend {
    pub fn from_config(config: &AiConfig) -> Result<Self, AiError> {
        Ok(Self {
            base: config.ollama_url()?,
            timeouts: HttpTimeouts {
                connect_ms: config.connect_timeout_ms,
                read_ms: config.read_timeout_ms,
            },
        })
    }

    pub fn with_base(base: Url, timeouts: HttpTimeouts) -> Self {
        Self { base, timeouts }
    }

    fn join(&self, path: &str) -> Result<Url, AiError> {
        self.base
            .join(path.trim_start_matches('/'))
            .map_err(|e| AiError::InvalidEndpoint(e.to_string()))
    }
}

impl AiBackend for OllamaBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::Ollama
    }

    fn name(&self) -> &str {
        "ollama"
    }

    fn probe(&self) -> Result<(), AiError> {
        let url = self.join("api/tags")?;
        let _ = http_get(&url, self.timeouts)?;
        Ok(())
    }

    fn list_models(&self) -> Result<Vec<ModelInfo>, AiError> {
        let url = self.join("api/tags")?;
        let body = http_get(&url, self.timeouts)?;
        let parsed: OllamaTagsResponse = serde_json::from_str(&body)?;
        Ok(parsed
            .models
            .into_iter()
            .map(|m| ModelInfo {
                id: m.name,
                detail: m.details.and_then(|d| d.family),
            })
            .collect())
    }

    fn chat(&self, request: &ChatRequest) -> Result<ChatResponse, AiError> {
        let url = self.join("api/chat")?;
        let payload = OllamaChatRequest {
            model: request.model.clone(),
            messages: request
                .messages
                .iter()
                .map(|m| OllamaMessage {
                    role: m.role.as_str().to_string(),
                    content: m.content.clone(),
                })
                .collect(),
            stream: false,
            options: ollama_options(request),
        };
        let body = http_post_json(&url, &serde_json::to_string(&payload)?, self.timeouts)?;
        let parsed: OllamaChatResponse = serde_json::from_str(&body)?;
        let content = parsed
            .message
            .map(|m| m.content)
            .unwrap_or_default();
        Ok(ChatResponse {
            model: parsed.model.unwrap_or_else(|| request.model.clone()),
            message: ChatMessage {
                role: ChatRole::Assistant,
                content,
            },
        })
    }
}

fn ollama_options(request: &ChatRequest) -> Option<OllamaOptions> {
    if request.temperature.is_none() && request.max_tokens.is_none() {
        return None;
    }
    Some(OllamaOptions {
        temperature: request.temperature,
        num_predict: request.max_tokens.map(|n| n as i64),
    })
}

#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    #[serde(default)]
    models: Vec<OllamaModel>,
}

#[derive(Debug, Deserialize)]
struct OllamaModel {
    name: String,
    #[serde(default)]
    details: Option<OllamaModelDetails>,
}

#[derive(Debug, Deserialize)]
struct OllamaModelDetails {
    #[serde(default)]
    family: Option<String>,
}

#[derive(Debug, Serialize)]
struct OllamaChatRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    options: Option<OllamaOptions>,
}

#[derive(Debug, Serialize)]
struct OllamaOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    num_predict: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
struct OllamaMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OllamaChatResponse {
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    message: Option<OllamaMessage>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_chat_payload() {
        let req = ChatRequest::new(
            "mistral",
            vec![ChatMessage::user("hello")],
        );
        let payload = OllamaChatRequest {
            model: req.model.clone(),
            messages: vec![OllamaMessage {
                role: "user".into(),
                content: "hello".into(),
            }],
            stream: false,
            options: None,
        };
        let json = serde_json::to_string(&payload).unwrap();
        assert!(json.contains("\"stream\":false"));
        assert!(json.contains("mistral"));
    }
}
