/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Bergamot / Marian pack layout and native backend placeholder.
//!
//! Firefox-style Bergamot packs ship Marian INT8 models plus SentencePiece
//! vocab/lexicon files. This module validates that layout. The actual inference
//! FFI (`bergamot-translator`) is not linked yet — [`BergamotBackend`] returns
//! [`TranslationError::BackendUnavailable`] until a native/WASM bridge lands.

use std::fs;
use std::path::{Path, PathBuf};

use crate::backend::TranslationBackend;
use crate::error::TranslationError;
use crate::lang::LanguagePair;

/// Files expected inside one language-pair pack directory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BergamotPackFiles {
    pub model: PathBuf,
    pub vocab: PathBuf,
    pub lex: PathBuf,
}

impl BergamotPackFiles {
    /// Canonical relative file names for a pair (Firefox Bergamot-inspired).
    pub fn expected_names(pair: &LanguagePair) -> Vec<String> {
        let src = pair.source.as_str().replace('-', "");
        let tgt = pair.target.as_str().replace('-', "");
        let tag = format!("{src}{tgt}");
        vec![
            format!("model.{tag}.intgemm.alphas.bin"),
            format!("vocab.{tag}.spm"),
            format!("lex.50.50.{tag}.s2t.bin"),
        ]
    }

    pub fn listed_names(&self) -> Vec<String> {
        vec![
            file_name(&self.model),
            file_name(&self.vocab),
            file_name(&self.lex),
        ]
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_owned()
}

/// Validate that `pack_dir` contains the required Bergamot/Marian artifacts.
pub fn validate_pack_dir(pack_dir: &Path) -> Result<BergamotPackFiles, TranslationError> {
    if !pack_dir.is_dir() {
        return Err(TranslationError::PackInvalid {
            path: pack_dir.to_path_buf(),
            reason: "not a directory".into(),
        });
    }

    let model = find_file(pack_dir, &["model.", ".bin"])?;
    let vocab = find_file(pack_dir, &["vocab.", ".spm"])?;
    let lex = find_file(pack_dir, &["lex.", ".bin"])?;

    for path in [&model, &vocab, &lex] {
        let meta = fs::metadata(path).map_err(|err| TranslationError::PackInvalid {
            path: pack_dir.to_path_buf(),
            reason: format!("{}: {err}", path.display()),
        })?;
        if meta.len() == 0 {
            return Err(TranslationError::PackInvalid {
                path: pack_dir.to_path_buf(),
                reason: format!("{} is empty", path.display()),
            });
        }
    }

    Ok(BergamotPackFiles { model, vocab, lex })
}

fn find_file(dir: &Path, parts: &[&str]) -> Result<PathBuf, TranslationError> {
    let mut matches = Vec::new();
    for entry in fs::read_dir(dir).map_err(|err| TranslationError::PackInvalid {
        path: dir.to_path_buf(),
        reason: err.to_string(),
    })? {
        let entry = entry.map_err(|err| TranslationError::PackInvalid {
            path: dir.to_path_buf(),
            reason: err.to_string(),
        })?;
        if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if parts.iter().all(|p| lower.contains(&p.to_ascii_lowercase())) {
            matches.push(entry.path());
        }
    }
    match matches.len() {
        1 => Ok(matches.remove(0)),
        0 => Err(TranslationError::PackInvalid {
            path: dir.to_path_buf(),
            reason: format!("missing file matching {:?}", parts),
        }),
        _ => Err(TranslationError::PackInvalid {
            path: dir.to_path_buf(),
            reason: format!("ambiguous files matching {:?}: {matches:?}", parts),
        }),
    }
}

/// Native Bergamot translator bridge (not linked in Phase 2).
///
/// Holds resolved pack file paths so a future FFI layer can load models once.
pub struct BergamotBackend {
    pair: LanguagePair,
    files: BergamotPackFiles,
}

impl BergamotBackend {
    pub fn open(pair: LanguagePair, pack_dir: &Path) -> Result<Self, TranslationError> {
        let files = validate_pack_dir(pack_dir)?;
        Ok(Self { pair, files })
    }

    pub fn pair(&self) -> &LanguagePair {
        &self.pair
    }

    pub fn files(&self) -> &BergamotPackFiles {
        &self.files
    }
}

impl TranslationBackend for BergamotBackend {
    fn name(&self) -> &'static str {
        "bergamot-marian"
    }

    fn translate_batch(
        &self,
        _pair: &LanguagePair,
        texts: &[String],
    ) -> Result<Vec<String>, TranslationError> {
        let _ = &self.files;
        Err(TranslationError::BackendUnavailable {
            detail: format!(
                "Bergamot/Marian FFI not linked yet ({} segments for {}); \
                 pack files are validated and ready for a future native bridge",
                texts.len(),
                self.pair.key()
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packs::write_minimal_bergamot_fixture;
    use tempfile::tempdir;

    #[test]
    fn validates_fixture_layout() {
        let tmp = tempdir().unwrap();
        let pair = LanguagePair::parse("en", "de").unwrap();
        write_minimal_bergamot_fixture(tmp.path(), &pair).unwrap();
        let files = validate_pack_dir(tmp.path()).unwrap();
        assert!(files.model.ends_with("model.ende.intgemm.alphas.bin"));
    }
}
