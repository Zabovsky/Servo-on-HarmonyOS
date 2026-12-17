/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Shared contract between the UI / engine-manager and concrete engines.

use std::error::Error;
use std::fmt;

/// Identifies which browser engine backs a tab.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum EngineKind {
    Servo,
    /// HarmonyOS / OpenHarmony system web engine (fallback for product builds).
    ArkWeb,
}

impl EngineKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Servo => "Servo",
            Self::ArkWeb => "ArkWeb",
        }
    }

    /// Parse a stored preference / wire value (case-insensitive).
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "servo" => Some(Self::Servo),
            "arkweb" | "ark" => Some(Self::ArkWeb),
            _ => None,
        }
    }

    /// Engines that can be offered for manual switching on this host OS.
    pub fn switch_candidates() -> &'static [EngineKind] {
        #[cfg(target_env = "ohos")]
        {
            &[Self::Servo, Self::ArkWeb]
        }
        #[cfg(not(target_env = "ohos"))]
        {
            // Desktop can rehearse the switch; live ArkWeb surface is Harmony HAP-only.
            &[Self::Servo, Self::ArkWeb]
        }
    }

    pub fn next_manual_candidate(self) -> EngineKind {
        let candidates = Self::switch_candidates();
        let idx = candidates
            .iter()
            .position(|kind| *kind == self)
            .unwrap_or(0);
        candidates[(idx + 1) % candidates.len()]
    }
}

impl fmt::Display for EngineKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Stable id for a live engine instance.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct EngineId(u64);

impl EngineId {
    pub fn new(raw: u64) -> Self {
        Self(raw)
    }

    pub fn raw(self) -> u64 {
        self.0
    }
}

/// Stable id for a browser tab known to the engine manager.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct TabId(u64);

impl TabId {
    pub fn new(raw: u64) -> Self {
        Self(raw)
    }

    pub fn raw(self) -> u64 {
        self.0
    }
}

/// Pixel rect in the window where the engine paints or overlays.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContentRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl ContentRect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// High-level load progress for chrome / manager decisions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum LoadState {
    #[default]
    Idle,
    Loading,
    Committed,
    Failed {
        message: String,
    },
}

/// Capability bits advertised by an adapter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EngineCapabilities {
    pub navigation: bool,
    pub history: bool,
    pub javascript: bool,
    pub isolated_cookies: bool,
}

impl EngineCapabilities {
    pub fn servo_defaults() -> Self {
        Self {
            navigation: true,
            history: true,
            javascript: true,
            isolated_cookies: true,
        }
    }

    pub fn arkweb_defaults() -> Self {
        Self {
            navigation: true,
            history: true,
            javascript: true,
            isolated_cookies: true,
        }
    }

    pub fn placeholder_defaults() -> Self {
        Self {
            navigation: true,
            history: false,
            javascript: false,
            isolated_cookies: true,
        }
    }
}

/// Opaque host window / surface identity for native overlays (e.g. ArkWeb).
///
/// Platform meaning is adapter-defined (`isize` raw handle).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HostWindowHandle {
    pub raw: isize,
}

impl HostWindowHandle {
    pub fn from_raw(raw: isize) -> Self {
        Self { raw }
    }

    pub fn raw(self) -> isize {
        self.raw
    }
}

/// Configuration used when creating an engine for a tab.
#[derive(Clone, Debug, Default)]
pub struct EngineCreateConfig {
    pub url: Option<String>,
    pub content_rect: ContentRect,
    pub scale_factor: f32,
    /// Engine-local profile / cookie jar path hint (not shared across engines).
    pub profile_dir: Option<String>,
    /// Parent window / surface for native overlays (ArkWeb and similar).
    pub host_window: Option<HostWindowHandle>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineError {
    NotAvailable {
        kind: EngineKind,
        reason: String,
    },
    UnknownTab(TabId),
    InvalidUrl(String),
    SwitchRejected(String),
    Internal(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAvailable { kind, reason } => {
                write!(f, "{kind} is not available: {reason}")
            },
            Self::UnknownTab(tab) => write!(f, "unknown tab {}", tab.raw()),
            Self::InvalidUrl(url) => write!(f, "invalid URL: {url}"),
            Self::SwitchRejected(reason) => write!(f, "engine switch rejected: {reason}"),
            Self::Internal(message) => write!(f, "engine error: {message}"),
        }
    }
}

