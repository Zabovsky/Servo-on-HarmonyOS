/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Per-tab engine selection and switch orchestration.

use std::collections::HashMap;

use engine_api::{
    BrowserEngine, ContentRect, EngineCreateConfig, EngineError, EngineFactory, EngineId,
    EngineKind, LoadState, PlaceholderEngine, TabId,
};
use engine_arkweb::ArkWebEngineFactory;
use engine_servo::{ServoEngine, ServoEngineFactory};
use log::{info, warn};

/// Outcome of a successful engine switch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchResult {
    pub tab: TabId,
    pub from: EngineKind,
    pub to: EngineKind,
    pub url: Option<String>,
    pub placeholder: bool,
}

struct TabEngineState {
    active_kind: EngineKind,
    preferred_kind: EngineKind,
    engine: Box<dyn BrowserEngine>,
    /// Preserved across switches so overlay engines (ArkWeb) can reattach.
    host_window: Option<engine_api::HostWindowHandle>,
    profile_dir: Option<String>,
}

/// Owns per-tab engine instances and registered factories.
pub struct EngineManager {
    tabs: HashMap<TabId, TabEngineState>,
    factories: HashMap<EngineKind, Box<dyn EngineFactory>>,
    next_tab_id: u64,
    next_engine_id: u64,
    default_kind: EngineKind,
    allow_placeholder_fallback: bool,
}

impl Default for EngineManager {
    fn default() -> Self {
        Self::new()
    }
}

impl EngineManager {
    pub fn new() -> Self {
        let mut manager = Self {
            tabs: HashMap::new(),
            factories: HashMap::new(),
            next_tab_id: 1,
            next_engine_id: 1,
            default_kind: EngineKind::Servo,
            allow_placeholder_fallback: true,
        };
        manager.register_factory(Box::new(ServoEngineFactory));
        manager.register_factory(Box::new(ArkWebEngineFactory));
        manager
    }

    pub fn set_allow_placeholder_fallback(&mut self, allow: bool) {
        self.allow_placeholder_fallback = allow;
    }

    pub fn register_factory(&mut self, factory: Box<dyn EngineFactory>) {
        self.factories.insert(factory.kind(), factory);
    }

    /// Remove a previously registered factory (tests / host teardown).
    pub fn unregister_factory(&mut self, kind: EngineKind) -> bool {
        self.factories.remove(&kind).is_some()
    }

    pub fn available_engines(&self) -> Vec<(EngineKind, bool)> {
        EngineKind::switch_candidates()
            .iter()
            .copied()
            .map(|kind| (kind, self.is_kind_available(kind)))
            .collect()
    }

    pub fn is_kind_available(&self, kind: EngineKind) -> bool {
        self.factories
            .get(&kind)
            .is_some_and(|factory| factory.available())
    }

    pub fn open_tab(&mut self, config: EngineCreateConfig) -> Result<TabId, EngineError> {
        let tab = TabId::new(self.next_tab_id);
        self.next_tab_id += 1;
        let host_window = config.host_window;
        let profile_dir = config.profile_dir.clone();
        let engine = self.create_engine(self.default_kind, config)?;
        self.tabs.insert(
            tab,
            TabEngineState {
                active_kind: self.default_kind,
                preferred_kind: self.default_kind,
                engine,
                host_window,
                profile_dir,
            },
        );
        Ok(tab)
    }

    /// Update the host window handle used when creating overlay engines.
    pub fn set_host_window(
        &mut self,
        tab: TabId,
        host_window: Option<engine_api::HostWindowHandle>,
    ) -> Result<(), EngineError> {
        let state = self
            .tabs
            .get_mut(&tab)
            .ok_or(EngineError::UnknownTab(tab))?;
        state.host_window = host_window;
        Ok(())
    }

    pub fn close_tab(&mut self, tab: TabId) {
        if let Some(mut state) = self.tabs.remove(&tab) {
            state.engine.set_visible(false);
        }
    }

    pub fn active_kind(&self, tab: TabId) -> Option<EngineKind> {
        self.tabs.get(&tab).map(|state| state.active_kind)
    }

    pub fn preferred_kind(&self, tab: TabId) -> Option<EngineKind> {
        self.tabs.get(&tab).map(|state| state.preferred_kind)
    }

    pub fn url(&self, tab: TabId) -> Option<String> {
        self.tabs.get(&tab).and_then(|state| state.engine.url())
    }

    pub fn is_placeholder(&self, tab: TabId) -> bool {
        self.tabs
            .get(&tab)
            .is_some_and(|state| state.engine.is_placeholder())
    }

