/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! BCP-47-ish language tags used for packs and cache keys.
//!
//! Phase 2 keeps tags simple: lowercase primary subtag (`en`, `ru`, `zh`) plus
//! optional script/region (`zh-Hans`, `pt-BR`). Full BCP-47 validation is out of scope.

use std::fmt;

use crate::error::TranslationError;

/// A normalized language tag for translation.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LanguageCode(String);

impl LanguageCode {
    /// Parse and normalize a language tag.
    pub fn parse(raw: &str) -> Result<Self, TranslationError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(TranslationError::InvalidLanguage(raw.to_owned()));
        }
        let mut parts = Vec::new();
        for (i, part) in trimmed.split('-').enumerate() {
            if part.is_empty() || !part.chars().all(|c| c.is_ascii_alphanumeric()) {
                return Err(TranslationError::InvalidLanguage(raw.to_owned()));
            }
            if i == 0 {
                if !(2..=3).contains(&part.len()) {
                    return Err(TranslationError::InvalidLanguage(raw.to_owned()));
                }
                parts.push(part.to_ascii_lowercase());
            } else if part.len() == 4 && part.chars().all(|c| c.is_ascii_alphabetic()) {
                // Script subtag: Title case (Hans).
                let mut chars = part.chars();
                let first = chars.next().unwrap().to_ascii_uppercase();
                let rest: String = chars.map(|c| c.to_ascii_lowercase()).collect();
                parts.push(format!("{first}{rest}"));
            } else {
                parts.push(part.to_ascii_uppercase());
            }
        }
        Ok(Self(parts.join("-")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LanguageCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Directed translation pair (source → target).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LanguagePair {
    pub source: LanguageCode,
    pub target: LanguageCode,
}

impl LanguagePair {
    pub fn new(source: LanguageCode, target: LanguageCode) -> Result<Self, TranslationError> {
        if source == target {
            return Err(TranslationError::InvalidLanguage(format!(
                "source and target must differ ({source})"
            )));
        }
        Ok(Self { source, target })
    }

    pub fn parse(source: &str, target: &str) -> Result<Self, TranslationError> {
        Self::new(LanguageCode::parse(source)?, LanguageCode::parse(target)?)
    }

    /// Stable directory / cache key: `en-ru`, `zh-Hans-en`.
    pub fn key(&self) -> String {
        format!("{}-{}", self.source.as_str(), self.target.as_str())
    }
}

impl fmt::Display for LanguagePair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.key())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_tags() {
        assert_eq!(LanguageCode::parse("EN").unwrap().as_str(), "en");
        assert_eq!(LanguageCode::parse("zh-hans").unwrap().as_str(), "zh-Hans");
        assert_eq!(LanguageCode::parse("pt-br").unwrap().as_str(), "pt-BR");
    }

    #[test]
    fn rejects_same_pair() {
        assert!(LanguagePair::parse("en", "en").is_err());
    }
}
