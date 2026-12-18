/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use std::collections::{HashMap, HashSet};
#[cfg(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "macos"
))]
use std::fs;
#[cfg(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "macos"
))]
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dpi::PhysicalSize;
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{
    Button, FontDefinitions, Id, Key, Label, LayerId, Modifiers, Order, PaintCallback, Panel,
};
#[cfg(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "macos"
))]
use egui::{FontData, FontFamily};
use egui_glow::{CallbackFn, EguiGlow};
use egui_winit::EventResponse;
use euclid::{Length, Point2D, Rect, Scale, Size2D};
#[cfg(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "macos"
))]
use log::info;
use servo::{
    DeviceIndependentPixel, DevicePixel, EmbedderControlId, Image, LoadStatus,
    OffscreenRenderingContext, PixelFormat, RenderingContext, TooltipControl, WebView, WebViewId,
};
use url::Url;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::Window;

use engine_api::EngineKind;

use crate::desktop::event_loop::AppEvent;
use crate::desktop::headed_window::{self, TOOLTIP_DELAY};
use crate::desktop::webview_widget::WebViewWidget;
use crate::running_app_state::{RunningAppState, UserInterfaceCommand};
use crate::window::ServoShellWindow;

pub struct ActiveTooltip {
    id: EmbedderControlId,
    webview_id: WebViewId,
    text: String,
    shown_at: Instant,
}

/// The user interface of a headed servoshell. Currently this is implemented via
/// egui.
pub struct Gui {
    rendering_context: Rc<OffscreenRenderingContext>,
    context: EguiGlow,
    toolbar_height: Length<f32, DeviceIndependentPixel>,

    location: String,

    /// Whether the location has been edited by the user without clicking Go.
    location_dirty: bool,

    /// The [`LoadStatus`] of the active `WebView`.
    load_status: LoadStatus,

    /// The text to display in the status bar on the bottom of the window.
    status_text: Option<String>,

    pub tooltip: Option<ActiveTooltip>,

    /// Whether or not the current `WebView` can navigate backward.
    can_go_back: bool,

    /// Whether or not the current `WebView` can navigate forward.
    can_go_forward: bool,

    /// Handle to the GPU texture of the favicon.
    ///
    /// These need to be cached across egui draw calls.
    favicon_textures: HashMap<WebViewId, (egui::TextureHandle, egui::load::SizedTexture)>,

    /// A record of accessibility tree ids that correspond to extant WebViews and have already been
    /// sent to AccessKit. This is used to avoid focusing a grafted tree before it has been sent.
    /// Pruned at the end of each GUI update.
    sent_webview_accesskit_trees: HashSet<accesskit::TreeId>,

    /// AccessKit tree updates pending to be sent during the next call to [`Self::update`].
    /// This allows us to ensure that graft nodes are sent before the subtrees they graft.
    pending_accesskit_updates: Vec<accesskit::TreeUpdate>,

    /// Whether the [`WebViewWidget`] corresponding to the currently active [`WebView`] has keyboard
    /// focus within the egui interface. This remains `true` even if the application loses system
    /// focus, so that application focus can be re-set to the [`WebViewWidget`] once the application
    /// regains system focus.
    webview_widget_focused: bool,

    /// Client settings window (local AI and related product prefs).
    settings: crate::desktop::settings_ui::SettingsUiState,
}

fn truncate_with_ellipsis(input: &str, max_length: usize) -> String {
    if input.chars().count() > max_length {
        let truncated: String = input.chars().take(max_length.saturating_sub(1)).collect();
        format!("{}…", truncated)
    } else {
        input.to_string()
    }
}

/// nightTab-inspired chrome palette — neutral dark surface + accent blue.
#[derive(Clone, Copy)]
pub(crate) struct BrowserPalette {
    pub(crate) tab_strip: egui::Color32,
    pub(crate) toolbar: egui::Color32,
    pub(crate) omnibox: egui::Color32,
    pub(crate) text: egui::Color32,
    pub(crate) tab_text: egui::Color32,
    pub(crate) icon: egui::Color32,
    pub(crate) tab_hover: egui::Color32,
    pub(crate) icon_hover: egui::Color32,
    pub(crate) accent: egui::Color32,
}

impl BrowserPalette {
    pub(crate) fn nighttab() -> Self {
        Self {
            // Matches servo:newtab --bg
            tab_strip: egui::Color32::from_rgb(0x1E, 0x21, 0x28),
            // Matches servo:newtab --surface
            toolbar: egui::Color32::from_rgb(0x2A, 0x2E, 0x38),
            omnibox: egui::Color32::from_rgb(0x2A, 0x2E, 0x38),
            text: egui::Color32::from_rgb(0xF0, 0xF2, 0xF5),
            tab_text: egui::Color32::from_rgb(0x8B, 0x92, 0x9E),
            icon: egui::Color32::from_rgb(0xC3, 0xC8, 0xD0),
            tab_hover: egui::Color32::from_rgb(0x32, 0x37, 0x43),
            icon_hover: egui::Color32::from_rgb(0x32, 0x37, 0x43),
            accent: egui::Color32::from_rgb(0x1A, 0x8C, 0xFF),
        }
    }
}

