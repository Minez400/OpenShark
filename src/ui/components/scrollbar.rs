use gpui::{IntoElement, ScrollHandle, div, prelude::*, px};

use crate::ui::theme::{BORDER_STRONG, TEXT_MUTED, c_rgb, c_rgba};

/// Minimal thin vertical scrollbar overlay bound to a GPUI `ScrollHandle`.
/// Gives users immediate visual feedback whenever an inspector panel has more content below.
pub fn scroll_indicator(handle: &ScrollHandle) -> impl IntoElement {
    let max_offset = f32::from(handle.max_offset().y);
    if max_offset <= 1.0 {
        return div().into_any_element();
    }
    let current = (-f32::from(handle.offset().y)).clamp(0.0, max_offset);
    let progress = (current / max_offset).clamp(0.0, 1.0);
    let viewport_h = f32::from(handle.bounds().size.height).max(120.0);
    let total_h = viewport_h + max_offset;
    let thumb_h = ((viewport_h / total_h) * (viewport_h - 16.0)).clamp(32.0, viewport_h * 0.65);
    let travel = (viewport_h - 16.0 - thumb_h).max(0.0);
    let thumb_top = 8.0 + progress * travel;

    div()
        .absolute()
        .right(px(3.))
        .top(px(6.))
        .bottom(px(6.))
        .w(px(5.))
        .rounded_full()
        .bg(c_rgba(0xFFFFFF08))
        .child(
            div()
                .absolute()
                .top(px((thumb_top - 6.0).max(0.0)))
                .left_0()
                .w(px(5.))
                .h(px(thumb_h))
                .rounded_full()
                .bg(c_rgb(if progress > 0.01 {
                    TEXT_MUTED
                } else {
                    BORDER_STRONG
                })),
        )
        .into_any_element()
}
