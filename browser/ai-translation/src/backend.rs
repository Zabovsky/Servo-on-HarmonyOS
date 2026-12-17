/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Pluggable MT backends. Production path is Bergamot/Marian; tests use maps.

use std::collections::HashMap;

use crate::error::TranslationError;
use crate::lang::LanguagePair;

/// Offline machine-translation backend (not an LLM chat API).
pub trait TranslationBackend: Send + Sync {
    fn name(&self) -> &str;

    /// Translate `texts` in order. Output length must match input length.
    fn translate_batch(
        &self,
        pair: &LanguagePair,
        texts: &[String],
    ) -> Result<Vec<String>, TranslationError>;
}

/// Deterministic dictionary backend for pipeline / cache tests.
pub struct DictionaryBackend {
    pair: LanguagePair,
    map: HashMap<String, String>,
}

impl DictionaryBackend {
    pub fn new(pair: LanguagePair, map: HashMap<String, String>) -> Self {
        Self { pair, map }
    }
}

impl TranslationBackend for DictionaryBackend {
    fn name(&self) -> &str {
        "dictionary"
    }

    fn translate_batch(
        &self,
        pair: &LanguagePair,
        texts: &[String],
    ) -> Result<Vec<String>, TranslationError> {
        if pair != &self.pair {
            return Err(TranslationError::Backend(format!(
                "dictionary backend is for {}, got {}",
                self.pair, pair
            )));
        }
        let mut out = Vec::with_capacity(texts.len());
        for text in texts {
            match self.map.get(text) {
                Some(translated) => out.push(translated.clone()),
                None => {
                    return Err(TranslationError::Backend(format!(
                        "no dictionary entry for {text:?}"
                    )));
                },
            }
        }
        Ok(out)
    }
}

/// Echo backend — returns source unchanged (wiring / DOM apply tests).
pub struct IdentityBackend;

impl TranslationBackend for IdentityBackend {
    fn name(&self) -> &str {
        "identity"
    }

    fn translate_batch(
        &self,
        _pair: &LanguagePair,
        texts: &[String],
    ) -> Result<Vec<String>, TranslationError> {
        Ok(texts.to_vec())
    }
}
