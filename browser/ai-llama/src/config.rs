/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Settings for a future in-process llama.cpp session.
///
/// Stored as product-layer config only — no runtime load until FFI lands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LlamaModelConfig {
    /// Absolute or profile-relative path to a `.gguf` file.
    pub model_path: PathBuf,
    /// Display / API model id (defaults to file stem when unset at call sites).
    pub model_id: Option<String>,
    /// Context window size (llama.cpp `n_ctx`).
    pub n_ctx: u32,
    /// Threads for CPU inference (`n_threads`); `None` = runtime default.
    pub n_threads: Option<u32>,
    /// GPU layers to offload (`n_gpu_layers`); `0` = CPU only.
    pub n_gpu_layers: u32,
    /// Sampling temperature default for chat.
    pub temperature: f32,
    /// Max new tokens default.
    pub max_tokens: u32,
}

impl LlamaModelConfig {
    pub fn new(model_path: impl Into<PathBuf>) -> Self {
        Self {
            model_path: model_path.into(),
            model_id: None,
            n_ctx: 4096,
            n_threads: None,
            n_gpu_layers: 0,
            temperature: 0.7,
            max_tokens: 512,
        }
    }

    pub fn with_model_id(mut self, id: impl Into<String>) -> Self {
        self.model_id = Some(id.into());
        self
    }

    pub fn with_n_ctx(mut self, n_ctx: u32) -> Self {
        self.n_ctx = n_ctx;
        self
    }

    pub fn with_n_gpu_layers(mut self, layers: u32) -> Self {
        self.n_gpu_layers = layers;
        self
    }

    /// Prefer file stem when `model_id` is unset.
    pub fn resolved_model_id(&self) -> String {
        if let Some(id) = &self.model_id {
            return id.clone();
        }
        self.model_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("llama")
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolved_id_from_stem() {
        let cfg = LlamaModelConfig::new("models/mistral-7b-instruct-v0.2.Q4_K_M.gguf");
        assert_eq!(cfg.resolved_model_id(), "mistral-7b-instruct-v0.2.Q4_K_M");
    }
}