    pub fn placeholder_message(&self, tab: TabId) -> Option<String> {
        self.tabs
            .get(&tab)
            .and_then(|state| state.engine.placeholder_message().map(str::to_owned))
    }

    pub fn uses_servo_surface(&self, tab: TabId) -> bool {
        self.tabs.get(&tab).is_some_and(|state| {
            state.active_kind == EngineKind::Servo && !state.engine.is_placeholder()
        })
    }

    pub fn with_engine_mut<R>(
        &mut self,
        tab: TabId,
        f: impl FnOnce(&mut dyn BrowserEngine) -> R,
    ) -> Result<R, EngineError> {
        let state = self
            .tabs
            .get_mut(&tab)
            .ok_or(EngineError::UnknownTab(tab))?;
        Ok(f(state.engine.as_mut()))
    }

    pub fn set_content_rect(&mut self, tab: TabId, rect: ContentRect) -> Result<(), EngineError> {
        self.with_engine_mut(tab, |engine| {
            engine.set_content_rect(rect);
        })
    }

    /// Update mirrored Servo navigation state from the host WebView.
    pub fn sync_servo_tab(
        &mut self,
        tab: TabId,
        url: Option<String>,
        load_state: LoadState,
        can_go_back: bool,
        can_go_forward: bool,
    ) -> Result<(), EngineError> {
        let state = self
            .tabs
            .get_mut(&tab)
            .ok_or(EngineError::UnknownTab(tab))?;
        if state.active_kind != EngineKind::Servo || state.engine.is_placeholder() {
            return Ok(());
        }

        let rect = state.engine.content_rect();
        let scale = state.engine.scale_factor();
        let visible = state.engine.visible();
        let id = state.engine.id();
        let host_window = state.host_window;
        let profile_dir = state.profile_dir.clone();
        let mut servo = ServoEngine::new(
            id,
            EngineCreateConfig {
                url: url.clone(),
                content_rect: rect,
                scale_factor: scale,
                profile_dir,
                host_window,
            },
        );
        servo.sync_from_host(url, load_state);
        servo.set_history_state(can_go_back, can_go_forward);
        servo.set_visible(visible);
        state.engine = Box::new(servo);
        Ok(())
    }

    /// Manual per-tab engine switch. Snapshots URL, tears down the previous
    /// instance, and creates the target (or a placeholder when the adapter is
    /// not registered yet).
    pub fn switch_engine(
        &mut self,
        tab: TabId,
        target: EngineKind,
    ) -> Result<SwitchResult, EngineError> {
        let Some(state) = self.tabs.get(&tab) else {
            return Err(EngineError::UnknownTab(tab));
        };
        let from = state.active_kind;
        if from == target && !state.engine.is_placeholder() {
            return Ok(SwitchResult {
                tab,
                from,
                to: target,
                url: state.engine.url(),
                placeholder: false,
            });
        }

        let url = state.engine.url();
        let content_rect = state.engine.content_rect();
        let scale_factor = state.engine.scale_factor();
        let config = EngineCreateConfig {
            url: url.clone(),
            content_rect,
            scale_factor,
            profile_dir: state.profile_dir.clone(),
            host_window: state.host_window,
        };

        let (engine, placeholder) = self.create_or_placeholder(target, config)?;

        let state = self.tabs.get_mut(&tab).expect("tab checked above");
        state.engine.set_visible(false);
        state.engine = engine;
        state.engine.set_visible(true);
        state.active_kind = target;
        state.preferred_kind = target;

        info!(
            "Switched tab {} from {from} to {target} (placeholder={placeholder})",
            tab.raw()
        );

        Ok(SwitchResult {
            tab,
            from,
            to: target,
            url,
            placeholder,
        })
    }

    pub fn cycle_engine(&mut self, tab: TabId) -> Result<SwitchResult, EngineError> {
        let current = self
            .active_kind(tab)
            .ok_or(EngineError::UnknownTab(tab))?;
        self.switch_engine(tab, current.next_manual_candidate())
    }

    fn create_or_placeholder(
        &mut self,
        kind: EngineKind,
        config: EngineCreateConfig,
    ) -> Result<(Box<dyn BrowserEngine>, bool), EngineError> {
        match self.create_engine(kind, config.clone()) {
            Ok(engine) => Ok((engine, false)),
            Err(error) if self.allow_placeholder_fallback => {
                warn!("Using placeholder for {kind}: {error}");
                let message = format!(
                    "{kind} adapter is not ready yet. Page state is paused; switch back to Servo to continue."
                );
                let id = self.allocate_engine_id();
                Ok((
                    Box::new(PlaceholderEngine::new(id, kind, config, message)),
                    true,
                ))
            },
            Err(error) => Err(error),
        }
    }

