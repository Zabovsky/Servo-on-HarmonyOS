/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Offline page translation for the multi-engine browser.
//!
//! Uses **Bergamot / Marian** machine translation (not large LLMs). Phase 2
//! ships the product-layer API: language packs, string cache, DOM-preserving
//! text units, and a Bergamot backend placeholder until native FFI is linked.
//!
//! See `docs/browser/TRANSLATION.md`.

mod backend;
mod bergamot;
mod cache;
mod dom;
mod error;
mod lang;
mod packs;
mod service;

pub use backend::{DictionaryBackend, IdentityBackend, TranslationBackend};
pub use bergamot::{BergamotBackend, BergamotPackFiles, validate_pack_dir};
pub use cache::{TranslationCache, content_hash};
pub use dom::{
    DomApplyError, SkipReason, TextReplacement, TextUnit, TranslateBatchResult,
    apply_replacements_to_html, extract_text_units_from_html,
};
pub use error::TranslationError;
pub use lang::{LanguageCode, LanguagePair};
pub use packs::{
    InstalledPack, LanguagePackManager, PackManifest, PackStatus, write_minimal_bergamot_fixture,
};
pub use service::TranslationService;