fn apply_browser_theme(ctx: &egui::Context) {
    let palette = BrowserPalette::nighttab();
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            style.visuals.selection.bg_fill = egui::Color32::from_rgb(0x32, 0x37, 0x43);
            style.visuals.selection.stroke.color = palette.text;
            style.visuals.hyperlink_color = palette.accent;
            style.visuals.weak_text_color = Some(palette.icon);
            style.visuals.text_edit_bg_color = Some(palette.omnibox);
            style.visuals.extreme_bg_color = palette.omnibox;
            style.visuals.window_fill = palette.toolbar;
            style.visuals.panel_fill = palette.toolbar;
            // Compact square chrome to match the startpage tiles.
            style.visuals.window_corner_radius = egui::CornerRadius::same(0);
            style.visuals.menu_corner_radius = egui::CornerRadius::same(0);
            style.visuals.widgets.noninteractive.fg_stroke.color = palette.icon;
            style.visuals.widgets.inactive.fg_stroke.color = palette.icon;
            style.visuals.widgets.hovered.fg_stroke.color = palette.text;
            style.visuals.widgets.active.fg_stroke.color = palette.text;
            style.visuals.widgets.inactive.bg_stroke.width = 0.0;
            style.visuals.widgets.hovered.bg_stroke.width = 0.0;
            style.visuals.widgets.active.bg_stroke.width = 0.0;
            style.visuals.widgets.hovered.weak_bg_fill = palette.icon_hover;
            style.visuals.widgets.active.weak_bg_fill = palette.icon_hover;
            style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(0);
            style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(0);
            style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(0);
            style.visuals.widgets.hovered.expansion = 0.0;
            style.visuals.widgets.active.expansion = 0.0;
        });
    }
}

const TAB_MIN_WIDTH: f32 = 72.0;
const TAB_MAX_WIDTH: f32 = 180.0;
const TAB_HEIGHT: f32 = 28.0;
const TOOLBAR_HEIGHT: f32 = 30.0;

#[cfg(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "macos"
))]
fn load_cjk_fonts(font_candidates: &[(&str, &str)]) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let mut loaded_font_names = Vec::new();

    for (path_str, font_name) in font_candidates.iter() {
        let font_path = Path::new(path_str);
        if font_path.exists() {
            match fs::read(font_path) {
                Ok(bytes) => {
                    if !fonts.font_data.contains_key(*font_name) {
                        fonts
                            .font_data
                            .insert(font_name.to_string(), Arc::new(FontData::from_owned(bytes)));
                        loaded_font_names.push(font_name.to_string());
                        info!("Loaded font: {}", font_name);
                    }
                },
                Err(error) => {
                    info!("Failed to read font {}: {}", font_name, error);
                },
            }
        }
    }

    if !loaded_font_names.is_empty()
        && let Some(proportional) = fonts.families.get_mut(&FontFamily::Proportional)
    {
        proportional.append(&mut loaded_font_names);
    }

    fonts
}

