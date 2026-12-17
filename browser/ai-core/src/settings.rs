/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Persisted AI preferences for the client settings UI (`ai/config.json`).

use std::fs;
use std::path::{Path, PathBuf};

use browser_storage::ProfilePaths;
use log::info;
use serde::{Deserialize, Serialize};

use crate::config::AiConfig;
use crate::error::AiError;

/// On-disk / settings-panel shape for optional local AI.
///
/// Written by the browser chrome settings UI; read when lazily constructing
/// [`crate::AiCore`]. Models are never bundled — only paths and daemon URLs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProductAiSettings {
    /// Master switch shown in settings (features may still stay unloaded until used).
    #[serde(default)]
    pub enabled: bool,
    #[serde(flatten)]
    pub config: AiConfig,
    /// Optional GGUF path for the `ai-llama` stub / future FFI.
    #[serde(default)]
    pub llama_model_path: Option<PathBuf>,
}

impl Default for ProductAiSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            config: AiConfig::default(),
            llama_model_path: None,
        }
    }
}

impl ProductAiSettings {
    /// Load from `path`. Missing file → defaults (not an error).
    pub fn load(path: impl AsRef<Path>) -> Result<Self, AiError> {
        let path = path.as_ref();
        if !path.is_file() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(path)?;
        let settings: Self = serde_json::from_str(&text)?;
        Ok(settings)
    }

    /// Write pretty JSON to `path`, creating parent dirs as needed.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), AiError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self)?;
        fs::write(path, text)?;
        info!("saved AI settings to {}", path.display());
        Ok(())
    }

    /// Load from the browser profile (`ai/config.json`).
    pub fn load_from_profile(paths: &ProfilePaths) -> Result<Self, AiError> {
        let _ = paths.ensure_ai_layout()?;
        Self::load(paths.ai_config_path())
    }

    /// Persist into the browser profile.
    pub fn save_to_profile(&self, paths: &ProfilePaths) -> Result<(), AiError> {
        let layout = paths.ensure_ai_layout()?;
        self.save(layout.config_path)
    }

    /// Validate endpoint URLs under the current remote policy (call before save from UI).
    pub fn validate_endpoints(&self) -> Result<(), AiError> {
        match self.config.preferred_backend {
            crate::types::BackendKind::Ollama => {
                let _ = self.config.ollama_url()?;
            },
            crate::types::BackendKind::LmStudio => {
                let _ = self.config.lmstudio_url()?;
            },
            crate::types::BackendKind::LlamaCpp => {
                // Path checked when opening `ai-llama`; empty path is allowed until user picks one.
            },
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::BackendKind;
    use tempfile::tempdir;

    #[test]
    fn roundtrip_json() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut settings = ProductAiSettings::default();
        settings.enabled = true;
        settings.config.preferred_backend = BackendKind::LmStudio;
        settings.config.default_model = Some("mistral".into());
        settings.llama_model_path = Some(PathBuf::from("models/toy.gguf"));
        settings.save(&path).unwrap();
        let loaded = ProductAiSettings::load(&path).unwrap();
        assert_eq!(loaded, settings);
    }

    #[test]
    fn missing_file_is_default() {
        let dir = tempdir().unwrap();
        let loaded = ProductAiSettings::load(dir.path().join("nope.json")).unwrap();
        assert_eq!(loaded, ProductAiSettings::default());
    }
}