impl Error for EngineError {}

/// Shared operations every adapter must support.
pub trait BrowserEngine {
    fn id(&self) -> EngineId;
    fn kind(&self) -> EngineKind;
    fn capabilities(&self) -> EngineCapabilities;

    fn load(&mut self, url: &str) -> Result<(), EngineError>;
    fn stop(&mut self);
    fn reload(&mut self);
    fn go_back(&mut self) -> bool;
    fn go_forward(&mut self) -> bool;
    fn can_go_back(&self) -> bool;
    fn can_go_forward(&self) -> bool;

    fn url(&self) -> Option<String>;
    fn load_state(&self) -> LoadState;

    fn set_content_rect(&mut self, rect: ContentRect);
    fn content_rect(&self) -> ContentRect;
    fn set_scale_factor(&mut self, scale: f32);
    fn scale_factor(&self) -> f32;

    fn set_visible(&mut self, visible: bool);
    fn visible(&self) -> bool;

    /// True when this instance is only a stand-in until a real adapter exists.
    fn is_placeholder(&self) -> bool {
        false
    }

    fn placeholder_message(&self) -> Option<&str> {
        None
    }
}

/// Lazy factory registered with the engine manager.
pub trait EngineFactory {
    fn kind(&self) -> EngineKind;
    fn available(&self) -> bool;
    fn unavailable_reason(&self) -> Option<&str> {
        None
    }
    fn create(
        &self,
        id: EngineId,
        config: EngineCreateConfig,
    ) -> Result<Box<dyn BrowserEngine>, EngineError>;
}

/// Stand-in engine used when a target adapter is not registered yet (manual switch stub).
pub struct PlaceholderEngine {
    id: EngineId,
    kind: EngineKind,
    url: Option<String>,
    load_state: LoadState,
    content_rect: ContentRect,
    scale_factor: f32,
    visible: bool,
    message: String,
}

impl PlaceholderEngine {
    pub fn new(
        id: EngineId,
        kind: EngineKind,
        config: EngineCreateConfig,
        message: impl Into<String>,
    ) -> Self {
        let url = config.url;
        let load_state = if url.is_some() {
            LoadState::Committed
        } else {
            LoadState::Idle
        };
        Self {
            id,
            kind,
            url,
            load_state,
            content_rect: config.content_rect,
            scale_factor: if config.scale_factor == 0.0 {
                1.0
            } else {
                config.scale_factor
            },
            visible: true,
            message: message.into(),
        }
    }
}

impl BrowserEngine for PlaceholderEngine {
    fn id(&self) -> EngineId {
        self.id
    }

    fn kind(&self) -> EngineKind {
        self.kind
    }

    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities::placeholder_defaults()
    }

    fn load(&mut self, url: &str) -> Result<(), EngineError> {
        if url.is_empty() {
            return Err(EngineError::InvalidUrl(url.to_owned()));
        }
        self.url = Some(url.to_owned());
        self.load_state = LoadState::Committed;
        Ok(())
    }

    fn stop(&mut self) {
        self.load_state = LoadState::Idle;
    }

    fn reload(&mut self) {
        if self.url.is_some() {
            self.load_state = LoadState::Committed;
        }
    }

    fn go_back(&mut self) -> bool {
        false
    }

    fn go_forward(&mut self) -> bool {
        false
    }

    fn can_go_back(&self) -> bool {
        false
    }

    fn can_go_forward(&self) -> bool {
        false
    }

    fn url(&self) -> Option<String> {
        self.url.clone()
    }

    fn load_state(&self) -> LoadState {
        self.load_state.clone()
    }

    fn set_content_rect(&mut self, rect: ContentRect) {
        self.content_rect = rect;
    }

    fn content_rect(&self) -> ContentRect {
        self.content_rect
    }

    fn set_scale_factor(&mut self, scale: f32) {
        self.scale_factor = scale;
    }

    fn scale_factor(&self) -> f32 {
        self.scale_factor
    }

    fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    fn visible(&self) -> bool {
        self.visible
    }

    fn is_placeholder(&self) -> bool {
        true
    }

    fn placeholder_message(&self) -> Option<&str> {
        Some(self.message.as_str())
    }
}
