//! Frosted-glass transparent theme layer for compositor blur (Hyprland / Wayland / macOS / Windows).
//!
//! Kept isolated in its own submodule so upstream theme/settings changes merge cleanly.

use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use gpui::prelude::*;
use gpui::{
    AnyElement, App, ElementId, Entity, FontWeight, SharedString, Window,
    WindowBackgroundAppearance, div,
};
use serde_json::json;

use crate::app::AppStore;
use crate::i18n::{Lang, t};
use crate::system::{SystemManager, window_state::ShellSettings};
use crate::ui::icons::{IconKind, icon};
use crate::ui::stepped_slider::{Scale, SteppedSlider};
use crate::ui::theme::{Palette, hex, hexa, sync_gpui_component_theme};
use crate::ui::zoom::px;

pub const MIN_OPACITY: i16 = 20;
pub const MAX_OPACITY: i16 = 95;
pub const DEFAULT_OPACITY: i16 = 55;
pub const OPACITY_STEPS: &'static [i16] = &[25, 40, 55, 70, 85, 95];

/// Disabled by default in static state so upstream palette unit tests see opaque palettes
/// unless explicitly activated from `ShellSettings` at app startup.
static ENABLED: AtomicBool = AtomicBool::new(false);
static OPACITY: AtomicU8 = AtomicU8::new(DEFAULT_OPACITY as u8);

pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
}

#[inline]
pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn set_opacity(percent: i16) {
    let clamped = percent.clamp(MIN_OPACITY, MAX_OPACITY) as u8;
    OPACITY.store(clamped, Ordering::Relaxed);
}

#[inline]
pub fn opacity() -> u8 {
    OPACITY.load(Ordering::Relaxed)
}

pub fn sync_from_settings(cfg: &ShellSettings) {
    set_enabled(cfg.transparent_theme);
    set_opacity(cfg.transparent_opacity);
}

/// Compact cache tag for `sync_gpui_component_theme` invalidation.
#[inline]
pub fn state_tag() -> u16 {
    if is_enabled() {
        0x0100 | u16::from(opacity())
    } else {
        0
    }
}

#[inline]
pub fn window_background() -> WindowBackgroundAppearance {
    if is_enabled() {
        WindowBackgroundAppearance::Blurred
    } else {
        WindowBackgroundAppearance::Opaque
    }
}

/// Piecewise linear alpha curve anchored at `DEFAULT_OPACITY` (55%), scaling down toward
/// crystal-clear glass at `MIN_OPACITY` (20%) and up toward dense frost at `MAX_OPACITY` (95%).
#[inline]
fn alpha_for(base_55: f32, lo_20: f32, hi_95: f32, pct: u8) -> f32 {
    let p = f32::from(pct.clamp(MIN_OPACITY as u8, MAX_OPACITY as u8));
    let mid = DEFAULT_OPACITY as f32;
    let lo = MIN_OPACITY as f32;
    let hi = MAX_OPACITY as f32;
    let a = if p <= mid {
        let t = (p - lo) / (mid - lo);
        lo_20 + (base_55 - lo_20) * t
    } else {
        let t = (p - mid) / (hi - mid);
        base_55 + (hi_95 - base_55) * t
    };
    a.clamp(0.0, 1.0)
}

/// Transform any upstream `Palette` (Obsidian Dark, OLED Black, or Light) into a layered
/// frosted-glass palette designed to sit over native compositor blur.
pub fn apply(pal: Palette) -> Palette {
    if !is_enabled() {
        return pal;
    }
    apply_with_opacity(pal, opacity())
}

