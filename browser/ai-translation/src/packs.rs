/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! On-demand language pack install / list / remove.
//!
//! Packs are **not** shipped in the base installer. Users (or a later download
//! helper) install Mozilla-style Bergamot/Marian model directories under the
//! profile `translation/packs/` tree.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::bergamot::{self, BergamotPackFiles};
use crate::error::TranslationError;
use crate::lang::LanguagePair;

/// Declared status of an installed pack.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackStatus {
    Ready,
    Incomplete,
}

/// On-disk manifest written next to model files.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PackManifest {
    pub schema_version: u32,
    pub source: String,
    pub target: String,
    pub engine: String,
    pub installed_at: i64,
    #[serde(default)]
    pub model_files: Vec<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

impl PackManifest {
    pub const SCHEMA_VERSION: u32 = 1;
    pub const ENGINE_BERGAMOT: &'static str = "bergamot-marian";

    pub fn for_pair(pair: &LanguagePair, files: &[String]) -> Self {
        Self {
            schema_version: Self::SCHEMA_VERSION,
            source: pair.source.as_str().to_owned(),
            target: pair.target.as_str().to_owned(),
            engine: Self::ENGINE_BERGAMOT.to_owned(),
            installed_at: unix_now(),
            model_files: files.to_vec(),
            notes: None,
        }
    }
}

/// Installed pack summary for UI / diagnostics.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstalledPack {
    pub pair: LanguagePair,
    pub path: PathBuf,
    pub status: PackStatus,
    pub engine: String,
}

/// Manages Bergamot/Marian language packs under a packs root directory.
pub struct LanguagePackManager {
    root: PathBuf,
}

impl LanguagePackManager {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, TranslationError> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn pack_dir(&self, pair: &LanguagePair) -> PathBuf {
        self.root.join(pair.key())
    }

    pub fn manifest_path(pack_dir: &Path) -> PathBuf {
        pack_dir.join("manifest.json")
    }

    /// Whether a ready pack exists for `pair`.
    pub fn is_installed(&self, pair: &LanguagePair) -> bool {
        matches!(
            self.inspect(pair),
            Ok(Some(InstalledPack {
                status: PackStatus::Ready,
                ..
            }))
        )
    }

    pub fn require_installed(&self, pair: &LanguagePair) -> Result<InstalledPack, TranslationError> {
        match self.inspect(pair)? {
            Some(pack) if pack.status == PackStatus::Ready => Ok(pack),
            Some(_) => Err(TranslationError::PackInvalid {
                path: self.pack_dir(pair),
                reason: "pack incomplete or missing required Bergamot files".into(),
            }),
            None => Err(TranslationError::PackNotInstalled {
                pair: pair.key(),
            }),
        }
    }

    pub fn inspect(
        &self,
        pair: &LanguagePair,
    ) -> Result<Option<InstalledPack>, TranslationError> {
        let path = self.pack_dir(pair);
        if !path.is_dir() {
            return Ok(None);
        }
        let status = if bergamot::validate_pack_dir(&path).is_ok() {
            PackStatus::Ready
        } else {
            PackStatus::Incomplete
        };
        let engine = read_manifest(&path)
            .ok()
            .flatten()
            .map(|m| m.engine)
            .unwrap_or_else(|| PackManifest::ENGINE_BERGAMOT.to_owned());
        Ok(Some(InstalledPack {
            pair: pair.clone(),
            path,
            status,
            engine,
        }))
    }

