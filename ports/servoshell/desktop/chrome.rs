/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Firefox-like desktop chrome: tab strip + navigation toolbar.
//! Tabs are rectangles with a small corner radius and shrink with the window.

use std::collections::HashMap;

use egui::{
    Align2, Color32, CornerRadius, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use servo::{WebView, WebViewId};
use winit::window::Window;

use crate::running_app_state::UserInterfaceCommand;
use crate::window::ServoShellWindow;
use engine_api::EngineKind;

/// Dark Firefox-like palette used by the shell and settings window.
#[derive(Clone, Copy)]
pub(crate) struct BrowserPalette {
    pub(crate) tab_strip: Color32,
    pub(crate) toolbar: Color32,
    pub(crate) omnibox: Color32,
    pub(crate) text: Color32,
    pub(crate) tab_text: Color32,
    pub(crate) icon: Color32,
    pub(crate) tab_hover: Color32,
    pub(crate) icon_hover: Color32,
    pub(crate) accent: Color32,
    pub(crate) tab_active: Color32,
    pub(crate) tab_inactive: Color32,
    pub(crate) separator: Color32,
    pub(crate) danger: Color32,
}

impl BrowserPalette {
    pub(crate) fn chrome() -> Self {
        Self {
            tab_strip: Color32::from_rgb(0x1C, 0x1B, 0x22),
            toolbar: Color32::from_rgb(0x2B, 0x2A, 0x33),
            omnibox: Color32::from_rgb(0x1C, 0x1B, 0x22),
            text: Color32::from_rgb(0xF9, 0xF9, 0xFA),
            tab_text: Color32::from_rgb(0xBF, 0xBF, 0xC6),
            icon: Color32::from_rgb(0xF9, 0xF9, 0xFA),
            tab_hover: Color32::from_rgb(0x3A, 0x39, 0x44),
            icon_hover: Color32::from_rgb(0x3A, 0x39, 0x44),
            accent: Color32::from_rgb(0x00, 0xDD, 0xFF),
            tab_active: Color32::from_rgb(0x12, 0x11, 0x16),
            tab_inactive: Color32::from_rgb(0x2A, 0x29, 0x32),
            separator: Color32::from_rgb(0x3A, 0x39, 0x44),
            danger: Color32::from_rgb(0xC4, 0x2B, 0x1C),
        }
    }

    pub(crate) fn nighttab() -> Self {
        Self::chrome()
    }
}

/// Window-dependent chrome sizes. Compact mode kicks in on narrow windows.
#[derive(Clone, Copy)]
pub(crate) struct ChromeMetrics {
    pub tab_strip_height: f32,
    pub toolbar_height: f32,
    pub tab_height: f32,
    pub tab_min_width: f32,
    pub tab_max_width: f32,
    pub tab_radius: u8,
    pub tab_gap: f32,
    pub new_tab_size: f32,
    pub nav_size: f32,
    pub caption_width: f32,
    pub omnibox_height: f32,
    pub omnibox_radius: u8,
    pub pad_h: f32,
    pub compact: bool,
}

impl ChromeMetrics {
    pub(crate) fn from_width(width: f32) -> Self {
        let compact = width < 760.0;
        let very_narrow = width < 520.0;
        if very_narrow {
            Self {
                tab_strip_height: 34.0,
                toolbar_height: 38.0,
                tab_height: 28.0,
                tab_min_width: 56.0,
                tab_max_width: 148.0,
                tab_radius: 4,
                tab_gap: 3.0,
                new_tab_size: 28.0,
                nav_size: 28.0,
                caption_width: 40.0,
                omnibox_height: 28.0,
                omnibox_radius: 5,
                pad_h: 6.0,
                compact: true,
            }
        } else if compact {
            Self {
                tab_strip_height: 36.0,
                toolbar_height: 40.0,
                tab_height: 30.0,
                tab_min_width: 72.0,
                tab_max_width: 176.0,
                tab_radius: 5,
                tab_gap: 4.0,
                new_tab_size: 30.0,
                nav_size: 30.0,
                caption_width: 42.0,
                omnibox_height: 30.0,
                omnibox_radius: 6,
                pad_h: 8.0,
                compact: true,
            }
        } else {
            Self {
                tab_strip_height: 40.0,
                toolbar_height: 44.0,
                tab_height: 32.0,
                tab_min_width: 96.0,
                tab_max_width: 220.0,
                tab_radius: 5,
                tab_gap: 4.0,
                new_tab_size: 32.0,
                nav_size: 32.0,
                caption_width: 46.0,
                omnibox_height: 32.0,
                omnibox_radius: 6,
                pad_h: 8.0,
                compact: false,
            }
        }
    }
}

pub(crate) fn apply_browser_theme(ctx: &egui::Context) {
    let palette = BrowserPalette::chrome();
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            style.visuals.selection.bg_fill = palette.icon_hover;
            style.visuals.selection.stroke.color = palette.text;
            style.visuals.hyperlink_color = palette.accent;
            style.visuals.weak_text_color = Some(palette.tab_text);
            style.visuals.text_edit_bg_color = Some(palette.omnibox);
            style.visuals.extreme_bg_color = palette.omnibox;
            style.visuals.window_fill = palette.toolbar;
            style.visuals.panel_fill = palette.toolbar;
            style.visuals.window_corner_radius = CornerRadius::same(6);
            style.visuals.menu_corner_radius = CornerRadius::same(6);
            style.visuals.widgets.noninteractive.fg_stroke.color = palette.icon;
            style.visuals.widgets.inactive.fg_stroke.color = palette.icon;
            style.visuals.widgets.hovered.fg_stroke.color = palette.text;
            style.visuals.widgets.active.fg_stroke.color = palette.text;
            style.visuals.widgets.inactive.bg_stroke.width = 0.0;
            style.visuals.widgets.hovered.bg_stroke.width = 0.0;
            style.visuals.widgets.active.bg_stroke.width = 0.0;
            style.visuals.widgets.hovered.weak_bg_fill = palette.icon_hover;
            style.visuals.widgets.active.weak_bg_fill = palette.icon_hover;
            style.visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
            style.visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
            style.visuals.widgets.active.corner_radius = CornerRadius::same(6);
            style.visuals.widgets.hovered.expansion = 0.0;
            style.visuals.widgets.active.expansion = 0.0;
            style.spacing.item_spacing = Vec2::new(4.0, 4.0);
            style.spacing.button_padding = Vec2::new(6.0, 4.0);
        });
    }
}

