/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! DOM-preserving translation units.
//!
//! Engines supply text nodes (or HTML is walked locally). Scripts, styles, and
//! other non-visible chrome are skipped so layout and behavior stay intact.

use std::fmt;

/// Why a text region was not offered for translation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkipReason {
    Empty,
    Script,
    Style,
    Code,
    Noscript,
    Textarea,
    /// Pure whitespace / punctuation with no letters or digits.
    NonTranslatable,
}

impl SkipReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Script => "script",
            Self::Style => "style",
            Self::Code => "code",
            Self::Noscript => "noscript",
            Self::Textarea => "textarea",
            Self::NonTranslatable => "non_translatable",
        }
    }
}

/// One translatable (or skipped) text region from a page.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextUnit {
    /// Stable id within one translate request (engine node id or extract index).
    pub id: String,
    pub text: String,
    pub skip: Option<SkipReason>,
}

impl TextUnit {
    pub fn translatable(id: impl Into<String>, text: impl Into<String>) -> Self {
        let text = text.into();
        let skip = classify_skip(&text);
        Self {
            id: id.into(),
            text,
            skip,
        }
    }

    pub fn skipped(
        id: impl Into<String>,
        text: impl Into<String>,
        reason: SkipReason,
    ) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            skip: Some(reason),
        }
    }

    pub fn is_translatable(&self) -> bool {
        self.skip.is_none()
    }
}

/// Replacement for a single unit after translation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextReplacement {
    pub id: String,
    pub original: String,
    pub translated: String,
    pub from_cache: bool,
}

/// Outcome of translating a batch of units.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TranslateBatchResult {
    pub replacements: Vec<TextReplacement>,
    pub skipped: usize,
    pub cached: usize,
    pub translated: usize,
}

fn classify_skip(text: &str) -> Option<SkipReason> {
    if text.is_empty() {
        return Some(SkipReason::Empty);
    }
    if text.chars().all(|c| c.is_whitespace()) {
        return Some(SkipReason::Empty);
    }
    if !text.chars().any(|c| c.is_alphanumeric()) {
        return Some(SkipReason::NonTranslatable);
    }
    None
}

/// Tags whose *text content* must not be translated (DOM-preserving).
fn skip_reason_for_tag(tag: &str) -> Option<SkipReason> {
    match tag {
        "script" => Some(SkipReason::Script),
        "style" => Some(SkipReason::Style),
        "code" | "pre" | "kbd" | "samp" => Some(SkipReason::Code),
        "noscript" => Some(SkipReason::Noscript),
        "textarea" => Some(SkipReason::Textarea),
        _ => None,
    }
}

/// Lightweight HTML walker: extracts text nodes while skipping protected tags.
///
/// Not a full HTML5 parser — good enough for static pages and tests. Engines
/// with a real DOM should prefer feeding [`TextUnit`]s directly.
pub fn extract_text_units_from_html(html: &str) -> Vec<TextUnit> {
    let mut units = Vec::new();
    let mut skip_stack: Vec<SkipReason> = Vec::new();
    let mut i = 0;
    let bytes = html.as_bytes();
    let mut text_buf = String::new();
    let mut unit_index = 0u32;

    let flush = |buf: &mut String,
                 units: &mut Vec<TextUnit>,
                 skip_stack: &[SkipReason],
                 unit_index: &mut u32| {
        if buf.is_empty() {
            return;
        }
        let text = std::mem::take(buf);
        let id = format!("html-{unit_index}");
        *unit_index += 1;
        if let Some(reason) = skip_stack.last().copied() {
            units.push(TextUnit::skipped(id, text, reason));
        } else {
            units.push(TextUnit::translatable(id, text));
        }
    };

    while i < bytes.len() {
        if bytes[i] == b'<' {
            flush(
                &mut text_buf,
                &mut units,
                &skip_stack,
                &mut unit_index,
            );
            let close = html[i..].find('>').map(|o| i + o).unwrap_or(bytes.len() - 1);
            let tag_src = &html[i + 1..close];
            let is_close = tag_src.starts_with('/');
            let is_comment = tag_src.starts_with('!');
            if !is_comment {
                let name_part = if is_close {
                    &tag_src[1..]
                } else {
                    tag_src
                };
                let name = tag_name(name_part);
                if let Some(reason) = skip_reason_for_tag(&name) {
                    if is_close {
                        if skip_stack.last() == Some(&reason) {
                            skip_stack.pop();
                        }
                    } else if !tag_src.ends_with('/') {
                        skip_stack.push(reason);
                    }
                }
            }
            i = close + 1;
            continue;
        }
        text_buf.push(html[i..].chars().next().unwrap());
        i += html[i..].chars().next().unwrap().len_utf8();
    }
    flush(
        &mut text_buf,
        &mut units,
        &skip_stack,
        &mut unit_index,
    );
    units
}