#[cfg(target_os = "windows")]
fn configure_fonts() -> FontDefinitions {
    load_cjk_fonts(&[
        (r"C:\Windows\Fonts\malgun.ttf", "Malgun Gothic"), // Korean
        (r"C:\Windows\Fonts\msyh.ttc", "Microsoft YaHei"), // Chinese + Japanese
    ])
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn configure_fonts() -> FontDefinitions {
    load_cjk_fonts(&[
        (
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "Noto Sans CJK",
        ), // Ubuntu/Debian
        (
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "Noto Sans CJK",
        ), // Fedora/Arch
        // FreeBSD splits the Noto CJK fonts into regional subsets
        (
            "/usr/local/share/fonts/noto/NotoSansCJKhk-Regular.otf",
            "Noto Sans CJK HK",
        ),
        (
            "/usr/local/share/fonts/noto/NotoSansCJKjp-Regular.otf",
            "Noto Sans CJK JP",
        ),
        (
            "/usr/local/share/fonts/noto/NotoSansCJKkr-Regular.otf",
            "Noto Sans CJK KR",
        ),
        (
            "/usr/local/share/fonts/noto/NotoSansCJKsc-Regular.otf",
            "Noto Sans CJK SC",
        ),
        (
            "/usr/local/share/fonts/noto/NotoSansCJKtc-Regular.otf",
            "Noto Sans CJK TC",
        ),
        (
            "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
            "WenQuanYi Micro Hei",
        ), // common fallback
        (
            "/usr/local/share/fonts/wqy/wqy-microhei.ttc",
            "WenQuanYi Micro Hei",
        ), // FreeBSD
    ])
}

#[cfg(target_os = "macos")]
fn configure_fonts() -> FontDefinitions {
    load_cjk_fonts(&[
        (
            "/System/Library/Fonts/AppleSDGothicNeo.ttc",
            "Apple SD Gothic Neo",
        ), // Korean
        ("/System/Library/Fonts/STHeiti Medium.ttc", "STHeiti Medium"), // Chinese + Japanese
    ])
}

impl Drop for Gui {
    fn drop(&mut self) {
        self.rendering_context
            .make_current()
            .expect("Could not make window RenderingContext current");
        self.context.destroy();
    }
}

impl Gui {
    pub(crate) fn new(
        winit_window: &Window,
        event_loop: &ActiveEventLoop,
        event_loop_proxy: EventLoopProxy<AppEvent>,
        rendering_context: Rc<OffscreenRenderingContext>,
        initial_url: Url,
        device_pixel_override: Option<f32>,
    ) -> Self {
        rendering_context
            .make_current()
            .expect("Could not make window RenderingContext current");
        let mut context = EguiGlow::new(
            event_loop,
            rendering_context.glow_gl_api(),
            None,
            None,
            false,
        );

        let font_definitions = configure_fonts();
        context.egui_ctx.set_fonts(font_definitions);

        context
            .egui_winit
            .init_accesskit(event_loop, winit_window, event_loop_proxy);
        winit_window.set_visible(true);

        context.egui_ctx.options_mut(|options| {
            // Disable the builtin egui handlers for the Ctrl+Plus, Ctrl+Minus and Ctrl+0
            // shortcuts as they don't work well with servoshell's `device-pixel-ratio` CLI argument.
            options.zoom_with_keyboard = false;

            // nightTab chrome stays dark and keyboard-centered.
            options.fallback_theme = egui::Theme::Dark;

            options.zoom_factor = device_pixel_override.map_or(1.0, |device_pixel_override| {
                device_pixel_override / winit_window.scale_factor() as f32
            });
        });
        context.egui_ctx.set_theme(egui::ThemePreference::Dark);
        apply_browser_theme(&context.egui_ctx);

        Self {
            rendering_context,
            context,
            toolbar_height: Default::default(),
            location: initial_url.to_string(),
            location_dirty: false,
            load_status: LoadStatus::Complete,
            status_text: None,
            tooltip: None,
            can_go_back: false,
            can_go_forward: false,
            favicon_textures: Default::default(),
            sent_webview_accesskit_trees: Default::default(),
            pending_accesskit_updates: vec![],
            webview_widget_focused: false,
            settings: crate::desktop::settings_ui::SettingsUiState::load_or_default(),
        }
    }

    /// See [`webview_widget_focused`](#structfield.webview_widget_focused)
    pub(crate) fn webview_widget_focused(&self) -> bool {
        self.webview_widget_focused
    }

    /// See [`webview_widget_focused`](#structfield.webview_widget_focused)
    pub(crate) fn set_webview_widget_focused(&mut self, focused: bool) {
        self.webview_widget_focused = focused;
    }

    pub(crate) fn on_window_event(
        &mut self,
        winit_window: &Window,
        event: &WindowEvent,
    ) -> EventResponse {
        self.context.on_window_event(winit_window, event)
    }

    /// The height of the top toolbar of this user inteface ie the distance from the top of the
    /// window to the position of the `WebView`.
    pub(crate) fn toolbar_height(&self) -> Length<f32, DeviceIndependentPixel> {
        self.toolbar_height
    }

    /// Return true iff the given position is over the egui toolbar.
    pub(crate) fn is_in_egui_toolbar_rect(
        &self,
        position: Point2D<f32, DeviceIndependentPixel>,
    ) -> bool {
        position.y < self.toolbar_height.get()
    }

    /// Draws a Firefox-style tab: title + close button (middle-click also closes).
    fn browser_tab(
        ui: &mut egui::Ui,
        window: &ServoShellWindow,
        webview: WebView,
        width: f32,
    ) {
        let label = match (webview.page_title(), webview.url()) {
            (Some(title), _)
                if !title.is_empty() && title != "New Tab" && title != "Bento" && title != "nightTab" =>
            {
                title
            },
            (_, Some(url))
                if url.as_str().starts_with("servo:newtab") ||
                    url.as_str().contains("nighttab/index.html") =>
            {
                "New Tab".into()
            },
            (Some(title), _) if !title.is_empty() => title,
            (_, Some(url)) => url.to_string(),
            _ => "New Tab".into(),
        };

        let palette = BrowserPalette::nighttab();
        let active = window.active_webview().map(|webview| webview.id()) == Some(webview.id());
        let text_color = if active {
            palette.text
        } else {
            palette.tab_text
        };

        const CLOSE_BTN_WIDTH: f32 = 22.0;
        let mut tab_frame = egui::Frame::NONE
            .corner_radius(egui::CornerRadius::same(0))
            .inner_margin(egui::Margin::symmetric(8, 4))
            .begin(ui);
        let content_width = (width - 16.0).max(48.0);
        tab_frame.content_ui.set_width(content_width);
        tab_frame.content_ui.set_min_height(TAB_HEIGHT - 8.0);
        {
            let visuals = tab_frame.content_ui.visuals_mut();
            visuals.widgets.active.bg_stroke.width = 0.0;
            visuals.widgets.hovered.bg_stroke.width = 0.0;
            visuals.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
            visuals.widgets.hovered.weak_bg_fill = palette.icon_hover;
            visuals.widgets.active.weak_bg_fill = palette.icon_hover;
            visuals.selection.bg_fill = egui::Color32::TRANSPARENT;
            visuals.selection.stroke.color = text_color;
            visuals.widgets.active.expansion = 0.0;
            visuals.widgets.hovered.expansion = 0.0;
        }

        let title_width = (content_width - CLOSE_BTN_WIDTH - 4.0).max(24.0);
        let max_chars = ((title_width / 7.5).floor() as usize).clamp(1, 24);
        let tab = tab_frame
            .content_ui
            .add_sized(
                egui::vec2(title_width, 18.0),
                Button::selectable(
                    active,
                    egui::RichText::new(truncate_with_ellipsis(&label, max_chars))
                        .size(12.0)
                        .color(text_color),
                )
                .frame(false),
            )
            .on_hover_ui(|ui| {
                ui.label(&label);
            });

        let close_button = tab_frame.content_ui.add_sized(
            egui::vec2(CLOSE_BTN_WIDTH, 18.0),
            Button::new(
                egui::RichText::new("×")
                    .size(14.0)
                    .color(if active { palette.text } else { palette.tab_text }),
            )
            .fill(egui::Color32::TRANSPARENT)
            .frame(false),
        )
        .on_hover_text("Close tab");

        if close_button.clicked() || close_button.middle_clicked() || tab.middle_clicked() {
            window.queue_user_interface_command(UserInterfaceCommand::CloseWebView(webview.id()));
        } else if !active && tab.clicked() {
            window.activate_webview(webview.id());
        }

        let response = tab_frame.allocate_space(ui);
        tab_frame.frame.fill = if active {
            palette.toolbar
        } else if tab.hovered() || close_button.hovered() || response.hovered() {
            palette.tab_hover
        } else {
            egui::Color32::TRANSPARENT
        };
        tab_frame.end(ui);
    }

    /// Update the user interface, but do not paint the updated state.
    pub(crate) fn update(
        &mut self,
        _state: &RunningAppState,
        window: &ServoShellWindow,
        headed_window: &headed_window::HeadedWindow,
    ) {
        self.rendering_context
            .make_current()
            .expect("Could not make RenderingContext current");
        let Self {
            rendering_context,
            context,
            toolbar_height,
            location,
            location_dirty,
            favicon_textures,
            settings,
            status_text,
            tooltip,
            ..
        } = self;

        let winit_window = headed_window.winit_window();
        context.run(winit_window, |ctx| {
            load_pending_favicons(ctx, window, favicon_textures);

            // TODO: While in fullscreen add some way to mitigate the increased phishing risk
            // when not displaying the URL bar: https://github.com/servo/servo/issues/32443
            // Show toolbar unless fullscreen is from document (web API)
            if !headed_window.is_fullscreen_from_document() {
                let palette = BrowserPalette::nighttab();

                // Firefox-style tab strip: closable tabs + new-tab button (Ctrl+T / Ctrl+W too).
                let tab_strip = egui::Frame::NONE.fill(palette.tab_strip);
                Panel::top("tabs")
                    .exact_height(TAB_HEIGHT)
                    .frame(tab_strip)
                    .show_separator_line(false)
                    .show(ctx, |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.spacing_mut().button_padding = egui::vec2(0.0, 0.0);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            let webviews = window.webviews();
                            let count = webviews.len().max(1) as f32;
                            const NEW_TAB_BTN: f32 = 32.0;
                            let viewport_width =
                                (ui.available_width() - NEW_TAB_BTN).max(TAB_MIN_WIDTH);
                            let tab_width =
                                (viewport_width / count).clamp(TAB_MIN_WIDTH, TAB_MAX_WIDTH);
                            egui::ScrollArea::horizontal()
                                .scroll_bar_visibility(
                                    egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                )
                                .max_width(viewport_width)
                                .show(ui, |ui| {
                                    for (_id, webview) in window.webviews() {
                                        Self::browser_tab(ui, window, webview, tab_width);
                                    }
                                });
                            let new_tab_button = ui
                                .add_sized(
                                    egui::vec2(NEW_TAB_BTN, TAB_HEIGHT),
                                    Button::new(
                                        egui::RichText::new("+")
                                            .size(16.0)
                                            .color(palette.icon),
                                    )
                                    .fill(egui::Color32::TRANSPARENT)
                                    .frame(false),
                                )
                                .on_hover_text("New tab (Ctrl+T)");
                            if new_tab_button.clicked() {
                                window.queue_user_interface_command(
                                    UserInterfaceCommand::NewWebView,
                                );
                            }
                        });
                    });

                // nightTab toolbar: engine badge + URL field.
                let toolbar = egui::Frame::NONE
                    .fill(palette.toolbar)
                    .inner_margin(egui::Margin::symmetric(10, 0));
                let toolbar_panel = Panel::top("toolbar")
                    .exact_height(TOOLBAR_HEIGHT)
                    .frame(toolbar)
                    .show_separator_line(false)
                    .show(ctx, |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            let engine_kind = window
                                .active_engine_kind()
                                .unwrap_or(EngineKind::Servo);
                            let engine_label = if window.active_engine_uses_servo_surface() {
                                engine_kind.as_str().to_owned()
                            } else {
                                format!("{}*", engine_kind.as_str())
                            };
                            let engine_button = ui
                                .add(
                                    Button::new(
                                        egui::RichText::new(engine_label)
                                            .size(11.0)
                                            .color(palette.text),
                                    )
                                    .fill(palette.omnibox)
                                    .corner_radius(0.0)
                                    .min_size(egui::vec2(64.0, TOOLBAR_HEIGHT - 8.0)),
                                )
                                .on_hover_text(
                                    "Click to switch engine for this tab (Servo ↔ ArkWeb)",
                                );
                            if engine_button.clicked() {
                                window.queue_user_interface_command(
                                    UserInterfaceCommand::CycleEngine,
                                );
                            }

                            let location_id = egui::Id::unique("location_input");
                            let on_newtab = (location.starts_with("servo:newtab") ||
                                location.contains("nighttab/index.html")) &&
                                !*location_dirty;
                            let hint = if on_newtab {
                                "Find bookmarks or search"
                            } else {
                                "Search or enter address"
                            };
                            // Show blank field on the startpage so the hint matches nightTab.
                            let mut display = if on_newtab {
                                String::new()
                            } else {
                                location.clone()
                            };
                            const SETTINGS_BTN_WIDTH: f32 = 32.0;
                            let location_width =
                                (ui.available_width() - SETTINGS_BTN_WIDTH - 8.0).max(80.0);
                            let location_field = ui.add_sized(
                                egui::vec2(location_width, TOOLBAR_HEIGHT - 4.0),
                                egui::TextEdit::singleline(&mut display)
                                    .id(location_id)
                                    .hint_text(
                                        egui::RichText::new(hint).color(palette.tab_text),
                                    )
                                    .text_color(palette.text)
                                    .frame(
                                        egui::Frame::NONE
                                            .fill(palette.omnibox)
                                            .stroke(egui::Stroke::NONE)
                                            .corner_radius(0.0)
                                            .inner_margin(egui::Margin::symmetric(4, 4)),
                                    )
                                    .desired_width(location_width),
                            );
                            let select_len = display.len();
                            if location_field.changed() {
                                *location = display;
                                *location_dirty = true;
                            }

                            let settings_button = ui
                                .add(
                                    Button::new(
                                        egui::RichText::new("⚙")
                                            .size(16.0)
                                            .color(palette.icon),
                                    )
                                    .fill(egui::Color32::TRANSPARENT)
                                    .corner_radius(0.0)
                                    .min_size(egui::vec2(SETTINGS_BTN_WIDTH, TOOLBAR_HEIGHT - 8.0)),
                                )
                                .on_hover_text("Settings");
                            if settings_button.clicked() {
                                settings.open = !settings.open;
                            }

                            if ui.input(|i| {
                                if cfg!(target_os = "macos") {
                                    i.clone().consume_key(Modifiers::COMMAND, Key::L)
                                } else {
                                    i.clone().consume_key(Modifiers::COMMAND, Key::L)
                                        || i.clone().consume_key(Modifiers::ALT, Key::D)
                                }
                            }) {
                                location_field.request_focus();
                            }
                            if location_field.gained_focus()
                                && let Some(mut state) = TextEditState::load(ui.ctx(), location_id)
                            {
                                let end = if select_len == 0 {
                                    location.len()
                                } else {
                                    select_len
                                };
                                state.cursor.set_char_range(Some(CCursorRange::two(
                                    CCursor::new(0),
                                    CCursor::new(end),
                                )));
                                state.store(ui.ctx(), location_id);
                            }
                            if location_field.lost_focus()
                                && ui.input(|i| i.clone().key_pressed(Key::Enter))
                            {
                                window.queue_user_interface_command(UserInterfaceCommand::Go(
                                    location.clone(),
                                ));
                            }
                        });
                    });

                *toolbar_height = Length::new(toolbar_panel.response.rect.max.y);
            } else {
                *toolbar_height = Length::default();
            }

            // If the top parts of the GUI changed size, then update the size of the WebView and also
            // the size of its RenderingContext.
            let webview_rect = ctx.available_rect_before_wrap();
            headed_window.for_each_active_dialog(window, |dialog| dialog.update(ctx, webview_rect));

            let paint_servo_surface = window.active_engine_uses_servo_surface();

            // Some other widget may have claimed focus on this tick, so detect if the currently
            // focused egui widget is still a WebView.
            let focused_widget = ctx.memory(|memory| memory.focused());
            if focused_widget.is_some_and(|focused_widget| {
                !window
                    .webview_collection()
                    .values()
                    .any(|webview| egui::Id::unique(webview.id()) == focused_widget)
            }) {
                self.webview_widget_focused = false;
            }

            // Create a WebViewWidget for each webview, not just the active one, so that every
            // webview gets an AccessKit graft node. This prevents any TreeUpdates from inactive
            // webviews from causing a panic in AccessKit.
            let scale_factor =
                Scale::<_, DeviceIndependentPixel, DevicePixel>::new(ctx.pixels_per_point());
            let active_webview = window.active_webview();
            for (_, webview) in window.webviews() {
                let webview_active = active_webview.as_ref() == Some(&webview);
                let webview_contains_focus =
                    webview_active && self.webview_widget_focused && paint_servo_surface;

                // AccessKit will panic if we try to focus a graft node whose grafted tree hasn't
                // been sent yet, so we need to keep track of whether a TreeUpdate containing the
                // grafted tree has been sent before focusing the WebViewWidget if accessibility is
                // active.
                let tree_id_sent = webview
                    .accesskit_tree_id()
                    .is_none_or(|tree_id| self.sent_webview_accesskit_trees.contains(&tree_id));
                let can_take_focus =
                    webview_active && webview.focused() && tree_id_sent && paint_servo_surface;
                let panel = WebViewWidget::new(
                    webview.clone(),
                    scale_factor,
                    webview_rect,
                    webview_contains_focus,
                    can_take_focus,
                );

                // If focus moves into the WebView via keyboard or assistive technology, then we need
                // to update the GUI state to reflect that.
                if ctx.add(panel).gained_focus() {
                    self.webview_widget_focused = true;
                }
            }

            let size = Size2D::new(webview_rect.width(), webview_rect.height()) * scale_factor;
            if let Some(webview) = window.active_webview()
                && size != webview.size()
            {
                // `rect` is sized to just the WebView viewport, which is required by
                // `OffscreenRenderingContext` See:
                // <https://github.com/servo/servo/issues/38369#issuecomment-3138378527>
                webview.resize(PhysicalSize::new(size.width as u32, size.height as u32))
            }

            if !paint_servo_surface {
                let placeholder_palette = BrowserPalette::nighttab();
                let kind = window
                    .active_engine_kind()
                    .unwrap_or(EngineKind::ArkWeb);
                let message = window.active_engine_placeholder_message().unwrap_or_else(|| {
                    format!(
                        "{kind} is selected for this tab. The live system Web surface runs in the HarmonyOS HAP; desktop shows this stub only."
                    )
                });
                egui::Area::new(Id::unique("engine_placeholder"))
                    .order(Order::Middle)
                    .fixed_pos(webview_rect.min)
                    .show(ctx, |ui| {
                        ui.set_min_size(webview_rect.size());
                        egui::Frame::NONE
                            .fill(placeholder_palette.tab_strip)
                            .show(ui, |ui| {
                                ui.set_min_size(webview_rect.size());
                                ui.vertical_centered(|ui| {
                                    ui.add_space(webview_rect.height() * 0.28);
                                    ui.label(
                                        egui::RichText::new(format!("Engine: {kind}"))
                                            .size(22.0)
                                            .color(placeholder_palette.text),
                                    );
                                    ui.add_space(12.0);
                                    ui.label(
                                        egui::RichText::new(message)
                                            .size(14.0)
                                            .color(placeholder_palette.tab_text),
                                    );
                                    ui.add_space(18.0);
                                    if ui
                                        .add(
                                            Button::new(
                                                egui::RichText::new("Switch back to Servo")
                                                    .color(placeholder_palette.text),
                                            )
                                            .fill(placeholder_palette.accent)
                                            .corner_radius(0.0),
                                        )
                                        .clicked()
                                    {
                                        window.queue_user_interface_command(
                                            UserInterfaceCommand::SwitchEngine(EngineKind::Servo),
                                        );
                                    }
                                });
                            });
                    });
            }

            if let Some(status_text) = status_text.as_ref() {
                egui::Tooltip::always_open(
                    ctx.clone(),
                    LayerId::new(Order::Tooltip, Id::unique("tooltip")),
                    Id::unique("tooltip layer"),
                    webview_rect.left_bottom() + egui::vec2(8.0, -4.0),
                )
                .show(|ui| ui.add(Label::new(status_text.clone()).extend()));
            }

            if let Some(tooltip) = tooltip.as_ref()
                && tooltip.shown_at.elapsed() >= TOOLTIP_DELAY
            {
                egui::Tooltip::always_open(
                    ctx.clone(),
                    LayerId::new(Order::Tooltip, Id::unique("embedder_tooltip")),
                    Id::unique("embedder tooltip layer"),
                    webview_rect.right_bottom(),
                )
                .at_pointer()
                .show(|ui| ui.add(Label::new(tooltip.text.clone()).extend()));
            }

            if paint_servo_surface {
                window.repaint_webviews();

                if let Some(render_to_parent) = rendering_context.render_to_parent_callback() {
                    ctx.layer_painter(LayerId::background()).add(PaintCallback {
                        rect: webview_rect,
                        callback: Arc::new(CallbackFn::new(move |info, painter| {
                            let clip = info.viewport_in_pixels();
                            let rect_in_parent = Rect::new(
                                Point2D::new(clip.left_px, clip.from_bottom_px),
                                Size2D::new(clip.width_px, clip.height_px),
                            );
                            render_to_parent(painter.gl(), rect_in_parent)
                        })),
                    });
                }
            }

            crate::desktop::settings_ui::show_settings_window(ctx, settings);
        });

        // If any egui widget requested a repaint, also request a repaint for our
        // containing window. This allows egui widget to animate on their own.
        if self.context.egui_ctx.has_requested_repaint() {
            window.set_needs_repaint();
        }

        let adapter = self
            .context
            .egui_winit
            .accesskit
            .as_mut()
            .expect("guaranteed by Gui::new()");
        for tree_update in self.pending_accesskit_updates.drain(..) {
            let tree_id = tree_update.tree_id;
            adapter.update_if_active(|| tree_update);
            self.sent_webview_accesskit_trees.insert(tree_id);
        }

        // Prune any AccessKit tree ids which don't correspond to extant WebViews.
        self.sent_webview_accesskit_trees.retain(|tree_id| {
            window
                .webview_collection()
                .values()
                .any(|webview| webview.accesskit_tree_id() == Some(*tree_id))
        });
    }

    /// Paint the GUI, as of the last update.
    pub(crate) fn paint(&mut self, window: &Window) {
        self.rendering_context
            .make_current()
            .expect("Could not make RenderingContext current");
        self.rendering_context
            .parent_context()
            .prepare_for_rendering();
        self.context.paint(window);
        self.rendering_context.parent_context().present();
    }

    /// Updates the location field from the given [`RunningAppState`], unless the user has started
    /// editing it without clicking Go, returning true iff it has changed (needing an egui update).
    fn update_location_in_toolbar(&mut self, window: &ServoShellWindow) -> bool {
        // User edited without clicking Go?
        if self.location_dirty {
            return false;
        }

        let current_url_string = window
            .active_webview()
            .and_then(|webview| Some(webview.url()?.to_string()));
        match current_url_string {
            Some(location) if location != self.location => {
                self.location = location;
                true
            },
            _ => false,
        }
    }

    fn update_load_status(&mut self, window: &ServoShellWindow) -> bool {
        let state_status = window
            .active_webview()
            .map(|webview| webview.load_status())
            .unwrap_or(LoadStatus::Complete);
        let old_status = std::mem::replace(&mut self.load_status, state_status);
        let status_changed = old_status != self.load_status;

        // When the load status changes, we want the new changes to the URL to start
        // being reflected in the location bar.
        if status_changed {
            self.location_dirty = false;
        }

        status_changed
    }

    fn update_status_text(&mut self, window: &ServoShellWindow) -> bool {
        let engine_status = window.take_engine_status();
        let state_status = engine_status.or_else(|| {
            window
                .active_webview()
                .and_then(|webview| webview.status_text())
        });
        let old_status = std::mem::replace(&mut self.status_text, state_status);
        old_status != self.status_text
    }

    pub(crate) fn show_tooltip(&mut self, webview_id: WebViewId, control: &TooltipControl) {
        self.tooltip = Some(ActiveTooltip {
            id: control.id,
            webview_id,
            text: control.text.clone(),
            shown_at: Instant::now(),
        });
    }

    /// Clears the tooltip only if it is still the one identified by `id`, so a late hide
    /// for an old tooltip doesn't remove a newer one.
    pub(crate) fn hide_tooltip(&mut self, id: EmbedderControlId) -> bool {
        if self
            .tooltip
            .as_ref()
            .is_some_and(|tooltip| tooltip.id == id)
        {
            self.tooltip = None;
            return true;
        }
        false
    }

    /// restart the delay if a tooltip is waiting to be shown. Return true if this did.
    pub(crate) fn restart_pending_tooltip_delay(&mut self) -> bool {
        match self.tooltip {
            Some(ref mut tooltip) if tooltip.shown_at.elapsed() != Duration::from_millis(0) => {
                tooltip.shown_at = Instant::now();
                true
            },
            _ => false,
        }
    }

    pub(crate) fn dismiss_tooltips_for_webview(&mut self, webview_id: WebViewId) -> bool {
        if self
            .tooltip
            .as_ref()
            .is_some_and(|tooltip| tooltip.webview_id == webview_id)
        {
            self.tooltip = None;
            return true;
        }
        false
    }

    fn update_can_go_back_and_forward(&mut self, window: &ServoShellWindow) -> bool {
        let (can_go_back, can_go_forward) = window
            .active_webview()
            .map(|webview| (webview.can_go_back(), webview.can_go_forward()))
            .unwrap_or((false, false));
        let old_can_go_back = std::mem::replace(&mut self.can_go_back, can_go_back);
        let old_can_go_forward = std::mem::replace(&mut self.can_go_forward, can_go_forward);
        old_can_go_back != self.can_go_back || old_can_go_forward != self.can_go_forward
    }

    /// Updates all fields taken from the given [`ServoShellWindow`], such as the location field.
    /// Returns true iff the egui needs an update.
    pub(crate) fn update_webview_data(&mut self, window: &ServoShellWindow) -> bool {
        // Note: We must use the "bitwise OR" (|) operator here instead of "logical OR" (||)
        //       because logical OR would short-circuit if any of the functions return true.
        //       We want to ensure that all functions are called. The "bitwise OR" operator
        //       does not short-circuit.
        self.update_load_status(window)
            | self.update_location_in_toolbar(window)
            | self.update_status_text(window)
            | self.update_can_go_back_and_forward(window)
    }

    /// Returns true if a redraw is required after handling the provided event.
    pub(crate) fn handle_accesskit_event(
        &mut self,
        event: &egui_winit::accesskit_winit::WindowEvent,
    ) -> bool {
        match event {
            egui_winit::accesskit_winit::WindowEvent::InitialTreeRequested => {
                self.context.egui_ctx.enable_accesskit();
                true
            },
            egui_winit::accesskit_winit::WindowEvent::ActionRequested(req) => {
                self.context
                    .egui_winit
                    .on_accesskit_action_request(req.clone());
                true
            },
            egui_winit::accesskit_winit::WindowEvent::AccessibilityDeactivated => {
                self.context.egui_ctx.disable_accesskit();
                false
            },
        }
    }

    pub(crate) fn set_zoom_factor(&self, factor: f32) {
        self.context.egui_ctx.set_zoom_factor(factor);
    }

    pub(crate) fn notify_accessibility_tree_update(&mut self, tree_update: accesskit::TreeUpdate) {
        self.pending_accesskit_updates.push(tree_update);
    }
}

