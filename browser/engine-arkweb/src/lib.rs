/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Logical ArkWeb engine adapter.
//!
//! On HarmonyOS the live system [`Web`](https://developer.huawei.com) component is owned by
//! the HAP (`support/openharmony`). This crate mirrors navigation state so
//! `engine-manager` can switch tabs without depending on ArkTS or Servo internals.
//!
//! Desktop hosts can still create this adapter for manual-switch rehearsals; they do not
//! paint an ArkWeb surface (servoshell shows a stub panel instead).

use engine_api::{
    BrowserEngine, ContentRect, EngineCapabilities, EngineCreateConfig, EngineError, EngineFactory,
    EngineId, EngineKind, LoadState,
};

/// State mirror for an ArkWeb-backed tab.
#[derive(Debug)]
pub struct ArkWebEngine {
    id: EngineId,
    url: Option<String>,
    load_state: LoadState,
    can_go_back: bool,
    can_go_forward: bool,
    content_rect: ContentRect,
    scale_factor: f32,
    visible: bool,
    profile_dir: Option<String>,
}

impl ArkWebEngine {
    pub fn new(id: EngineId, config: EngineCreateConfig) -> Self {
        let url = config.url;
        let load_state = if url.is_some() {
            LoadState::Loading
        } else {
            LoadState::Idle
        };
        Self {
            id,
            url,
            load_state,
            can_go_back: false,
            can_go_forward: false,
            content_rect: config.content_rect,
            scale_factor: if config.scale_factor == 0.0 {
                1.0
            } else {
                config.scale_factor
            },
            visible: true,
            profile_dir: config.profile_dir,
        }
    }

    /// Isolated cookie / user-data path hint (not shared with Servo).
    pub fn profile_dir(&self) -> Option<&str> {
        self.profile_dir.as_deref()
    }

    /// Sync history affordances observed on the HAP `WebviewController`.
    pub fn set_history_state(&mut self, can_go_back: bool, can_go_forward: bool) {
        self.can_go_back = can_go_back;
        self.can_go_forward = can_go_forward;
    }

    /// Sync URL / load status observed on the HAP Web component.
    pub fn sync_from_host(&mut self, url: Option<String>, load_state: LoadState) {
        self.url = url;
        self.load_state = load_state;
    }
}

impl BrowserEngine for ArkWebEngine {
    fn id(&self) -> EngineId {
        self.id
    }

    fn kind(&self) -> EngineKind {
        EngineKind::ArkWeb
    }

    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities::arkweb_defaults()
    }

    fn load(&mut self, url: &str) -> Result<(), EngineError> {
        if url.is_empty() {
            return Err(EngineError::InvalidUrl(url.to_owned()));
        }
        self.url = Some(url.to_owned());
        self.load_state = LoadState::Loading;
        Ok(())
    }

    fn stop(&mut self) {
        self.load_state = LoadState::Idle;
    }

    fn reload(&mut self) {
        if self.url.is_some() {
            self.load_state = LoadState::Loading;
        }
    }

    fn go_back(&mut self) -> bool {
        self.can_go_back
    }

    fn go_forward(&mut self) -> bool {
        self.can_go_forward
    }

    fn can_go_back(&self) -> bool {
        self.can_go_back
    }

    fn can_go_forward(&self) -> bool {
        self.can_go_forward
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
}

/// Factory that creates [`ArkWebEngine`] instances.
///
/// Always reports available: the logical adapter works everywhere; the live
/// system Web surface is provided by the Harmony HAP when running on device.
#[derive(Debug, Default)]
pub struct ArkWebEngineFactory;

impl EngineFactory for ArkWebEngineFactory {
    fn kind(&self) -> EngineKind {
        EngineKind::ArkWeb
    }

    fn available(&self) -> bool {
        true
    }

    fn create(
        &self,
        id: EngineId,
        config: EngineCreateConfig,
    ) -> Result<Box<dyn BrowserEngine>, EngineError> {
        Ok(Box::new(ArkWebEngine::new(id, config)))
    }
}
