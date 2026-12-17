/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Lazy local AI coordinator. Browsing must work with this never constructed.

use std::sync::Arc;

use browser_storage::ProfilePaths;
use log::info;

use crate::backend::AiBackend;
use crate::config::AiConfig;
use crate::error::AiError;
use crate::lmstudio::LmStudioBackend;
use crate::ollama::OllamaBackend;
use crate::types::{BackendKind, ChatRequest, ChatResponse, ModelInfo};

/// Optional AI entry point for chrome features (chat, summarize, …).
///
/// Constructed only when a feature requests it. Missing daemons fail soft —
/// engines and navigation are unaffected.
pub struct AiCore {
    config: AiConfig,
    backend: Option<Arc<dyn AiBackend>>,
}

impl AiCore {
    /// Create an uninitialized core (no network, no backend).
    pub fn new(config: AiConfig) -> Self {
        Self {
            config,
            backend: None,
        }
    }

    /// Default config, still lazy (not connected).
    pub fn lazy_default() -> Self {
        Self::new(AiConfig::default())
    }

    /// Open under a browser profile (ensures `ai/` layout; does not connect).
    pub fn open_profile(paths: &ProfilePaths, config: AiConfig) -> Result<Self, AiError> {
        let _layout = paths.ensure_ai_layout()?;
        Ok(Self::new(config))
    }

    /// Load [`crate::ProductAiSettings`] from the profile and build an uninitialized core.
    pub fn from_profile_settings(paths: &ProfilePaths) -> Result<Self, AiError> {
        let settings = crate::ProductAiSettings::load_from_profile(paths)?;
        Ok(Self::new(settings.config))
    }

    pub fn config(&self) -> &AiConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut AiConfig {
        &mut self.config
    }

    pub fn is_ready(&self) -> bool {
        self.backend.is_some()
    }

    pub fn backend_kind(&self) -> Option<BackendKind> {
        self.backend.as_ref().map(|b| b.kind())
    }

    pub fn backend_name(&self) -> Option<&str> {
        self.backend.as_ref().map(|b| b.name())
    }

    /// Inject any backend (tests, `ai-llama` stub, custom).
    pub fn set_backend(&mut self, backend: Arc<dyn AiBackend>) {
        info!("ai-core using backend {}", backend.name());
        self.backend = Some(backend);
    }

    pub fn clear_backend(&mut self) {
        self.backend = None;
    }

    /// Connect HTTP backends from config. `LlamaCpp` must be set via
    /// [`Self::set_backend`] from the `ai-llama` crate.
    pub fn connect(&mut self, kind: BackendKind) -> Result<(), AiError> {
        let backend: Arc<dyn AiBackend> = match kind {
            BackendKind::Ollama => Arc::new(OllamaBackend::from_config(&self.config)?),
            BackendKind::LmStudio => Arc::new(LmStudioBackend::from_config(&self.config)?),
            BackendKind::LlamaCpp => {
                return Err(AiError::BackendUnavailable {
                    detail: "use ai-llama::LlamaCppBackend and AiCore::set_backend \
                             (in-process llama.cpp is not wired in ai-core connect)"
                        .into(),
                });
            },
        };
        info!("ai-core connected to {}", backend.name());
        self.backend = Some(backend);
        Ok(())
    }

    /// Connect using [`AiConfig::preferred_backend`].
    pub fn connect_preferred(&mut self) -> Result<(), AiError> {
        self.connect(self.config.preferred_backend)
    }

    /// Probe the active backend (daemon up / stub status).
    pub fn probe(&self) -> Result<(), AiError> {
        self.backend
            .as_ref()
            .ok_or(AiError::NotInitialized)?
            .probe()
    }

    pub fn list_models(&self) -> Result<Vec<ModelInfo>, AiError> {
        self.backend
            .as_ref()
            .ok_or(AiError::NotInitialized)?
            .list_models()
    }

    pub fn chat(&self, request: &ChatRequest) -> Result<ChatResponse, AiError> {
        self.backend
            .as_ref()
            .ok_or(AiError::NotInitialized)?
            .chat(request)
    }

    /// Convenience: one user message against `model` (or config default).
    pub fn ask(&self, model: Option<&str>, prompt: &str) -> Result<ChatResponse, AiError> {
        let model = model
            .map(str::to_string)
            .or_else(|| self.config.default_model.clone())
            .ok_or_else(|| AiError::Backend("no model specified".into()))?;
        let request = ChatRequest::new(model, vec![crate::types::ChatMessage::user(prompt)]);
        self.chat(&request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::EchoBackend;
    use crate::types::ChatMessage;
    use std::sync::Arc;

    #[test]
    fn lazy_core_is_not_ready() {
        let core = AiCore::lazy_default();
        assert!(!core.is_ready());
        assert!(matches!(core.probe(), Err(AiError::NotInitialized)));
    }

    #[test]
    fn echo_backend_roundtrip() {
        let mut core = AiCore::lazy_default();
        core.set_backend(Arc::new(EchoBackend::new("test-model")));
        assert!(core.is_ready());
        let resp = core
            .chat(&ChatRequest::new(
                "test-model",
                vec![ChatMessage::user("ping")],
            ))
            .unwrap();
        assert_eq!(resp.message.content, "echo: ping");
        assert_eq!(core.list_models().unwrap()[0].id, "test-model");
    }

    #[test]
    fn connect_llama_requires_ai_llama() {
        let mut core = AiCore::lazy_default();
        let err = core.connect(BackendKind::LlamaCpp).unwrap_err();
        assert!(matches!(err, AiError::BackendUnavailable { .. }));
    }

    #[test]
    fn open_profile_creates_ai_layout() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ProfilePaths::from_root(dir.path()).unwrap();
        let core = AiCore::open_profile(&paths, AiConfig::default()).unwrap();
        assert!(!core.is_ready());
        assert!(paths.ai_models_dir().is_dir());
    }
}