pub fn apply_with_opacity(mut pal: Palette, pct: u8) -> Palette {

    if pal.is_oled {
        pal.bg = pal.bg.alpha(alpha_for(0.06, 0.00, 0.42, pct));
        pal.chat_bg = pal.chat_bg.alpha(alpha_for(0.26, 0.08, 0.76, pct));
        pal.bg2 = pal.bg2.alpha(alpha_for(0.42, 0.16, 0.86, pct));
        pal.rail = pal.rail.alpha(alpha_for(0.56, 0.24, 0.90, pct));
        pal.panel2 = pal.panel2.alpha(alpha_for(0.60, 0.28, 0.88, pct));
        pal.surface = pal.surface.alpha(alpha_for(0.64, 0.34, 0.90, pct));
        pal.surface2 = pal.surface2.alpha(alpha_for(0.74, 0.48, 0.94, pct));
        pal.surface3 = pal.surface3.alpha(alpha_for(0.80, 0.56, 0.95, pct));
        pal.composer_bg = pal.composer_bg.alpha(alpha_for(0.72, 0.42, 0.92, pct));
        pal.pinned_bg = pal.pinned_bg.alpha(alpha_for(0.68, 0.36, 0.88, pct));
        pal.glass = pal.glass.alpha(alpha_for(0.84, 0.60, 0.96, pct));
        pal.control_track = pal.control_track.alpha(alpha_for(0.48, 0.22, 0.78, pct));
        pal.mine = pal.mine.alpha(alpha_for(0.80, 0.54, 0.95, pct));
        pal.overlay = pal.overlay.alpha(alpha_for(0.52, 0.34, 0.70, pct));
        pal.line_soft = hexa(0xffffff, 0.10);
        pal.border = hexa(0xffffff, 0.16);
        pal.border_strong = hexa(0xffffff, 0.27);
        pal.mine_border = pal.mine_border.alpha(0.44);
        pal.hover_subtle = hexa(0xffffff, 0.10);
        pal.muted = hex(0xb3b3bc);
        pal.faint = hex(0x95959e);
    } else if pal.is_dark {
        pal.bg = pal.bg.alpha(alpha_for(0.08, 0.00, 0.45, pct));
        pal.chat_bg = pal.chat_bg.alpha(alpha_for(0.28, 0.08, 0.78, pct));
        pal.bg2 = pal.bg2.alpha(alpha_for(0.44, 0.16, 0.86, pct));
        pal.rail = pal.rail.alpha(alpha_for(0.56, 0.24, 0.90, pct));
        pal.panel2 = pal.panel2.alpha(alpha_for(0.60, 0.28, 0.88, pct));
        pal.surface = pal.surface.alpha(alpha_for(0.62, 0.34, 0.90, pct));
        pal.surface2 = pal.surface2.alpha(alpha_for(0.74, 0.48, 0.94, pct));
        pal.surface3 = pal.surface3.alpha(alpha_for(0.80, 0.56, 0.95, pct));
        pal.composer_bg = pal.composer_bg.alpha(alpha_for(0.72, 0.42, 0.92, pct));
        pal.pinned_bg = pal.pinned_bg.alpha(alpha_for(0.66, 0.36, 0.88, pct));
        pal.glass = pal.glass.alpha(alpha_for(0.82, 0.58, 0.96, pct));
        pal.control_track = pal.control_track.alpha(alpha_for(0.44, 0.20, 0.76, pct));
        pal.mine = pal.mine.alpha(alpha_for(0.80, 0.54, 0.95, pct));
        pal.overlay = pal.overlay.alpha(alpha_for(0.46, 0.30, 0.66, pct));
        pal.line_soft = hexa(0xffffff, 0.09);
        pal.border = hexa(0xffffff, 0.14);
        pal.border_strong = hexa(0xffffff, 0.24);
        pal.mine_border = pal.mine_border.alpha(0.42);
        pal.hover_subtle = hexa(0xffffff, 0.09);
        pal.muted = hex(0xa2b0c7);
        pal.faint = hex(0x8391a8);
    } else {
        pal.bg = pal.bg.alpha(alpha_for(0.12, 0.00, 0.50, pct));
        pal.chat_bg = pal.chat_bg.alpha(alpha_for(0.36, 0.14, 0.84, pct));
        pal.bg2 = pal.bg2.alpha(alpha_for(0.52, 0.24, 0.90, pct));
        pal.rail = pal.rail.alpha(alpha_for(0.74, 0.46, 0.94, pct));
        pal.panel2 = pal.panel2.alpha(alpha_for(0.68, 0.38, 0.92, pct));
        pal.surface = pal.surface.alpha(alpha_for(0.76, 0.48, 0.94, pct));
        pal.surface2 = pal.surface2.alpha(alpha_for(0.78, 0.52, 0.94, pct));
        pal.surface3 = pal.surface3.alpha(alpha_for(0.84, 0.60, 0.96, pct));
        pal.composer_bg = pal.composer_bg.alpha(alpha_for(0.80, 0.52, 0.95, pct));
        pal.pinned_bg = pal.pinned_bg.alpha(alpha_for(0.76, 0.48, 0.92, pct));
        pal.glass = pal.glass.alpha(alpha_for(0.86, 0.64, 0.97, pct));
        pal.control_track = pal.control_track.alpha(alpha_for(0.54, 0.28, 0.82, pct));
        pal.mine = pal.mine.alpha(alpha_for(0.82, 0.58, 0.96, pct));
        pal.overlay = pal.overlay.alpha(alpha_for(0.28, 0.18, 0.44, pct));
        pal.line_soft = hexa(0x0f172a, 0.09);
        pal.border = hexa(0x0f172a, 0.15);
        pal.border_strong = hexa(0x0f172a, 0.24);
        pal.mine_border = pal.mine_border.alpha(0.32);
        pal.hover_subtle = hexa(0x0f172a, 0.08);
        pal.muted = hex(0x4b5563);
        pal.faint = hex(0x647080);
    }

    pal
}

