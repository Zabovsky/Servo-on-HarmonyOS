/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Prep / stub for in-process **llama.cpp** (GGUF) behind [`ai_core`].
//!
//! Phase 3 lands configuration, model-file validation, and an [`AiBackend`]
//! that reports [`AiError::BackendUnavailable`] until native FFI is linked.
//! Models stay on disk under the browser profile (`ai/models/`); nothing is
//! bundled in the installer.
//!
//! See `docs/browser/AI_CORE.md`.

mod backend;
mod config;

pub use backend::{LlamaCppBackend, validate_gguf_path};
pub use config::LlamaModelConfig;
