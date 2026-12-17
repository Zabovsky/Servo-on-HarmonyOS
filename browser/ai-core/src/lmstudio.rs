/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! LM Studio OpenAI-compatible HTTP backend (`/v1/models`, `/v1/chat/completions`).

use serde::{Deserialize, Serialize};
use url::Url;

use crate::backend::AiBackend;
use crate::config::AiConfig;
use crate::error::AiError;
use crate::http::{HttpTimeouts, http_get, http_post_json};
use crate::types::{BackendKind, ChatMessage, ChatRequest, ChatResponse, ChatRole, ModelInfo};

/// Talks to LM Studio's local OpenAI-compatible server (typical port 1234).
pub struct LmStudioBackend {
    base: Url,
    timeouts: HttpTimeouts,
}

impl LmStudioBackend {
    pub fn from_config(config: &AiConfig) -> Result<Self, AiError> {
        Ok(Self {
            base: config.lmstudio_url()?,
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

impl AiBackend for LmStudioBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::LmStudio
    }

    fn name(&self) -> &str {
        "lmstudio"
    }

    fn probe(&self) -> Result<(), AiError> {
        let url = self.join("v1/models")?;
        let _ = http_get(&url, self.timeouts)?;
        Ok(())
    }

    fn list_models(&self) -> Result<Vec<ModelInfo>, AiError> {
        let url = self.join("v1/models")?;
        let body = http_get(&url, self.timeouts)?;
        let parsed: OpenAiModelsResponse = serde_json::from_str(&body)?;
        Ok(parsed
            .data
            .into_iter()
            .map(|m| ModelInfo {
                id: m.id,
                detail: m.owned_by,
            })
            .collect())
    }

    fn chat(&self, request: &ChatRequest) -> Result<ChatResponse, AiError> {
        let url = self.join("v1/chat/completions")?;
        let payload = OpenAiChatRequest {
            model: request.model.clone(),
            messages: request
                .messages
                .iter()
                .map(|m| OpenAiMessage {
                    role: m.role.as_str().to_string(),
                    content: m.content.clone(),
                })
                .collect(),
            temperature: request.temperature,
            max_tokens: request.max_tokens,
            stream: false,
        };
        let body = http_post_json(&url, &serde_json::to_string(&payload)?, self.timeouts)?;
        let parsed: OpenAiChatResponse = serde_json::from_str(&body)?;
        let choice = parsed
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| AiError::Backend("LM Studio returned no choices".into()))?;
        let content = choice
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

#[derive(Debug, Deserialize)]
struct OpenAiModelsResponse {
    #[serde(default)]
    data: Vec<OpenAiModel>,
}

#[derive(Debug, Deserialize)]
struct OpenAiModel {
    id: String,
    #[serde(default)]
    owned_by: Option<String>,
}

#[derive(Debug, Serialize)]
struct OpenAiChatRequest {
    model: String,
    messages: Vec<OpenAiMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    stream: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct OpenAiMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct OpenAiChatResponse {
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    choices: Vec<OpenAiChoice>,
}

#[derive(Debug, Deserialize)]
struct OpenAiChoice {
    #[serde(default)]
    message: Option<OpenAiMessage>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_openai_chat() {
        let payload = OpenAiChatRequest {
            model: "local-model".into(),
            messages: vec![OpenAiMessage {
                role: "user".into(),
                content: "hi".into(),
            }],
            temperature: Some(0.2),
            max_tokens: Some(64),
            stream: false,
        };
        let json = serde_json::to_string(&payload).unwrap();
        assert!(json.contains("\"max_tokens\":64"));
        assert!(json.contains("local-model"));
    }
}