    pub fn list_installed(&self) -> Result<Vec<InstalledPack>, TranslationError> {
        let mut out = Vec::new();
        if !self.root.is_dir() {
            return Ok(out);
        }
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let Some(pair) = parse_pair_key(name) else {
                continue;
            };
            if let Some(pack) = self.inspect(&pair)? {
                out.push(pack);
            }
        }
        out.sort_by(|a, b| a.pair.cmp(&b.pair));
        Ok(out)
    }

    /// Install a pack by copying a prepared model directory into the profile.
    ///
    /// `source_dir` must already contain Bergamot/Marian files (see
    /// [`bergamot::BergamotPackFiles`]). Download/fetch is intentionally out of
    /// band so packs stay out of the installer and network policy stays explicit.
    pub fn install_from_directory(
        &self,
        pair: &LanguagePair,
        source_dir: &Path,
    ) -> Result<InstalledPack, TranslationError> {
        if self.is_installed(pair) {
            return Err(TranslationError::PackAlreadyInstalled {
                pair: pair.key(),
            });
        }
        let files = bergamot::validate_pack_dir(source_dir)?;
        let dest = self.pack_dir(pair);
        if dest.exists() {
            fs::remove_dir_all(&dest)?;
        }
        copy_dir_recursive(source_dir, &dest)?;

        let file_names = files.listed_names();
        let manifest = PackManifest::for_pair(pair, &file_names);
        let manifest_path = Self::manifest_path(&dest);
        fs::write(
            &manifest_path,
            serde_json::to_string_pretty(&manifest)?,
        )?;

        self.require_installed(pair)
    }

    /// Register an already-valid pack directory in place (e.g. tests / custom layout).
    pub fn register_existing(
        &self,
        pair: &LanguagePair,
        pack_dir: &Path,
    ) -> Result<InstalledPack, TranslationError> {
        let files = bergamot::validate_pack_dir(pack_dir)?;
        let dest = self.pack_dir(pair);
        if dest != pack_dir {
            if dest.exists() {
                fs::remove_dir_all(&dest)?;
            }
            copy_dir_recursive(pack_dir, &dest)?;
        }
        let manifest = PackManifest::for_pair(pair, &files.listed_names());
        fs::write(
            Self::manifest_path(&dest),
            serde_json::to_string_pretty(&manifest)?,
        )?;
        self.require_installed(pair)
    }

    pub fn uninstall(&self, pair: &LanguagePair) -> Result<bool, TranslationError> {
        let path = self.pack_dir(pair);
        if !path.exists() {
            return Ok(false);
        }
        fs::remove_dir_all(path)?;
        Ok(true)
    }
}

fn read_manifest(pack_dir: &Path) -> Result<Option<PackManifest>, TranslationError> {
    let path = LanguagePackManager::manifest_path(pack_dir);
    if !path.is_file() {
        return Ok(None);
    }
    let data = fs::read_to_string(path)?;
    Ok(Some(serde_json::from_str(&data)?))
}

fn parse_pair_key(key: &str) -> Option<LanguagePair> {
    // Keys look like `en-ru` or `zh-Hans-en` — split on last hyphen group carefully.
    // We try progressive splits: find a valid LanguageCode prefix then suffix.
    let parts: Vec<&str> = key.split('-').collect();
    if parts.len() < 2 {
        return None;
    }
    for split_at in 1..parts.len() {
        let source = parts[..split_at].join("-");
        let target = parts[split_at..].join("-");
        if let Ok(pair) = LanguagePair::parse(&source, &target) {
            return Some(pair);
        }
    }
    None
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &to)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

fn unix_now() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Helper used by tests / pack scaffolding.
pub fn write_minimal_bergamot_fixture(dir: &Path, pair: &LanguagePair) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let files = BergamotPackFiles::expected_names(pair);
    for name in files {
        fs::write(dir.join(&name), format!("fixture:{name}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn install_list_uninstall() {
        let tmp = tempdir().unwrap();
        let packs = LanguagePackManager::new(tmp.path().join("packs")).unwrap();
        let pair = LanguagePair::parse("en", "ru").unwrap();

        let src = tmp.path().join("src-pack");
        write_minimal_bergamot_fixture(&src, &pair).unwrap();

        let installed = packs.install_from_directory(&pair, &src).unwrap();
        assert_eq!(installed.status, PackStatus::Ready);
        assert!(packs.is_installed(&pair));
        assert_eq!(packs.list_installed().unwrap().len(), 1);

        assert!(packs.uninstall(&pair).unwrap());
        assert!(!packs.is_installed(&pair));
    }

    #[test]
    fn parses_script_pair_keys() {
        let pair = parse_pair_key("zh-Hans-en").unwrap();
        assert_eq!(pair.source.as_str(), "zh-Hans");
        assert_eq!(pair.target.as_str(), "en");
    }
}
