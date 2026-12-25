use gpui::{App, ClickEvent, IntoElement, Window, div, prelude::*, px};

use crate::model::i18n::{Language, tr};
use crate::model::x6_state::ChargingState;
use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::tooltip::with_tooltip;
use crate::ui::theme::{
    BG_APP, BG_CONTROL, BG_HOVER, BORDER_SUBTLE, DIVIDER, ERROR, ERROR_SOFT, SUCCESS, TEXT_PRIMARY,
    TEXT_SECONDARY, WARNING, WARNING_SOFT, c_rgb,
};

/// Returns `(fill_color_hex, soft_bg_hex, border_hex)` for a battery percentage & charging state.
pub fn battery_palette(percent: u8, charging: ChargingState) -> (u32, u32, u32) {
    if charging == ChargingState::Charging {
        return (SUCCESS, BG_CONTROL, DIVIDER);
    }
    if percent <= 20 {
        (ERROR, ERROR_SOFT, 0x5C232B)
    } else if percent <= 45 {
        (WARNING, WARNING_SOFT, 0x4D3915)
    } else {
        (SUCCESS, BG_CONTROL, DIVIDER)
    }
}

/// Computes inner bar width in pixels (`1.5..=12.0`) proportional to `0..=100%`.
pub fn battery_fill_px(percent: u8) -> f32 {
    let clamped = f32::from(percent.min(100));
    ((clamped / 100.0) * 12.0).clamp(1.5, 12.0)
}

/// Dynamic top-bar battery chip shown ONLY when the active mouse reports real battery telemetry.
/// Renders a proportional vector battery gauge (or charging bolt when charging) and jumps to System view on click.
pub fn battery_top_badge<F>(
    percent: u8,
    charging: ChargingState,
    lang: Language,
    on_click: F,
) -> impl IntoElement
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let pct = percent.min(100);
    let (accent_col, bg_col, border_col) = battery_palette(pct, charging);
    let fill_w = battery_fill_px(pct);

    let state_desc = match charging {
        ChargingState::Charging => tr(lang, "Carregando", "Charging"),
        ChargingState::Full => tr(lang, "Carga completa", "Fully charged"),
        ChargingState::Discharging | ChargingState::Unknown => {
            if pct <= 20 {
                tr(lang, "Bateria baixa", "Low battery")
            } else {
                tr(lang, "Na bateria", "On battery")
            }
        }
    };
    let tooltip_text = format!(
        "{pct}% · {state_desc} — {}",
        tr(
            lang,
            "Ver energia e hibernação",
            "View power & sleep settings"
        )
    );

    let battery_graphic = if charging == ChargingState::Charging {
        div()
            .flex()
            .items_center()
            .justify_center()
            .child(icon(Icon::BatteryCharging, 13.0, c_rgb(accent_col)))
            .into_any_element()
    } else {
        div()
            .flex()
            .items_center()
            .gap(px(1.0))
            .child(
                div()
                    .w(px(16.0))
                    .h(px(9.5))
                    .p(px(1.5))
                    .rounded(px(2.5))
                    .bg(c_rgb(BG_APP))
                    .border_1()
                    .border_color(c_rgb(if pct <= 20 {
                        accent_col
                    } else {
                        TEXT_SECONDARY
                    }))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .w(px(fill_w))
                            .h_full()
                            .rounded(px(1.0))
                            .bg(c_rgb(accent_col)),
                    ),
            )
            .child(
                div()
                    .w(px(1.8))
                    .h(px(4.5))
                    .rounded_r(px(1.0))
                    .bg(c_rgb(if pct <= 20 {
                        accent_col
                    } else {
                        TEXT_SECONDARY
                    })),
            )
            .into_any_element()
    };

    with_tooltip(
        div()
            .id("hdr-battery-chip")
            .px_2p5()
            .py_1()
            .rounded_full()
            .bg(c_rgb(bg_col))
            .border_1()
            .border_color(c_rgb(border_col))
            .flex()
            .items_center()
            .gap_1p5()
            .cursor_pointer()
            .hover(|s| s.bg(c_rgb(BG_HOVER)).border_color(c_rgb(BORDER_SUBTLE)))
            .on_click(on_click)
            .child(battery_graphic)
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(c_rgb(if pct <= 20 && charging != ChargingState::Charging {
                        accent_col
                    } else {
                        TEXT_PRIMARY
                    }))
                    .child(format!("{pct}%")),
            ),
        tooltip_text,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_fill_and_palette_scale_with_level() {
        assert_eq!(battery_fill_px(100), 12.0);
        assert_eq!(battery_fill_px(50), 6.0);
        assert!(battery_fill_px(0) >= 1.5);

        assert_eq!(battery_palette(15, ChargingState::Discharging).0, ERROR);
        assert_eq!(battery_palette(35, ChargingState::Discharging).0, WARNING);
        assert_eq!(battery_palette(80, ChargingState::Discharging).0, SUCCESS);
        assert_eq!(battery_palette(10, ChargingState::Charging).0, SUCCESS);
    }
}