pub(crate) fn tab_label(webview: &WebView) -> String {
    match (webview.page_title(), webview.url()) {
        (Some(title), _)
            if !title.is_empty() &&
                title != "New Tab" &&
                title != "Новая вкладка" &&
                title != "Bento" &&
                title != "nightTab" =>
        {
            title
        },
        (_, Some(url))
            if url.as_str().starts_with("servo:newtab") ||
                url.as_str().contains("nighttab/index.html") ||
                url.as_str().contains("newtab.html") =>
        {
            "Новая вкладка".into()
        },
        (Some(title), _) if !title.is_empty() => title,
        (_, Some(url)) => url.to_string(),
        _ => "Новая вкладка".into(),
    }
}

fn paint_omnibox_mark(ui: &Ui, center: Pos2, secure: bool, color: Color32) {
    let stroke = Stroke::new(1.2, color);
    if secure {
        let body = Rect::from_center_size(Pos2::new(center.x, center.y + 1.5), Vec2::new(8.0, 6.0));
        ui.painter()
            .rect_stroke(body, CornerRadius::same(1), stroke, StrokeKind::Inside);
        ui.painter().circle_stroke(Pos2::new(center.x, center.y - 2.0), 2.6, stroke);
    } else {
        ui.painter().circle_stroke(center, 4.2, stroke);
        ui.painter().line_segment(
            [
                Pos2::new(center.x + 3.0, center.y + 3.0),
                Pos2::new(center.x + 6.0, center.y + 6.0),
            ],
            stroke,
        );
    }
}

fn truncate_to_width(text: &str, max_width: f32, char_width: f32) -> String {
    if max_width <= char_width {
        return String::new();
    }
    let max_chars = ((max_width / char_width).floor() as usize).max(1);
    let count = text.chars().count();
    if count > max_chars {
        let truncated: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{truncated}…")
    } else {
        text.to_string()
    }
}

