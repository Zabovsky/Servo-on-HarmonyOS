/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Translation string cache keyed by (language pair, content hash).

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

use crate::error::TranslationError;
use crate::lang::LanguagePair;

/// SHA-256 hex digest of UTF-8 source text.
pub fn content_hash(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// SQLite-backed translation cache.
pub struct TranslationCache {
    conn: Connection,
}

impl TranslationCache {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, TranslationError> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let cache = Self { conn };
        cache.migrate()?;
        Ok(cache)
    }

    pub fn open_in_memory() -> Result<Self, TranslationError> {
        let conn = Connection::open_in_memory()?;
        let cache = Self { conn };
        cache.migrate()?;
        Ok(cache)
    }

    fn migrate(&self) -> Result<(), TranslationError> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS translation_cache (
                pair TEXT NOT NULL,
                content_hash TEXT NOT NULL,
                source_text TEXT NOT NULL,
                translated_text TEXT NOT NULL,
                updated_at INTEGER NOT NULL,
                PRIMARY KEY (pair, content_hash)
            );
            CREATE INDEX IF NOT EXISTS idx_translation_cache_pair
                ON translation_cache(pair);",
        )?;
        Ok(())
    }

    pub fn get(
        &self,
        pair: &LanguagePair,
        source_text: &str,
    ) -> Result<Option<String>, TranslationError> {
        let hash = content_hash(source_text);
        let pair_key = pair.key();
        let translated: Option<String> = self
            .conn
            .query_row(
                "SELECT translated_text FROM translation_cache
                 WHERE pair = ?1 AND content_hash = ?2",
                params![pair_key, hash],
                |row| row.get(0),
            )
            .optional()?;
        Ok(translated)
    }

    pub fn put(
        &self,
        pair: &LanguagePair,
        source_text: &str,
        translated_text: &str,
    ) -> Result<(), TranslationError> {
        let hash = content_hash(source_text);
        let pair_key = pair.key();
        let updated_at = unix_now();
        self.conn.execute(
            "INSERT INTO translation_cache
                (pair, content_hash, source_text, translated_text, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(pair, content_hash) DO UPDATE SET
                source_text = excluded.source_text,
                translated_text = excluded.translated_text,
                updated_at = excluded.updated_at",
            params![pair_key, hash, source_text, translated_text, updated_at],
        )?;
        Ok(())
    }

    pub fn clear_pair(&self, pair: &LanguagePair) -> Result<usize, TranslationError> {
        let changed = self.conn.execute(
            "DELETE FROM translation_cache WHERE pair = ?1",
            params![pair.key()],
        )?;
        Ok(changed)
    }

    pub fn clear_all(&self) -> Result<usize, TranslationError> {
        let changed = self.conn.execute("DELETE FROM translation_cache", [])?;
        Ok(changed)
    }

    pub fn len(&self) -> Result<usize, TranslationError> {
        let count: i64 =
            self.conn
                .query_row("SELECT COUNT(*) FROM translation_cache", [], |row| row.get(0))?;
        Ok(count as usize)
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_cache() {
        let cache = TranslationCache::open_in_memory().unwrap();
        let pair = LanguagePair::parse("en", "ru").unwrap();
        assert!(cache.get(&pair, "Hello").unwrap().is_none());
        cache.put(&pair, "Hello", "Привет").unwrap();
        assert_eq!(
            cache.get(&pair, "Hello").unwrap().as_deref(),
            Some("Привет")
        );
        assert_eq!(cache.len().unwrap(), 1);
        assert_eq!(cache.clear_pair(&pair).unwrap(), 1);
        assert_eq!(cache.len().unwrap(), 0);
    }
}