fn embedder_image_to_egui_image(image: &Image) -> egui::ColorImage {
    let width = image.width as usize;
    let height = image.height as usize;

    match image.format {
        PixelFormat::K8 => egui::ColorImage::from_gray([width, height], image.data()),
        PixelFormat::KA8 => {
            // Convert to rgba
            let (chunks, _) = image.data().as_chunks::<2>();
            let data: Vec<u8> = chunks
                .iter()
                .flat_map(|pixel| [pixel[0], pixel[0], pixel[0], pixel[1]])
                .collect();
            egui::ColorImage::from_rgba_unmultiplied([width, height], &data)
        },
        PixelFormat::RGB8 => egui::ColorImage::from_rgb([width, height], image.data()),
        PixelFormat::RGBA8 => {
            egui::ColorImage::from_rgba_unmultiplied([width, height], image.data())
        },
        PixelFormat::BGRA8 => {
            // Convert from BGRA to RGBA
            let (chunks, _) = image.data().as_chunks::<4>();
            let data: Vec<u8> = chunks
                .iter()
                .flat_map(|chunk| [chunk[2], chunk[1], chunk[0], chunk[3]])
                .collect();
            egui::ColorImage::from_rgba_unmultiplied([width, height], &data)
        },
    }
}

/// Uploads all favicons that have not yet been processed to the GPU.
fn load_pending_favicons(
    ctx: &egui::Context,
    window: &ServoShellWindow,
    texture_cache: &mut HashMap<WebViewId, (egui::TextureHandle, egui::load::SizedTexture)>,
) {
    for id in window.take_pending_favicon_loads() {
        let Some(webview) = window.webview_by_id(id) else {
            continue;
        };
        let Some(favicon) = webview.favicon() else {
            texture_cache.remove(&id);
            continue;
        };

        let egui_image = embedder_image_to_egui_image(&favicon);
        let handle = ctx.load_texture(format!("favicon-{id:?}"), egui_image, Default::default());
        let texture = egui::load::SizedTexture::new(
            handle.id(),
            egui::vec2(favicon.width as f32, favicon.height as f32),
        );

        // We don't need the handle anymore but we can't drop it either since that would cause
        // the texture to be freed.
        texture_cache.insert(id, (handle, texture));
    }
}