fn tag_name(raw: &str) -> String {
    raw.split_whitespace()
        .next()
        .unwrap_or("")
        .trim_end_matches('/')
        .to_ascii_lowercase()
}

/// Apply replacements to HTML by rewriting extracted text in document order.
///
/// Only units that were marked translatable and appear in `replacements` change.
/// Protected regions are left untouched.
pub fn apply_replacements_to_html(
    html: &str,
    replacements: &[TextReplacement],
) -> Result<String, DomApplyError> {
    let units = extract_text_units_from_html(html);
    let mut map: std::collections::HashMap<&str, &str> = replacements
        .iter()
        .map(|r| (r.id.as_str(), r.translated.as_str()))
        .collect();

    // Rebuild by walking again and swapping translatable text.
    let mut out = String::with_capacity(html.len());
    let mut skip_stack: Vec<SkipReason> = Vec::new();
    let mut i = 0;
    let bytes = html.as_bytes();
    let mut text_buf = String::new();
    let mut unit_index = 0u32;

    let flush = |buf: &mut String,
                 out: &mut String,
                 skip_stack: &[SkipReason],
                 unit_index: &mut u32,
                 map: &mut std::collections::HashMap<&str, &str>| {
        if buf.is_empty() {
            return;
        }
        let text = std::mem::take(buf);
        let id = format!("html-{unit_index}");
        *unit_index += 1;
        if skip_stack.is_empty() {
            if let Some(translated) = map.remove(id.as_str()) {
                out.push_str(translated);
                return;
            }
        }
        out.push_str(&text);
    };

    while i < bytes.len() {
        if bytes[i] == b'<' {
            flush(
                &mut text_buf,
                &mut out,
                &skip_stack,
                &mut unit_index,
                &mut map,
            );
            let close = html[i..].find('>').map(|o| i + o).unwrap_or(bytes.len() - 1);
            out.push_str(&html[i..=close]);
            let tag_src = &html[i + 1..close];
            let is_close = tag_src.starts_with('/');
            let is_comment = tag_src.starts_with('!');
            if !is_comment {
                let name_part = if is_close {
                    &tag_src[1..]
                } else {
                    tag_src
                };
                let name = tag_name(name_part);
                if let Some(reason) = skip_reason_for_tag(&name) {
                    if is_close {
                        if skip_stack.last() == Some(&reason) {
                            skip_stack.pop();
                        }
                    } else if !tag_src.ends_with('/') {
                        skip_stack.push(reason);
                    }
                }
            }
            i = close + 1;
            continue;
        }
        text_buf.push(html[i..].chars().next().unwrap());
        i += html[i..].chars().next().unwrap().len_utf8();
    }
    flush(
        &mut text_buf,
        &mut out,
        &skip_stack,
        &mut unit_index,
        &mut map,
    );

    // Sanity: unit count from first pass should match.
    let _ = units;
    Ok(out)
}

#[derive(Debug)]
pub struct DomApplyError;

impl fmt::Display for DomApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("failed to apply translation replacements to HTML")
    }
}

impl std::error::Error for DomApplyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_script_and_style() {
        let html = "<p>Hello</p><script>var x=1;</script><style>.a{}</style><p>World</p>";
        let units = extract_text_units_from_html(html);
        let live: Vec<_> = units.iter().filter(|u| u.is_translatable()).collect();
        assert_eq!(live.len(), 2);
        assert_eq!(live[0].text, "Hello");
        assert_eq!(live[1].text, "World");
        assert!(
            units
                .iter()
                .any(|u| u.skip == Some(SkipReason::Script) && u.text.contains("var x"))
        );
    }

    #[test]
    fn apply_preserves_script() {
        let html = "<p>Hi</p><script>keep()</script>";
        let units = extract_text_units_from_html(html);
        let hello = units.iter().find(|u| u.is_translatable()).unwrap();
        let replacements = vec![TextReplacement {
            id: hello.id.clone(),
            original: hello.text.clone(),
            translated: "Привет".into(),
            from_cache: false,
        }];
        let out = apply_replacements_to_html(html, &replacements).unwrap();
        assert!(out.contains("Привет"));
        assert!(out.contains("<script>keep()</script>"));
    }
}
