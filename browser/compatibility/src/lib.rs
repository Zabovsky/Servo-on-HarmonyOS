/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Local compatibility preferences: site host → preferred [`EngineKind`].
//!
//! Milestone 1 treats these as **hints** for manual switching / chrome; the
//! engine-manager may consult them when opening or switching tabs.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use engine_api::EngineKind;
use rusqlite::{Connection, OptionalExtension, params};
use url::Url;

/// How a preference was recorded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PreferenceSource {
    /// Explicit user choice (“always use … for this site”).
    User,
    /// Soft hint (future automatic policy).
    Hint,
}

impl PreferenceSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Hint => "hint",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "user" => Some(Self::User),
            "hint" => Some(Self::Hint),
            _ => None,
        }
    }
}

/// One stored site preference row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SiteEnginePreference {
    pub host: String,
    pub engine: EngineKind,
    pub source: PreferenceSource,
    pub updated_at: i64,
}

/// SQLite-backed compatibility database.
pub struct CompatibilityDb {
    conn: Connection,
}

impl CompatibilityDb {
    /// Open (or create) the database at `path`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, CompatibilityError> {
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    /// In-memory database for tests.
    pub fn open_in_memory() -> Result<Self, CompatibilityError> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<(), CompatibilityError> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS site_engine_prefs (
                host TEXT PRIMARY KEY NOT NULL COLLATE NOCASE,
                engine TEXT NOT NULL,
                source TEXT NOT NULL DEFAULT 'user',
                updated_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_site_engine_prefs_engine
                ON site_engine_prefs(engine);",
        )?;
        Ok(())
    }

    /// Look up the preferred engine for a host (exact match, case-insensitive).
    pub fn preferred_engine(&self, host: &str) -> Result<Option<EngineKind>, CompatibilityError> {
        let host = normalize_host(host)?;
        let engine: Option<String> = self
            .conn
            .query_row(
                "SELECT engine FROM site_engine_prefs WHERE host = ?1 COLLATE NOCASE",
                params![host],
                |row| row.get(0),
            )
            .optional()?;
        match engine {
            Some(name) => EngineKind::parse(&name)
                .ok_or_else(|| CompatibilityError::InvalidEngine(name))
                .map(Some),
            None => Ok(None),
        }
    }

    /// Convenience: extract host from a URL, then look up.
    pub fn preferred_engine_for_url(
        &self,
        url: &str,
    ) -> Result<Option<EngineKind>, CompatibilityError> {
        match host_from_url(url)? {
            Some(host) => self.preferred_engine(&host),
            None => Ok(None),
        }
    }

    /// Insert or replace a preference for `host`.
    pub fn set_preferred_engine(
        &self,
        host: &str,
        engine: EngineKind,
        source: PreferenceSource,
    ) -> Result<(), CompatibilityError> {
        let host = normalize_host(host)?;
        let updated_at = unix_now();
        self.conn.execute(
            "INSERT INTO site_engine_prefs (host, engine, source, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(host) DO UPDATE SET
                engine = excluded.engine,
                source = excluded.source,
                updated_at = excluded.updated_at",
            params![host, engine.as_str(), source.as_str(), updated_at],
        )?;
        Ok(())
    }

    pub fn clear_host(&self, host: &str) -> Result<bool, CompatibilityError> {
        let host = normalize_host(host)?;
        let changed = self
            .conn
            .execute(
                "DELETE FROM site_engine_prefs WHERE host = ?1 COLLATE NOCASE",
                params![host],
            )?;
        Ok(changed > 0)
    }

    pub fn list_all(&self) -> Result<Vec<SiteEnginePreference>, CompatibilityError> {
        let mut stmt = self.conn.prepare(
            "SELECT host, engine, source, updated_at
             FROM site_engine_prefs
             ORDER BY host COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |row| {
            let host: String = row.get(0)?;
            let engine: String = row.get(1)?;
            let source: String = row.get(2)?;
            let updated_at: i64 = row.get(3)?;
            Ok((host, engine, source, updated_at))
        })?;

        let mut out = Vec::new();
        for row in rows {
            let (host, engine, source, updated_at) = row?;
            let engine = EngineKind::parse(&engine)
                .ok_or_else(|| CompatibilityError::InvalidEngine(engine))?;
            let source = PreferenceSource::parse(&source).ok_or_else(|| {
                CompatibilityError::InvalidSource(source)
            })?;
            out.push(SiteEnginePreference {
                host,
                engine,
                source,
                updated_at,
            });
        }
        Ok(out)
    }
}