    fn create_engine(
        &mut self,
        kind: EngineKind,
        config: EngineCreateConfig,
    ) -> Result<Box<dyn BrowserEngine>, EngineError> {
        let available = self
            .factories
            .get(&kind)
            .map(|factory| {
                (
                    factory.available(),
                    factory.unavailable_reason().map(str::to_owned),
                )
            });
        match available {
            None => {
                return Err(EngineError::NotAvailable {
                    kind,
                    reason: "no factory registered".into(),
                });
            },
            Some((false, reason)) => {
                return Err(EngineError::NotAvailable {
                    kind,
                    reason: reason.unwrap_or_else(|| "factory reports unavailable".into()),
                });
            },
            Some((true, _)) => {},
        }

        let id = self.allocate_engine_id();
        let factory = self.factories.get(&kind).expect("checked above");
        factory.create(id, config)
    }

    fn allocate_engine_id(&mut self) -> EngineId {
        let id = EngineId::new(self.next_engine_id);
        self.next_engine_id += 1;
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_tabs_on_servo_by_default() {
        let mut manager = EngineManager::new();
        let tab = manager
            .open_tab(EngineCreateConfig {
                url: Some("https://example.com".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(manager.active_kind(tab), Some(EngineKind::Servo));
        assert!(manager.uses_servo_surface(tab));
    }

    #[test]
    fn manual_switch_to_arkweb_uses_real_adapter() {
        let mut manager = EngineManager::new();
        let tab = manager
            .open_tab(EngineCreateConfig {
                url: Some("https://example.com".into()),
                ..Default::default()
            })
            .unwrap();
        let result = manager.switch_engine(tab, EngineKind::ArkWeb).unwrap();
        assert_eq!(result.to, EngineKind::ArkWeb);
        assert!(!result.placeholder);
        assert!(!manager.uses_servo_surface(tab));
        assert_eq!(manager.url(tab).as_deref(), Some("https://example.com"));
        assert!(manager.is_kind_available(EngineKind::ArkWeb));
    }

    #[test]
    fn missing_factory_uses_placeholder_when_allowed() {
        let mut manager = EngineManager::new();
        // Drop ArkWeb so the switch falls back to PlaceholderEngine.
        assert!(manager.unregister_factory(EngineKind::ArkWeb));
        let tab = manager
            .open_tab(EngineCreateConfig {
                url: Some("https://example.com".into()),
                ..Default::default()
            })
            .unwrap();
        let result = manager.switch_engine(tab, EngineKind::ArkWeb).unwrap();
        assert!(result.placeholder);
        assert!(!manager.uses_servo_surface(tab));
    }

    #[test]
    fn switch_back_to_servo_restores_surface() {
        let mut manager = EngineManager::new();
        let tab = manager
            .open_tab(EngineCreateConfig {
                url: Some("https://example.com".into()),
                ..Default::default()
            })
            .unwrap();
        manager.switch_engine(tab, EngineKind::ArkWeb).unwrap();
        let result = manager.switch_engine(tab, EngineKind::Servo).unwrap();
        assert!(!result.placeholder);
        assert!(manager.uses_servo_surface(tab));
    }

    #[test]
    fn cycle_engine_rotates_when_multiple_candidates_exist() {
        let mut manager = EngineManager::new();
        let tab = manager.open_tab(EngineCreateConfig::default()).unwrap();
        let candidates = EngineKind::switch_candidates();
        if candidates.len() < 2 {
            let result = manager.cycle_engine(tab).unwrap();
            assert_eq!(result.to, EngineKind::Servo);
            return;
        }
        let first = manager.cycle_engine(tab).unwrap();
        assert_ne!(first.to, EngineKind::Servo);
        let second = manager.cycle_engine(tab).unwrap();
        assert_eq!(second.to, EngineKind::Servo);
    }

    #[test]
    fn rejecting_placeholder_surfaces_not_available() {
        let mut manager = EngineManager::new();
        assert!(manager.unregister_factory(EngineKind::ArkWeb));
        manager.set_allow_placeholder_fallback(false);
        let tab = manager.open_tab(EngineCreateConfig::default()).unwrap();
        let err = manager.switch_engine(tab, EngineKind::ArkWeb).unwrap_err();
        assert!(matches!(
            err,
            EngineError::NotAvailable {
                kind: EngineKind::ArkWeb,
                ..
            }
        ));
    }
}