fn patch_transparent(
    store: &Entity<AppStore>,
    patch: serde_json::Value,
    window: Option<&mut Window>,
    cx: &mut App,
) {
    let next = SystemManager::update_shell_settings(patch);
    let theme_now = next.theme.clone();
    sync_from_settings(&next);
    store.update(cx, |s, cx| {
        s.shell_settings = next;
        cx.notify();
    });
    sync_gpui_component_theme(&theme_now, window, cx);
}

fn row_icon(kind: IconKind, pal: Palette) -> gpui::Div {
    div()
        .size(px(26.0))
        .rounded(px(7.5))
        .bg(pal.accent_soft)
        .border_1()
        .border_color(pal.accent_border)
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .child(icon(kind, 14.0, pal.accent_fg))
}

fn switch_pill(
    id: impl Into<ElementId>,
    checked: bool,
    pal: Palette,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let track_bg = if checked {
        pal.accent
    } else if pal.is_dark {
        hexa(0xffffff, 0.14)
    } else {
        pal.surface3
    };
    let track_border = if checked {
        pal.accent_border
    } else {
        pal.border_strong
    };
    let knob_bg = if checked { pal.accent_ink } else { hex(0xffffff) };

    div()
        .id(id)
        .w(px(40.0))
        .h(px(22.0))
        .p(px(2.0))
        .rounded_full()
        .bg(track_bg)
        .border_1()
        .border_color(track_border)
        .flex()
        .items_center()
        .flex_shrink_0()
        .when(checked, |d| d.justify_end())
        .when(!checked, |d| d.justify_start())
        .cursor_pointer()
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_toggle(!checked, window, cx);
        })
        .child(div().size(px(16.0)).rounded_full().bg(knob_bg).shadow_sm())
        .into_any_element()
}