fn paint_icon_button(ui: &mut Ui, size: f32, enabled: bool, tip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let palette = BrowserPalette::chrome();
    let hovered = enabled && response.hovered();
    if hovered {
        ui.painter()
            .rect_filled(rect.shrink(1.0), CornerRadius::same(6), palette.icon_hover);
    }
    response.on_hover_text(tip)
}

fn paint_menu_glyph(ui: &Ui, rect: Rect) {
    let palette = BrowserPalette::chrome();
    let stroke = Stroke::new(1.4, palette.icon);
    let c = rect.center();
    for dy in [-5.0, 0.0, 5.0] {
        ui.painter()
            .hline((c.x - 6.0)..=(c.x + 6.0), c.y + dy, stroke);
    }
}

fn paint_nav_glyph(ui: &Ui, rect: Rect, glyph: &str, enabled: bool) {
    let palette = BrowserPalette::chrome();
    let color = if enabled {
        palette.icon
    } else {
        Color32::from_rgb(0x6B, 0x6B, 0x73)
    };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(16.0),
        color,
    );
}

enum CaptionKind {
    Minimize,
    Maximize,
    Restore,
    Close,
}

fn paint_caption_button(ui: &mut Ui, width: f32, height: f32, kind: CaptionKind) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let palette = BrowserPalette::chrome();
    let hovered = response.hovered();
    let fill = match kind {
        CaptionKind::Close if hovered => palette.danger,
        _ if hovered => palette.icon_hover,
        _ => Color32::TRANSPARENT,
    };
    if fill != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
    }

    let color = if matches!(kind, CaptionKind::Close) && hovered {
        Color32::WHITE
    } else {
        palette.icon
    };
    let stroke = Stroke::new(1.2, color);
    let c = rect.center();
    match kind {
        CaptionKind::Minimize => {
            ui.painter()
                .hline((c.x - 5.0)..=(c.x + 5.0), c.y + 0.5, stroke);
        },
        CaptionKind::Maximize => {
            let r = Rect::from_center_size(c, Vec2::splat(10.0));
            ui.painter()
                .rect_stroke(r, CornerRadius::ZERO, stroke, StrokeKind::Inside);
        },
        CaptionKind::Restore => {
            let back = Rect::from_min_size(Pos2::new(c.x - 3.0, c.y - 6.0), Vec2::splat(8.0));
            let front = Rect::from_min_size(Pos2::new(c.x - 6.0, c.y - 3.0), Vec2::splat(8.0));
            ui.painter()
                .rect_stroke(back, CornerRadius::ZERO, stroke, StrokeKind::Inside);
            if fill != Color32::TRANSPARENT {
                ui.painter().rect_filled(front, CornerRadius::ZERO, fill);
            }
            ui.painter()
                .rect_stroke(front, CornerRadius::ZERO, stroke, StrokeKind::Inside);
        },
        CaptionKind::Close => {
            ui.painter().line_segment(
                [Pos2::new(c.x - 5.0, c.y - 5.0), Pos2::new(c.x + 5.0, c.y + 5.0)],
                stroke,
            );
            ui.painter().line_segment(
                [Pos2::new(c.x + 5.0, c.y - 5.0), Pos2::new(c.x - 5.0, c.y + 5.0)],
                stroke,
            );
        },
    }
    response
}

fn handle_window_drag(response: &Response, winit_window: &Window) {
    if response.drag_started() {
        let _ = winit_window.drag_window();
    }
    if response.double_clicked() {
        winit_window.set_maximized(!winit_window.is_maximized());
    }
}

