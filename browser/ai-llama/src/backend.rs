/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Stub [`AiBackend`] for llama.cpp — validates GGUF layout, no inference yet.

use std::fs;
use std::path::{Path, PathBuf};

use ai_core::{
    AiBackend, AiError, BackendKind, ChatRequest, ChatResponse, ModelInfo,
};
use log::info;

use crate::config::LlamaModelConfig;

/// Minimum bytes we treat as a plausible GGUF header presence check.
const MIN_GGUF_BYTES: u64 = 16;
/// GGUF magic (`GGUF` little-endian ASCII).
const GGUF_MAGIC: &[u8; 4] = b"GGUF";

/// Prep backend: accepts config + on-disk GGUF checks; chat/probe report unlinked FFI.
pub struct LlamaCppBackend {
    config: LlamaModelConfig,
}

impl LlamaCppBackend {
    /// Build from config without touching the filesystem yet.
    pub fn prep(config: LlamaModelConfig) -> Self {
        Self { config }
    }

    /// Validate the model file exists and looks like GGUF, then return a stub backend.
    pub fn open(config: LlamaModelConfig) -> Result<Self, AiError> {
        validate_gguf_path(&config.model_path)?;
        info!(
            "ai-llama prepared model {} ({})",
            config.resolved_model_id(),
            config.model_path.display()
        );
        Ok(Self { config })
    }

    pub fn config(&self) -> &LlamaModelConfig {
        &self.config
    }

    fn unavailable() -> AiError {
        AiError::BackendUnavailable {
            detail: "llama.cpp FFI not linked yet (ai-llama Phase 3 stub); \
                     use Ollama or LM Studio via ai-core for local chat"
                .into(),
        }
    }
}

impl AiBackend for LlamaCppBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::LlamaCpp
    }

    fn name(&self) -> &str {
        "llama.cpp"
    }

    fn probe(&self) -> Result<(), AiError> {
        validate_gguf_path(&self.config.model_path)?;
        Err(Self::unavailable())
    }

    fn list_models(&self) -> Result<Vec<ModelInfo>, AiError> {
        validate_gguf_path(&self.config.model_path)?;
        Ok(vec![ModelInfo {
            id: self.config.resolved_model_id(),
            detail: Some(format!(
                "gguf stub; n_ctx={} n_gpu_layers={}",
                self.config.n_ctx, self.config.n_gpu_layers
            )),
        }])
    }

    fn chat(&self, _request: &ChatRequest) -> Result<ChatResponse, AiError> {
        validate_gguf_path(&self.config.model_path)?;
        Err(Self::unavailable())
    }
}

/// Ensure `path` exists, has a `.gguf` extension, and starts with the GGUF magic.
pub fn validate_gguf_path(path: impl AsRef<Path>) -> Result<PathBuf, AiError> {
    let path = path.as_ref();
    if !path.is_file() {
        return Err(AiError::ModelNotFound {
            path: path.to_path_buf(),
        });
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext != "gguf" {
        return Err(AiError::Backend(format!(
            "expected .gguf model file, got {}",
            path.display()
        )));
    }
    let meta = fs::metadata(path)?;
    if meta.len() < MIN_GGUF_BYTES {
        return Err(AiError::Backend(format!(
            "model file too small to be GGUF: {}",
            path.display()
        )));
    }
    let mut magic = [0u8; 4];
    let mut file = fs::File::open(path)?;
    use std::io::Read;
    file.read_exact(&mut magic)?;
    if &magic != GGUF_MAGIC {
        return Err(AiError::Backend(format!(
            "file is not GGUF (bad magic): {}",
            path.display()
        )));
    }
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn rejects_missing_file() {
        let err = validate_gguf_path("/no/such/model.gguf").unwrap_err();
        assert!(matches!(err, AiError::ModelNotFound { .. }));
    }

    #[test]
    fn accepts_minimal_gguf_fixture() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("toy.gguf");
        let mut f = fs::File::create(&path).unwrap();
        f.write_all(b"GGUF").unwrap();
        f.write_all(&[0u8; 32]).unwrap();
        validate_gguf_path(&path).unwrap();

        let backend = LlamaCppBackend::open(LlamaModelConfig::new(&path)).unwrap();
        let models = backend.list_models().unwrap();
        assert_eq!(models[0].id, "toy");
        assert!(matches!(
            backend.chat(&ChatRequest::new("toy", vec![])),
            Err(AiError::BackendUnavailable { .. })
        ));
    }

    #[test]
    fn rejects_wrong_magic() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fake.gguf");
        fs::write(&path, b"NOTG................").unwrap();
        let err = validate_gguf_path(&path).unwrap_err();
        assert!(matches!(err, AiError::Backend(_)));
    }
}