/// Settings → General rows (toggle + opacity slider when active), styled identically
/// to the surrounding `appearance_group` rows.
pub fn settings_rows(
    store: Entity<AppStore>,
    lang: Lang,
    cfg: &ShellSettings,
    pal: Palette,
) -> Vec<AnyElement> {
    let enabled = cfg.transparent_theme;
    let st_row = store.clone();
    let st_sw = store.clone();

    let toggle_row = div()
        .id("set-transparent-theme")
        .w_full()
        .px(px(12.0))
        .py(px(7.0))
        .border_t_1()
        .border_color(pal.line_soft)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .cursor_pointer()
        .hover(move |s| s.bg(pal.surface2))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            patch_transparent(
                &st_row,
                json!({ "transparent_theme": !enabled }),
                Some(window),
                cx,
            );
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(9.0))
                .min_w_0()
                .child(row_icon(IconKind::Sparkles, pal))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.5))
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(pal.text)
                                .child(t(lang, "Nền kính trong suốt", "Transparent glass")),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(pal.muted)
                                .child(SharedString::from(t(
                                    lang,
                                    "Kết hợp hiệu ứng làm mờ nền của hệ thống (Hyprland / Blur)",
                                    "Translucent surfaces paired with compositor blur",
                                ))),
                        ),
                ),
        )
        .child(switch_pill(
            "set-transparent-theme-sw",
            enabled,
            pal,
            move |next, window, cx| {
                patch_transparent(
                    &st_sw,
                    json!({ "transparent_theme": next }),
                    Some(window),
                    cx,
                );
            },
        ))
        .into_any_element();

    let mut rows = vec![toggle_row];

    if enabled {
        let opacity_label = t(lang, "Độ đậm kính", "Glass opacity");
        let st_slider = store;
        let slider_row = div()
            .w_full()
            .px(px(12.0))
            .py(px(5.5))
            .border_t_1()
            .border_color(pal.line_soft)
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .min_w_0()
                    .child(row_icon(IconKind::Eye, pal))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(pal.text)
                            .child(opacity_label),
                    ),
            )
            .child(
                div()
                    .w(px(282.0))
                    .max_w_full()
                    .flex_shrink_0()
                    .child(SteppedSlider {
                        id: "set-transparent-opacity".into(),
                        label: opacity_label,
                        inline: true,
                        percent_input_max: Some(MAX_OPACITY),
                        scale: Scale::Progressive,
                        steps: OPACITY_STEPS,
                        value: cfg.transparent_opacity,
                        default: DEFAULT_OPACITY,
                        format: |value, _| format!("{value}%"),
                        release_only: false,
                        disabled: false,
                        pal,
                        lang,
                        on_change: Rc::new(move |value, cx| {
                            patch_transparent(
                                &st_slider,
                                json!({ "transparent_opacity": value }),
                                None,
                                cx,
                            );
                        }),
                    }),
            )
            .into_any_element();
        rows.push(slider_row);
    }

    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{dark_palette, light_palette};

    #[test]
    fn alpha_curve_is_monotonic_and_bounded() {
        let mut prev = -1.0f32;
        for pct in (MIN_OPACITY as u8)..=(MAX_OPACITY as u8) {
            let a = alpha_for(0.28, 0.08, 0.78, pct);
            assert!((0.0..=1.0).contains(&a));
            assert!(a >= prev - 1e-6);
            prev = a;
        }
        assert!((alpha_for(0.28, 0.08, 0.78, DEFAULT_OPACITY as u8) - 0.28).abs() < 1e-5);
    }

    #[test]
    fn apply_layers_alphas_hierarchically() {
        let dark = dark_palette();
        let light = light_palette();

        let td = apply_with_opacity(dark, DEFAULT_OPACITY as u8);
        let tl = apply_with_opacity(light, DEFAULT_OPACITY as u8);

        assert!(td.bg.a < td.chat_bg.a);
        assert!(td.chat_bg.a < td.bg2.a);
        assert!(td.bg2.a < td.rail.a);
        assert!(td.chat_bg.a < td.surface2.a);
        assert!(td.surface2.a <= td.glass.a);

        assert!(tl.bg.a < tl.chat_bg.a);
        assert!(tl.chat_bg.a < tl.bg2.a);
        assert!(tl.bg2.a < tl.rail.a);
    }
}
