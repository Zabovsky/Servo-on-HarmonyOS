/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Client settings window (egui) — product preferences including local AI.

use ai_core::{BackendKind, ProductAiSettings};
use browser_storage::ProfilePaths;
use egui::{self, RichText};

use super::gui::BrowserPalette;

/// Mutable state for the headed settings window.
pub(crate) struct SettingsUiState {
    pub open: bool,
    pub ai: ProductAiSettings,
    /// Parallel draft for `default_model` (Option ↔ TextEdit).
    pub default_model_draft: String,
    /// Parallel draft for `llama_model_path`.
    pub llama_path_draft: String,
    pub status: Option<String>,
    pub status_is_error: bool,
}

impl Default for SettingsUiState {
    fn default() -> Self {
        Self::load_or_default()
    }
}

impl SettingsUiState {
    pub fn load_or_default() -> Self {
        let ai = ProfilePaths::default_profile()
            .ok()
            .and_then(|paths| ProductAiSettings::load_from_profile(&paths).ok())
            .unwrap_or_default();
        Self::from_settings(ai)
    }

    fn from_settings(ai: ProductAiSettings) -> Self {
        Self {
            open: false,
            default_model_draft: ai.config.default_model.clone().unwrap_or_default(),
            llama_path_draft: ai
                .llama_model_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            ai,
            status: None,
            status_is_error: false,
        }
    }

    fn sync_drafts_into_ai(&mut self) {
        self.ai.config.default_model = if self.default_model_draft.trim().is_empty() {
            None
        } else {
            Some(self.default_model_draft.trim().to_string())
        };
        self.ai.llama_model_path = if self.llama_path_draft.trim().is_empty() {
            None
        } else {
            Some(std::path::PathBuf::from(self.llama_path_draft.trim()))
        };
    }

    fn reload(&mut self) {
        let next = Self::load_or_default();
        self.ai = next.ai;
        self.default_model_draft = next.default_model_draft;
        self.llama_path_draft = next.llama_path_draft;
        self.status = Some("Reloaded from profile.".into());
        self.status_is_error = false;
    }

    fn save(&mut self) {
        self.sync_drafts_into_ai();
        if let Err(err) = self.ai.validate_endpoints() {
            self.status = Some(err.to_string());
            self.status_is_error = true;
            return;
        }
        match ProfilePaths::default_profile() {
            Ok(paths) => match self.ai.save_to_profile(&paths) {
                Ok(()) => {
                    self.status = Some(format!(
                        "Saved to {}",
                        paths.ai_config_path().display()
                    ));
                    self.status_is_error = false;
                },
                Err(err) => {
                    self.status = Some(err.to_string());
                    self.status_is_error = true;
                },
            },
            Err(err) => {
                self.status = Some(format!("profile path: {err}"));
                self.status_is_error = true;
            },
        }
    }
}

/// Draw the settings window when open. Call every frame from the chrome update loop.
pub(crate) fn show_settings_window(ctx: &egui::Context, state: &mut SettingsUiState) {
    if !state.open {
        return;
    }

    let palette = BrowserPalette::nighttab();
    let mut open = state.open;
    egui::Window::new("Settings")
        .open(&mut open)
        .resizable(true)
        .default_width(460.0)
        .default_height(420.0)
        .show(ctx, |ui| {
            ui.heading(RichText::new("Local AI").color(palette.text));
            ui.label(
                RichText::new(
                    "Optional. Models are not shipped with the browser — point at Ollama, \
                     LM Studio, or a local GGUF file.",
                )
                .size(12.0)
                .color(palette.tab_text),
            );
            ui.add_space(8.0);

            ui.checkbox(
                &mut state.ai.enabled,
                RichText::new("Enable local AI features").color(palette.text),
            );

            ui.add_space(6.0);
            ui.label(RichText::new("Backend").color(palette.tab_text));
            egui::ComboBox::from_id_salt("ai_backend")
                .selected_text(state.ai.config.preferred_backend.as_str())
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut state.ai.config.preferred_backend,
                        BackendKind::Ollama,
                        "Ollama",
                    );
                    ui.selectable_value(
                        &mut state.ai.config.preferred_backend,
                        BackendKind::LmStudio,
                        "LM Studio",
                    );
                    ui.selectable_value(
                        &mut state.ai.config.preferred_backend,
                        BackendKind::LlamaCpp,
                        "llama.cpp (GGUF stub)",
                    );
                });

            ui.add_space(8.0);
            ui.label(RichText::new("Ollama base URL").color(palette.tab_text));
            ui.add(
                egui::TextEdit::singleline(&mut state.ai.config.ollama_base)
                    .desired_width(f32::INFINITY)
                    .hint_text("http://127.0.0.1:11434"),
            );

            ui.label(RichText::new("LM Studio base URL").color(palette.tab_text));
            ui.add(
                egui::TextEdit::singleline(&mut state.ai.config.lmstudio_base)
                    .desired_width(f32::INFINITY)
                    .hint_text("http://127.0.0.1:1234"),
            );

            ui.label(RichText::new("Default model id").color(palette.tab_text));
            ui.add(
                egui::TextEdit::singleline(&mut state.default_model_draft)
                    .desired_width(f32::INFINITY)
                    .hint_text("e.g. mistral"),
            );

            if state.ai.config.preferred_backend == BackendKind::LlamaCpp {
                ui.label(RichText::new("GGUF model path").color(palette.tab_text));
                ui.add(
                    egui::TextEdit::singleline(&mut state.llama_path_draft)
                        .desired_width(f32::INFINITY)
                        .hint_text(r"…\ai\models\model.gguf"),
                );
            }

            ui.add_space(6.0);
            ui.checkbox(
                &mut state.ai.config.allow_remote,
                RichText::new("Allow non-localhost AI endpoints")
                    .color(palette.text),
            )
            .on_hover_text(
                "Off by default. Only enable if you intentionally use a remote LLM host.",
            );

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::Button::new(RichText::new("Save").color(palette.text))
                            .fill(palette.accent)
                            .corner_radius(0.0),
                    )
                    .clicked()
                {
                    state.save();
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("Reload").color(palette.text))
                            .fill(palette.omnibox)
                            .corner_radius(0.0),
                    )
                    .clicked()
                {
                    state.reload();
                }
            });

            if let Some(status) = &state.status {
                let color = if state.status_is_error {
                    egui::Color32::from_rgb(0xE0, 0x6C, 0x75)
                } else {
                    palette.tab_text
                };
                ui.add_space(6.0);
                ui.label(RichText::new(status).size(12.0).color(color));
            }
        });
    state.open = open;
}
