/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! High-level offline page translation: packs + cache + MT backend.

use std::path::Path;
use std::sync::Arc;

use browser_storage::ProfilePaths;
use log::info;

use crate::backend::TranslationBackend;
use crate::bergamot::BergamotBackend;
use crate::cache::TranslationCache;
use crate::dom::{
    TextReplacement, TextUnit, TranslateBatchResult, apply_replacements_to_html,
    extract_text_units_from_html,
};
use crate::error::TranslationError;
use crate::lang::LanguagePair;
use crate::packs::{InstalledPack, LanguagePackManager};

/// Coordinates language packs, string cache, and a Bergamot/Marian backend.
pub struct TranslationService {
    packs: LanguagePackManager,
    cache: TranslationCache,
    backend: Option<Arc<dyn TranslationBackend>>,
}

impl TranslationService {
    /// Open packs + cache under a browser profile.
    pub fn open_profile(paths: &ProfilePaths) -> Result<Self, TranslationError> {
        let translation = paths.ensure_translation_layout()?;
        let packs = LanguagePackManager::new(translation.packs_dir)?;
        let cache = TranslationCache::open(translation.cache_db)?;
        Ok(Self {
            packs,
            cache,
            backend: None,
        })
    }

    /// Explicit roots (tests / custom embeds).
    pub fn open(packs_root: impl AsRef<Path>, cache_db: impl AsRef<Path>) -> Result<Self, TranslationError> {
        Ok(Self {
            packs: LanguagePackManager::new(packs_root.as_ref())?,
            cache: TranslationCache::open(cache_db)?,
            backend: None,
        })
    }

    /// Inject a backend (dictionary / future FFI). When unset, translating a
    /// ready Bergamot pack uses [`BergamotBackend`] which validates files and
    /// reports that native inference is not linked yet.
    pub fn set_backend(&mut self, backend: Arc<dyn TranslationBackend>) {
        self.backend = Some(backend);
    }

    pub fn clear_backend(&mut self) {
        self.backend = None;
    }

    pub fn packs(&self) -> &LanguagePackManager {
        &self.packs
    }

    pub fn cache(&self) -> &TranslationCache {
        &self.cache
    }

    pub fn list_packs(&self) -> Result<Vec<InstalledPack>, TranslationError> {
        self.packs.list_installed()
    }

    /// Translate pre-extracted DOM text units (preferred engine bridge).
    pub fn translate_units(
        &self,
        pair: &LanguagePair,
        units: &[TextUnit],
    ) -> Result<TranslateBatchResult, TranslationError> {
        self.packs.require_installed(pair)?;

        let mut result = TranslateBatchResult::default();
        let mut pending_ids = Vec::new();
        let mut pending_texts = Vec::new();

        for unit in units {
            if !unit.is_translatable() {
                result.skipped += 1;
                continue;
            }
            if let Some(hit) = self.cache.get(pair, &unit.text)? {
                result.replacements.push(TextReplacement {
                    id: unit.id.clone(),
                    original: unit.text.clone(),
                    translated: hit,
                    from_cache: true,
                });
                result.cached += 1;
                continue;
            }
            pending_ids.push(unit.id.clone());
            pending_texts.push(unit.text.clone());
        }

        if pending_texts.is_empty() {
            return Ok(result);
        }

        let translated = self.run_backend(pair, &pending_texts)?;
        if translated.len() != pending_texts.len() {
            return Err(TranslationError::Backend(format!(
                "backend returned {} strings for {} inputs",
                translated.len(),
                pending_texts.len()
            )));
        }

        for ((id, original), translated_text) in pending_ids
            .into_iter()
            .zip(pending_texts.into_iter())
            .zip(translated.into_iter())
        {
            self.cache.put(pair, &original, &translated_text)?;
            result.replacements.push(TextReplacement {
                id,
                original,
                translated: translated_text,
                from_cache: false,
            });
            result.translated += 1;
        }

        info!(
            "translated {} units ({} cached, {} skipped) for {}",
            result.translated, result.cached, result.skipped, pair
        );
        Ok(result)
    }

    /// Convenience: extract → translate → apply for an HTML document string.
    pub fn translate_html(
        &self,
        pair: &LanguagePair,
        html: &str,
    ) -> Result<String, TranslationError> {
        let units = extract_text_units_from_html(html);
        let batch = self.translate_units(pair, &units)?;
        apply_replacements_to_html(html, &batch.replacements)
            .map_err(|_| TranslationError::Backend("DOM apply failed".into()))
    }

    fn run_backend(
        &self,
        pair: &LanguagePair,
        texts: &[String],
    ) -> Result<Vec<String>, TranslationError> {
        if let Some(backend) = &self.backend {
            return backend.translate_batch(pair, texts);
        }
        let pack = self.packs.require_installed(pair)?;
        let bergamot = BergamotBackend::open(pair.clone(), &pack.path)?;
        if bergamot.pair() != pair {
            return Err(TranslationError::Backend(format!(
                "Bergamot backend pair mismatch: {} vs {}",
                bergamot.pair(),
                pair
            )));
        }
        bergamot.translate_batch(pair, texts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::DictionaryBackend;
    use crate::packs::write_minimal_bergamot_fixture;
    use std::collections::HashMap;
    use tempfile::tempdir;

    #[test]
    fn pipeline_uses_cache_and_dictionary() {
        let tmp = tempdir().unwrap();
        let mut service = TranslationService::open(
            tmp.path().join("packs"),
            tmp.path().join("cache.sqlite"),
        )
        .unwrap();
        let pair = LanguagePair::parse("en", "ru").unwrap();
        let src = tmp.path().join("fixture");
        write_minimal_bergamot_fixture(&src, &pair).unwrap();
        service.packs().install_from_directory(&pair, &src).unwrap();

        let mut map = HashMap::new();
        map.insert("Hello".into(), "Привет".into());
        map.insert("World".into(), "Мир".into());
        service.set_backend(Arc::new(DictionaryBackend::new(pair.clone(), map)));

        let html = "<p>Hello</p><script>x()</script><p>World</p>";
        let out = service.translate_html(&pair, html).unwrap();
        assert!(out.contains("Привет"));
        assert!(out.contains("Мир"));
        assert!(out.contains("<script>x()</script>"));

        // Second pass should hit cache only (dictionary still fine).
        let units = extract_text_units_from_html(html);
        let batch = service.translate_units(&pair, &units).unwrap();
        assert_eq!(batch.translated, 0);
        assert_eq!(batch.cached, 2);
    }

    #[test]
    fn bergamot_backend_reports_unlinked() {
        let tmp = tempdir().unwrap();
        let service = TranslationService::open(
            tmp.path().join("packs"),
            tmp.path().join("cache.sqlite"),
        )
        .unwrap();
        let pair = LanguagePair::parse("en", "de").unwrap();
        let src = tmp.path().join("fixture");
        write_minimal_bergamot_fixture(&src, &pair).unwrap();
        service.packs().install_from_directory(&pair, &src).unwrap();

        let units = vec![TextUnit::translatable("1", "Hello")];
        let err = service.translate_units(&pair, &units).unwrap_err();
        assert!(matches!(err, TranslationError::BackendUnavailable { .. }));
    }
}
