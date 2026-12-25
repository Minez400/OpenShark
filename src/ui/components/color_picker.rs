use std::rc::Rc;

use gpui::{App, ClipboardItem, IntoElement, SharedString, Window, div, prelude::*, px};

use crate::ui::components::icons::{Icon, icon};
use crate::ui::components::slider::{ActiveSliderDrag, SliderRange, slider_track};
use crate::ui::theme::{
    ACCENT, BG_APP, BG_CONTROL, BG_HOVER, BG_PANEL, BORDER_SUBTLE, DIVIDER, PRESET_COLORS,
    TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, format_rgb_hex, rgb_to_gpui,
};

/// Clean 6×2 swatch grid + copyable/editable `#RRGGBB` pill + root-captured R/G/B sliders.
pub fn rgb_picker_panel<F, C, S>(
    id_prefix: &'static str,
    color: [u8; 3],
    on_change: F,
    on_commit: C,
    on_start_drag: S,
) -> impl IntoElement
where
    F: Fn([u8; 3], &mut Window, &mut App) + 'static,
    C: Fn(&mut Window, &mut App) + 'static,
    S: Fn(ActiveSliderDrag, &mut Window, &mut App) + 'static,
{
    let on_change = Rc::new(on_change);
    let on_commit = Rc::new(on_commit);
    let on_start_drag = Rc::new(on_start_drag);
    let hex_str = format_rgb_hex(color);
    let hex_copy = hex_str.clone();

    let make_row =
        |offset: usize| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_1p5()
                .children(PRESET_COLORS[offset..offset + 6].iter().enumerate().map(
                    |(j, &preset)| {
                        let idx = offset + j;
                        let cb = on_change.clone();
                        let commit = on_commit.clone();
                        let selected = preset == color;
                        let dot = div()
                            .id((id_prefix, idx))
                            .size(px(22.))
                            .rounded_full()
                            .bg(rgb_to_gpui(preset))
                            .border_color(c_rgb(if selected { 0xFFFFFF } else { BG_PANEL }))
                            .cursor_pointer()
                            .hover(|s| s.border_color(c_rgb(0xFFFFFF)))
                            .on_click(move |_, w, cx| {
                                cb(preset, w, cx);
                                commit(w, cx);
                            });
                        if selected {
                            dot.border_2().shadow_sm()
                        } else {
                            dot.border_1()
                        }
                    },
                ))
        };

    let channel_row = |ch_idx: usize, label: &'static str, val: u8, tint: u32| {
        let cb = on_change.clone();
        let commit = on_commit.clone();
        let start_drag = on_start_drag.clone();
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .w(px(12.))
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(c_rgb(tint))
                    .child(label),
            )
            .child(slider_track(
                SharedString::from(format!("{id_prefix}-ch-{ch_idx}")),
                SliderRange::new(f32::from(val), 0.0, 255.0, 1.0),
                c_rgb(tint),
                move |next, w, cx| {
                    let mut updated = color;
                    updated[ch_idx] = next.round().clamp(0.0, 255.0) as u8;
                    cb(updated, w, cx);
                },
                move |w, cx| commit(w, cx),
                move |drag, w, cx| start_drag(drag, w, cx),
            ))
            .child(
                div()
                    .w(px(26.))
                    .text_xs()
                    .text_color(c_rgb(TEXT_MUTED))
                    .child(val.to_string()),
            )
    };

    div()
        .flex()
        .flex_col()
        .gap_2p5()
        .p_3()
        .rounded_xl()
        .bg(c_rgb(BG_APP))
        .border_1()
        .border_color(c_rgb(DIVIDER))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .size(px(16.))
                                .rounded_md()
                                .bg(rgb_to_gpui(color))
                                .border_1()
                                .border_color(c_rgb(BORDER_SUBTLE)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(c_rgb(TEXT_PRIMARY))
                                .child(hex_str),
                        ),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-copy-hex")))
                        .px_2()
                        .py_0p5()
                        .rounded_md()
                        .bg(c_rgb(BG_CONTROL))
                        .border_1()
                        .border_color(c_rgb(DIVIDER))
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_xs()
                        .text_color(c_rgb(TEXT_SECONDARY))
                        .cursor_pointer()
                        .hover(|s| {
                            s.bg(c_rgb(BG_HOVER))
                                .border_color(c_rgb(ACCENT))
                                .text_color(c_rgb(TEXT_PRIMARY))
                        })
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(hex_copy.clone()));
                        })
                        .child(icon(Icon::Copy, 11.5, c_rgb(TEXT_SECONDARY)))
                        .child("HEX"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(make_row(0))
                .child(make_row(6)),
        )
        .child(channel_row(0, "R", color[0], 0xEF4444))
        .child(channel_row(1, "G", color[1], 0x22C55E))
        .child(channel_row(2, "B", color[2], 0x3B82F6))
}