/// Draw one tab as a slightly rounded rectangle. Returns the close-button response via clicks.
#[allow(clippy::too_many_arguments)]
fn draw_tab(
    ui: &mut Ui,
    window: &ServoShellWindow,
    webview: WebView,
    width: f32,
    metrics: ChromeMetrics,
    favicon: Option<egui::load::SizedTexture>,
) {
    let palette = BrowserPalette::chrome();
    let active = window.active_webview().map(|active| active.id()) == Some(webview.id());
    let label = tab_label(&webview);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, metrics.tab_height), Sense::click());

    let fill = if active {
        palette.tab_active
    } else if response.hovered() {
        palette.tab_hover
    } else {
        palette.tab_inactive
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(metrics.tab_radius), fill);

    let show_close = width >= 72.0;
    let show_title = width >= 64.0;
    let close_size = 18.0;
    let mut cursor_x = rect.left() + 8.0;
    let mid_y = rect.center().y;

    if let Some(texture) = favicon {
        let icon_rect = Rect::from_center_size(Pos2::new(cursor_x + 8.0, mid_y), Vec2::splat(16.0));
        ui.painter().image(
            texture.id,
            icon_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        cursor_x += 20.0;
    }

    let close_left = if show_close {
        rect.right() - close_size - 6.0
    } else {
        rect.right() - 6.0
    };

    if show_title {
        let title_width = (close_left - cursor_x - 4.0).max(0.0);
        let title = truncate_to_width(&label, title_width, 7.0);
        let color = if active {
            palette.text
        } else {
            palette.tab_text
        };
        ui.painter().text(
            Pos2::new(cursor_x, mid_y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(12.5),
            color,
        );
    }

    let mut close_clicked = false;
    if show_close {
        let close_rect = Rect::from_center_size(
            Pos2::new(close_left + close_size * 0.5, mid_y),
            Vec2::splat(close_size),
        );
        let close_id = ui.id().with(("tab-close", webview.id()));
        let close = ui.interact(close_rect, close_id, Sense::click());
        if close.hovered() {
            ui.painter().rect_filled(
                close_rect,
                CornerRadius::same(4),
                palette.icon_hover,
            );
        }
        ui.painter().text(
            close_rect.center(),
            Align2::CENTER_CENTER,
            "×",
            FontId::proportional(14.0),
            if active {
                palette.text
            } else {
                palette.tab_text
            },
        );
        close_clicked = close.clicked();
        let _ = close.on_hover_text("Закрыть вкладку");
    }

    if close_clicked || response.middle_clicked() {
        window.queue_user_interface_command(UserInterfaceCommand::CloseWebView(webview.id()));
    } else if !active && response.clicked() {
        window.activate_webview(webview.id());
    }

    response.on_hover_text(label);
}

pub(crate) fn tab_width_for_strip(available: f32, count: usize, metrics: ChromeMetrics) -> f32 {
    let count = count.max(1) as f32;
    let gaps = metrics.tab_gap * (count - 1.0).max(0.0);
    let per = ((available - gaps) / count).max(1.0);
    if per < metrics.tab_min_width {
        per.max(48.0)
    } else {
        per.min(metrics.tab_max_width)
    }
}

/// Tab strip: square tabs, new-tab button, optional custom caption buttons.
pub(crate) fn show_tab_strip(
    ui: &mut Ui,
    window: &ServoShellWindow,
    winit_window: &Window,
    metrics: ChromeMetrics,
    favicons: &HashMap<WebViewId, (egui::TextureHandle, egui::load::SizedTexture)>,
) {
    let palette = BrowserPalette::chrome();
    let custom_caption = !winit_window.is_decorated();
    ui.spacing_mut().item_spacing.x = metrics.tab_gap;
    ui.spacing_mut().button_padding = Vec2::ZERO;

    ui.horizontal_centered(|ui| {
        ui.add_space(metrics.pad_h);
        let caption_reserve = if custom_caption {
            metrics.caption_width * 3.0
        } else {
            0.0
        };
        let plus_reserve = metrics.new_tab_size + metrics.tab_gap + metrics.pad_h;
        let tabs_available =
            (ui.available_width() - plus_reserve - caption_reserve).max(metrics.tab_min_width);
        let webviews = window.webviews();
        let tab_width = tab_width_for_strip(tabs_available, webviews.len(), metrics);

        egui::ScrollArea::horizontal()
            .id_salt("chrome-tabs")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .max_width(tabs_available)
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = metrics.tab_gap;
                    for (_id, webview) in window.webviews() {
                        let favicon = favicons.get(&webview.id()).map(|(_, texture)| *texture);
                        draw_tab(ui, window, webview, tab_width, metrics, favicon);
                    }
                });
            });

        let plus = paint_icon_button(ui, metrics.new_tab_size, true, "Новая вкладка (Ctrl+T)");
        paint_nav_glyph(ui, plus.rect, "+", true);
        if plus.clicked() {
            window.queue_user_interface_command(UserInterfaceCommand::NewWebView);
        }

        let drag_width = (ui.available_width() - caption_reserve).max(8.0);
        let drag = ui.allocate_response(
            Vec2::new(drag_width, ui.available_height().max(metrics.tab_height)),
            Sense::click_and_drag(),
        );
        if custom_caption {
            handle_window_drag(&drag, winit_window);
        }

        if custom_caption {
            let height = metrics.tab_strip_height;
            if paint_caption_button(ui, metrics.caption_width, height, CaptionKind::Minimize)
                .clicked()
            {
                winit_window.set_minimized(true);
            }
            let maximized = winit_window.is_maximized();
            let max_kind = if maximized {
                CaptionKind::Restore
            } else {
                CaptionKind::Maximize
            };
            if paint_caption_button(ui, metrics.caption_width, height, max_kind).clicked() {
                winit_window.set_maximized(!maximized);
            }
            if paint_caption_button(ui, metrics.caption_width, height, CaptionKind::Close).clicked()
            {
                window.schedule_close();
            }
        }
    });

    let strip = ui.max_rect();
    ui.painter().hline(
        strip.left()..=strip.right(),
        strip.bottom() - 0.5,
        Stroke::new(1.0, palette.separator),
    );
}

