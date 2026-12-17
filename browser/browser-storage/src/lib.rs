/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Profile directory layout for product-layer persistence.
//!
//! Engines keep isolated cookie / user-data trees under `engines/<kind>/`.
//! Compatibility prefs live in a single SQLite file at the profile root.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use engine_api::EngineKind;

const PRODUCT_DIR_NAME: &str = "ServoBrowser";

/// Resolved on-disk layout for one browser profile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProfilePaths {
    root: PathBuf,
}

impl ProfilePaths {
    /// Default local profile: `%LOCALAPPDATA%/ServoBrowser` (or platform equivalent).
    pub fn default_profile() -> io::Result<Self> {
        let base = dirs::data_local_dir().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "could not resolve local data directory",
            )
        })?;
        Self::from_root(base.join(PRODUCT_DIR_NAME))
    }

    /// Use an explicit profile root (tests / custom installs).
    pub fn from_root(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        fs::create_dir_all(root.join("engines"))?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// SQLite database for site → preferred engine prefs.
    pub fn compatibility_db(&self) -> PathBuf {
        self.root.join("compatibility.sqlite")
    }

    /// Root for offline translation (packs + cache).
    pub fn translation_root(&self) -> PathBuf {
        self.root.join("translation")
    }

    /// Bergamot/Marian language packs (`translation/packs/<pair>/`).
    pub fn translation_packs_dir(&self) -> PathBuf {
        self.translation_root().join("packs")
    }

    /// SQLite cache for translated strings.
    pub fn translation_cache_db(&self) -> PathBuf {
        self.translation_root().join("cache.sqlite")
    }

    /// Ensure translation directories exist and return their paths.
    pub fn ensure_translation_layout(&self) -> io::Result<TranslationPaths> {
        let root = self.translation_root();
        let packs_dir = self.translation_packs_dir();
        fs::create_dir_all(&packs_dir)?;
        Ok(TranslationPaths {
            root,
            packs_dir,
            cache_db: self.translation_cache_db(),
        })
    }

    /// Root for optional local AI (models + config). Models are user-provided.
    pub fn ai_root(&self) -> PathBuf {
        self.root.join("ai")
    }

    /// Directory for GGUF / other on-disk models (`ai/models/`).
    pub fn ai_models_dir(&self) -> PathBuf {
        self.ai_root().join("models")
    }

    /// Optional JSON config for AI backends (`ai/config.json`).
    pub fn ai_config_path(&self) -> PathBuf {
        self.ai_root().join("config.json")
    }

    /// Ensure AI directories exist and return their paths.
    pub fn ensure_ai_layout(&self) -> io::Result<AiPaths> {
        let root = self.ai_root();
        let models_dir = self.ai_models_dir();
        fs::create_dir_all(&models_dir)?;
        Ok(AiPaths {
            root,
            models_dir,
            config_path: self.ai_config_path(),
        })
    }

    /// Isolated user-data / cookie directory for one engine kind.
    pub fn engine_profile(&self, kind: EngineKind) -> PathBuf {
        self.root.join("engines").join(kind.as_str().to_ascii_lowercase())
    }

    /// Ensure the engine profile directory exists and return it.
    pub fn ensure_engine_profile(&self, kind: EngineKind) -> io::Result<PathBuf> {
        let path = self.engine_profile(kind);
        fs::create_dir_all(&path)?;
        Ok(path)
    }
}

/// On-disk layout for offline translation under a profile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TranslationPaths {
    pub root: PathBuf,
    pub packs_dir: PathBuf,
    pub cache_db: PathBuf,
}

/// On-disk layout for optional local AI under a profile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AiPaths {
    pub root: PathBuf,
    pub models_dir: PathBuf,
    pub config_path: PathBuf,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_layout_under_explicit_root() {
        let dir = std::env::temp_dir().join(format!(
            "servo-browser-storage-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let paths = ProfilePaths::from_root(&dir).expect("profile");
        assert!(paths.root().is_dir());
        assert!(paths.root().join("engines").is_dir());
        assert_eq!(
            paths.compatibility_db(),
            dir.join("compatibility.sqlite")
        );
        let servo = paths.ensure_engine_profile(EngineKind::Servo).unwrap();
        assert!(servo.is_dir());
        let translation = paths.ensure_translation_layout().unwrap();
        assert!(translation.packs_dir.is_dir());
        assert_eq!(
            translation.cache_db,
            dir.join("translation").join("cache.sqlite")
        );
        let ai = paths.ensure_ai_layout().unwrap();
        assert!(ai.models_dir.is_dir());
        assert_eq!(ai.config_path, dir.join("ai").join("config.json"));
        let _ = fs::remove_dir_all(&dir);
    }
}