/// Extract a hostname suitable for preference keys.
pub fn host_from_url(url: &str) -> Result<Option<String>, CompatibilityError> {
    let parsed = Url::parse(url).map_err(|_| CompatibilityError::InvalidUrl(url.to_owned()))?;
    Ok(parsed.host_str().map(|h| h.to_ascii_lowercase()))
}

fn normalize_host(host: &str) -> Result<String, CompatibilityError> {
    let trimmed = host.trim().trim_end_matches('.');
    if trimmed.is_empty() || trimmed.contains('/') || trimmed.contains(':') {
        // Allow bracket-free IPv6 later; for v1 reject obvious non-hosts.
        if trimmed.contains('/') {
            return Err(CompatibilityError::InvalidHost(host.to_owned()));
        }
    }
    if trimmed.is_empty() {
        return Err(CompatibilityError::InvalidHost(host.to_owned()));
    }
    // Strip accidental scheme leftovers like "https://example.com"
    if let Ok(url) = Url::parse(trimmed) {
        if let Some(h) = url.host_str() {
            return Ok(h.to_ascii_lowercase());
        }
    }
    if let Ok(url) = Url::parse(&format!("https://{trimmed}")) {
        if let Some(h) = url.host_str() {
            return Ok(h.to_ascii_lowercase());
        }
    }
    Ok(trimmed.to_ascii_lowercase())
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Debug)]
pub enum CompatibilityError {
    Sqlite(rusqlite::Error),
    InvalidUrl(String),
    InvalidHost(String),
    InvalidEngine(String),
    InvalidSource(String),
}

impl std::fmt::Display for CompatibilityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sqlite(err) => write!(f, "compatibility db: {err}"),
            Self::InvalidUrl(url) => write!(f, "invalid URL: {url}"),
            Self::InvalidHost(host) => write!(f, "invalid host: {host}"),
            Self::InvalidEngine(name) => write!(f, "unknown engine in db: {name}"),
            Self::InvalidSource(name) => write!(f, "unknown preference source: {name}"),
        }
    }
}

impl std::error::Error for CompatibilityError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(err) => Some(err),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for CompatibilityError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preference() {
        let db = CompatibilityDb::open_in_memory().unwrap();
        assert_eq!(db.preferred_engine("example.com").unwrap(), None);

        db.set_preferred_engine("Example.COM", EngineKind::ArkWeb, PreferenceSource::User)
            .unwrap();
        assert_eq!(
            db.preferred_engine("example.com").unwrap(),
            Some(EngineKind::ArkWeb)
        );
        assert_eq!(
            db.preferred_engine_for_url("https://example.com/path?q=1")
                .unwrap(),
            Some(EngineKind::ArkWeb)
        );

        let listed = db.list_all().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].host, "example.com");
        assert_eq!(listed[0].engine, EngineKind::ArkWeb);

        assert!(db.clear_host("example.com").unwrap());
        assert_eq!(db.preferred_engine("example.com").unwrap(), None);
    }

    #[test]
    fn persists_to_tempfile() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("compatibility.sqlite");
        {
            let db = CompatibilityDb::open(&path).unwrap();
            db.set_preferred_engine("servo.org", EngineKind::Servo, PreferenceSource::Hint)
                .unwrap();
        }
        let db = CompatibilityDb::open(&path).unwrap();
        assert_eq!(
            db.preferred_engine("servo.org").unwrap(),
            Some(EngineKind::Servo)
        );
    }
}