pub(crate) struct ToolbarOutput {
    pub location_changed: bool,
    pub go: bool,
    pub location_gained_focus: bool,
    pub location_lost_focus: bool,
    pub select_len: usize,
    pub location_id: egui::Id,
}

/// Navigation toolbar: back / forward / reload, engine chip, omnibox, settings.
#[allow(clippy::too_many_arguments)]
pub(crate) fn show_toolbar(
    ui: &mut Ui,
    window: &ServoShellWindow,
    metrics: ChromeMetrics,
    location: &mut String,
    location_dirty: &mut bool,
    can_go_back: bool,
    can_go_forward: bool,
    settings_open: &mut bool,
) -> ToolbarOutput {
    let palette = BrowserPalette::chrome();
    ui.spacing_mut().item_spacing.x = 2.0;

    let mut output = ToolbarOutput {
        location_changed: false,
        go: false,
        location_gained_focus: false,
        location_lost_focus: false,
        select_len: 0,
        location_id: egui::Id::unique("location_input"),
    };

    ui.horizontal_centered(|ui| {
        ui.add_space(metrics.pad_h - 2.0);

        let back = paint_icon_button(ui, metrics.nav_size, can_go_back, "Назад");
        paint_nav_glyph(ui, back.rect, "←", can_go_back);
        if back.clicked() && can_go_back {
            window.queue_user_interface_command(UserInterfaceCommand::Back);
        }

        let forward = paint_icon_button(ui, metrics.nav_size, can_go_forward, "Вперёд");
        paint_nav_glyph(ui, forward.rect, "→", can_go_forward);
        if forward.clicked() && can_go_forward {
            window.queue_user_interface_command(UserInterfaceCommand::Forward);
        }

        let reload = paint_icon_button(ui, metrics.nav_size, true, "Обновить");
        paint_nav_glyph(ui, reload.rect, "↻", true);
        if reload.clicked() {
            window.queue_user_interface_command(UserInterfaceCommand::Reload);
        }

        ui.add_space(4.0);

        let engine_kind = window.active_engine_kind().unwrap_or(EngineKind::Servo);
        let engine_label = if metrics.compact {
            if window.active_engine_uses_servo_surface() {
                engine_kind.as_str().chars().next().unwrap_or('S').to_string()
            } else {
                format!("{}*", engine_kind.as_str().chars().next().unwrap_or('A'))
            }
        } else if window.active_engine_uses_servo_surface() {
            engine_kind.as_str().to_owned()
        } else {
            format!("{}*", engine_kind.as_str())
        };
        let engine_width = if metrics.compact { 28.0 } else { 68.0 };
        let (engine_rect, engine) =
            ui.allocate_exact_size(Vec2::new(engine_width, metrics.nav_size), Sense::click());
        let engine_fill = if engine.hovered() {
            palette.tab_hover
        } else {
            palette.tab_inactive
        };
        ui.painter()
            .rect_filled(engine_rect, CornerRadius::same(5), engine_fill);
        ui.painter().text(
            engine_rect.center(),
            Align2::CENTER_CENTER,
            engine_label,
            FontId::proportional(if metrics.compact { 12.0 } else { 11.0 }),
            palette.text,
        );
        if engine
            .on_hover_text("Переключить движок этой вкладки (Servo ↔ ArkWeb)")
            .clicked()
        {
            window.queue_user_interface_command(UserInterfaceCommand::CycleEngine);
        }

        ui.add_space(6.0);

        let settings_reserve = metrics.nav_size + metrics.pad_h + 4.0;
        let omnibox_width = (ui.available_width() - settings_reserve).max(96.0);
        let (omnibox_rect, _) = ui.allocate_exact_size(
            Vec2::new(omnibox_width, metrics.omnibox_height),
            Sense::hover(),
        );
        ui.painter().rect_filled(
            omnibox_rect,
            CornerRadius::same(metrics.omnibox_radius),
            palette.omnibox,
        );
        ui.painter().rect_stroke(
            omnibox_rect,
            CornerRadius::same(metrics.omnibox_radius),
            Stroke::new(1.0, palette.separator),
            StrokeKind::Inside,
        );

        let on_newtab = (location.starts_with("servo:newtab") ||
            location.contains("nighttab/index.html") ||
            location.contains("newtab.html")) &&
            !*location_dirty;
        let hint = if on_newtab {
            "Введите запрос или адрес"
        } else {
            "Поиск или адрес"
        };
        let mut display = if on_newtab {
            String::new()
        } else {
            location.clone()
        };
        output.select_len = display.len();

        let https = display.starts_with("https://");
        paint_omnibox_mark(
            ui,
            Pos2::new(omnibox_rect.left() + 16.0, omnibox_rect.center().y),
            https,
            palette.tab_text,
        );

        let edit_rect = Rect::from_min_max(
            Pos2::new(omnibox_rect.left() + 28.0, omnibox_rect.top() + 2.0),
            Pos2::new(omnibox_rect.right() - 8.0, omnibox_rect.bottom() - 2.0),
        );
        let location_field = ui.put(
            edit_rect,
            egui::TextEdit::singleline(&mut display)
                .id(output.location_id)
                .hint_text(egui::RichText::new(hint).color(palette.tab_text))
                .text_color(palette.text)
                .frame(egui::Frame::NONE)
                .desired_width(edit_rect.width()),
        );
        if location_field.has_focus() {
            ui.painter().rect_stroke(
                omnibox_rect,
                CornerRadius::same(metrics.omnibox_radius),
                Stroke::new(1.5, palette.accent),
                StrokeKind::Inside,
            );
        }

        if location_field.changed() {
            *location = display;
            *location_dirty = true;
            output.location_changed = true;
        }
        output.location_gained_focus = location_field.gained_focus();
        output.location_lost_focus = location_field.lost_focus();
        if output.location_lost_focus && ui.ctx().input(|i| i.key_pressed(egui::Key::Enter)) {
            output.go = true;
        }

        let focus_location = ui.ctx().input_mut(|i| {
            if cfg!(target_os = "macos") {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::L)
            } else {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::L) ||
                    i.consume_key(egui::Modifiers::ALT, egui::Key::D)
            }
        });
        if focus_location {
            location_field.request_focus();
        }

        ui.add_space(4.0);
        let settings = paint_icon_button(ui, metrics.nav_size, true, "Настройки");
        paint_menu_glyph(ui, settings.rect);
        if settings.clicked() {
            *settings_open = !*settings_open;
        }
        ui.add_space(metrics.pad_h - 2.0);
    });

    let bar = ui.max_rect();
    ui.painter().hline(
        bar.left()..=bar.right(),
        bar.bottom() - 0.5,
        Stroke::new(1.0, palette.separator),
    );

    output
}
